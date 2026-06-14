use anyhow::Result;
use serde::Deserialize;
use crate::db::Database;
use crate::llm::{LLMClient, STATIC_SYSTEM_PROMPT, PASS1_ENTITY_TEMPLATE};
use crate::llm::prompt::build_user_prompt;
use crate::models::{Entity, EntityAttribute, Chapter};
use super::quote_validator::{validate_quote, QuoteValidation};
use super::context_builder::build_dynamic_context;
use std::sync::Arc;
use uuid::Uuid;

/// Pass 1 抽取结果（LLM 返回的 JSON 结构）
#[derive(Debug, Deserialize)]
struct Pass1Response {
    result: Vec<RawEntity>,
    #[allow(dead_code)]
    notes: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RawEntity {
    canonical_name: String,
    #[serde(rename = "type")]
    entity_type: String,
    #[serde(default)]
    aliases: Vec<String>,
    #[serde(default = "default_importance")]
    importance: u32,
    #[serde(default)]
    attributes: Vec<RawAttribute>,
    first_appear_quote: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RawAttribute {
    key: String,
    value: String,
    quote: String,
}

fn default_importance() -> u32 { 1 }

/// 抽取单章实体
pub async fn extract_chapter_entities(
    db: &Arc<Database>,
    llm: &Arc<LLMClient>,
    book_id: &str,
    chapter: &Chapter,
    all_entities: &[Entity],
    active_loops: &[crate::models::OpenLoop],
) -> Result<Vec<Entity>> {
    // 1. 构建动态上下文
    let context = build_dynamic_context(all_entities, active_loops, chapter.idx);
    
    // 2. 构建 User Prompt
    let chapter_title = chapter.title.as_deref().unwrap_or("无标题");
    let user_prompt = build_user_prompt(
        PASS1_ENTITY_TEMPLATE,
        chapter.idx,
        chapter_title,
        &chapter.content,
        &context,
    );
    
    // 3. 调用 LLM
    let response: Pass1Response = llm.call_and_parse(STATIC_SYSTEM_PROMPT, &user_prompt).await?;
    
    // 4. 处理结果
    let mut new_entities = Vec::new();
    let conn = db.conn();
    let now = chrono::Utc::now().timestamp();
    
    for raw in response.result {
        // 校验 first_appear_quote
        let quote_validation = if let Some(ref quote) = raw.first_appear_quote {
            validate_quote(quote, &chapter.content)
        } else {
            QuoteValidation::Suspicious
        };
        
        // 只有非 Stitched 和非 NotFound 的才写入
        if matches!(quote_validation, QuoteValidation::Stitched | QuoteValidation::NotFound) {
            log::warn!("实体 {} 的 quote 校验失败: {:?}", raw.canonical_name, quote_validation);
            continue;
        }
        
        let entity_id = format!("e_{}", &Uuid::new_v4().to_string().replace('-', "")[..8]);
        
        let entity = Entity {
            id: entity_id.clone(),
            book_id: book_id.to_string(),
            canonical_name: raw.canonical_name,
            entity_type: raw.entity_type,
            aliases: raw.aliases,
            first_chapter: chapter.idx,
            last_chapter: Some(chapter.idx),
            importance: raw.importance,
            status: "active".to_string(),
            confidence: match quote_validation {
                QuoteValidation::Verified | QuoteValidation::NearVerified => "high".to_string(),
                QuoteValidation::Summarized => "medium".to_string(),
                _ => "low".to_string(),
            },
            created_at: now,
        };
        
        // 写入实体
        crate::db::operations::insert_entity(&conn, &entity)?;
        
        // 写入属性
        for attr in raw.attributes {
            let attr_validation = validate_quote(&attr.quote, &chapter.content);
            if matches!(attr_validation, QuoteValidation::Stitched | QuoteValidation::NotFound) {
                continue;
            }
            
            let entity_attr = EntityAttribute {
                id: format!("ea_{}", &Uuid::new_v4().to_string().replace('-', "")[..8]),
                entity_id: entity_id.clone(),
                key: attr.key,
                value: attr.value,
                chapter: chapter.idx,
                quote: attr.quote,
                confidence: match attr_validation {
                    QuoteValidation::Verified | QuoteValidation::NearVerified => "high".to_string(),
                    QuoteValidation::Summarized => "medium".to_string(),
                    _ => "low".to_string(),
                },
                validation: format!("{:?}", attr_validation).to_lowercase(),
            };
            crate::db::operations::insert_entity_attribute(&conn, &entity_attr)?;
        }
        
        new_entities.push(entity);
    }
    
    Ok(new_entities)
}
