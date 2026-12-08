//! Provider catalog contracts: Siskin is built in, PATH detection is exact,
//! and only audited package-manager plans may become one-click installs.

use crate::domain::agent_catalog::{
    AgentProviderId, InstallPlan, ProviderAvailability, ProviderCatalog,
};
use crate::domain::agent_runtime::SiskinAgentState;

#[test]
fn siskin_agent_is_built_in_and_ready_without_an_external_cli() {
    let catalog = ProviderCatalog::scan_path("/definitely/not/on/path");
    let siskin = catalog.provider(AgentProviderId::Siskin).unwrap();

    assert_eq!(siskin.availability, ProviderAvailability::BuiltIn);
    assert!(siskin.install_plan.is_none());
}

#[test]
fn path_scan_marks_only_an_exact_provider_executable_as_installed() {
    let temporary = tempfile::tempdir().unwrap();
    std::fs::write(temporary.path().join("claude"), "").unwrap();
    std::fs::write(temporary.path().join("not-codex"), "").unwrap();
    let catalog = ProviderCatalog::scan_path(temporary.path().to_str().unwrap());

    assert_eq!(
        catalog
            .provider(AgentProviderId::ClaudeCode)
            .unwrap()
            .availability,
        ProviderAvailability::Installed
    );
    assert!(
        catalog
            .provider(AgentProviderId::ClaudeCode)
            .unwrap()
            .executable
            .is_some()
    );
    assert_eq!(
        catalog
            .provider(AgentProviderId::Codex)
            .unwrap()
            .availability,
        ProviderAvailability::Available
    );
}

#[test]
fn only_audited_package_manager_plans_are_one_click_installable() {
    let catalog = ProviderCatalog::scan_path("");

    assert!(matches!(
        catalog
            .provider(AgentProviderId::Aider)
            .unwrap()
            .install_plan,
        Some(InstallPlan::Pipx { .. })
    ));
    assert!(
        catalog
            .provider(AgentProviderId::Droid)
            .unwrap()
            .install_plan
            .is_none()
    );
}

#[test]
fn siskin_agent_needs_its_own_runtime_configuration_not_an_external_cli() {
    let state = SiskinAgentState::default();

    assert_eq!(state.label(), "尚未就绪");
}
