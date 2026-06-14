pub mod db;
pub mod parser;
pub mod extraction;
pub mod llm;
pub mod query;
pub mod models;
pub mod commands;

use std::sync::Arc;
use tauri::Manager;
use commands::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    env_logger::init();

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .setup(|app| {
            log::info!("BookBrain starting...");

            // 初始化数据库
            let database = db::Database::new()
                .expect("Failed to initialize database");

            // 从数据库加载 LLM 配置
            let llm_config = {
                let conn = database.conn();
                load_llm_config(&conn)
            };

            let llm_client = llm::LLMClient::new(llm_config);

            let app_state = Arc::new(AppState {
                db: Arc::new(database),
                llm: Arc::new(tokio::sync::RwLock::new(llm_client)),
            });

            app.manage(app_state);
            log::info!("BookBrain ready.");
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::list_books,
            commands::import_book,
            commands::confirm_split,
            commands::start_extraction,
            commands::get_extraction_progress,
            commands::get_entities,
            commands::get_entity_detail,
            commands::get_events,
            commands::get_chapter,
            commands::get_chapter_count,
            commands::query_kb,
            commands::search_fulltext,
            commands::correct_entity,
            commands::get_llm_config,
            commands::set_llm_config,
            commands::test_llm_connection,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn load_llm_config(conn: &rusqlite::Connection) -> llm::LLMConfig {
    let result = conn.query_row(
        "SELECT provider, base_url, api_key, model, max_concurrent FROM llm_config WHERE id = 'default'",
        [],
        |row| {
            Ok(llm::LLMConfig {
                provider: row.get(0)?,
                base_url: row.get(1)?,
                api_key: row.get(2)?,
                model: row.get(3)?,
                max_concurrent: row.get::<_, u32>(4)? as usize,
                timeout_secs: 60,
                max_retries: 3,
            })
        },
    );

    result.unwrap_or_else(|_| llm::LLMConfig::default())
}
