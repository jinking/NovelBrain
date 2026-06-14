use anyhow::Result;
use crate::db::Database;
use crate::models::SearchResult;

/// FTS5 全文搜索
pub fn search_chapters(db: &Database, book_id: &str, query: &str) -> Result<Vec<SearchResult>> {
    let conn = db.conn();

    // 使用 FTS5 搜索
    let mut stmt = conn.prepare(
        "SELECT c.idx, c.title, snippet(chapters_fts, 0, '<mark>', '</mark>', '...', 32) as snippet
         FROM chapters_fts fts
         JOIN chapters c ON c.rowid = fts.rowid
         WHERE c.book_id = ?1 AND chapters_fts MATCH ?2
         ORDER BY rank
         LIMIT 20"
    )?;

    let results = stmt.query_map(rusqlite::params![book_id, query], |row| {
        Ok(SearchResult {
            chapter_idx: row.get(0)?,
            chapter_title: row.get(1)?,
            snippet: row.get(2)?,
            score: 0.0,  // FTS5 rank 已排序
        })
    })?
    .filter_map(|r| r.ok())
    .collect();

    Ok(results)
}

/// 简单关键词搜索（FTS5 不可用时的 fallback）
pub fn search_chapters_simple(db: &Database, book_id: &str, keyword: &str) -> Result<Vec<SearchResult>> {
    let conn = db.conn();

    let mut stmt = conn.prepare(
        "SELECT idx, title, content FROM chapters WHERE book_id = ?1 AND content LIKE ?2 LIMIT 20"
    )?;

    let pattern = format!("%{}%", keyword);
    let results = stmt.query_map(rusqlite::params![book_id, pattern], |row| {
        let idx: u32 = row.get(0)?;
        let title: Option<String> = row.get(1)?;
        let content: String = row.get(2)?;

        // 提取匹配片段（前后各取 50 字）
        let snippet = extract_snippet(&content, keyword);

        Ok(SearchResult {
            chapter_idx: idx,
            chapter_title: title,
            snippet,
            score: 1.0,
        })
    })?
    .filter_map(|r| r.ok())
    .collect();

    Ok(results)
}

fn extract_snippet(content: &str, keyword: &str) -> String {
    if let Some(pos) = content.find(keyword) {
        let start = content[..pos].char_indices()
            .rev()
            .nth(50)
            .map(|(i, _)| i)
            .unwrap_or(0);
        let end = content[pos..].char_indices()
            .nth(50 + keyword.len())
            .map(|(i, _)| pos + i)
            .unwrap_or(content.len());
        format!("...{}...", &content[start..end])
    } else {
        content.chars().take(100).collect::<String>() + "..."
    }
}
