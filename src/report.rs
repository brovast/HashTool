use chrono::{DateTime, Local};

use crate::hash::HashResult;

/// 生成默认的 Markdown 报告文件名。
pub fn default_report_name(now: DateTime<Local>) -> String {
    format!("{}_哈希.md", now.format("%Y%m%d_%H%M%S"))
}

/// 生成 Markdown 报告内容。
pub fn generate_report(results: &[HashResult], generated_at: &str) -> String {
    let algorithm = results
        .first()
        .map(|result| result.algorithm.as_str())
        .unwrap_or("Unknown");

    let mut lines = vec![
        "# 哈希值提取报告".to_string(),
        String::new(),
        format!("**生成时间**: {generated_at}"),
        format!("**哈希算法**: {algorithm}"),
        format!("**文件数量**: {}", results.len()),
        String::new(),
        "---".to_string(),
        String::new(),
    ];

    for (index, result) in results.iter().enumerate() {
        lines.extend([
            format!("## {}. {}", index + 1, result.filename),
            String::new(),
            format!("- **文件名**: {}", result.filename),
            format!("- **文件路径**: `{}`", result.filepath),
            format!("- **提取命令**: `{}`", result.command),
            format!("- **哈希值**: `{}`", result.hash),
            String::new(),
        ]);
    }

    lines.push("---".to_string());
    lines.push("*由 HashTool 自动生成*".to_string());
    lines.join("\n")
}

/// 生成“复制全部结果”使用的文本。
pub fn copy_all_text(results: &[HashResult]) -> String {
    let mut lines = Vec::new();
    for result in results {
        lines.extend([
            format!("文件名：{}", result.filename),
            format!("文件路径：{}", result.filepath),
            format!("提取命令：{}", result.command),
            format!("哈希值：{}", result.hash),
            String::new(),
        ]);
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> HashResult {
        HashResult {
            filename: "sample.zip".to_string(),
            filepath: r"D:\files\sample.zip".to_string(),
            command: r#"certutil -hashfile "D:\files\sample.zip" SHA256"#.to_string(),
            hash: "abcd".repeat(16),
            algorithm: "SHA256".to_string(),
        }
    }

    #[test]
    fn report_matches_expected_markdown() {
        let report = generate_report(&[sample()], "2025-01-02 03:04:05");
        assert!(report.starts_with("# 哈希值提取报告\n\n**生成时间**: 2025-01-02 03:04:05\n"));
        assert!(report.contains("**哈希算法**: SHA256"));
        assert!(report.contains("## 1. sample.zip"));
        assert!(
            report.contains(r#"- **提取命令**: `certutil -hashfile "D:\files\sample.zip" SHA256`"#)
        );
        assert!(report.ends_with("*由 HashTool 自动生成*"));
    }

    #[test]
    fn copy_all_uses_unified_field_labels() {
        let text = copy_all_text(&[sample()]);
        assert_eq!(
            text,
            format!(
                "文件名：sample.zip\n文件路径：D:\\files\\sample.zip\n提取命令：certutil -hashfile \"D:\\files\\sample.zip\" SHA256\n哈希值：{}\n",
                "abcd".repeat(16)
            )
        );
    }
}
