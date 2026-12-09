<!--
@Time    : 2026/12/8 08:40
@Author  : fzf
@FileName: rebuild-v2.md
@Software: Siskin
-->

# Siskin v2 重建方案

基线快照：`d2bc145`。本次重建只替换界面外壳，PTY / VT / 网格 / 分屏 / 按键编码原样复用。

2026/12/8 修订：借鉴 otty.sh 的交互（不 1:1 照搬），恢复常驻左侧会话栏；目标平台 deepin 20.9（DDE / KWin），不按 macOS 习惯设计。

## 1. 为什么重建

旧界面有 6 块常驻区域（顶栏、标签栏、工具栏、左会话栏、右检查器、状态栏），
3 个 `Page`、3 个检查器 tab 再加 Agent 侧栏，入口重复、终端被挤压，
Agent 区域展示的是尚未接入的能力。

初版 v2 收成「只剩终端」又过头：会话的状态、目录、分支失去了常驻的位置。

## 2. 原则

1. 终端是主体；常驻的只有标题条与左侧会话栏，其余按需出现、`Esc` 可退。
2. 一个入口：所有操作都能从指令层到达，快捷键只是指令层的加速。
3. 不展示假功能：未接入的 Agent 不出现在界面上。
4. 同一时刻最多一个浮层 + 一个抽屉；关闭后焦点必然回到终端。
5. 键盘优先，不引入 IDE 式按钮墙。

## 3. 信息架构

```
┌ 标题条 28px：标签（横排时） · 目录 · 分支 ───────────────┐
│ 会话栏 │                                   │ 抽屉(可选) │
│ 搜索   │        终端网格（分屏树）          │ 变更/命令/ │
│ ● zsh  │                                   │ 栖木       │
│ ● cargo│     ┌ 指令层（顶部居中浮出）┐      │            │
│ ○ ssh  │     └───────────────────────┘      │            │
└────────┴───────────────────────────────────┴────────────┘
```

| 层 | 触发 | 内容 |
|---|---|---|
| 标题条 | 常驻 | 标签（未读点 / 失败红点）、目录、分支 |
| 会话栏 | 常驻，默认展开；`Ctrl+Shift+B` 收成状态点窄条；窄窗自动收起 | 搜索框；每行状态点、标题、目录、分支 |
| 指令层 | `Ctrl+Shift+P`（保留 `Ctrl+K`）；`Ctrl+Shift+O` 直接进 `@` | `>` 动作 · `@` 会话/分屏 · `/` 回滚搜索 · `:` 设置直达 |
| 抽屉 | 指令层或 `Ctrl+Shift+E/H/A/I`（分屏占用 D/K、`S` 为选区收进栖木，2026-12-09 改；`I` 代理抽屉仅在会话里跑着 Agent CLI 时可用） | 变更（只读 diff）· 命令（OSC 133）· 栖木（选区片段）· 代理（进程树识别的 Agent CLI 卡片） |
| 设置 | `Ctrl+,` | 覆盖层：外观 / 终端 / Shell / 标签位置，即改即存 |
| 提示 | 事件 | 右下角 3 秒：网格尺寸、错误、保存失败 |

`Esc` 优先级：浮层（指令层 / 设置）→ 抽屉 → 终端（透传给 PTY）。会话栏不参与 `Esc`。

标签位置（设置项）：`顶部`（默认，标题条横排 + 会话栏）/ `仅左栏`（标题条只留目录与分支）。

## 4. 状态模型

`domain/surface.rs`（纯数据，无 gpui）：

```rust
enum Overlay { Command(LayerMode), Settings }
enum Drawer { Changes, Commands, Perch }
struct Surface { overlay: Option<Overlay>, drawer: Option<Drawer> }
```

会话栏状态独立于 `Surface`：`rail: RailState { Expanded, Collapsed }`，用户偏好落盘；
窄窗（≤ 1080px）只影响渲染，不改写偏好。

替代 `Page`、`WorkspaceUi`、`AgentPanelState`、`inspector_open`。
`Surface::escape()` 返回是否已消费，未消费的 `Esc` 交给终端。

## 5. 模块处理

- 保留：`io/*`、`theme/*`、`ui/{grid,input*,terminal_mouse,scrollbar,palette 的匹配逻辑}`、
  `app/{pane,pane_ops,tab_ops,session,events,terminal_ops,search_ops,clipboard,ghost,shell_marks,prefs_ops,fuzzy}`。
