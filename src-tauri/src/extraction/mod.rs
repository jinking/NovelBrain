pub mod pass1_entity;
pub mod quote_validator;
pub mod context_builder;
pub mod pass3_event;
pub mod open_loop;

use anyhow::Result;
use std::sync::Arc;
use crate::db::Database;
use crate::llm::LLMClient;
use crate::models::{Chapter, Entity};

/// 抽取选项
#[derive(Debug, Clone)]
pub struct ExtractionOptions {
    pub mode: ExtractionMode,
    pub batch_size: usize,
}

#[derive(Debug, Clone)]
pub enum ExtractionMode {
    Economy,   // Pass 1 + Pass 3
    Standard,  // + Pass 2 + Pass 4
    Full,      // + Pass 5 + Pass 6 + Pass 7
}

impl Default for ExtractionOptions {
    fn default() -> Self {
        Self {
            mode: ExtractionMode::Economy,
            batch_size: 10,
        }
    }
}

/// Pass 1 全书抽取（批次并发）
pub async fn run_pass1_entity(
    db: &Arc<Database>,
    llm: &Arc<LLMClient>,
    book_id: &str,
    chapters: &[Chapter],
    options: &ExtractionOptions,
) -> Result<()> {
    log::info!("[Pass 1] 开始实体抽取，共 {} 章", chapters.len());
    
    let mut all_entities: Vec<Entity> = Vec::new();
    
    // 分批处理
    for (batch_idx, batch) in chapters.chunks(options.batch_size).enumerate() {
        log::info!("[Pass 1] 批次 {} / {}", batch_idx + 1, 
            (chapters.len() + options.batch_size - 1) / options.batch_size);
        
        // 获取当前活跃开环
        let active_loops = {
            let conn = db.conn();
            crate::db::operations::get_active_loops(&conn, book_id)
                .unwrap_or_default()
        };
        
        // 批内并发抽取
        let mut tasks = Vec::new();
        for chapter in batch {
            let db = Arc::clone(db);
            let llm = Arc::clone(llm);
            let book_id = book_id.to_string();
            let chapter = chapter.clone();
            let entities_snapshot = all_entities.clone();
            let loops_snapshot = active_loops.clone();
            
            tasks.push(tokio::spawn(async move {
                pass1_entity::extract_chapter_entities(
                    &db, &llm, &book_id, &chapter, &entities_snapshot, &loops_snapshot
                ).await
            }));
        }
        
        // 等待批次完成
        let results = futures::future::join_all(tasks).await;
        
        for result in results {
            match result {
                Ok(Ok(entities)) => {
                    all_entities.extend(entities);
                }
                Ok(Err(e)) => {
                    log::error!("[Pass 1] 抽取错误: {}", e);
                }
                Err(e) => {
                    log::error!("[Pass 1] 任务 panic: {}", e);
                }
            }
        }
        
        // 更新进度
        let progress_pct = ((batch_idx + 1) * options.batch_size).min(chapters.len());
        log::info!("[Pass 1] 已处理 {}/{} 章，累计实体 {} 个", 
            progress_pct, chapters.len(), all_entities.len());
    }
    
    log::info!("[Pass 1] 完成，共抽取 {} 个实体", all_entities.len());
    Ok(())
}

/// Pass 3 全书事件抽取（批次并发 + 批后衰减）
pub async fn run_pass3_event(
    db: &Arc<Database>,
    llm: &Arc<LLMClient>,
    book_id: &str,
    chapters: &[Chapter],
    options: &ExtractionOptions,
) -> Result<()> {
    log::info!("[Pass 3] 开始事件抽取，共 {} 章", chapters.len());

    let mut all_events: Vec<crate::models::Event> = Vec::new();

    for (batch_idx, batch) in chapters.chunks(options.batch_size).enumerate() {
        log::info!("[Pass 3] 批次 {} / {}", batch_idx + 1,
            (chapters.len() + options.batch_size - 1) / options.batch_size);

        // 获取当前状态
        let (all_entities, active_loops) = {
            let conn = db.conn();
            let entities = crate::db::operations::get_entities(&conn, book_id, None, None)
                .unwrap_or_default();
            let loops = crate::db::operations::get_active_loops(&conn, book_id)
                .unwrap_or_default();
            (entities, loops)
        };

        // 批内并发
        let mut tasks = Vec::new();
        for chapter in batch {
            let db = Arc::clone(db);
            let llm = Arc::clone(llm);
            let book_id = book_id.to_string();
            let chapter = chapter.clone();
            let entities_snapshot = all_entities.clone();
            let loops_snapshot = active_loops.clone();

            tasks.push(tokio::spawn(async move {
                pass3_event::extract_chapter_events(
                    &db, &llm, &book_id, &chapter, &entities_snapshot, &loops_snapshot
                ).await
            }));
        }

        let results = futures::future::join_all(tasks).await;

        for result in results {
            match result {
                Ok(Ok((events, _loops))) => {
                    all_events.extend(events);
                }
                Ok(Err(e)) => {
                    log::error!("[Pass 3] 事件抽取错误: {}", e);
                }
                Err(e) => {
                    log::error!("[Pass 3] 任务 panic: {}", e);
                }
            }
        }

        // 关键：批次完成后串行衰减（v4 竞态修复）
        let batch_max_chapter = batch.iter().map(|c| c.idx).max().unwrap_or(0);
        if let Err(e) = open_loop::decay_open_loops_batch(db, book_id, batch_max_chapter) {
            log::error!("[Pass 3] 衰减失败: {}", e);
        }
    }

    log::info!("[Pass 3] 完成，共抽取 {} 个事件", all_events.len());
    Ok(())
}

/// 完整的抽取流程编排（v4 正确顺序）
pub async fn run_extraction(
    db: &Arc<Database>,
    llm: &Arc<LLMClient>,
    book_id: &str,
    options: &ExtractionOptions,
) -> Result<()> {
    let chapters = {
        let conn = db.conn();
        crate::db::operations::get_chapters(&conn, book_id)?
    };

    if chapters.is_empty() {
        return Err(anyhow::anyhow!("书籍没有章节数据"));
    }

    // ═══ 阶段一：Pass 1 + Pass 3 并发 ═══
    log::info!("[抽取] 阶段一：实体 + 事件并发抽取");
    let db1 = Arc::clone(db);
    let db3 = Arc::clone(db);
    let llm1 = Arc::clone(llm);
    let llm3 = Arc::clone(llm);
    let book_id1 = book_id.to_string();
    let book_id3 = book_id.to_string();
    let chapters1 = chapters.clone();
    let chapters3 = chapters.clone();
    let options1 = options.clone();
    let options3 = options.clone();

    let (r1, r3) = tokio::join!(
        run_pass1_entity(&db1, &llm1, &book_id1, &chapters1, &options1),
        run_pass3_event(&db3, &llm3, &book_id3, &chapters3, &options3),
    );

    r1?;
    r3?;
    log::info!("[抽取] 阶段一完成");

    // 更新书籍状态
    {
        let conn = db.conn();
        crate::db::operations::update_book_status(&conn, book_id, "ready")?;
    }

    log::info!("[抽取] 全部完成");
    Ok(())
}
