# Siskin v1 · 最终交互设计

> 状态：**已确认，按阶段迁移到原生 GPUI UI。**
>
> 交互原型：`docs/design/index.html`。本文件定义该原型需要达到的最终
> 产品模型、页面和迁移边界；原生实现必须以此为契约。

## 1. 产品一句话

Siskin 是一个 **终端优先的 Linux AI 工作台**：真实 PTY 是底座，Siskin
Agent 是一等运行时，外部 Agent 是可选的独立 Provider，Git 与任务信息仅在
用户需要时进入当前工作流。

## 2. 概念模型（不可混用）

| 对象 | 所有者 | 用户看到的状态 | 不是什么 |
| --- | --- | --- | --- |
| 项目 | 工作区 | 根目录、Git 状态、最近会话 | 单个终端会话 |
| 终端会话 | PTY | 启动中、运行中、退出、失败 | Agent 任务 |
| 标签 | 工作区布局 | 当前项目中的终端画布 | pane 本身 |
| pane | 标签分屏树 | 键盘焦点、cwd、输出 | 项目或任务 |
| Shell 命令 | OSC 133 | 运行、完成、失败、耗时 | Agent 生命周期 |
| Siskin Agent | Siskin runtime | 未配置、就绪、运行、等待确认、完成、失败 | 模型或外部 CLI |
| 模型 | Siskin Agent 配置 | 未配置、可用、不可用 | Agent |
| 外部 Provider | 第三方 | 未发现、已安装、Adapter 未启用、Adapter 已启用 | Siskin Agent 后端 |

### Siskin Agent 最小运行时契约

Siskin Agent 是内部实现，必须拥有：

1. **模型配置**：模型 endpoint / auth / model id；
2. **任务状态机**：草稿 → 队列 → 运行 → 等待确认 / 完成 / 失败 / 取消；
3. **上下文附件**：终端输出片段、当前目录、Git 状态、选中 diff；
4. **工具权限**：读取、建议命令、执行命令、写文件必须分别确认；
5. **可恢复记录**：任务摘要、消息、工具调用、错误原因；
6. **独立于 Provider**：Claude Code/Codex 等是并列会话，不是默认 fallback。

在上述运行时不存在前，UI 只能显示“尚未完成 Agent 配置”，不得显示假对话、假
执行进度或假完成状态。

## 3. 信息架构

```text
Siskin Window
├── Application Header
│   ├── Siskin brand
│   ├── Project switcher
│   ├── Quick switcher
│   ├── Theme controls
│   └── Start Siskin Agent
├── Session Navigation (left)
│   ├── Siskin Agent tasks
│   ├── External Agent sessions
│   ├── Terminal sessions
│   └── Command palette / Settings
├── Main Canvas
│   ├── Workspace tabs
│   ├── Project/path toolbar
│   └── One focused surface
│       ├── Terminal / pane tree (default)
│       ├── Siskin Agent task (when explicitly opened)
│       └── External Provider session terminal
└── Inspector (right, opt-in)
    ├── Assistant context
    ├── Tasks and shell command status
    └── Git changes / diff review
```

## 4. 默认工作区

### 尺寸和优先级

| 区域 | 宽/高 | 可见策略 |
| --- | --- | --- |
| Header | 62px | 永远可见 |
| Session navigation | 236px | 宽屏常驻；窄屏折叠为图标/抽屉 |
| Workspace tabs | 43px | 永远可见 |
| Project toolbar | 42px | 永远可见 |
| Terminal canvas | 剩余空间 | 默认焦点，绝不被侧面板压到不可读 |
| Inspector | 315px | 默认隐藏，`Ctrl+Shift+I` 或按钮打开 |

### 默认状态

- 打开后显示当前终端会话，终端取得所有可用主画布宽度；
- 左侧仅显示会话导航，不显示任务详情或 Git diff；
- 上方标签只放 tab；项目路径只放在路径工具栏；
- AI、任务与变更只由右侧 Inspector 的显式入口打开；
- 终端键盘焦点明显，打开/关闭 Inspector 后必须回到原 pane 与原光标位置。

### 终端流程

1. **新建终端**：继承焦点 pane cwd，新 tab，焦点进入新 PTY；
2. **分屏**：新 pane 属于当前 tab，不出现在 tab 列表；
3. **切换会话**：恢复此 tab 上次 focused pane；
4. **关闭**：有运行任务时显示真实确认；不重启、不中断其它 pane；
5. **搜索**：仅搜索焦点 pane scrollback；不打开 Inspector。

## 5. Siskin Agent 流程

### 5.1 创建任务

入口：Header「新建 Agent」、命令面板、左侧 Agent 区。

```text
点击新建 Agent
  ├── Siskin Agent runtime 未完成配置
  │   └── 打开 Agent 设置 / 配置向导（不自动选外部 CLI）
  └── runtime 就绪
      └── 打开 Agent task 主画布，Composer 获得焦点
```

### 5.2 Composer

- 输入框上方固定显示已选上下文：终端输出 / 当前目录 / Git 状态 / 选中 diff；
- 发送目标显示为 **Siskin Agent**；外部 Provider 必须明确选择；
- `Enter` 发送、`Shift+Enter` 换行、`Esc` 清空草稿；
- 任务运行时新消息可以立即发送或加入队列，由用户明确选择；
- 工具调用前展示操作摘要与所需权限；不能静默执行命令或写文件。

