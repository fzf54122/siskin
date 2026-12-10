// @Time    : 2026/12/10 18:00
// @Author  : fzf
// @FileName: mod.rs
// @Software: Siskin

//! AI 功能的纯逻辑：打码、提示词拼装、命令提取。不碰网络、不碰 UI。
//! 网络与密钥读取在 `io::ai`。

// A1–A3 接线前暂无调用方，接线时去掉。
#![allow(dead_code)]

pub(crate) mod command;
pub(crate) mod danger;
pub(crate) mod prompt;
pub(crate) mod redact;
