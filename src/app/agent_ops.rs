// @Time    : 2026/12/9 12:00
// @Author  : fzf
// @FileName: agent_ops.rs
// @Software: Siskin

//! 代理抽屉的应用层逻辑：Agent CLI 识别、统计、PR、提示队列与预览。
//! 从 `workspace_ops.rs` 按行搬出，逻辑未改。

use super::SiskinApp;

impl SiskinApp {
    /// 按会话 shell pid 扫 `/proc` 认 Agent CLI；有变化返回 `true`。
    /// 扫不到时关掉已开的「代理」页：无数据源不显示。
    pub(crate) fn refresh_agents(&mut self, now: std::time::Instant) -> bool {
        if now.duration_since(self.agents_scanned) < std::time::Duration::from_secs(2) {
            return false;
        }
        self.agents_scanned = now;
        let roots: Vec<(u64, i32)> = self
            .sessions
            .iter()
            .filter_map(|(_, session)| Some((session.id, session.pty()?.child_pid()?)))
            .collect();
        let pids: Vec<i32> = roots.iter().map(|root| root.1).collect();
        let found = crate::io::procs::agent_cli_names(&pids);
        let next: Vec<(u64, String)> = roots
            .iter()
            .filter_map(|(id, pid)| {
                found
                    .iter()
                    .find(|hit| hit.0 == *pid)
                    .map(|hit| (*id, hit.1.clone()))
            })
            .collect();
        let agent_roots: Vec<(u64, i32)> = roots
            .iter()
            .filter(|(id, _)| next.iter().any(|agent| agent.0 == *id))
            .copied()
            .collect();
        let agent_pids: Vec<i32> = agent_roots.iter().map(|root| root.1).collect();
        let ports: std::collections::HashMap<u64, Vec<u16>> =
            crate::io::procs::listening_ports(&agent_pids)
                .into_iter()
                .filter_map(|(pid, ports)| {
                    agent_roots
                        .iter()
                        .find(|root| root.1 == pid)
                        .map(|root| (root.0, ports))
                })
                .collect();
        if next == self.agents && ports == self.agent_ports {
            return false;
        }
        self.agents = next;
        self.agent_ports = ports;
        if self.agents.is_empty()
            && self.surface.drawer() == Some(crate::domain::surface::Drawer::Agents)
        {
            self.toggle_drawer(crate::domain::surface::Drawer::Agents);
        }
        true
    }
}

impl SiskinApp {
    /// 代理会话目录的 diff 统计：后台跑 `git diff --numstat`，5 秒限频。
    /// 非仓库 / 失败的会话不进结果，卡片就不显示统计行。
    pub(crate) fn refresh_agent_stats(&mut self, cx: &mut gpui::Context<Self>) {
        if self.agents.is_empty() {
            self.agent_stats.clear();
            return;
        }
        if self.agent_stats_pending
            || self
                .agent_stats_at
                .is_some_and(|at| at.elapsed() < std::time::Duration::from_secs(5))
        {
            return;
        }
        let dirs: Vec<(u64, std::path::PathBuf)> = self
            .agents
            .iter()
            .filter_map(|(id, _)| {
                let session = self.sessions.get(self.sessions.position(*id)?)?;
                let dir = session
                    .pty()
                    .and_then(|pty| pty.working_directory())
                    .or_else(|| session.directory.clone())?;
                Some((*id, dir))
            })
            .collect();
        self.agent_stats_pending = true;
        self.agent_stats_at = Some(std::time::Instant::now());
        cx.spawn(async move |this, cx| {
            let stats = cx
                .background_executor()
                .spawn(async move {
                    dirs.into_iter()
                        .filter_map(|(id, dir)| match crate::io::git::numstat(&dir) {
                            Ok(crate::io::git::GitOutput::Text(raw)) => {
                                Some((id, crate::domain::git_changes::parse_numstat(&raw)))
                            }
                            _ => None,
                        })
                        .collect::<std::collections::HashMap<_, _>>()
                })
                .await;
            let _ = this.update(cx, |app, cx| {
                app.agent_stats_pending = false;
                if app.agent_stats != stats {
                    app.agent_stats = stats;
                    cx.notify();
                }
            });
        })
        .detach();
    }
}

