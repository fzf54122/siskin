# Siskin · Fielddesk 设计提案

直接在浏览器打开 [index.html](index.html)。这是可操作的本地原型，不替换 `docs/design/index.html`，不读取本机终端、仓库或配置。`#terminal`、`#perch`、`#agent`、`#changes`、`#settings` 可直达各页。

## 产品取舍

Siskin 首先是 Linux 原生终端。设计对象分为**会话、分屏、上下文快照、Agent 草稿**：会话拥有分屏；快照属于收录它的分屏；草稿只引用用户选择的快照。外部 Provider 仍可在真实终端里独立运行，不是 Siskin Agent 后端。

Fielddesk 使用纸白外框、石墨终端和黄绿色焦点线；设置及文本页使用低饱和绿灰。UI 用系统无衬线，路径、读数和输出用等宽；细线分区，避免标题大幅占用终端。桌面以 190px 导航定位页面，窄屏先压缩导航，分屏再上下排列；切换不重置焦点分屏。深色模式保持同一层级。图标沿用目录中已有的 Lucide 资源。

- [Otty](https://otty.sh/)：命令面板、会话导航与从终端带走输出。Siskin 先把输出固定为本地快照，不直接发给 Agent。
- [Ghostty](https://github.com/ghostty-org/ghostty)：原生终端是主体验；默认进入终端，保留本地 Shell、ANSI 与键盘语义。
- [Rex](https://www.superlogical.com/rex/docs/what-is-rex)：会话、标签和 pane 是可独立定位的对象；状态只能来自对应对象。此稿不引入远程服务或进程恢复承诺。

## 本轮交互规格

从终端排查问题时，搜索条应能逐项定位当前分屏的命中；选区可单独收进栖木，先看清来源和内容，再决定是否附加到 Agent 草稿。命令面板既能去页面，也能按会话名或目录回到对应分屏。终端底部合并为一条状态栏，页面导航在 960px 桌面窄窗降为图标；终端内不新增常驻工具栏。

## 页面与交互

| 页面 | 主路径 | 边界 |
| --- | --- | --- |
| 终端 | 新建与切换会话；当前会话左右分屏；搜索当前 pane；关闭会话时可取消 | 只回放示例输出，不启动 Shell；分屏不新建会话 |
| 栖木 | 从当前 pane 收录目录、最近命令或输出；移除、复制、带入 Agent 草稿 | 固定收录时的文本，后续 pane 输出不会改变快照 |
| Agent | 写草稿、选择附带快照、审阅发送范围 | 运行时未接入；没有聊天回复、队列与伪造状态，不能发送或执行 |
| 变更 | 选择示例文件查看只读 diff；切换干净、失败和非仓库状态 | 不读取本机 Git，不执行暂存、回滚或提交 |
| 设置 | 切换外观、调整终端字号 | 只改变原型内存；不会写用户配置 |

`Ctrl+K` 打开跳转面板，`Ctrl+Shift+F` 搜索当前 pane，`Ctrl+Shift+A` 打开栖木。关闭浮层恢复打开前的焦点；返回终端恢复焦点 pane 和未提交输入。所有示例状态刷新重置。

## 预览与验证

- 1360 × 820：[浅色终端](previews-v2/terminal.png)、[分屏搜索](previews-v2/search.png)、[选区收录](previews-v2/perch-selection.png)、[切换会话](previews-v2/session-picker.png)、[Agent 审阅](previews-v2/agent-review.png)、[变更](previews-v2/changes.png)、[深色设置](previews-v2/settings-dark.png)。
- 窄窗：[960 × 640](previews-v2/terminal-narrow.png)、[375 × 740](previews-v2/terminal-375.png)。
- 原生已迁移搜索的双向命中按钮和当前分屏的选区收录；此处的主题方案、按目录检索会话及 Agent 草稿仍是原型。
- 在仓库根目录运行 `node docs/prototypes/fielddesk/check.mjs`，使用本机 Chrome 验证交互。可用 `CHROME` 指定浏览器路径，或额外传入一个新目录存放截图。脚本不需要启动 Web 服务或安装 npm 依赖。

这些是浏览器原型截图，不是 GPUI 原生窗口截图。

## 原生迁移顺序

1. 先核对终端首屏、窄窗和键盘路径。复用现有 GPUI、PTY、分屏模型和窗口尺寸测试，不动 VT 解析。
2. 把栖木、Git 和设置作为独立画布接入；复用现有本地快照和只读 Git。先验收真实窗口下的跨页焦点、中文输入和全屏 TUI。
3. 接入 Agent 草稿和发送预览，仍保持不可发送。真实运行时单独立项：先定义任务状态、实际发送的上下文、权限和失败恢复，再连模型与工具。
