use anyhow::Result;
use serde::Deserialize;
use crate::db::Database;
use crate::llm::{LLMClient, STATIC_SYSTEM_PROMPT};
use crate::llm::prompt::{build_user_prompt, PASS3_EVENT_TEMPLATE};
use crate::models::{Chapter, Event, OpenLoop};
use super::quote_validator::{validate_quote, QuoteValidation};
use super::context_builder::build_dynamic_context;
use super::open_loop::classify_priority;
use std::sync::Arc;
use uuid::Uuid;

/// Pass 3 LLM 返回结构
#[derive(Debug, Deserialize)]
struct Pass3Response {
    result: Vec<RawEvent>,
    #[serde(default)]
    open_loops: Vec<RawOpenLoop>,
    #[serde(default)]
    closed_loops: Vec<RawClosedLoop>,
    #[allow(dead_code)]
    notes: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RawEvent {
    title: String,
    description: Option<String>,
    #[serde(rename = "type")]
    event_type: String,
    importance: u32,
    quote: String,
    #[serde(default)]
    participants: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct RawOpenLoop {
    topic: String,
    anchor_quote: String,
    #[serde(default = "default_priority")]
    #[allow(dead_code)]
    priority: String,
    #[serde(default)]
    related_entities: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct RawClosedLoop {
    topic: String,
    resolution_quote: Option<String>,
}

fn default_priority() -> String { "side".to_string() }

/// 抽取单章事件
pub async fn extract_chapter_events(
    db: &Arc<Database>,
    llm: &Arc<LLMClient>,
    book_id: &str,
    chapter: &Chapter,
    all_entities: &[crate::models::Entity],
    active_loops: &[OpenLoop],
) -> Result<(Vec<Event>, Vec<OpenLoop>)> {
    // 1. 构建动态上下文
    let context = build_dynamic_context(all_entities, active_loops, chapter.idx);

    // 2. 构建 User Prompt
    let chapter_title = chapter.title.as_deref().unwrap_or("无标题");
    let user_prompt = build_user_prompt(
        PASS3_EVENT_TEMPLATE,
        chapter.idx,
        chapter_title,
        &chapter.content,
        &context,
    );

    // 3. 调用 LLM
    let response: Pass3Response = llm.call_and_parse(STATIC_SYSTEM_PROMPT, &user_prompt).await?;

    // 4. 处理事件
    let conn = db.conn();
    let mut new_events = Vec::new();

    for raw in response.result {
        let quote_validation = validate_quote(&raw.quote, &chapter.content);

        if matches!(quote_validation, QuoteValidation::Stitched | QuoteValidation::NotFound) {
            log::warn!("[Pass 3] 事件 '{}' quote 校验失败，跳过", raw.title);
            continue;
        }

        let event_id = format!("ev_{}", &Uuid::new_v4().to_string().replace("-", "")[..8]);

        let event = Event {
            id: event_id.clone(),
            book_id: book_id.to_string(),
            chapter: chapter.idx,
            title: raw.title,
            description: raw.description,
            event_type: raw.event_type,
            quote: raw.quote,
            quote_validation: format!("{:?}", quote_validation).to_lowercase(),
            confidence: match quote_validation {
                QuoteValidation::Verified | QuoteValidation::NearVerified => "high".to_string(),
                QuoteValidation::Summarized => "medium".to_string(),
                _ => "low".to_string(),
            },
            importance: raw.importance,
        };

        crate::db::operations::insert_event(&conn, &event)?;

        // 写入事件参与者
        for participant in &raw.participants {
            // 尝试匹配已知实体
            if let Some(entity) = all_entities.iter().find(|e| {
                e.canonical_name == *participant || e.aliases.contains(participant)
            }) {
                conn.execute(
                    "INSERT OR IGNORE INTO event_participants (event_id, entity_id, role) VALUES (?1, ?2, ?3)",
                    rusqlite::params![event_id, entity.id, "participant"],
                )?;
            }
        }

        new_events.push(event);
    }

    // 5. 处理新开环
    let mut new_loops = Vec::new();
    for raw_loop in response.open_loops {
        let quote_validation = validate_quote(&raw_loop.anchor_quote, &chapter.content);
        if matches!(quote_validation, QuoteValidation::Stitched | QuoteValidation::NotFound) {
            continue;
        }

        let priority = classify_priority(&raw_loop.topic, 2);  // 默认 importance=2
        let loop_id = format!("ol_{}", &Uuid::new_v4().to_string().replace("-", "")[..8]);

        let open_loop = OpenLoop {
            id: loop_id,
            book_id: book_id.to_string(),
            topic: raw_loop.topic,
            anchor_quote: raw_loop.anchor_quote,
            opened_chapter: chapter.idx,
            last_touched_chapter: chapter.idx,
            status: "active".to_string(),
            priority,
            mention_count: 1,
            closed_chapter: None,
            closed_quote: None,
            related_entity_ids: raw_loop.related_entities,
        };

        crate::db::operations::insert_open_loop(&conn, &open_loop)?;
        new_loops.push(open_loop);
    }

    // 6. 处理关闭的开环
    for closed in response.closed_loops {
        // 尝试在活跃开环中找到匹配的
        if let Some(matching_loop) = active_loops.iter().find(|l| {
            l.topic.contains(&closed.topic) || closed.topic.contains(&l.topic)
        }) {
            conn.execute(
                "UPDATE open_loops SET status = 'closed', closed_chapter = ?1, closed_quote = ?2 WHERE id = ?3",
                rusqlite::params![chapter.idx, closed.resolution_quote, matching_loop.id],
            )?;
        }
    }

    Ok((new_events, new_loops))
}
