use super::*;

impl SiskinApp {
    pub(super) fn siskin_agent_settings(
        &self,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        div()
            .id("siskin-agent-settings")
            .debug_selector(|| "siskin-agent-settings".into())
            .flex()
            .flex_col()
            .gap(px(24.))
            .child(self.siskin_agent_setting(p, cx))
            .child(self.siskin_model_configuration(p, cx))
            .child(self.siskin_context_policy(p))
            .child(self.siskin_permission_policy(p))
            .child(self.agent_behavior_group(p, cx))
    }

    pub(super) fn external_provider_settings(
        &self,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        div()
            .id("external-providers-settings")
            .debug_selector(|| "external-providers-settings".into())
            .flex()
            .flex_col()
            .gap(px(24.))
            .child(self.detected_provider_group(p, cx))
            .when_some(self.provider_install_status(p, cx), |view, status| {
                view.child(status)
            })
            .child(self.provider_catalog_group(p, cx))
    }

    fn siskin_agent_setting(&self, p: &Palette, cx: &mut Context<Self>) -> Stateful<Div> {
        div()
            .id("siskin-agent-setting")
            .debug_selector(|| "siskin-agent-setting".into())
            .child(group_heading("默认执行器", "Siskin Agent 是内置工作区，不需要安装外部 CLI。", p))
            .child(
                div()
                    .p(px(14.))
                    .rounded(px(7.))
                    .border_1()
                    .border_color(rgb(p.accent))
                    .bg(rgb(p.tint))
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .child(
                        div()
                            .size(px(34.))
                            .rounded(px(8.))
                            .bg(rgb(p.accent))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(chrome_icon(ChromeIcon::Terminal, p.window).size(px(18.))),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(
                                label(
                                    format!(
                                        "Siskin Agent · {}",
                                        self.siskin_agent.label()
                                    ),
                                    p.ink,
                                )
                                .text_size(px(13.)),
                            )
                            .child(
                                detail(
                                    "这是 Siskin 自己的 Agent runtime：它持有任务、上下文、工具、权限和生命周期；模型只是其独立配置的一项依赖，外部 CLI 仅是并列 Provider。",
                                    p,
                                )
                                .text_size(px(11.))
                                .mt(px(4.)),
                            ),
                    )
                    .child(
                        action("siskin-agent-workspace", "打开栖木", p, cx, |app| {
                            app.dispatch(crate::domain::Action::OpenSiskinAgent);
                        }),
                    ),
            )
    }

    fn siskin_model_configuration(&self, p: &Palette, cx: &mut Context<Self>) -> Stateful<Div> {
        group()
            .id("siskin-model-configuration")
            .debug_selector(|| "siskin-model-configuration".into())
            .child(group_heading(
                "模型依赖",
                "模型是 Siskin Agent 的推理依赖，不是 Agent 本身。",
                p,
            ))
            .child(self.model_dependency_row(p, cx))
    }

    fn siskin_context_policy(&self, p: &Palette) -> Div {
        group()
            .child(group_heading(
                "上下文策略",
                "任何上下文都必须由用户显式附加。",
                p,
            ))
            .child(form_row(
                "默认附件",
                "终端输出、当前目录、Git 状态和 diff 都不会自动发送。",
                detail("每次任务选择", p).text_size(px(11.)),
                p,
            ))
    }

    fn siskin_permission_policy(&self, p: &Palette) -> Stateful<Div> {
        group()
            .id("siskin-permission-policy")
            .debug_selector(|| "siskin-permission-policy".into())
            .child(group_heading(
                "工具与权限",
                "Siskin Agent 的工具调用始终可见、可拒绝。",
                p,
            ))
            .child(form_row(
                "默认策略",
                "读取、建议命令、执行命令、写文件均需要独立明确授权。",
                detail("安全默认", p).text_size(px(11.)),
                p,
            ))
    }

    fn agent_behavior_group(&self, p: &Palette, _cx: &mut Context<Self>) -> Div {
        group()
            .child(group_heading(
                "工作区行为",
                "Siskin Agent runtime 就绪后应用这些偏好。",
                p,
            ))
            .child(form_row(
                "状态通知",
                "仅在 Siskin Agent runtime 报告明确的完成或等待输入状态时通知。",
                detail("启用", p).text_size(px(11.)),
                p,
            ))
            .child(form_row(
                "提示队列",
                "任务繁忙时保留后续提示，直到执行器确认可接收。",
                detail("启用", p).text_size(px(11.)),
                p,
            ))
    }
}
