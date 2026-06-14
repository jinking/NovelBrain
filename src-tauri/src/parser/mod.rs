// parser - 章节切分模块，负责小说文本的解析和章节识别

pub mod chapter_splitter;
pub mod encoding;
pub mod epub;

use anyhow::Result;
use std::path::Path;

pub use chapter_splitter::{RawChapter, SplitQuality, SplitResult, SplitWarning};

/// 解析文件（自动检测格式）
///
/// 根据文件扩展名选择合适的解析方式：
/// - `.epub` 使用 EPUB 解析器提取文本
/// - 其他格式（如 `.txt`）使用编码检测读取
///
/// 返回 (文本内容, 文件哈希)
pub fn parse_book_file(path: &Path) -> Result<(String, String)> {
    let extension = path
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("")
        .to_lowercase();

    let content = match extension.as_str() {
        "epub" => epub::extract_epub_text(path)?,
        _ => encoding::read_file_auto_encoding(path)?, // txt 和其他格式
    };

    let file_hash = encoding::compute_file_hash(&content);

    Ok((content, file_hash))
}

/// 完整的导入流程：读取文件 + 切分章节
///
/// 一站式接口，完成文件解析和章节切分：
/// 1. 自动检测文件格式和编码
/// 2. 提取文本内容
/// 3. 使用正则规则集切分章节
///
/// 返回 (切分结果, 文件哈希)
pub fn import_and_split(path: &Path) -> Result<(SplitResult, String)> {
    let (content, file_hash) = parse_book_file(path)?;
    let split_result = chapter_splitter::split_book(&content);
    Ok((split_result, file_hash))
}
