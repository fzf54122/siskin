<!--
@Time    : 2026/11/13
@Author  : fzf
@FileName: git-changes.md
@Software: Siskin
-->

# Git 变更页

Agent 侧栏「变更」tab 的契约：**只读**的 Git 状态与 diff 审阅，对应
plan.md P5「代码上下文与变更审阅」的第一块。不做任何 Git 写操作。

## 打开与刷新

- tab 切到「变更」即发起一次采集；之后 render 每帧检查，1s 节流 +
  `pending` 防重，同一时刻至多一个 git 进程。
- 读取目录是焦点 pane 的实时 cwd（`/proc/<pid>/cwd`），探不到退回会话
  缓存目录。切目录 / 切会话命中「目录变了就立即重算」，不白等节流。
- 侧栏被窄窗口（< 1100px）隐藏或面板收起时不发起采集。

## 显示什么

| 区域 | 内容 |
| --- | --- |
| 头部 | 「变更」+ N 个文件；右侧当前分支（空仓库显示「main · 暂无提交」） |
| 列表行 | 暂存 / 未暂存两列徽章（M A D R C T ?? U）+ 路径；重命名 `原路径 → 新路径` |
| diff 页 | 返回按钮 + 路径 + 取向说明；正文按行前缀着色，等宽字体 |

- diff 取向：该文件有未暂存改动 → `git diff -- <path>`（工作区 vs 暂存
  区）；只有暂存改动 → `git diff --cached -- <path>`（暂存区 vs HEAD）。
- 未跟踪文件没有 diff，显示说明文案，不发 git 进程。
- 超过 2000 行的 diff 截断并注明；stdout 超 256 KiB 读满即杀进程。

## 状态来源与诚实边界

- 状态只来自 `git status --porcelain=v1 -z --branch` 的真实输出，坏行
  跳过，不推断「也许改过」。
- git 偶发失败（仓库锁、权限、二进制缺失）不清旧数据，列表顶部一行
  提示；目录不是 Git 仓库是正常态，有专门空态。
- 「git 报错」与「shell 命令失败」不混用；本页与 OSC 133 任务状态无关。

## 代码落点

| 层 | 文件 | 职责 |
| --- | --- | --- |
| domain | `src/domain/git_changes.rs` | porcelain / diff 解析、`GitView` 缓存模型，纯函数 |
| io | `src/io/git.rs` | 只跑 `status` / `diff` 两个子命令，输出截断、LC_ALL=C |
| app | `src/app/git_ops.rs` | 节流、后台任务编排、选中与过期结果处理 |
| ui | `src/ui/changes_panel.rs` | 列表 / diff / 空态渲染，debug selector 见下 |

测试锚点（`src/tests/git_changes.rs`）：解析、真实临时仓库采集、状态
应用与选中同步、渲染与点选交互。

## debug selectors

`changes-panel`、`changes-list`、`changes-empty`、`git-change-{i}`、
`git-diff`、`git-diff-scroll`、`changes-back`。
