# Native UI redesign brief

## Baseline

`docs/design/index.html` is the visual and interaction target. Native GPUI
surfaces converge toward it; existing terminal behavior remains real.

## First vertical slice: default terminal workspace

| Area | Contract |
| --- | --- |
| Header | 62px. Brand, project selector, theme controls, settings action. |
| Session rail | 236px. Terminal sessions and global actions. No Agent dashboard by default. |
| Canvas tabs | 43px. Only tabs and tab-level actions. |
| Path toolbar | 42px. Directory context, scrollback search, explicit inspector action. |
| Terminal | Default, full remaining canvas. No permanent Assistant / Tasks / Changes panel. |
| Inspector | 315px only after explicit open. Its tabs select one surface at a time. |

## 本轮落实：蓝灰终端工作台

保留已认可的 HTML 布局。借鉴 Otty 的会话切换、Design Prompts 的 Terminal 字体层级与 Basalt 的细边界，不复制网页外框、阴影或模拟内容。蓝色用于选中与操作反馈，绿色、琥珀色和红色只表达真实状态。终端输出是视觉主体，Shell 字体、ANSI 和分屏行为不变。

- 顶栏：品牌、真实当前目录、单选主题和全局入口。尚无项目切换器，因此目录不是假按钮；路径工具栏保留完整定位。
- 会话栏：宽屏保留 236px 双行列表；窗口宽度不超过 1080px 时压为 58px，仍可选会话、启动终端及打开设置。
- 标签栏只放标签与新建终端。搜索与唯一的 Inspector 开关在路径栏，右栏关闭时不预留空间。
- 28px 底栏只属于终端画布；左栏和右侧 Inspector 延伸到底部。底栏不重复目录，保留活动会话、PTY 行列与编码。
- Inspector 宽 315px，标签行高 43px；宽度与显隐由同一布局结果提供给渲染和 PTY。窄窗暂时隐藏，保留原已打开面板的选中页。
- 本轮保留「新建 Agent」直达现有配置的行为。下一阶段先完善 Inspector 内容与设置，再单独设计接入真实运行时的流程。

## Runtime terminology

- **Siskin Agent** is Siskin's own runtime. It owns tasks, context, tools,
  permission policy, queues, persistence and lifecycle.
- A **model** is one independent dependency configured for that runtime.
- **External Providers** (Claude Code, Codex, Droid, Cursor, etc.) are
  independent agents. Installation and discovery do not enable an adapter.
- OSC 133 describes shell commands only.

## Explicit non-goals for this slice

- No fake Siskin Agent conversation.
- No automatic external-CLI fallback.
- No glass card, shadow, or rounded-panel treatment around the terminal shell.
- No project breadcrumb inside the tab strip.

## Evidence required before accepting a slice

1. Current native screenshot at the target viewport.
2. Matching `docs/design/index.html` state.
3. Formatting, clippy, full test suite, build and diff checks.
