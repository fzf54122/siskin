<!--
@Time    : 2026/12/10 17:40
@Author  : fzf
@FileName: plan.md
@Software: Siskin
-->

# Siskin 0.4.0 计划：内置 AI 终端

更新日期：2026-12-10。取代「0.3.0 发布计划」：用户决定不把普通终端单独发版，等 AI 成为特色后再发。0.3.0 不单独发布，CHANGELOG 中 0.3.0 一节并入 0.4.0。
**tag、push、GitHub Release 发布、仓库 Settings 修改都由用户确认或手动执行。**

## 定位

「一个安静、专注、懂你命令行的 Linux 终端」。AI 是终端的一部分：帮你写命令、读报错、看输出，但**不替你执行任何东西**。

## 前提（2026-12-10 确认，不同意直接改）

1. **模型接入**：只接 OpenAI 兼容接口（`/v1/chat/completions`，流式 SSE）。一套配置（base_url、model、key）覆盖 OpenAI、DeepSeek、通义、本地 Ollama。
2. **API Key**：优先读环境变量 `SISKIN_AI_API_KEY`；其次读 D-Bus Secret Service（复用已有 `zbus`，不加 keyring crate）。**不明文写入 `preferences.json`**。Secret Service 不可用时只支持环境变量，界面写明原因。
3. **首发三个功能**：A 自然语言转命令；B 解释失败命令；C 选中输出问 AI。
4. **安全底线**：
   - AI 生成的命令只填进输入行，绝不自动加回车、不自动执行。
   - 每次发送前展示将发送的全文预览；默认同一会话内首次发送需用户确认，之后只显示预览。新会话或打码规则变更后重新确认。
   - 发送前自动打码常见密钥格式（`sk-…`、`ghp_…`、`AKIA…`、`-----BEGIN … PRIVATE KEY-----`、`password=…` 等）。
   - 终端输出和模型回复都按不可信输入处理：回复只渲染成文本，不解析其中的控制序列。
   - 全局开关：AI 默认**关闭**，没配置时所有 AI 入口都不出现（沿用「不展示假功能」原则）。
5. **不做**：多轮 Agent、自动执行、工具调用、云同步、内置付费服务、遥测。
6. 构建 / 验收机、支持范围、Pages、crates.io 等前提同旧计划：本机 Deepin 20.9 / X11 / glibc 2.28 构建，`publish = false`。

## A0 基础设施

- [ ] **HTTP 客户端**：新增一个阻塞 HTTP 客户端，在后台线程运行，经 `async-channel` 回传分片。候选 `ureq`（rustls，体积小），对比后再定；记录新增依赖数与 release 体积变化。不引入第二个 async 运行时。
- [ ] **`io/ai/`**：`client.rs`（请求、SSE 解析、超时 30s、可取消）、`secret.rs`（环境变量 → Secret Service）。错误分类：未配置 / 鉴权失败 / 网络 / 限流 / 超时 / 响应格式错，界面只显示中文摘要。
- [ ] **`domain/ai/`**（纯逻辑，不碰网络）：`prompt.rs`（三种功能的提示词拼装，输入长度上限 8 KiB，超出截尾并注明）、`redact.rs`（打码）、`command.rs`（从回复中提取单条命令：去掉代码围栏，拒绝多行或含控制字符的结果）。
- [ ] **偏好**：`Preferences` 加 `ai: AiPrefs { enabled, base_url, model, confirm_mode }`，`#[serde(default)]`，不升版本号；`apply` 里校验 base_url 必须是 http(s)。
- [ ] **设置**：`SettingsSection` 新增 `Ai`（「AI」，描述「模型接入与隐私。」），放在 `Terminal` 之后；提供「测试连接」按钮。
- [ ] `CommandSpan::failed()` 去掉 `#[cfg(test)]`，转为正式代码。

验收：`domain/ai` 单测覆盖打码（每种格式正反例）、命令提取（围栏、多行、控制字符）、截断；`client` 用本地假服务器测 SSE 分片、超时、取消；未配置时界面上没有任何 AI 入口。

## A1 自然语言转命令（`?` 模式）

- [ ] `LayerMode` 新增 `Ask`，前缀 `?`。输入「找出大于 100M 的文件」→ 流式显示候选命令和一句说明。
- [ ] 上下文：当前 shell 类型、工作目录（只发路径名，不发目录内容）、OS 名称。
- [ ] `Enter` 把命令填进当前会话输入行（不带回车）；`Esc` 取消请求。
- [ ] 危险命令提示：`rm -rf`、`dd`、`mkfs`、`> /dev/sd*`、`chmod -R 777`、`curl … | sh` 等标红并加说明，仍然只填入、不执行。

