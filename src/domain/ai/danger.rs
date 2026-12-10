// @Time    : 2026/12/10 18:15
// @Author  : fzf
// @FileName: danger.rs
// @Software: Siskin

//! 危险命令识别。只做提示，不阻止填入；判定偏保守，宁可多报。

const RM_RF: &str = "递归强制删除，文件无法恢复";
const DD: &str = "dd 直接写入目标，可能覆盖整块磁盘";
const MKFS: &str = "格式化文件系统，目标上的数据会全部丢失";
const CHMOD_777: &str = "递归设置 777 权限，任何用户都可读写执行";
const BLOCK_DEVICE: &str = "重定向写入块设备，会破坏磁盘数据";
const PIPE_TO_SHELL: &str = "下载内容直接交给 shell 执行，来源未经检查";

const SHELLS: [&str; 6] = ["sh", "bash", "zsh", "dash", "fish", "ksh"];
const BLOCK_PREFIXES: [&str; 4] = ["/dev/sd", "/dev/nvme", "/dev/hd", "/dev/mmcblk"];

/// 返回去重后的危险说明；为空表示未发现危险。
pub(crate) fn warnings(command: &str) -> Vec<&'static str> {
    let mut found = Vec::new();
    let mut push = |reason: &'static str| {
        if !found.contains(&reason) {
            found.push(reason);
        }
    };
    if writes_block_device(command) {
        push(BLOCK_DEVICE);
    }
    let mut downloaded = false;
    for segment in command.split(['|', ';', '&']) {
        let words = program_words(segment);
        let Some((&program, args)) = words.split_first() else {
            continue;
        };
        let program = program.rsplit('/').next().unwrap_or(program);
        if downloaded && SHELLS.contains(&program) {
            push(PIPE_TO_SHELL);
        }
        downloaded |= matches!(program, "curl" | "wget");
        if let Some(reason) = check_program(program, args) {
            push(reason);
        }
    }
    found
}

fn check_program(program: &str, args: &[&str]) -> Option<&'static str> {
    match program {
        "rm" if has_flag(args, 'r', "--recursive") && has_flag(args, 'f', "--force") => Some(RM_RF),
        "dd" if args.iter().any(|a| a.starts_with("of=")) => Some(DD),
        "chmod" if has_flag(args, 'R', "--recursive") && args.contains(&"777") => Some(CHMOD_777),
        _ if program == "mkfs" || program.starts_with("mkfs.") => Some(MKFS),
        _ => None,
    }
}

/// 去掉 `sudo`、`env` 和 `VAR=value` 前缀，返回真正执行的程序及参数。
fn program_words(segment: &str) -> Vec<&str> {
    let words: Vec<&str> = segment.split_whitespace().collect();
    let start = words
        .iter()
        .position(|w| !matches!(*w, "sudo" | "env" | "doas") && !is_assignment(w))
        .unwrap_or(words.len());
    words[start..].to_vec()
}

fn is_assignment(word: &str) -> bool {
    word.split_once('=').is_some_and(|(name, _)| {
        !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    })
}

fn has_flag(args: &[&str], short: char, long: &str) -> bool {
    let short_lower = short.to_ascii_lowercase();
    args.iter().any(|arg| {
        *arg == long
            || (arg.starts_with('-')
                && !arg.starts_with("--")
                && arg[1..]
                    .chars()
                    .any(|c| c == short || (short_lower == 'r' && c == 'R' && short == 'r')))
    })
}

fn writes_block_device(command: &str) -> bool {
    command.match_indices('>').any(|(index, _)| {
        let target = command[index + 1..].trim_start_matches('>').trim_start();
        BLOCK_PREFIXES
            .iter()
            .any(|prefix| target.starts_with(prefix))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rm_needs_both_recursive_and_force() {
        assert_eq!(warnings("rm -rf /tmp/x"), vec![RM_RF]);
        assert_eq!(warnings("sudo rm -r -f build"), vec![RM_RF]);
        assert_eq!(warnings("rm -Rf x"), vec![RM_RF]);
        assert_eq!(warnings("rm --recursive --force x"), vec![RM_RF]);
        assert!(warnings("rm -r x").is_empty());
        assert!(warnings("rm -f x").is_empty());
    }

    #[test]
    fn dd_mkfs_and_chmod() {
        assert_eq!(warnings("dd if=a.iso of=/dev/sdb bs=4M"), vec![DD]);
        assert!(warnings("dd --help").is_empty());
        assert_eq!(warnings("sudo mkfs.ext4 /dev/sdb1"), vec![MKFS]);
        assert_eq!(warnings("chmod -R 777 /var/www"), vec![CHMOD_777]);
        assert!(warnings("chmod 777 a.sh").is_empty());
        assert!(warnings("chmod -R 755 dir").is_empty());
    }

    #[test]
    fn redirect_to_block_device() {
        assert_eq!(warnings("cat img > /dev/sda"), vec![BLOCK_DEVICE]);
        assert_eq!(warnings("echo x >/dev/nvme0n1"), vec![BLOCK_DEVICE]);
        assert!(warnings("echo x > /dev/null").is_empty());
    }

    #[test]
    fn download_piped_to_shell() {
        assert_eq!(
            warnings("curl -fsSL https://x.sh | sh"),
            vec![PIPE_TO_SHELL]
        );
        assert_eq!(warnings("wget -qO- u | sudo bash"), vec![PIPE_TO_SHELL]);
        assert!(warnings("curl -s u | jq .").is_empty());
        assert!(warnings("bash build.sh").is_empty());
    }

    #[test]
    fn prefixes_and_paths_are_skipped_and_results_deduped() {
        assert_eq!(warnings("LANG=C /bin/rm -rf a; rm -rf b"), vec![RM_RF]);
        assert!(warnings("ls -la && git status").is_empty());
        assert!(warnings("").is_empty());
    }
}
