use std::sync::Arc;
use tauri::State;
use serde::{Serialize, Deserialize};
use crate::db::Database;
use crate::llm::{LLMClient, LLMConfig};
use crate::models::*;
use crate::parser;
use crate::extraction::{ExtractionOptions, ExtractionMode};

/// App 状态
pub struct AppState {
    pub db: Arc<Database>,
    pub llm: Arc<tokio::sync::RwLock<LLMClient>>,
}

// ========== 书籍相关 ==========

#[tauri::command]
pub async fn list_books(state: State<'_, Arc<AppState>>) -> Result<Vec<Book>, String> {
    let conn = state.db.conn();
    crate::db::operations::list_books(&conn).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn import_book(state: State<'_, Arc<AppState>>, file_path: String) -> Result<ImportResult, String> {
    let path = std::path::Path::new(&file_path);

    // 1. 解析文件 + 切分
    let (split_result, file_hash) = parser::import_and_split(path)
        .map_err(|e| format!("文件解析失败: {}", e))?;

    // 2. 创建书籍记录
    let book_id = format!("b_{}", &uuid::Uuid::new_v4().to_string().replace('-', "")[..8]);
    let title = path.file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("未知书名")
        .to_string();
    let now = chrono::Utc::now().timestamp();

    let book = Book {
        id: book_id.clone(),
        title,
        file_path: file_path.clone(),
        file_hash,
        total_chars: Some(split_result.total_chars as i64),
        total_chapters: split_result.chapters.len() as i64,
        status: "imported".to_string(),
        created_at: now,
        updated_at: now,
    };

    let conn = state.db.conn();
    crate::db::operations::insert_book(&conn, &book).map_err(|e| e.to_string())?;

    // 3. 写入章节
    let chapters: Vec<Chapter> = split_result.chapters.iter().map(|ch| {
        Chapter {
            id: format!("ch_{}_{}", book_id, ch.idx),
            book_id: book_id.clone(),
            idx: ch.idx,
            title: ch.title.clone(),
            content: ch.content.clone(),
            char_count: ch.char_count,
            byte_offset_start: ch.byte_offset_start as u64,
            byte_offset_end: ch.byte_offset_end as u64,
            split_confidence: ch.split_confidence,
        }
    }).collect();

    crate::db::operations::insert_chapters(&conn, &chapters).map_err(|e| e.to_string())?;

    Ok(ImportResult {
        book_id,
        book,
        split_quality: format!("{:?}", split_result.quality),
        warnings: split_result.warnings,
        total_chapters: chapters.len() as u32,
        total_chars: split_result.total_chars,
    })
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ImportResult {
    pub book_id: String,
    pub book: Book,
    pub split_quality: String,
    pub warnings: Vec<crate::parser::SplitWarning>,
    pub total_chapters: u32,
    pub total_chars: usize,
}

#[tauri::command]
pub async fn confirm_split(
    state: State<'_, Arc<AppState>>,
    book_id: String,
) -> Result<(), String> {
    let conn = state.db.conn();
    crate::db::operations::update_book_status(&conn, &book_id, "split_confirmed")
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn start_extraction(
    state: State<'_, Arc<AppState>>,
    book_id: String,
    mode: String,
) -> Result<(), String> {
    let db = Arc::clone(&state.db);
    let llm = state.llm.read().await;
    let llm_client = Arc::new(LLMClient::new(llm.config().clone()));
    drop(llm);

    let extraction_mode = match mode.as_str() {
        "economy" => ExtractionMode::Economy,
        "standard" => ExtractionMode::Standard,
        "full" => ExtractionMode::Full,
        _ => ExtractionMode::Economy,
    };

    let options = ExtractionOptions {
        mode: extraction_mode,
        batch_size: 10,
    };

    // 更新状态
    {
        let conn = db.conn();
        crate::db::operations::update_book_status(&conn, &book_id, "extracting")
            .map_err(|e| e.to_string())?;
    }

    // 在后台线程执行抽取
    let book_id_clone = book_id.clone();
    tokio::spawn(async move {
        if let Err(e) = crate::extraction::run_extraction(&db, &llm_client, &book_id_clone, &options).await {
            log::error!("抽取失败: {}", e);
            let conn = db.conn();
            crate::db::operations::update_book_status(&conn, &book_id_clone, "error").ok();
        }
    });

    Ok(())
}

#[tauri::command]
pub async fn get_extraction_progress(
    state: State<'_, Arc<AppState>>,
    book_id: String,
) -> Result<ExtractionProgress, String> {
    let conn = state.db.conn();
    crate::db::operations::get_extraction_progress(&conn, &book_id)
        .map_err(|e| e.to_string())
}

// ========== 实体相关 ==========

#[tauri::command]
pub async fn get_entities(
    state: State<'_, Arc<AppState>>,
    book_id: String,
    type_filter: Option<String>,
    progress: Option<u32>,
) -> Result<Vec<Entity>, String> {
    let conn = state.db.conn();
    crate::db::operations::get_entities(&conn, &book_id, type_filter.as_deref(), progress)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_entity_detail(
    state: State<'_, Arc<AppState>>,
    entity_id: String,
    progress: Option<u32>,
) -> Result<EntityDetail, String> {
    let conn = state.db.conn();

    let entity = crate::db::operations::get_entity(&conn, &entity_id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "实体不存在".to_string())?;

    let attributes = crate::db::operations::get_entity_attributes(&conn, &entity_id)
        .map_err(|e| e.to_string())?;

    // 防剧透过滤属性
    let filtered_attrs = if let Some(max_ch) = progress {
        attributes.into_iter().filter(|a| a.chapter <= max_ch).collect()
    } else {
        attributes
    };

    // 获取相关事件
    let events = crate::db::operations::get_events_by_entity(&conn, &entity_id)
        .map_err(|e| e.to_string())?;
    let filtered_events = if let Some(max_ch) = progress {
        events.into_iter().filter(|e| e.chapter <= max_ch).collect()
    } else {
        events
    };

    Ok(EntityDetail {
        entity,
        attributes: filtered_attrs,
        events: filtered_events,
    })
}

#[derive(Debug, Serialize, Deserialize)]
pub struct EntityDetail {
    pub entity: Entity,
    pub attributes: Vec<EntityAttribute>,
    pub events: Vec<Event>,
}

// ========== 事件相关 ==========

#[tauri::command]
pub async fn get_events(
    state: State<'_, Arc<AppState>>,
    book_id: String,
    max_chapter: Option<u32>,
) -> Result<Vec<Event>, String> {
    let conn = state.db.conn();
    crate::db::operations::get_events(&conn, &book_id, max_chapter)
        .map_err(|e| e.to_string())
}

// ========== 章节相关 ==========

#[tauri::command]
pub async fn get_chapter(
    state: State<'_, Arc<AppState>>,
    book_id: String,
    idx: u32,
) -> Result<Option<Chapter>, String> {
    let conn = state.db.conn();
    crate::db::operations::get_chapter(&conn, &book_id, idx)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_chapter_count(
    state: State<'_, Arc<AppState>>,
    book_id: String,
) -> Result<u32, String> {
    let conn = state.db.conn();
    crate::db::operations::get_chapter_count(&conn, &book_id)
        .map_err(|e| e.to_string())
}

// ========== 查询 ==========

#[tauri::command]
pub async fn query_kb(
    state: State<'_, Arc<AppState>>,
    book_id: String,
    question: String,
    progress: Option<u32>,
) -> Result<crate::query::Answer, String> {
    crate::query::query_knowledge_base(&state.db, &book_id, &question, progress)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn search_fulltext(
    state: State<'_, Arc<AppState>>,
    book_id: String,
    keyword: String,
) -> Result<Vec<SearchResult>, String> {
    // 先尝试 FTS5，失败则用简单搜索
    match crate::query::search_chapters(&state.db, &book_id, &keyword) {
        Ok(results) if !results.is_empty() => Ok(results),
        _ => crate::query::search_chapters_simple(&state.db, &book_id, &keyword)
            .map_err(|e| e.to_string()),
    }
}

// ========== 用户校正 ==========

#[tauri::command]
pub async fn correct_entity(
    state: State<'_, Arc<AppState>>,
    entity_id: String,
    field: String,
    new_value: String,
) -> Result<(), String> {
    let conn = state.db.conn();
    let now = chrono::Utc::now().timestamp();
    let correction_id = format!("uc_{}", &uuid::Uuid::new_v4().to_string().replace('-', "")[..8]);

    conn.execute(
        "INSERT INTO user_corrections (id, book_id, target_type, target_id, field, new_value, created_at) 
         VALUES (?1, (SELECT book_id FROM entities WHERE id = ?2), 'entity', ?2, ?3, ?4, ?5)",
        rusqlite::params![correction_id, entity_id, field, new_value, now],
    ).map_err(|e| e.to_string())?;

    // 如果是 canonical_name，直接更新实体
    if field == "canonical_name" {
        conn.execute(
            "UPDATE entities SET canonical_name = ?1 WHERE id = ?2",
            rusqlite::params![new_value, entity_id],
        ).map_err(|e| e.to_string())?;
    }

    Ok(())
}

// ========== LLM 配置 ==========

#[tauri::command]
pub async fn get_llm_config(state: State<'_, Arc<AppState>>) -> Result<LLMConfig, String> {
    let llm = state.llm.read().await;
    Ok(llm.config().clone())
}

#[tauri::command]
pub async fn set_llm_config(
    state: State<'_, Arc<AppState>>,
    config: LLMConfig,
) -> Result<(), String> {
    // 保存到数据库
    let conn = state.db.conn();
    conn.execute(
        "INSERT OR REPLACE INTO llm_config (id, provider, base_url, api_key, model, max_concurrent) VALUES ('default', ?1, ?2, ?3, ?4, ?5)",
        rusqlite::params![config.provider, config.base_url, config.api_key, config.model, config.max_concurrent],
    ).map_err(|e| e.to_string())?;

    // 更新运行时配置
    let mut llm = state.llm.write().await;
    llm.update_config(config);

    Ok(())
}

#[tauri::command]
pub async fn test_llm_connection(state: State<'_, Arc<AppState>>) -> Result<String, String> {
    let llm = state.llm.read().await;
    llm.test_connection().await.map_err(|e| e.to_string())
}
