use crate::models::Entity;
use crate::llm::token::estimate_tokens;

/// 实体在注入花名册时的动态评分
fn score_entity_for_chapter(entity: &Entity, chapter_idx: u32) -> f64 {
    let mut score = 0.0;
    
    // 1. 静态重要性
    score += entity.importance as f64 * 2.0;
    
    // 2. 最近登场加权
    let last = entity.last_chapter.unwrap_or(entity.first_chapter);
    let chapters_since = chapter_idx.saturating_sub(last);
    score += match chapters_since {
        0..=5 => 5.0,
        6..=20 => 3.0,
        21..=50 => 1.0,
        _ => 0.0,
    };
    
    // 3. 首次登场加分
    if entity.first_chapter <= 10 {
        score += 3.0;
    }
    
    // 4. 类型加权
    score += match entity.entity_type.as_str() {
        "character" => 2.0,
        "faction" => 1.5,
        "location" => 1.0,
        _ => 0.5,
    };
    
    score
}

/// 构建花名册（严格 token 预算）
pub fn build_entities_roster(entities: &[Entity], chapter_idx: u32, max_tokens: usize) -> String {
    if entities.is_empty() {
        return "（暂无已知实体）".to_string();
    }
    
    let mut scored: Vec<(f64, &Entity)> = entities.iter()
        .map(|e| (score_entity_for_chapter(e, chapter_idx), e))
        .collect();
    scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    
    let mut result = String::new();
    let mut token_count = 0usize;
    let mut included = 0usize;
    
    for (_, entity) in &scored {
        let aliases_str = if entity.aliases.is_empty() {
            String::new()
        } else {
            format!(" ({})", entity.aliases.join("/"))
        };
        let line = format!(
            "[{}] {}{}\n",
            entity.entity_type,
            entity.canonical_name,
            aliases_str,
        );
        let line_tokens = estimate_tokens(&line);
        
        if token_count + line_tokens > max_tokens {
            let remaining = scored.len() - included;
            if remaining > 0 {
                result.push_str(&format!("... 还有 {} 个次要实体未列出\n", remaining));
            }
            break;
        }
        
        result.push_str(&line);
        token_count += line_tokens;
        included += 1;
    }
    
    result
}

/// 构建完整的动态上下文
pub fn build_dynamic_context(
    entities: &[Entity],
    active_loops: &[crate::models::OpenLoop],
    chapter_idx: u32,
) -> String {
    let roster = build_entities_roster(entities, chapter_idx, 3000);
    
    // 开环部分（最多 1500 token）
    let loops_text = if active_loops.is_empty() {
        "（无活跃开环）".to_string()
    } else {
        let mut text = String::new();
        let mut token_count = 0;
        for l in active_loops.iter().take(30) {
            let line = format!("- [第{}章] {}\n", l.opened_chapter, l.topic);
            let tokens = estimate_tokens(&line);
            if token_count + tokens > 1500 { break; }
            text.push_str(&line);
            token_count += tokens;
        }
        text
    };
    
    format!(
        "### 已知实体花名册\n{}\n### 活跃开环\n{}",
        roster, loops_text
    )
}
