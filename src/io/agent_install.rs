//! Explicit, user-confirmed installation of audited package-manager plans.
//!
//! This module never accepts arbitrary shell text. It invokes a program with a
//! fixed argument vector, captures only bounded diagnostics, and is called
//! from the background executor.

use std::process::Command;

use crate::domain::agent_catalog::InstallPlan;

const OUTPUT_LIMIT: usize = 8 * 1024;

pub(crate) fn run(plan: InstallPlan) -> Result<(), String> {
    let output = Command::new(plan.program())
        .args(plan.arguments())
        .output()
        .map_err(|error| format!("无法启动 {}：{error}", plan.program()))?;
    if output.status.success() {
        return Ok(());
    }
    let text = String::from_utf8_lossy(&output.stderr);
    let message: String = text.chars().take(OUTPUT_LIMIT).collect();
    Err(if message.trim().is_empty() {
        format!("{} 退出：{}", plan.program(), output.status)
    } else {
        message.trim().to_string()
    })
}
