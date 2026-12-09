// @Time    : 2026/12/9 04:35
// @Author  : fzf
// @FileName: pull_request.rs
// @Software: Siskin

//! PR 卡片的纯数据：解析 `gh pr view --json number,title,state,url,isDraft`。

use serde::Deserialize;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub(crate) struct PrSummary {
    pub number: u64,
    pub title: String,
    pub state: String,
    pub url: String,
    #[serde(rename = "isDraft", default)]
    pub is_draft: bool,
}

/// 解析失败返回 `None`：字段不全的输出不显示，不猜。
pub(crate) fn parse_pr(raw: &str) -> Option<PrSummary> {
    serde_json::from_str(raw).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_gh_pr_view_json() {
        let raw = r#"{"isDraft":true,"number":12,"state":"OPEN","title":"feat: x","url":"https://github.com/a/b/pull/12"}"#;
        let pr = parse_pr(raw).expect("应解析成功");
        assert_eq!(
            (pr.number, pr.state.as_str(), pr.is_draft),
            (12, "OPEN", true)
        );
        assert_eq!(pr.title, "feat: x");
    }

    #[test]
    fn rejects_incomplete_or_garbage_output() {
        assert!(parse_pr("").is_none());
        assert!(parse_pr(r#"{"number":1}"#).is_none());
        assert!(parse_pr("no pull requests found").is_none());
    }
}
