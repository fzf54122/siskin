// @Time    : 2026/12/10 18:00
// @Author  : fzf
// @FileName: redact.rs
// @Software: Siskin

//! 发送前打码。只认常见密钥格式，宁可漏判也不改坏普通输出：
//! 每条规则都要求词边界，避免 `task-…`、`tokens=3` 这类误伤。

pub(crate) const MASK: &str = "[REDACTED]";
const PEM_MASK: &str = "[REDACTED PRIVATE KEY]";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Redacted {
    pub text: String,
    /// 打码处数，供预览提示「已隐藏 N 处」。
    pub count: usize,
}

pub(crate) fn redact(input: &str) -> Redacted {
    let mut count = 0;
    let text = redact_pem(input, &mut count);
    let text = redact_tokens(&text, &mut count);
    Redacted { text, count }
}

fn redact_pem(input: &str, count: &mut usize) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(start) = find_pem_begin(rest) {
        out.push_str(&rest[..start]);
        out.push_str(PEM_MASK);
        *count += 1;
        // 没有 END 时一直打码到末尾：截断的私钥同样不能发出去。
        rest = pem_end(&rest[start..]).map_or("", |end| &rest[start + end..]);
    }
    out.push_str(rest);
    out
}

fn find_pem_begin(s: &str) -> Option<usize> {
    let mut from = 0;
    while let Some(offset) = s[from..].find("-----BEGIN ") {
        let at = from + offset;
        let header_end = s[at..].find('\n').map_or(s.len(), |n| at + n);
        if s[at..header_end].contains("PRIVATE KEY-----") {
            return Some(at);
        }
        from = at + 1;
    }
    None
}

/// 块结束位置（相对 `s`）；找不到 END 行时返回 `None`。
fn pem_end(s: &str) -> Option<usize> {
    let end = s.find("-----END ")?;
    let tail = end + "-----END ".len();
    let close = s[tail..].find("-----")?;
    Some(tail + close + "-----".len())
}

struct TokenRule {
    prefix: &'static str,
    min: usize,
    max: usize,
    /// 只认大写字母与数字（AWS Access Key）。
    upper: bool,
}

const fn rule(prefix: &'static str, min: usize) -> TokenRule {
    TokenRule {
        prefix,
        min,
        max: usize::MAX,
        upper: false,
    }
}

const TOKEN_RULES: &[TokenRule] = &[
    rule("sk-", 16),
    rule("ghp_", 20),
    rule("gho_", 20),
    rule("ghs_", 20),
    rule("ghu_", 20),
    rule("github_pat_", 20),
    TokenRule {
        prefix: "AKIA",
        min: 16,
        max: 16,
        upper: true,
    },
];

/// 赋值形式的键名，大小写不敏感。不含 `pwd`：`env` 输出里的
/// `PWD=/home/…` 是工作目录，不是密码。
const ASSIGN_KEYS: &[&str] = &["password", "passwd", "secret", "token", "api_key", "apikey"];

fn redact_tokens(s: &str, count: &mut usize) -> String {
    let bytes = s.as_bytes();
    let mut out = String::with_capacity(s.len());
    let (mut i, mut last) = (0, 0);
    while i < bytes.len() {
        // 规则都以 ASCII 开头、以 ASCII 或末尾结束，所以切片总在字符边界上。
        if let Some((end, replacement)) = match_token(s, i).or_else(|| match_assign(s, i)) {
            out.push_str(&s[last..i]);
            out.push_str(&replacement);
            *count += 1;
            (i, last) = (end, end);
            continue;
        }
        i += 1;
    }
    out.push_str(&s[last..]);
    out
}

fn is_key_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_'
}

fn match_token(s: &str, i: usize) -> Option<(usize, String)> {
    let bytes = s.as_bytes();
    if i > 0 && is_key_byte(bytes[i - 1]) {
        return None;
    }
    for rule in TOKEN_RULES {
        if !bytes[i..].starts_with(rule.prefix.as_bytes()) {
            continue;
        }
        let start = i + rule.prefix.len();
        let run = bytes[start..]
            .iter()
            .take_while(|&&c| {
                if rule.upper {
                    c.is_ascii_uppercase() || c.is_ascii_digit()
                } else {
                    is_key_byte(c)
                }
            })
            .count();
        if (rule.min..=rule.max).contains(&run) {
            return Some((start + run, format!("{}{MASK}", rule.prefix)));
        }
    }
    None
}

fn is_value_end(byte: u8) -> bool {
    byte.is_ascii_whitespace() || matches!(byte, b'"' | b'\'' | b'&' | b';' | b',')
}

