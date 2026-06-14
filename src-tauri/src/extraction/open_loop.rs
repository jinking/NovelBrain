use anyhow::Result;
use crate::db::Database;
use crate::models::OpenLoop;
use std::collections::HashSet;

/// 开环优先级
#[allow(dead_code)]
pub enum LoopPriority {
    Main,       // 主线：永远不衰减
    Important,  // 重要支线：100 章衰减窗口
    Side,       // 一般支线：50 章窗口
    Trivial,    // 琐碎：20 章窗口
}

/// 判定开环优先级
pub fn classify_priority(topic: &str, importance: u32) -> String {
    let main_keywords = ["三年之约", "复仇", "登顶", "称帝", "灭门", "血海深仇",
                         "天命", "主线", "终极", "命运", "使命", "最终"];
    if main_keywords.iter().any(|k| topic.contains(k)) {
        return "main".to_string();
    }
    if importance >= 4 {
        return "important".to_string();
    }
    if importance >= 2 {
        return "side".to_string();
    }
    "trivial".to_string()
}

/// 衰减调度（批次完成后串行执行，使用事务）
/// 关键设计：在并发抽取批次完成后调用，避免竞态条件
pub fn decay_open_loops_batch(db: &Database, book_id: &str, current_chapter: u32) -> Result<()> {
    let conn = db.conn();

    // 使用事务保证原子性
    conn.execute_batch("BEGIN IMMEDIATE")?;

    let loops = crate::db::operations::get_active_loops(&conn, book_id)?;

    for l in &loops {
        let decay_window: u32 = match l.priority.as_str() {
            "main" => u32::MAX,
            "important" => 100,
            "side" => 50,
            _ => 20,  // trivial
        };

        let chapters_inactive = current_chapter.saturating_sub(l.last_touched_chapter);

        let new_status = if decay_window != u32::MAX && chapters_inactive > decay_window * 2 {
            Some("abandoned")
        } else if decay_window != u32::MAX && chapters_inactive > decay_window {
            Some("dormant")
        } else {
            None
        };

        if let Some(status) = new_status {
            conn.execute(
                "UPDATE open_loops SET status = ?1 WHERE id = ?2",
                rusqlite::params![status, l.id],
            )?;
        }
    }

    conn.execute_batch("COMMIT")?;
    log::debug!("[开环衰减] 第{}章完成衰减检查，{} 个活跃开环", current_chapter, loops.len());
    Ok(())
}

/// 选择要注入的开环（按登场实体交集打分）
pub fn select_loops_to_inject<'a>(
    active_loops: &'a [OpenLoop],
    chapter_entity_names: &HashSet<String>,
    max_count: usize,
    max_tokens: usize,
) -> Vec<&'a OpenLoop> {
    // 按"是否与本章登场实体有交集"打分
    let mut scored: Vec<(usize, &OpenLoop)> = active_loops.iter()
        .map(|l| {
            let intersection = l.related_entity_ids.iter()
                .filter(|eid| chapter_entity_names.contains(eid.as_str()))
                .count();
            (intersection, l)
        })
        .collect();

    // 排序：先按交集数（降序），再按优先级
    scored.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then_with(|| priority_rank(&b.1.priority).cmp(&priority_rank(&a.1.priority)))
    });

    // 取 Top max_count，同时控制 token 预算
    let mut result = Vec::new();
    let mut token_count = 0;

    for (_, l) in scored.into_iter().take(max_count) {
        let line = format!("- [第{}章] {}\n", l.opened_chapter, l.topic);
        let tokens = crate::llm::token::estimate_tokens(&line);
        if token_count + tokens > max_tokens { break; }
        token_count += tokens;
        result.push(l);
    }

    result
}

fn priority_rank(priority: &str) -> u32 {
    match priority {
        "main" => 4,
        "important" => 3,
        "side" => 2,
        "trivial" => 1,
        _ => 0,
    }
}
