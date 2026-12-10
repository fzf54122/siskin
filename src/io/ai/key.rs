// @Time    : 2026/12/10 18:10
// @Author  : fzf
// @FileName: key.rs
// @Software: Siskin

//! API Key 读取：先看 `SISKIN_AI_KEY`，再看配置目录下的 `ai_key`。
//! 文件必须只有属主可读写，否则拒绝读取，避免密钥被其他用户看到。

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

pub(crate) const ENV_VAR: &str = "SISKIN_AI_KEY";
const FILE_NAME: &str = "ai_key";

#[derive(Debug)]
pub(crate) enum KeyError {
    Missing,
    Insecure(PathBuf, u32),
    Io(PathBuf, std::io::Error),
}

impl std::fmt::Display for KeyError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            KeyError::Missing => write!(
                formatter,
                "未配置 API Key：请设置 {ENV_VAR} 或写入配置目录下的 {FILE_NAME}"
            ),
            KeyError::Insecure(path, mode) => write!(
                formatter,
                "{} 权限为 {mode:o}，其他用户可读；请执行 chmod 600 后重试",
                path.display()
            ),
            KeyError::Io(path, error) => {
                write!(formatter, "无法读取 {}：{error}", path.display())
            }
        }
    }
}

impl std::error::Error for KeyError {}

pub(crate) fn default_file() -> Option<PathBuf> {
    crate::io::preferences::default_path()
        .and_then(|path| path.parent().map(|dir| dir.join(FILE_NAME)))
}

pub(crate) fn load() -> Result<String, KeyError> {
    resolve(std::env::var(ENV_VAR).ok(), default_file().as_deref())
}

fn resolve(env: Option<String>, file: Option<&Path>) -> Result<String, KeyError> {
    if let Some(key) = env.map(|v| v.trim().to_string()).filter(|v| !v.is_empty()) {
        return Ok(key);
    }
    let Some(path) = file else {
        return Err(KeyError::Missing);
    };
    let meta = match std::fs::metadata(path) {
        Ok(meta) => meta,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Err(KeyError::Missing);
        }
        Err(error) => return Err(KeyError::Io(path.to_path_buf(), error)),
    };
    let mode = meta.permissions().mode() & 0o777;
    if mode & 0o077 != 0 {
        return Err(KeyError::Insecure(path.to_path_buf(), mode));
    }
    let text =
        std::fs::read_to_string(path).map_err(|error| KeyError::Io(path.to_path_buf(), error))?;
    let key = text.trim();
    if key.is_empty() {
        return Err(KeyError::Missing);
    }
    Ok(key.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write_key(dir: &Path, body: &str, mode: u32) -> PathBuf {
        let path = dir.join(FILE_NAME);
        std::fs::write(&path, body).expect("写入测试密钥");
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode)).expect("设置权限");
        path
    }

    #[test]
    fn env_wins_over_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = write_key(dir.path(), "from-file", 0o600);
        let key = resolve(Some(" from-env ".into()), Some(&path)).unwrap();
        assert_eq!(key, "from-env");
    }

    #[test]
    fn blank_env_falls_back_to_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = write_key(dir.path(), "from-file\n", 0o600);
        assert_eq!(
            resolve(Some("  ".into()), Some(&path)).unwrap(),
            "from-file"
        );
    }

    #[test]
    fn group_readable_file_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let path = write_key(dir.path(), "k", 0o640);
        assert!(matches!(
            resolve(None, Some(&path)),
            Err(KeyError::Insecure(_, 0o640))
        ));
    }

    #[test]
    fn missing_or_empty_is_missing() {
        let dir = tempfile::tempdir().unwrap();
        let absent = dir.path().join(FILE_NAME);
        assert!(matches!(
            resolve(None, Some(&absent)),
            Err(KeyError::Missing)
        ));
        let empty = write_key(dir.path(), "\n", 0o600);
        assert!(matches!(
            resolve(None, Some(&empty)),
            Err(KeyError::Missing)
        ));
        assert!(matches!(resolve(None, None), Err(KeyError::Missing)));
    }
}
