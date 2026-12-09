# Siskin 0.3.0 收尾与 0.4.0 规划

更新日期：2026-12-09。依据：[v2 重建方案](docs/design/rebuild-v2.md) 第 8 节与当前代码。
**v2 第 1–6 步全部落地、验证并通过目标机验收后才发 0.3.0；发布动作由用户确认。**

## 版本拆分（2026-12-09 确认）

- **0.3.0**：v2 第 1–6 步——Surface 状态机、标题条 + 会话栏、指令层、抽屉、设置覆盖层 / 提示 / 未读点、内嵌图片（Kitty、iTerm2、Sixel）。
- **0.4.0**：v2 第 7–8 步——代理工作区、长任务通知、recipes。

## 当前基线（2026-12-09）

- 版本号已升到 0.3.0（`Cargo.toml`、`Cargo.lock`、README 安装命令、`docs/compat-matrix.md`）。
- 已删除过时文档 `docs/agent-sidebar.md`、`docs/design/native-state-matrix.md`。
- `make check` 全绿：375 例通过，结构门禁 0 项（原「三个结构门禁失败」已修复）。
- 已落地：`domain/surface.rs`（6 个单测）、`ui/{titlebar,session_rail,drawer,settings_overlay}.rs`；指令层四种模式（`>` `@` `/` `:`）在 `app/palette.rs`；抽屉三页（变更 / 命令 / 栖木）已接线。
- 已落地：提示（`status_banner`，3 秒）、未读点与失败红点（标题条与会话栏）、Kitty / iTerm2 / Sixel 内嵌图片，另有提前落地的代理抽屉（`Ctrl+Shift+I`）。

## 快捷键决定（2026-12-09）

分屏键不动（`Ctrl+Shift+D/R/J/K/Q`）。抽屉实际绑定（以代码为准，2026-12-09 核对）：变更 `Ctrl+Shift+E`、命令 `Ctrl+Shift+H`、栖木 `Ctrl+Shift+A`、代理 `Ctrl+Shift+I`；`Ctrl+Shift+S` 只把选区存入栖木，不开合抽屉。与最初决定（栖木走 `S`）不同，待用户确认是否改回。指令层 `Ctrl+Shift+P`（保留 `Ctrl+K`），`Ctrl+Shift+O` 直接进 `@`。

## 0.3.0 执行顺序（每步 `make check` 全绿并补对应测试）

### 1. 清理遗留入口与快捷键

- [x] 删除 `Action::ToggleInspector`：快捷键 `Ctrl+Shift+I`、命令面板条目、D-Bus 全局菜单 `TOGGLE_INSPECTOR`、`tests/palette.rs` 引用。
- [x] `Action::OpenSiskinAgent` 改名 `OpenPerch`；释放 `Ctrl+Shift+A`。
- [x] 按上面的决定绑定抽屉键与 `Ctrl+Shift+P/O`，补按键单测。

### 2. 焦点归还端到端用例

- [x] 视图测试：指令层 / 设置 / 抽屉经 `Esc`、指令层与设置经点遮罩关闭后，焦点回到视图根且浮层不再吞字符键。测试环境不派生 PTY，「进 PTY」以焦点与浮层状态代证；抽屉无遮罩，不测点击。

### 3. 提示与未读点

- [x] 提示：沿用 `ui/workspace.rs::status_banner`（未另建 `toast.rs`），右下角 3 秒，同时最多一条，新的替换旧的并重新计时。
- [x] 未读点：非当前会话有新输出时标题条标签与会话栏亮强调色小点，切过去清除；OSC 133 失败命令显示红点。标题条此前只在会话失败时画点，已补，并加视图测试。
- [x] 状态逻辑放 domain 层单测：抽到 `domain/attention.rs`（`Attention` + `AttentionDot`，7 个单测），`Session` 两个布尔改为 `attention` 字段；视图测试已同步。

### 4. 内嵌图片