fn match_assign(s: &str, i: usize) -> Option<(usize, String)> {
    let bytes = s.as_bytes();
    // 允许前面是 `_`，这样 `DB_PASSWORD=…` 也能命中。
    if i > 0 && bytes[i - 1].is_ascii_alphanumeric() {
        return None;
    }
    for key in ASSIGN_KEYS {
        let end = i + key.len();
        if bytes.len() < end || !bytes[i..end].eq_ignore_ascii_case(key.as_bytes()) {
            continue;
        }
        let mut j = end;
        match bytes.get(j) {
            Some(b'=') => j += 1,
            Some(b':') => {
                j += 1;
                if bytes.get(j) == Some(&b' ') {
                    j += 1;
                }
            }
            _ => continue,
        }
        let quoted = matches!(bytes.get(j), Some(b'"' | b'\''));
        let value_start = j + usize::from(quoted);
        let value_len = bytes[value_start..]
            .iter()
            .take_while(|&&c| !is_value_end(c))
            .count();
        if value_len == 0 {
            continue;
        }
        return Some((
            value_start + value_len,
            format!("{}{MASK}", &s[i..value_start]),
        ));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(input: &str) -> String {
        redact(input).text
    }

    #[test]
    fn openai_style_key_is_masked() {
        assert_eq!(
            text("key sk-abcdefghijklmnop1234 end"),
            "key sk-[REDACTED] end"
        );
    }

    #[test]
    fn short_or_embedded_sk_is_left_alone() {
        assert_eq!(text("sk-short"), "sk-short");
        assert_eq!(
            text("task-abcdefghijklmnopqrst"),
            "task-abcdefghijklmnopqrst"
        );
    }

    #[test]
    fn github_tokens_are_masked() {
        let token = format!("ghp_{}", "a1".repeat(18));
        assert_eq!(text(&format!("t={token}")), "t=ghp_[REDACTED]");
        let pat = format!("github_pat_{}", "B2".repeat(15));
        assert_eq!(text(&pat), "github_pat_[REDACTED]");
        assert_eq!(text("ghp_abc"), "ghp_abc");
    }

    #[test]
    fn aws_access_key_needs_exactly_sixteen_upper_chars() {
        assert_eq!(text("AKIAIOSFODNN7EXAMPLE"), "AKIA[REDACTED]");
        assert_eq!(text("AKIAlowercase1234567"), "AKIAlowercase1234567");
        assert_eq!(text("AKIAIOSFODNN7EXAMPLEXX"), "AKIAIOSFODNN7EXAMPLEXX");
    }

    #[test]
    fn private_key_block_is_masked_whole() {
        let input =
            "a\n-----BEGIN RSA PRIVATE KEY-----\nMIIE\nabc\n-----END RSA PRIVATE KEY-----\nb";
        assert_eq!(text(input), "a\n[REDACTED PRIVATE KEY]\nb");
    }

    #[test]
    fn unterminated_private_key_masks_to_the_end() {
        let input = "x -----BEGIN OPENSSH PRIVATE KEY-----\nabc";
        assert_eq!(text(input), "x [REDACTED PRIVATE KEY]");
    }

    #[test]
    fn certificates_are_not_private_keys() {
        let input = "-----BEGIN CERTIFICATE-----\nMIIB\n-----END CERTIFICATE-----";
        assert_eq!(text(input), input);
    }

    #[test]
    fn assignments_are_masked() {
        assert_eq!(text("password=hunter2 ok"), "password=[REDACTED] ok");
        assert_eq!(text("DB_PASSWORD=\"s3cr3t\""), "DB_PASSWORD=\"[REDACTED]\"");
        assert_eq!(text("Token: abc123"), "Token: [REDACTED]");
        assert_eq!(text("?api_key=xyz&b=1"), "?api_key=[REDACTED]&b=1");
    }

    #[test]
    fn non_assignments_are_left_alone() {
        assert_eq!(text("tokens=3"), "tokens=3");
        assert_eq!(text("password reset"), "password reset");
        assert_eq!(text("PWD=/home/fzf"), "PWD=/home/fzf");
        assert_eq!(text("mypassword=x"), "mypassword=x");
    }

    #[test]
    fn non_ascii_text_survives_and_count_is_reported() {
        let result = redact("密码 password=秘密 结束 sk-abcdefghijklmnop1234");
        assert_eq!(result.text, "密码 password=[REDACTED] 结束 sk-[REDACTED]");
        assert_eq!(result.count, 2);
    }
}
