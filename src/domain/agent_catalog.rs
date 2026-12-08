//! Provider catalog and PATH discovery for local coding agents.
//!
//! This is intentionally pure: it never starts a process, downloads a package,
//! or reads a project. The IO layer may execute only the explicit `InstallPlan`
//! selected by the user after the UI has shown it for confirmation.

use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AgentProviderId {
    Siskin,
    ClaudeCode,
    OpenCode,
    Codex,
    Gemini,
    Grok,
    Droid,
    Cursor,
    Copilot,
    Aider,
    Goose,
    Crush,
    Amp,
    Qwen,
    AmazonQ,
    Plandex,
    Continue,
    Cline,
    RooCode,
    KiloCode,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ProviderKind {
    Native,
    Cli,
    EditorExtension,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ProviderAvailability {
    BuiltIn,
    Installed,
    Available,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum InstallPlan {
    Npm { package: &'static str },
    Pipx { package: &'static str },
}

impl InstallPlan {
    pub(crate) fn program(self) -> &'static str {
        match self {
            Self::Npm { .. } => "npm",
            Self::Pipx { .. } => "pipx",
        }
    }

    pub(crate) fn arguments(self) -> Vec<&'static str> {
        match self {
            Self::Npm { package } => vec!["install", "--global", package],
            Self::Pipx { package } => vec!["install", package],
        }
    }

    pub(crate) fn source(self) -> &'static str {
        match self {
            Self::Npm { .. } => "npm registry",
            Self::Pipx { .. } => "PyPI via pipx",
        }
    }

    pub(crate) fn destination(self) -> &'static str {
        match self {
            Self::Npm { .. } => "npm 全局目录（由 npm prefix 决定）",
            Self::Pipx { .. } => "pipx 虚拟环境与 PATH",
        }
    }

    pub(crate) fn display_command(self) -> String {
        std::iter::once(self.program())
            .chain(self.arguments())
            .collect::<Vec<_>>()
            .join(" ")
    }
}

#[derive(Clone, Copy, Debug)]
struct ProviderDefinition {
    id: AgentProviderId,
    name: &'static str,
    description: &'static str,
    kind: ProviderKind,
    executable: Option<&'static str>,
    install_plan: Option<InstallPlan>,
}

const PROVIDERS: &[ProviderDefinition] = &[
    ProviderDefinition {
        id: AgentProviderId::Siskin,
        name: "Siskin Agent",
        description: "内置的终端优先 Agent 工作区",
        kind: ProviderKind::Native,
        executable: None,
        install_plan: None,
    },
    ProviderDefinition {
        id: AgentProviderId::ClaudeCode,
        name: "Claude Code",
        description: "Anthropic 的本地代码 Agent CLI",
        kind: ProviderKind::Cli,
        executable: Some("claude"),
        install_plan: Some(InstallPlan::Npm {
            package: "@anthropic-ai/claude-code",
        }),
    },
    ProviderDefinition {
        id: AgentProviderId::OpenCode,
        name: "OpenCode",
        description: "终端优先的开源代码 Agent",
        kind: ProviderKind::Cli,
        executable: Some("opencode"),
        install_plan: None,
    },
    ProviderDefinition {
        id: AgentProviderId::Codex,
        name: "Codex CLI",
        description: "OpenAI 的命令行编码 Agent",
        kind: ProviderKind::Cli,
        executable: Some("codex"),
        install_plan: Some(InstallPlan::Npm {
            package: "@openai/codex",
        }),
    },
    ProviderDefinition {
        id: AgentProviderId::Gemini,
        name: "Gemini CLI",
        description: "Google Gemini 的终端代码助手",
        kind: ProviderKind::Cli,
        executable: Some("gemini"),
        install_plan: Some(InstallPlan::Npm {
            package: "@google/gemini-cli",
        }),
    },
    ProviderDefinition {
        id: AgentProviderId::Grok,
        name: "Grok Code",
        description: "xAI 的代码 Agent",
        kind: ProviderKind::Cli,
        executable: Some("grok"),
        install_plan: None,
    },
    ProviderDefinition {
        id: AgentProviderId::Droid,
        name: "Droid",
        description: "Factory 的自主代码 Agent",
        kind: ProviderKind::Cli,
        executable: Some("droid"),
        install_plan: None,
    },
    ProviderDefinition {
        id: AgentProviderId::Cursor,
        name: "Cursor Agent",
        description: "Cursor 的命令行 Agent 工作流",
        kind: ProviderKind::Cli,
        executable: Some("cursor-agent"),
        install_plan: None,
    },
    ProviderDefinition {
        id: AgentProviderId::Copilot,
        name: "GitHub Copilot",
        description: "GitHub 的终端编码 Agent",
        kind: ProviderKind::Cli,
        executable: Some("copilot"),
        install_plan: None,
    },
    ProviderDefinition {
        id: AgentProviderId::Aider,
        name: "Aider",
        description: "Git 感知的终端结对编程 Agent",
        kind: ProviderKind::Cli,
        executable: Some("aider"),
        install_plan: Some(InstallPlan::Pipx {
            package: "aider-chat",
        }),
    },
    ProviderDefinition {
        id: AgentProviderId::Goose,
        name: "Goose",
        description: "Block 的开源本地 Agent",
        kind: ProviderKind::Cli,
        executable: Some("goose"),
        install_plan: None,
    },
    ProviderDefinition {
        id: AgentProviderId::Crush,
        name: "Crush",
        description: "Charm 的终端代码 Agent",
        kind: ProviderKind::Cli,
        executable: Some("crush"),
        install_plan: None,
    },
    ProviderDefinition {
        id: AgentProviderId::Amp,
        name: "Amp",
        description: "Sourcegraph 的终端编码 Agent",
        kind: ProviderKind::Cli,
        executable: Some("amp"),
        install_plan: None,
    },
    ProviderDefinition {
        id: AgentProviderId::Qwen,
        name: "Qwen Code",
        description: "Qwen 的命令行编码助手",
        kind: ProviderKind::Cli,
        executable: Some("qwen"),
        install_plan: None,
    },
    ProviderDefinition {
        id: AgentProviderId::AmazonQ,
        name: "Amazon Q Developer",
        description: "Amazon 的终端开发助手",
        kind: ProviderKind::Cli,
        executable: Some("q"),
        install_plan: None,
    },
    ProviderDefinition {
        id: AgentProviderId::Plandex,
        name: "Plandex",
        description: "面向大型任务的终端 Agent",
        kind: ProviderKind::Cli,
        executable: Some("plandex"),
        install_plan: None,
    },
    ProviderDefinition {
        id: AgentProviderId::Continue,
        name: "Continue",
        description: "可扩展的开源编码 Agent",
        kind: ProviderKind::EditorExtension,
        executable: Some("continue"),
        install_plan: None,
    },
    ProviderDefinition {
        id: AgentProviderId::Cline,
        name: "Cline",
        description: "编辑器内的 Agent 工作流",
        kind: ProviderKind::EditorExtension,
        executable: None,
        install_plan: None,
    },
    ProviderDefinition {
        id: AgentProviderId::RooCode,
        name: "Roo Code",
        description: "可扩展的编辑器 Agent",
        kind: ProviderKind::EditorExtension,
        executable: None,
        install_plan: None,
    },
    ProviderDefinition {
        id: AgentProviderId::KiloCode,
        name: "Kilo Code",
        description: "开源的编辑器 Agent",
        kind: ProviderKind::EditorExtension,
        executable: None,
        install_plan: None,
    },
];

#[derive(Clone, Debug)]
pub(crate) struct AgentProvider {
    pub id: AgentProviderId,
    pub name: &'static str,
    pub description: &'static str,
    pub kind: ProviderKind,
    pub availability: ProviderAvailability,
    pub install_plan: Option<InstallPlan>,
    /// 仅在 PATH 精确命中时保留可执行文件的绝对路径。启动不重新解析
    /// 不可信字符串，也不会从 UI 接收任意命令。
    pub executable: Option<PathBuf>,
}

#[derive(Clone, Debug)]
pub(crate) struct ProviderCatalog {
    providers: Vec<AgentProvider>,
}

impl ProviderCatalog {
    pub(crate) fn scan_environment() -> Self {
        Self::scan_path(&std::env::var("PATH").unwrap_or_default())
    }

    pub(crate) fn scan_path(path: &str) -> Self {
        let paths: Vec<PathBuf> = std::env::split_paths(path).collect();
        let providers = PROVIDERS
            .iter()
            .map(|definition| AgentProvider {
                id: definition.id,
                name: definition.name,
                description: definition.description,
                kind: definition.kind,
                availability: availability(definition, &paths),
                install_plan: definition.install_plan,
                executable: executable_path(definition, &paths),
            })
            .collect();
        Self { providers }
    }

    pub(crate) fn providers(&self) -> &[AgentProvider] {
        &self.providers
    }

    pub(crate) fn provider(&self, id: AgentProviderId) -> Option<&AgentProvider> {
        self.providers.iter().find(|provider| provider.id == id)
    }
}

fn availability(definition: &ProviderDefinition, paths: &[PathBuf]) -> ProviderAvailability {
    if definition.kind == ProviderKind::Native {
        return ProviderAvailability::BuiltIn;
    }
    let installed = executable_path(definition, paths).is_some();
    if installed {
        ProviderAvailability::Installed
    } else {
        ProviderAvailability::Available
    }
}

fn executable_path(definition: &ProviderDefinition, paths: &[PathBuf]) -> Option<PathBuf> {
    let executable = definition.executable?;
    paths
        .iter()
        .map(|directory| Path::new(directory).join(executable))
        .find(|candidate| candidate.is_file())
}
