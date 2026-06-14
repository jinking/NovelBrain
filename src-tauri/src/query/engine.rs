use anyhow::Result;
use crate::db::Database;
use crate::models::*;
use serde::{Serialize, Deserialize};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Answer {
    pub found: bool,
    pub summary: String,
    pub facts: Vec<AnswerFact>,
    pub suggestions: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnswerFact {
    pub content: String,
    pub chapter: u32,
    pub quote: String,
    pub confidence: String,
    pub source_type: String,  // "entity" / "event" / "attribute"
    pub source_id: String,
}

/// 查询知识库（防幻觉版本）
pub fn query_knowledge_base(
    db: &Database,
    book_id: &str,
    question: &str,
    progress: Option<u32>,  // 防剧透：只返回此章节之前的信息
) -> Result<Answer> {
    let conn = db.conn();

    // 1. 查询缓存
    let cache_key = compute_cache_key(book_id, question, progress);
    if let Ok(Some(cached)) = get_cached_answer(&conn, &cache_key) {
        return Ok(cached);
    }

    // 2. 关键词提取（jieba 分词）
    let keywords = extract_query_keywords(question);

    // 3. 在实体中搜索
    let mut facts: Vec<AnswerFact> = Vec::new();

    // 搜索实体名称/别名匹配
    let entities = crate::db::operations::get_entities(&conn, book_id, None, progress)?;
    for entity in &entities {
        let name_match = keywords.iter().any(|kw| {
            entity.canonical_name.contains(kw) ||
            entity.aliases.iter().any(|a| a.contains(kw))
        });

        if name_match {
            // 获取该实体的属性
            let attrs = crate::db::operations::get_entity_attributes(&conn, &entity.id)?;
            for attr in attrs {
                // 防剧透过滤
                if let Some(max_ch) = progress {
                    if attr.chapter > max_ch { continue; }
                }

                facts.push(AnswerFact {
                    content: format!("{}: {}", attr.key, attr.value),
                    chapter: attr.chapter,
                    quote: attr.quote.clone(),
                    confidence: attr.confidence.clone(),
                    source_type: "attribute".to_string(),
                    source_id: attr.id.clone(),
                });
            }
        }
    }

    // 4. 在事件中搜索
    let events = crate::db::operations::get_events(&conn, book_id, progress)?;
    for event in &events {
        let event_match = keywords.iter().any(|kw| {
            event.title.contains(kw) ||
            event.description.as_deref().unwrap_or("").contains(kw)
        });

        if event_match {
            facts.push(AnswerFact {
                content: format!("第{}章: {}", event.chapter, event.title),
                chapter: event.chapter,
                quote: event.quote.clone(),
                confidence: event.confidence.clone(),
                source_type: "event".to_string(),
                source_id: event.id.clone(),
            });
        }
    }

    // 5. 按相关性排序（匹配关键词数量 + 章节靠后的优先）
    facts.sort_by(|a, b| b.chapter.cmp(&a.chapter));
    facts.truncate(10);  // 最多返回 10 条事实

    // 6. 构建答案
    let answer = if facts.is_empty() {
        // 查不到就说查不到
        Answer {
            found: false,
            summary: "知识库中未找到与该问题直接相关的信息。".to_string(),
            facts: vec![],
            suggestions: generate_suggestions(&entities, &keywords),
        }
    } else {
        let summary = facts.iter()
            .take(3)
            .map(|f| f.content.clone())
            .collect::<Vec<_>>()
            .join("；");
        Answer {
            found: true,
            summary,
            facts,
            suggestions: vec![],
        }
    };

    // 7. 缓存答案
    cache_answer(&conn, &cache_key, book_id, question, &answer).ok();

    Ok(answer)
}

/// 关键词提取
fn extract_query_keywords(question: &str) -> Vec<String> {
    use crate::extraction::quote_validator::extract_keywords;
    let mut keywords = extract_keywords(question);
    // 也保留原始问题中的长词（可能是人名）
    for word in question.split(|c: char| c.is_whitespace() || "？?，。！".contains(c)) {
        let word = word.trim();
        if word.chars().count() >= 2 && !keywords.contains(&word.to_string()) {
            keywords.push(word.to_string());
        }
    }
    keywords.dedup();
    keywords
}

/// 生成建议（当查不到时提供）
fn generate_suggestions(entities: &[Entity], keywords: &[String]) -> Vec<String> {
    let mut suggestions = Vec::new();
    // 找相似的实体名
    for entity in entities.iter().take(100) {
        for kw in keywords {
            if entity.canonical_name.contains(kw) || kw.contains(&entity.canonical_name) {
                suggestions.push(format!("您是否在找「{}」？", entity.canonical_name));
            }
        }
    }
    suggestions.truncate(3);
    suggestions
}

fn compute_cache_key(book_id: &str, question: &str, progress: Option<u32>) -> String {
    let mut hasher = DefaultHasher::new();
    book_id.hash(&mut hasher);
    question.hash(&mut hasher);
    progress.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

fn get_cached_answer(conn: &rusqlite::Connection, cache_key: &str) -> Result<Option<Answer>> {
    let result = conn.query_row(
        "SELECT answer_json FROM query_cache WHERE cache_key = ?1",
        rusqlite::params![cache_key],
        |row| row.get::<_, String>(0),
    );
    match result {
        Ok(json) => Ok(serde_json::from_str(&json)?),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(e.into()),
    }
}

fn cache_answer(conn: &rusqlite::Connection, cache_key: &str, book_id: &str, question: &str, answer: &Answer) -> Result<()> {
    let now = chrono::Utc::now().timestamp();
    let json = serde_json::to_string(answer)?;
    conn.execute(
        "INSERT OR REPLACE INTO query_cache (cache_key, book_id, question, answer_json, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
        rusqlite::params![cache_key, book_id, question, json, now],
    )?;
    Ok(())
}
