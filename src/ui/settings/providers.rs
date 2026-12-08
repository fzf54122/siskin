use super::*;
use crate::app::agent_providers::InstallState;
use crate::domain::agent_catalog::{
    AgentProvider, AgentProviderId, ProviderAvailability, ProviderKind,
};

impl SiskinApp {
    pub(super) fn detected_provider_group(&self, p: &Palette, cx: &mut Context<Self>) -> Div {
        let detected: Vec<_> = self
            .agent_providers
            .catalog
            .providers()
            .iter()
            .filter(|provider| provider.availability == ProviderAvailability::Installed)
            .collect();
        group()
            .child(group_heading(
                "已发现的执行器",
                "扫描只读取 PATH 和可执行文件。",
                p,
            ))
            .children(
                detected
                    .iter()
                    .enumerate()
                    .map(|(index, provider)| self.provider_row(provider, index, p, cx)),
            )
            .child(
                action("rescan-agent-providers", "重新扫描", p, cx, |app| {
                    app.rescan_agent_providers();
                })
                .mt(px(12.)),
            )
    }

    pub(super) fn provider_catalog_group(&self, p: &Palette, cx: &mut Context<Self>) -> Div {
        group()
            .child(group_heading(
                "扩展执行器",
                "可安装 CLI 与编辑器 Provider；无安全安装计划的 Provider 只显示可用状态。",
                p,
            ))
            .children(
                self.agent_providers
                    .catalog
                    .providers()
                    .iter()
                    .enumerate()
                    .map(|(index, provider)| self.provider_row(provider, index + 100, p, cx)),
            )
    }

    fn provider_row(
        &self,
        provider: &AgentProvider,
        index: usize,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let id = provider.id;
        let availability = Self::provider_availability(provider.availability);
        let kind = Self::provider_kind(provider.kind);
        let plan_available = provider.install_plan.is_some()
            && provider.availability == ProviderAvailability::Available;
        div()
            .id(("agent-provider", index))
            .debug_selector(move || format!("agent-provider-{index}"))
            .py(px(10.))
            .border_b_1()
            .border_color(rgb(p.hairline))
            .flex()
            .items_center()
            .gap(px(10.))
            .child(Self::provider_mark(provider, p))
            .child(Self::provider_copy(provider, kind, p))
            .child(detail(availability, p).text_size(px(10.)))
            .when(Self::provider_can_start(provider), |view| {
                view.child(Self::provider_start_action(id, index, p, cx))
            })
            .when(plan_available, |view| {
                view.child(Self::provider_install_action(id, index, p, cx))
            })
    }

    fn provider_mark(provider: &AgentProvider, p: &Palette) -> Div {
        div()
            .size(px(26.))
            .rounded(px(5.))
            .border_1()
            .border_color(rgb(p.border))
            .flex()
            .items_center()
            .justify_center()
            .child(
                label(
                    provider.name.chars().next().unwrap_or('A').to_string(),
                    p.accent,
                )
                .text_size(px(11.)),
            )
    }

    fn provider_copy(provider: &AgentProvider, kind: &str, p: &Palette) -> Div {
        div()
            .flex_1()
            .min_w_0()
            .child(label(provider.name, p.ink).text_size(px(12.)))
            .child(
                detail(format!("{kind} · {}", provider.description), p)
                    .text_size(px(10.))
                    .truncate(),
            )
    }

    fn provider_can_start(provider: &AgentProvider) -> bool {
        provider.availability == ProviderAvailability::Installed
            && provider.kind == ProviderKind::Cli
    }

    fn provider_start_action(
        id: AgentProviderId,
        index: usize,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        div()
            .id(("start-agent-provider", index))
            .debug_selector(move || format!("start-agent-provider-{index}"))
            .px(px(8.))
            .py(px(5.))
            .rounded(px(3.))
            .bg(rgb(p.accent))
            .text_size(px(11.))
            .text_color(rgb(p.window))
            .cursor_pointer()
            .on_click(cx.listener(move |app, _, _, cx| {
                app.start_agent_provider(id);
                cx.notify();
            }))
            .child("启动")
    }

    fn provider_install_action(
        id: AgentProviderId,
        index: usize,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        div()
            .id(("preview-agent-install", index))
            .debug_selector(move || format!("preview-agent-install-{index}"))
            .px(px(8.))
            .py(px(5.))
            .rounded(px(3.))
            .border_1()
            .border_color(rgb(p.border))
            .text_size(px(11.))
            .text_color(rgb(p.accent))
            .cursor_pointer()
            .hover(|style| style.bg(rgb(p.tint)))
            .on_click(cx.listener(move |app, _, _, cx| {
                app.preview_agent_install(id);
                cx.notify();
            }))
            .child("安装")
    }

