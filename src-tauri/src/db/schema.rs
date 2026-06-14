use rusqlite::Connection;
use anyhow::Result;

/// 执行所有建表语句和数据库迁移
pub fn run_migrations(conn: &Connection) -> Result<()> {
    conn.execute_batch(SCHEMA_SQL)?;
    Ok(())
}

const SCHEMA_SQL: &str = r#"
-- 书籍表
CREATE TABLE IF NOT EXISTS books (
    id          TEXT PRIMARY KEY,
    title       TEXT NOT NULL,
    file_path   TEXT NOT NULL,
    file_hash   TEXT NOT NULL,
    total_chars INTEGER,
    total_chapters INTEGER DEFAULT 0,
    status      TEXT DEFAULT 'imported',
    created_at  INTEGER NOT NULL,
    updated_at  INTEGER NOT NULL
);

-- 章节表
CREATE TABLE IF NOT EXISTS chapters (
    id          TEXT PRIMARY KEY,
    book_id     TEXT NOT NULL REFERENCES books(id),
    idx         INTEGER NOT NULL,
    title       TEXT,
    content     TEXT NOT NULL,
    char_count  INTEGER NOT NULL,
    byte_offset_start INTEGER NOT NULL,
    byte_offset_end   INTEGER NOT NULL,
    split_confidence  REAL DEFAULT 1.0,
    UNIQUE(book_id, idx)
);
CREATE INDEX IF NOT EXISTS idx_chapters_book ON chapters(book_id, idx);

-- 实体表
CREATE TABLE IF NOT EXISTS entities (
    id              TEXT PRIMARY KEY,
    book_id         TEXT NOT NULL REFERENCES books(id),
    canonical_name  TEXT NOT NULL,
    type            TEXT NOT NULL,
    aliases         TEXT NOT NULL DEFAULT '[]',
    first_chapter   INTEGER NOT NULL,
    last_chapter    INTEGER,
    importance      INTEGER DEFAULT 1,
    status          TEXT DEFAULT 'active',
    confidence      TEXT DEFAULT 'high',
    created_at      INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_entities_book ON entities(book_id, type);
CREATE INDEX IF NOT EXISTS idx_entities_name ON entities(book_id, canonical_name);

-- 实体属性表
CREATE TABLE IF NOT EXISTS entity_attributes (
    id          TEXT PRIMARY KEY,
    entity_id   TEXT NOT NULL REFERENCES entities(id),
    key         TEXT NOT NULL,
    value       TEXT NOT NULL,
    chapter     INTEGER NOT NULL,
    quote       TEXT NOT NULL,
    confidence  TEXT DEFAULT 'high',
    validation  TEXT DEFAULT 'verified'
);
CREATE INDEX IF NOT EXISTS idx_ea_entity ON entity_attributes(entity_id);

-- 事件表
CREATE TABLE IF NOT EXISTS events (
    id              TEXT PRIMARY KEY,
    book_id         TEXT NOT NULL REFERENCES books(id),
    chapter         INTEGER NOT NULL,
    title           TEXT NOT NULL,
    description     TEXT,
    type            TEXT NOT NULL,
    quote           TEXT NOT NULL,
    quote_validation TEXT DEFAULT 'verified',
    confidence      TEXT DEFAULT 'high',
    importance      INTEGER DEFAULT 1
);
CREATE INDEX IF NOT EXISTS idx_events_book_chapter ON events(book_id, chapter);

-- 事件参与者
CREATE TABLE IF NOT EXISTS event_participants (
    event_id    TEXT NOT NULL REFERENCES events(id),
    entity_id   TEXT NOT NULL REFERENCES entities(id),
    role        TEXT,
    PRIMARY KEY(event_id, entity_id)
);

-- 开环表
CREATE TABLE IF NOT EXISTS open_loops (
    id              TEXT PRIMARY KEY,
    book_id         TEXT NOT NULL REFERENCES books(id),
    topic           TEXT NOT NULL,
    anchor_quote    TEXT NOT NULL,
    opened_chapter  INTEGER NOT NULL,
    last_touched_chapter INTEGER NOT NULL,
    status          TEXT DEFAULT 'active',
    priority        TEXT DEFAULT 'side',
    mention_count   INTEGER DEFAULT 1,
    closed_chapter  INTEGER,
    closed_quote    TEXT,
    related_entity_ids TEXT DEFAULT '[]'
);
CREATE INDEX IF NOT EXISTS idx_loops_book_status ON open_loops(book_id, status);

-- 伏笔对表
CREATE TABLE IF NOT EXISTS foreshadowings (
    id              TEXT PRIMARY KEY,
    book_id         TEXT NOT NULL REFERENCES books(id),
    laid_chapter    INTEGER NOT NULL,
    laid_quote      TEXT NOT NULL,
    paid_chapter    INTEGER,
    paid_quote      TEXT,
    status          TEXT DEFAULT 'open',
    confidence      TEXT DEFAULT 'medium',
    span_chapters   INTEGER
);

-- 矛盾记录表
CREATE TABLE IF NOT EXISTS conflicts (
    id          TEXT PRIMARY KEY,
    book_id     TEXT NOT NULL REFERENCES books(id),
    entity_id   TEXT REFERENCES entities(id),
    description TEXT NOT NULL,
    fact_a_chapter INTEGER NOT NULL,
    fact_a_quote   TEXT NOT NULL,
    fact_b_chapter INTEGER NOT NULL,
    fact_b_quote   TEXT NOT NULL,
    resolution  TEXT,
    resolved_at INTEGER
);

-- 抽取进度追踪
CREATE TABLE IF NOT EXISTS extraction_tasks (
    id          TEXT PRIMARY KEY,
    book_id     TEXT NOT NULL REFERENCES books(id),
    pass        TEXT NOT NULL,
    chapter_idx INTEGER,
    status      TEXT DEFAULT 'pending',
    error_msg   TEXT,
    started_at  INTEGER,
    finished_at INTEGER,
    retry_count INTEGER DEFAULT 0
);
CREATE INDEX IF NOT EXISTS idx_tasks_book_pass ON extraction_tasks(book_id, pass, status);

-- 查询缓存
CREATE TABLE IF NOT EXISTS query_cache (
    cache_key   TEXT PRIMARY KEY,
    book_id     TEXT NOT NULL,
    question    TEXT NOT NULL,
    answer_json TEXT NOT NULL,
    created_at  INTEGER NOT NULL
);

-- 用户校正
CREATE TABLE IF NOT EXISTS user_corrections (
    id          TEXT PRIMARY KEY,
    book_id     TEXT NOT NULL,
    target_type TEXT NOT NULL,
    target_id   TEXT NOT NULL,
    field       TEXT NOT NULL,
    old_value   TEXT,
    new_value   TEXT NOT NULL,
    created_at  INTEGER NOT NULL
);

-- FTS5 全文搜索
CREATE VIRTUAL TABLE IF NOT EXISTS chapters_fts USING fts5(
    content, content_rowid='rowid', tokenize='unicode61'
);

-- LLM 配置表
CREATE TABLE IF NOT EXISTS llm_config (
    id          TEXT PRIMARY KEY DEFAULT 'default',
    provider    TEXT NOT NULL DEFAULT 'deepseek',
    base_url    TEXT NOT NULL DEFAULT 'https://api.deepseek.com/v1',
    api_key     TEXT DEFAULT '',
    model       TEXT NOT NULL DEFAULT 'deepseek-chat',
    max_concurrent INTEGER DEFAULT 8
);
"#;
