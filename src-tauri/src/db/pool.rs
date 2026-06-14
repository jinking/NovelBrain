use r2d2::Pool;
use r2d2_sqlite::SqliteConnectionManager;
use std::path::PathBuf;
use anyhow::Result;

pub type DbPool = Pool<SqliteConnectionManager>;

/// 获取数据库存储目录
pub fn get_data_dir() -> PathBuf {
    #[cfg(target_os = "macos")]
    {
        let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
        PathBuf::from(home).join("Library/Application Support/bookbrain")
    }
    #[cfg(target_os = "linux")]
    {
        let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
        PathBuf::from(home).join(".config/bookbrain")
    }
    #[cfg(target_os = "windows")]
    {
        let appdata = std::env::var("APPDATA").unwrap_or_else(|_| "C:\\".to_string());
        PathBuf::from(appdata).join("bookbrain")
    }
}

/// 创建数据库连接池
pub fn create_pool() -> Result<DbPool> {
    let data_dir = get_data_dir();
    std::fs::create_dir_all(&data_dir)?;
    let db_path = data_dir.join("bookbrain.db");

    log::info!("Database path: {:?}", db_path);

    let manager = SqliteConnectionManager::file(&db_path)
        .with_init(|c| {
            c.execute_batch(
                "PRAGMA journal_mode = WAL;
                 PRAGMA synchronous = NORMAL;
                 PRAGMA cache_size = -64000;
                 PRAGMA temp_store = MEMORY;
                 PRAGMA foreign_keys = ON;",
            )?;
            Ok(())
        });

    let pool = Pool::builder()
        .max_size(16)
        .build(manager)?;

    Ok(pool)
}