    pub(super) fn provider_install_status(
        &self,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> Option<Stateful<Div>> {
        match self.agent_providers.install.as_ref() {
            Some(InstallState::Preview(id)) => Some(self.install_preview(*id, p, cx)),
            Some(InstallState::Installing(id)) => Some(self.install_notice(*id, "正在安装…", p)),
            Some(InstallState::Finished(id)) => {
                Some(self.install_notice(*id, "安装完成；可重新扫描验证 PATH。", p))
            }
            Some(InstallState::Failed(id, message)) => {
                Some(self.install_failure(*id, message, p, cx))
            }
            None => None,
        }
    }

    fn install_preview(
        &self,
        id: AgentProviderId,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let Some(provider) = self.agent_providers.catalog.provider(id) else {
            return div().id("agent-install-preview-missing");
        };
        let Some(plan) = provider.install_plan else {
            return div().id("agent-install-preview-missing");
        };
        div()
            .id("agent-install-preview")
            .debug_selector(|| "agent-install-preview".into())
            .p(px(14.))
            .rounded(px(7.))
            .border_1()
            .border_color(rgb(p.accent))
            .bg(rgb(p.tint))
            .child(label(format!("安装预览 · {}", provider.name), p.ink).text_size(px(13.)))
            .child(
                detail(
                    format!("来源：{}\n写入：{}", plan.source(), plan.destination()),
                    p,
                )
                .mt(px(8.))
                .line_height(px(18.)),
            )
            .child(
                label(plan.display_command(), p.ink)
                    .font_family(self.mono.clone())
                    .text_size(px(11.))
                    .mt(px(10.))
                    .p(px(8.))
                    .bg(rgb(p.window)),
            )
            .child(
                div()
                    .flex()
                    .gap(px(8.))
                    .mt(px(12.))
                    .child(
                        div()
                            .id("confirm-agent-install")
                            .debug_selector(|| "confirm-agent-install".into())
                            .px(px(10.))
                            .py(px(6.))
                            .rounded(px(3.))
                            .border_1()
                            .border_color(rgb(p.accent))
                            .bg(rgb(p.accent))
                            .text_size(px(13.))
                            .text_color(rgb(p.window))
                            .cursor_pointer()
                            .on_click(cx.listener(|app, _, _, cx| {
                                app.confirm_agent_install(cx);
                                cx.notify();
                            }))
                            .child("确认并安装"),
                    )
                    .child(action("cancel-agent-install", "取消", p, cx, |app| {
                        app.cancel_agent_install();
                    })),
            )
    }

    fn provider_kind(kind: ProviderKind) -> &'static str {
        match kind {
            ProviderKind::Native => "原生",
            ProviderKind::Cli => "CLI",
            ProviderKind::EditorExtension => "编辑器扩展",
        }
    }

    fn provider_availability(availability: ProviderAvailability) -> &'static str {
        match availability {
            ProviderAvailability::BuiltIn => "已内置",
            ProviderAvailability::Installed => "已安装",
            ProviderAvailability::Available => "可安装",
        }
    }

    fn install_notice(
        &self,
        id: AgentProviderId,
        message: &'static str,
        p: &Palette,
    ) -> Stateful<Div> {
        let name = self
            .agent_providers
            .catalog
            .provider(id)
            .map_or("执行器", |provider| provider.name);
        div()
            .id("agent-install-notice")
            .p(px(12.))
            .rounded(px(6.))
            .bg(rgb(p.sidebar))
            .child(label(format!("{name}：{message}"), p.ink).text_size(px(12.)))
    }

    fn install_failure(
        &self,
        id: AgentProviderId,
        message: &str,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let name = self
            .agent_providers
            .catalog
            .provider(id)
            .map_or("执行器", |provider| provider.name);
        div()
            .id("agent-install-failure")
            .p(px(12.))
            .rounded(px(6.))
            .border_1()
            .border_color(rgb(p.error))
            .child(label(format!("{name} 安装失败"), p.error).text_size(px(12.)))
            .child(
                detail(message.to_string(), p)
                    .mt(px(6.))
                    .line_height(px(17.)),
            )
            .child(
                action("dismiss-agent-install", "关闭", p, cx, |app| {
                    app.cancel_agent_install()
                })
                .mt(px(10.)),
            )
    }
}
