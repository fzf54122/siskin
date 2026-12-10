// @Time    : 2026/12/10 18:10
// @Author  : fzf
// @FileName: mod.rs
// @Software: Siskin

//! AI 功能的系统边界：读取 API Key、发 HTTP 请求。提示词与打码在 `domain::ai`。

// A1–A3 接线前暂无调用方，接线时去掉。
#![allow(dead_code)]

pub(crate) mod client;
pub(crate) mod key;
