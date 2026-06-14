use anyhow::Result;
use std::path::Path;

/// 从 EPUB 文件中提取纯文本内容
///
/// EPUB 本质上是 ZIP 文件，包含 XHTML 章节。
/// 本实现读取所有 .xhtml/.html/.htm 文件并提取纯文本。
pub fn extract_epub_text(path: &Path) -> Result<String> {
    let file = std::fs::File::open(path)?;
    let mut archive = zip::ZipArchive::new(file)?;

    let mut all_text = String::new();

    for i in 0..archive.len() {
        let mut file = archive.by_index(i)?;
        let name = file.name().to_string();

        if name.ends_with(".xhtml") || name.ends_with(".html") || name.ends_with(".htm") {
            let mut content = String::new();
            std::io::Read::read_to_string(&mut file, &mut content)?;
            // 简单去除 HTML 标签
            let text = strip_html_tags(&content);
            if !text.trim().is_empty() {
                all_text.push_str(&text);
                all_text.push('\n');
            }
        }
    }

    Ok(all_text)
}

/// 简单的 HTML 标签去除
///
/// 移除所有 HTML 标签并处理常见 HTML 实体，返回纯文本内容。
fn strip_html_tags(html: &str) -> String {
    let mut result = String::new();
    let mut in_tag = false;

    for ch in html.chars() {
        match ch {
            '<' => {
                in_tag = true;
            }
            '>' => {
                in_tag = false;
            }
            _ if !in_tag => {
                result.push(ch);
            }
            _ => {}
        }
    }

    // 处理 HTML 实体
    result = result.replace("&nbsp;", " ");
    result = result.replace("&lt;", "<");
    result = result.replace("&gt;", ">");
    result = result.replace("&amp;", "&");
    result = result.replace("&quot;", "\"");

    result
}