- [x] Kitty：解析层接入 PTY 读线程，图片锚定到 cell，后台解码，GPUI 纹理绘制在网格之上、光标之下。
- [x] 限额与安全按方案 §9：单图 ≤ 4096×4096、单会话 ≤ 256MB 丢最旧；`t=f` 仅本机普通文件。（实现更严：`t=f/t/s` 一律拒绝，返回 `UnsupportedMedium`）
- [x] iTerm2 `OSC 1337;File=`，再做 Sixel `DCS q`。每个协议配解析单测与渲染视图测试。

### 5. 文档

- [x] 按真实代码重写 `CHANGELOG.md` 为 `## 0.3.0 — <发布日期>`：新增 v2 外壳、指令层、抽屉、设置覆盖层、提示、未读点、内嵌图片；移除旧 Agent 侧栏 / 助手页 / 检查器 / 模型配置；保留仍有效的修复条目。
- [x] README：重写「这是什么」、快捷键表、目录树（去掉 `sidebar.rs`、`inspector.rs`）。
- [x] `rebuild-v2.md` 与实现保持一致。

### 6. 集中验证

```bash
python3 scripts/check_structure.py --max-lines 400 --max-fn-lines 60
cargo fmt --all --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --all-targets --locked
cargo build --release --locked
git diff --check
```

逐条记录结果；代码变了不沿用旧结论。

2026-12-09 结果：结构门禁违规 0 项（此前修掉 5 个超长函数，并拆分 `session.rs` → `sessions.rs`、`pty_read.rs` → `pty_read/parse.rs`、`terminal.rs` → `grid_images.rs`、`actions.rs` → `palette_entries.rs`；缩进告警 77 项不拦截）；fmt 通过；clippy 无告警；test 431 通过 0 失败；release 构建成功；`git diff --check` 干净。

### 7. 打包与目标机验收

- [x] `python3 scripts/build_deb.py --skip-build`，记录产物 `siskin_0.3.0_amd64.deb`、大小与架构。（2026-12-09：`target/debian/siskin_0.3.0_amd64.deb`，8,681,608 字节，Package siskin / Version 0.3.0 / Architecture amd64）
- [ ] 在可回滚的 Deepin 20.9 / X11 上按 [发版手动清单](docs/manual-checklist.md) 验收安装、启动、卸载；重点：中文输入法、多行粘贴不误执行、`vim` / `tmux` 按键、缩放后网格、异常退出恢复、旧配置加载、内嵌图片（`kitten icat`、`imgcat`、`img2sixel`）。
- [ ] 截图：浅色 / 深色、窄窗、指令层、设置、抽屉、内嵌图片。没有目标机就标未验收。

## 发布判定

- 全部检查通过、目标机核心流程无阻断、安装卸载成功、文档与实测一致：建议发布 0.3.0，由用户确认后打 tag。
- 任一失败或缺目标机验收：保留候选状态，记录阻塞，不发布。

## 0.4.0 规划（v2 第 7–8 步）

原则不变：每项无真实数据源时不出现在界面上。

1. **代理卡片**：右侧抽屉新增「代理」页，复用暂缓的 `domain/agent_catalog`、`io/{agent_install,procs}`，显示本机代理 CLI 在线状态、改动文件、diff 统计。
2. **PR 卡片**：`gh pr view --json`；`gh` 未安装或未登录时不显示。
3. **Prompt Queue**：按序写入代理会话 PTY，以 OSC 133 / 进程空闲判断上一条结束。
4. **实时预览**：独立 helper `siskin-preview`（WebKitGTK 4.0），`x11rb` reparent 进抽屉区域并同步几何；helper 崩溃不影响终端。先做 `localhost:端口` 检测，不可达时显示状态并可 `xdg-open`。
5. **长任务通知**：OSC 133 时长 > 10s 且窗口失焦或会话不在当前标签 → `org.freedesktop.Notifications`。
6. **recipes**：指令层 `!` 前缀，存 `~/.config/siskin/recipes.json`（命令、片段或分屏布局）。

风险：预览 helper（x11rb reparent、DDE 下的窗口几何）牵涉最大，排在最后，可单独拆成 0.4.1。