impl SiskinApp {
    /// 代理会话目录的 PR：后台跑 `gh pr view`，走网络所以 60 秒限频。
    /// 没装 gh、未登录、无 PR 的会话不进结果，卡片不显示 PR 行。
    pub(crate) fn refresh_agent_prs(&mut self, cx: &mut gpui::Context<Self>) {
        if self.agents.is_empty() {
            self.agent_prs.clear();
            return;
        }
        if self.agent_prs_pending
            || self
                .agent_prs_at
                .is_some_and(|at| at.elapsed() < std::time::Duration::from_secs(60))
        {
            return;
        }
        let dirs: Vec<(u64, std::path::PathBuf)> = self
            .agents
            .iter()
            .filter_map(|(id, _)| {
                let session = self.sessions.get(self.sessions.position(*id)?)?;
                let dir = session
                    .pty()
                    .and_then(|pty| pty.working_directory())
                    .or_else(|| session.directory.clone())?;
                Some((*id, dir))
            })
            .collect();
        self.agent_prs_pending = true;
        self.agent_prs_at = Some(std::time::Instant::now());
        cx.spawn(async move |this, cx| {
            let prs = cx
                .background_executor()
                .spawn(async move {
                    dirs.into_iter()
                        .filter_map(|(id, dir)| {
                            let raw = crate::io::gh::pr_view(&dir)?;
                            Some((id, crate::domain::pull_request::parse_pr(&raw)?))
                        })
                        .collect::<std::collections::HashMap<_, _>>()
                })
                .await;
            let _ = this.update(cx, |app, cx| {
                app.agent_prs_pending = false;
                if app.agent_prs != prs {
                    app.agent_prs = prs;
                    cx.notify();
                }
            });
        })
        .detach();
    }
}

impl SiskinApp {
    /// 逐会话推进 Prompt Queue：上一条结束就把下一条写进 PTY（正文走
    /// paste，再补回车提交）。有发送返回 `true`。
    pub(crate) fn pump_prompt_queues(&mut self, now: std::time::Instant) -> bool {
        let mut sent = false;
        for index in 0..self.sessions.len() {
            let Some(session) = self.sessions.get_mut(index) else {
                continue;
            };
            if let Some(prompt) = session.prompt_queue.poll(now, session.last_output) {
                session.paste(&prompt);
                session.write(b"\r");
                sent = true;
            }
        }
        sent
    }
}

impl SiskinApp {
    /// 队列目标：当前会话在跑 Agent 时选它，否则选第一个检测到的。
    pub(crate) fn prompt_target(&self) -> Option<u64> {
        let active = self.session().id;
        self.agents
            .iter()
            .find(|(id, _)| *id == active)
            .or_else(|| self.agents.first())
            .map(|(id, _)| *id)
    }

    pub(crate) fn begin_prompt_edit(&mut self) {
        if let Some(id) = self.prompt_target() {
            self.prompt_edit = Some((id, crate::domain::text_edit::TextEdit::new(String::new())));
            self.request_focus = true;
        }
    }

    pub(crate) fn commit_prompt_edit(&mut self) {
        let Some((id, edit)) = self.prompt_edit.take() else {
            return;
        };
        if let Some(index) = self.sessions.position(id)
            && let Some(session) = self.sessions.get_mut(index)
        {
            session.prompt_queue.push(edit.text);
        }
        self.request_focus = true;
    }

    /// 输入框按键：回车入队，Esc 取消，其余是 `TextEdit` 常规编辑。
    pub(crate) fn prompt_key(&mut self, press: &crate::app::keys::KeyPress<'_>) {
        match press.key {
            "escape" => {
                self.prompt_edit = None;
                self.request_focus = true;
                return;
            }
            "enter" => {
                self.commit_prompt_edit();
                return;
            }
            _ => {}
        }
        let Some((_, edit)) = self.prompt_edit.as_mut() else {
            return;
        };
        match press.key {
            "a" if press.control || press.platform => edit.select_all(),
            "left" => edit.move_character(false, press.shift),
            "right" => edit.move_character(true, press.shift),
            "home" => edit.move_to(0, press.shift),
            "end" => edit.move_to(edit.text.len(), press.shift),
            "backspace" => edit.delete(true),
            "delete" => edit.delete(false),
            _ if !press.modified() => {
                if let Some(text) = press
                    .key_char
                    .or_else(|| (press.key.len() == 1).then_some(press.key))
                {
                    edit.replace(None, text, false);
                }
            }
            _ => {}
        }
    }
}

impl SiskinApp {
    /// 预览目标端口：队列目标会话监听的第一个端口。
    pub(crate) fn preview_port(&self) -> Option<u16> {
        let id = self.prompt_target()?;
        self.agent_ports.get(&id)?.first().copied()
    }

    /// 用系统浏览器打开 `http://localhost:<端口>`；失败只记日志。
    pub(crate) fn open_agent_preview(&mut self) {
        let Some(port) = self.preview_port() else {
            return;
        };
        let url = format!("http://localhost:{port}");
        if let Err(error) = crate::io::links::open(&crate::io::links::Target::Web(url)) {
            eprintln!("siskin: {error}");
        }
    }
}