### 5.3 Agent 页面状态

| 状态 | 主画布 | Inspector |
| --- | --- | --- |
| 未配置 | 运行时配置说明 + 去配置按钮 | 当前项目上下文说明 |
| 空闲 | 新任务 Composer + 最近任务 | 可附加上下文 |
| 运行 | 对话、工具卡、取消按钮、队列 | 任务状态 / 日志摘要 |
| 等待确认 | 明确的批准/拒绝卡片 | 将受影响的文件/命令 |
| 完成 | 结果、变更摘要、继续/新分支 | Git review 入口 |
| 失败 | 原因、重试、复制诊断 | 运行日志摘要 |

## 6. Inspector

Inspector 是当前焦点的辅助手段，不是第二个常驻主应用。

### Assistant tab

- 显示当前 Siskin Agent task 的上下文和运行时状态；
- 未配置时只显示缺少的配置和入口；
- 不显示 Git 空仓库提示，不伪造聊天内容。

### Tasks tab

两类内容视觉分组，不能混淆：

1. Siskin Agent tasks（仅 runtime 真实上报）；
2. Shell commands（明确标注 OSC 133 命令状态）。

### Changes tab

- 只读 `git status` / `git diff`；
- 非仓库是正常空态；
- 未跟踪文件无 diff；
- 不能从该页面执行 Git 写操作。

## 7. Settings

### 分类

1. 通用
2. 外观
3. 终端与字体
4. **Siskin Agent**
5. 外部 Providers
6. 快捷键
7. 关于与诊断

### Siskin Agent 设置

按以下顺序组织，不能把它写成 Provider 目录：

1. Runtime readiness：模型、工具、权限策略、任务存储；
2. Model configuration：模型是 runtime 依赖；
3. Context policy：哪些内容可被附加；
4. Permission policy：读/命令/写文件的确认策略；
5. Queue / notification policy；
6. Runtime diagnostics。

### External Providers 设置

1. PATH 只读发现；
2. Adapter 状态；
3. 受控安装预览；
4. Adapter 配置预览 / 明确授权；
5. 卸载或禁用不会损坏第三方配置。

## 8. 视觉系统

### Light

| Token | Value | Usage |
| --- | --- | --- |
| Canvas | `#EDF4FF` | 应用背景 |
| Sidebar | `#F2F7FE` | 左侧导航 |
| Terminal | `#F9FBFE` | 终端画布 |
| Window | `#FFFFFF` | 浮层/设置内容 |
| Ink | `#172033` | 主文案 |
| Accent | `#176AC6` | 焦点、选中下划线、主行动 |
| Hairline | `#DCE5F1` | 分区线 |

### Dark

| Token | Value | Usage |
| --- | --- | --- |
| Canvas | `#101724` | 应用背景 |
| Sidebar | `#121B28` | 左侧导航 |
| Terminal | `#0D1521` | 终端画布 |
| Window | `#1B2536` | 浮层/设置内容 |
| Ink | `#EDF3FF` | 主文案 |
| Accent | `#64ABFF` | 焦点、选中下划线、主行动 |

### UI rules

- 不使用大面积玻璃、悬浮阴影或无语义圆角卡片；
- 面板靠 1px 分隔线建立层级；
- 只有独立可操作对象可使用 6–8px 圆角；
- Lucide 线框风格统一图标，避免 Unicode/emoji/填充图标混用；
- 小字必须通过对比度测试；
- 终端 ANSI 输出不被 UI 配色覆盖。

## 9. 当前实现到最终设计的迁移

| 当前能力 | 保留 | 重写/替换 |
| --- | --- | --- |
| PTY / VT / 输入法 / 滚动 | 是 | 只替换外框和可用区域计算 |
| Session / tab / pane | 是 | 重新映射到会话栏、标签栏与 pane 焦点 |
| OSC 133 commands | 是 | 移到 Inspector Tasks 的 Shell 分组 |
| Git read-only diff | 是 | 移到 Inspector Changes |
| 旧 Agent sidebar | 否 | 替换为按需 Inspector shell |
| Assistant empty state | 否 | 替换为 Siskin Agent runtime 状态页 |
| Provider catalog | 是 | 移到独立 External Providers 设置类别 |
| 现有主题 | 部分 | 用最终 light/dark token 重整并跑对比测试 |

## 10. 实施阶段（确认后）

1. **P1 Shell**：Header、session rail、tab strip、path toolbar、terminal geometry；
2. **P2 Inspector**：统一的 opt-in shell，接入 Tasks/Changes；
3. **P3 Siskin Agent runtime config**：完整 settings 结构和真实未配置态；
4. **P4 Siskin Agent execution**：模型、任务、Composer、工具权限和队列；
5. **P5 External adapters**：逐 Provider 接入真实状态，不猜；
6. **P6 Desktop polish**：截图比对 light/dark/narrow/Agent/Git 状态。

每阶段都必须先更新 HTML 状态、再改 GPUI、再抓取真实窗口截图、最后过全套验证。
