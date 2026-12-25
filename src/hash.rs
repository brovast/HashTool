use std::path::Path;
use std::process::Command;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

/// 支持的哈希算法，顺序与界面下拉框一致。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Algorithm {
    Sha256,
    Sha1,
    Md5,
    Sha384,
    Sha512,
}

impl Algorithm {
    pub fn name(self) -> &'static str {
        match self {
            Algorithm::Sha256 => "SHA256",
            Algorithm::Sha1 => "SHA1",
            Algorithm::Md5 => "MD5",
            Algorithm::Sha384 => "SHA384",
            Algorithm::Sha512 => "SHA512",
        }
    }
}

/// 单个文件的哈希提取结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HashResult {
    pub filename: String,
    pub filepath: String,
    pub command: String,
    pub hash: String,
    pub algorithm: String,
}

/// 生成界面、日志与报告统一展示的提取命令。
pub fn display_command(path: &Path, algorithm: Algorithm) -> String {
    format!(
        "certutil -hashfile \"{}\" {}",
        path.display(),
        algorithm.name()
    )
}

/// 调用 Windows 内置 certutil 计算单个文件的哈希值。
pub fn calculate_hash(path: &Path, algorithm: Algorithm) -> Result<HashResult, String> {
    let mut command = Command::new("certutil");
    command.arg("-hashfile").arg(path).arg(algorithm.name());

    #[cfg(windows)]
    command.creation_flags(0x0800_0000);

    let output = command
        .output()
        .map_err(|error| format!("无法启动 certutil: {error}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(if stderr.is_empty() {
            format!(
                "certutil 执行失败 (退出码: {})",
                output.status.code().unwrap_or(-1)
            )
        } else {
            format!("certutil 执行失败: {stderr}")
        });
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let hash = parse_certutil_output(&stdout).ok_or_else(|| String::from("无法解析哈希值"))?;
    let filename = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();

    Ok(HashResult {
        filename,
        filepath: path.display().to_string(),
        command: display_command(path, algorithm),
        hash,
        algorithm: algorithm.name().to_string(),
    })
}

/// 从 certutil 输出中提取哈希行，忽略空行、提示行与本地化说明行。
pub fn parse_certutil_output(output: &str) -> Option<String> {
    for raw_line in output.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with("CertUtil") {
            continue;
        }
        let compact: String = line.chars().filter(|ch| !ch.is_whitespace()).collect();
        if matches!(compact.len(), 32 | 40 | 64 | 96 | 128)
            && compact.chars().all(|ch| ch.is_ascii_hexdigit())
        {
            return Some(compact);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_sha256_output() {
        let output = "\r\nSHA256 hash of file sample.zip:\r\ne3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855\r\nCertUtil: -hashfile command completed successfully.\r\n";
        assert_eq!(
            parse_certutil_output(output).as_deref(),
            Some("e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855")
        );
    }

    #[test]
    fn parses_spaced_hash_and_skips_localized_footer() {
        let output = "\r\nMD5 hash of file report.txt:\r\n12 34 56 78 90 ab cd ef 12 34 56 78 90 ab cd ef\r\nCertUtil: -hashfile 命令成功完成。\r\n";
        assert_eq!(
            parse_certutil_output(output).as_deref(),
            Some("1234567890abcdef1234567890abcdef")
        );
    }

    #[test]
    fn rejects_output_without_hash() {
        assert_eq!(
            parse_certutil_output("CertUtil: -hashfile 命令失败。\r\n拒绝访问。"),
            None
        );
    }

    #[test]
    fn display_command_quotes_path() {
        assert_eq!(
            display_command(Path::new(r"C:\测试文件夹\a.zip"), Algorithm::Sha512),
            r#"certutil -hashfile "C:\测试文件夹\a.zip" SHA512"#
        );
    }

    #[cfg(windows)]
    #[test]
    fn certutil_computes_known_sha256() {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("time")
            .as_nanos();
        let path =
            std::env::temp_dir().join(format!("hashtool-test-{}-{unique}.txt", std::process::id()));
        std::fs::write(&path, b"abc").expect("write fixture");

        let result = calculate_hash(&path, Algorithm::Sha256).expect("certutil works");
        let _ = std::fs::remove_file(&path);

        assert_eq!(
            result.hash,
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(result.algorithm, "SHA256");
    }
}
