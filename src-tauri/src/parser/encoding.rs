use encoding_rs::*;
use anyhow::Result;

/// 读取文件并自动检测编码，返回 UTF-8 字符串
///
/// 依次尝试以下编码：
/// 1. UTF-8（含 BOM）
/// 2. GBK/GB2312
/// 3. GB18030
/// 4. UTF-8 lossy 兜底
pub fn read_file_auto_encoding(path: &std::path::Path) -> Result<String> {
    let bytes = std::fs::read(path)?;

    // 尝试 UTF-8
    if let Ok(text) = std::str::from_utf8(&bytes) {
        return Ok(text.to_string());
    }

    // 尝试带 BOM 的 UTF-8
    if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        if let Ok(text) = std::str::from_utf8(&bytes[3..]) {
            return Ok(text.to_string());
        }
    }

    // 尝试 GBK/GB2312
    let (decoded, _, had_errors) = GBK.decode(&bytes);
    if !had_errors {
        return Ok(decoded.into_owned());
    }

    // 尝试 GB18030（兼容 GBK 的超集）
    let (decoded, _, had_errors) = GB18030.decode(&bytes);
    if !had_errors {
        return Ok(decoded.into_owned());
    }

    // 最后兜底：强制 UTF-8 lossy
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

/// 计算文件内容的哈希值（用于检测文件变化）
///
/// 使用标准库 DefaultHasher 生成 64 位哈希的十六进制表示
pub fn compute_file_hash(content: &str) -> String {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    let mut hasher = DefaultHasher::new();
    content.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}
