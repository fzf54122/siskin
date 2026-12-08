//! Provider directory operations: scan PATH and run only an explicitly
//! confirmed, audited package-manager plan. Provider-specific adapters remain
//! deliberately disabled until their event contract is implemented.

use crate::domain::agent_catalog::{
    AgentProviderId, InstallPlan, ProviderAvailability, ProviderCatalog,
};

use super::{Session, SiskinApp};
use crate::domain::SessionSpec;

#[derive(Clone, Debug)]
pub(crate) enum InstallState {
    Preview(AgentProviderId),
    Installing(AgentProviderId),
    Finished(AgentProviderId),
    Failed(AgentProviderId, String),
}

#[derive(Clone, Debug)]
pub(crate) struct ProviderState {
    pub catalog: ProviderCatalog,
    pub install: Option<InstallState>,
}

impl Default for ProviderState {
    fn default() -> Self {
        Self {
            catalog: ProviderCatalog::scan_environment(),
            install: None,
        }
    }
}

impl SiskinApp {
    pub(crate) fn start_agent_provider(&mut self, provider: AgentProviderId) {
        let Some(item) = self.agent_providers.catalog.provider(provider) else {
            return;
        };
        let Some(executable) = item.executable.clone() else {
            self.status = Some(format!("{} 没有可启动的本机 CLI。", item.name));
            return;
        };
        let name = item.name;
        let directory = self
            .session()
            .pty()
            .and_then(|pty| pty.working_directory())
            .or_else(|| self.session().directory.clone());
        let id = self.sessions.next_id();
        let mut session = Session::starting(id, name, self.settings.shell);
        session.directory = directory.clone();
        let index = self.sessions.add(session);
        self.active_pane = id;
        self.pane_focus.insert(id, id);
        let spec = SessionSpec::command(name, executable, Vec::new()).with_directory(directory);
        if let Err(error) = self.spawn_spec(index, &spec) {
            self.status = Some(format!("无法启动 {name}：{error}"));
        }
        self.agent_panel_set_open(true);
        self.request_focus = true;
        self.mark_dirty();
        self.set_page(crate::settings::Page::Terminal);
    }

    pub(crate) fn rescan_agent_providers(&mut self) {
        self.agent_providers.catalog = ProviderCatalog::scan_environment();
        self.agent_providers.install = None;
    }

    pub(crate) fn preview_agent_install(&mut self, provider: AgentProviderId) {
        if self.install_plan(provider).is_some() {
            self.agent_providers.install = Some(InstallState::Preview(provider));
        }
    }

    pub(crate) fn cancel_agent_install(&mut self) {
        if !matches!(
            self.agent_providers.install,
            Some(InstallState::Installing(_))
        ) {
            self.agent_providers.install = None;
        }
    }

    pub(crate) fn confirm_agent_install(&mut self, cx: &mut gpui::Context<Self>) {
        let Some(InstallState::Preview(provider)) = self.agent_providers.install.clone() else {
            return;
        };
        let Some(plan) = self.install_plan(provider) else {
            return;
        };
        self.agent_providers.install = Some(InstallState::Installing(provider));
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { crate::io::agent_install::run(plan) })
                .await;
            let _ = this.update(cx, |app, cx| {
                app.finish_agent_install(provider, result);
                cx.notify();
            });
        })
        .detach();
    }

    fn finish_agent_install(&mut self, provider: AgentProviderId, result: Result<(), String>) {
        self.agent_providers.install = Some(match result {
            Ok(()) => {
                self.agent_providers.catalog = ProviderCatalog::scan_environment();
                InstallState::Finished(provider)
            }
            Err(message) => InstallState::Failed(provider, message),
        });
    }

    fn install_plan(&self, provider: AgentProviderId) -> Option<InstallPlan> {
        let item = self.agent_providers.catalog.provider(provider)?;
        (item.availability == ProviderAvailability::Available).then_some(item.install_plan)?
    }

    #[cfg(test)]
    pub(crate) fn provider_install_state(&self) -> Option<InstallState> {
        self.agent_providers.install.clone()
    }
}