验收：填入后 shell 里只出现命令文本、没有执行；断网 / 未配置 / 超时三种情况都有明确提示；中文输入法在 `?` 模式下正常。

## A2 解释失败命令

- [ ] 依赖 OSC 133：`last_span()` 退出码非 0 时，提示行末尾出现「解释」入口（默认快捷键 `Ctrl+Shift+X`，指令层同样可调用）。没装 shell 集成时不出现。
- [ ] 绑定 `Ctrl+Shift+X` 时同步修改 `src/tests/keys.rs` 中以 `ctrl-shift-x` 作为「未绑定键」示例的断言，换成其他空闲组合。
- [ ] 发送内容：命令文本、退出码、输出尾部（最多 200 行 / 8 KiB）。
- [ ] 结果放在右侧抽屉新页「AI」：原因 + 修复建议；建议中的命令可「填入输入行」。

验收：`false`、`ls /nope`、编译错误三种场景各跑一遍；发送预览与实际请求体一致（测试里比对）。

## A3 选中输出问 AI

- [ ] 选中文本后右键菜单 / 快捷键「问 AI」，打开抽屉 AI 页，选中内容作为引用，用户补一句问题后发送。
- [ ] 单轮问答；每次提问都带上引用，不保留历史上下文。
- [ ] 用量 / token 提示：每次请求后在抽屉 AI 页显示本次及本会话累计 token（仅本地统计，不上传）。

验收：选中含密钥的文本时预览里已打码；超长选中被截断并提示。

## A4 ghost text 接入 AI（可选，排在最后）

- [ ] 本地历史没有命中时，停顿 600ms 后请求 AI 补全，默认关闭。每次按键都取消上一个请求；只补全当前这一行。
- 风险：延迟和费用不可控，体验不达标就推迟到 0.4.x。

## R0 发布前阻塞项（任一未完成不打 tag）

- [ ] A0–A3 全部验收通过。
- [ ] 原 0.3.0 阻塞项照旧：本机按 [发版手动清单](docs/manual-checklist.md) 验收 deb（中文输入法、多行粘贴、`vim` / `tmux`、缩放、异常退出恢复、旧配置加载、内嵌图片）。手动清单补充 AI 部分：未配置、配置错误、断网各跑一遍；Ollama 等本地模型只验证端点兼容（0.4 仅手动验证，不单独适配）。
- [ ] 隐私说明：README 加「AI 与隐私」一节，写明发送什么、发到哪、怎么关；默认关闭。
- [ ] 截图包含 `?` 模式、失败解释、设置 AI 页。
- [ ] 栖木快捷键（`Ctrl+Shift+A` 或 `Ctrl+Shift+S`）定下来，并确认与新增 AI 快捷键不冲突。
- [ ] CHANGELOG：0.3.0 一节并入 `## 0.4.0 — <发布日期>`。
- [ ] 在发版 commit 上跑门禁：`make check`、`cargo build --release --locked`、`git diff --check`；新增依赖跑 `cargo audit`。

## R1–R4 发布流程（沿用旧计划，版本号改为 0.4.0）

- R1 `scripts/release.sh <ver> [--upload]`：校验 → `make check` → `make deb` → 产出 deb、tar.gz、`SHA256SUMS`、`notes.md`；默认离线只读，`--upload` 才建 draft Release。
- R2 GitHub Pages：`site/` 单页 + `pages.yml`；首页突出 AI 功能与隐私说明。
- R3 发版：提交 → CI 绿 → 用户打 tag `v0.4.0` 并推送 → 生成 draft → 检查 → 用户点 Publish。
- R4 回滚：未 Publish 删 draft 重做；已 Publish 则修复后发 `v0.4.1`，不强推已公开 tag。

## 0.5.0 及以后（原 0.4.0 规划顺延）

Agent 宿主能力：代理抽屉、PR 行、Prompt Queue 已有，待实机验证；待开发：长任务通知、recipes（`!` 前缀）、端口 / 实时预览 helper（风险最大，排最后）。

## 顺序与风险

A0 → A1 → A2 → A3 →（A4）→ R0 → R1–R3。
最大风险：HTTP 依赖对 glibc 2.28 和 release 体积的影响（A0 先验证）、Secret Service 在 DDE 下是否可用（A0 先探测，不可用就只支持环境变量）。