- 新建：`domain/surface.rs`、`ui/{titlebar,session_rail,drawer,settings_overlay}.rs`。
  指令层沿用 `ui/palette.rs`；提示是 `ui/workspace.rs` 的 `status_banner`，没有独立的 `command_layer.rs` / `toast.rs`。
- 删除：`ui/{header,sidebar,session_navigation,agent_sidebar,assistant_panel}`、
  `ui/settings/{agent,model_dialog,providers}`、`app/{agent_sidebar,agent_providers,model_config}`、
  `domain/{workspace_ui,agent_sidebar,agent_entries,agent_runtime,model_config}` 及对应测试。
- 已接回：`domain/agent_catalog`、`io/{agent_install,procs}` 由代理抽屉使用。

## 6. 视觉与平台（deepin 20.9）

克制的编辑风格：中性灰阶 + 单一语义强调色（焦点 / 选中），红只表示失败，未读用强调色小点。
层级靠字号与留白而非边框；玻璃仅用于指令层与设置覆盖层，KWin 未开特效时退回不透明。
快捷键只用 `Ctrl` / `Ctrl+Shift`，避开 DDE 占用的 `Super` 系列与 `Ctrl+Alt+T`。
不画 macOS 红绿灯；窗口控制交给 DDE。通知与菜单走 freedesktop D-Bus。

## 7. 借鉴 otty 的范围

- 做：可搜索会话栏、标签状态徽标与未读点、命令面板、Open Quickly、会话恢复（标签顺序 + 分屏布局）、普通路径可点击、内嵌图片（见 §9）。
- 做（第 8 步）：长任务完成桌面通知（OSC 133 时长 > 10s 且窗口失焦或会话不在当前标签 → `org.freedesktop.Notifications`）；snippets / recipes（指令层 `!` 前缀，存 `~/.config/siskin/recipes.json`，可为命令、片段或分屏布局）。
- 做（第 7 步，必须接真实数据，原则 3 不变）：
  - 代理卡片：接本机代理 CLI（复用暂缓的 `domain/agent_catalog`、`io/agent_install`），显示在线状态、改动文件、diff 统计。
  - PR 卡片：走 `gh pr view --json`；未安装或未登录时不显示。
  - Prompt Queue：按序写入代理会话 PTY，以 OSC 133 / 进程空闲判断上一条结束。
  - 实时预览：内嵌 WebView。方案 A：独立 helper 进程 `siskin-preview`（WebKitGTK **4.0**，deepin 20.9 只有 4.0）渲染页面，主窗口用 `x11rb` 把 helper 窗口 reparent 进抽屉区域并同步几何；helper 崩溃只影响预览，不影响终端。先做 `localhost:端口` 检测，可达时在抽屉内嵌显示，不可达时显示状态并可 `xdg-open` 外部打开。
- 不做：无。

## 9. 内嵌图片

- 协议：Kitty graphics（`APC _G`，优先）、iTerm2 `OSC 1337;File=`、Sixel（`DCS q`）。
- 模型：图片锚定到 cell（行号 + 列 + 占用行列数），随回滚滚动；清屏、被文本覆盖或滚出回滚上限时释放。
- 渲染：解码在后台线程，按 cell 尺寸缩放后作为 GPUI 纹理绘制在网格层之上、光标之下。
- 限额：单图 ≤ 4096×4096 像素，单会话图片总内存 ≤ 256MB，超限丢弃最旧的；解码失败只记日志。
- 安全：不支持从路径读取文件（Kitty `t=f` 等）以外的远程来源；`t=f` 仅限本机、普通文件。

## 8. 实施步骤（每步 `make check` 全绿）

1. `Surface` 状态机 + 单测（Esc 优先级、焦点归还、互斥）。
2. 外壳：标题条 + 会话栏 + 终端，删旧布局，重写视图测试（含标签重命名 / 拖拽接线、分屏叶不进标签）。
3. 指令层：合并命令面板 / 会话切换 / 搜索入口，`Ctrl+Shift+O`。
4. 抽屉：变更、命令、栖木。
5. 设置覆盖层（含标签位置）、提示、未读点、README / CHANGELOG。
6. 内嵌图片：先 Kitty + iTerm2，再 Sixel；每个协议配解析单测与渲染视图测试。
7. 代理工作区：代理卡片 → PR 卡片 → Prompt Queue → 预览卡片；放在右侧抽屉新增「代理」页，每项无数据源时不出现。
8. 长任务通知 + snippets / recipes。
