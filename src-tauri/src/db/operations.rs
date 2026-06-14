use rusqlite::{params, Connection};
use anyhow::Result;
use crate::models::{
    Book, Chapter, Entity, EntityAttribute, Event, OpenLoop, ExtractionTask, ExtractionProgress, SearchResult,
};

// ==================== 书籍操作 ====================

pub fn insert_book(conn: &Connection, book: &Book) -> Result<()> {
    conn.execute(
        "INSERT INTO books (id, title, file_path, file_hash, total_chars, total_chapters, status, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            book.id,
            book.title,
            book.file_path,
            book.file_hash,
            book.total_chars,
            book.total_chapters,
            book.status,
            book.created_at,
            book.updated_at,
        ],
    )?;
    Ok(())
}

pub fn get_book(conn: &Connection, book_id: &str) -> Result<Option<Book>> {
    let mut stmt = conn.prepare(
        "SELECT id, title, file_path, file_hash, total_chars, total_chapters, status, created_at, updated_at
         FROM books WHERE id = ?1",
    )?;
    let mut rows = stmt.query(params![book_id])?;
    match rows.next()? {
        Some(row) => Ok(Some(Book {
            id: row.get(0)?,
            title: row.get(1)?,
            file_path: row.get(2)?,
            file_hash: row.get(3)?,
            total_chars: row.get(4)?,
            total_chapters: row.get(5)?,
            status: row.get(6)?,
            created_at: row.get(7)?,
            updated_at: row.get(8)?,
        })),
        None => Ok(None),
    }
}

pub fn list_books(conn: &Connection) -> Result<Vec<Book>> {
    let mut stmt = conn.prepare(
        "SELECT id, title, file_path, file_hash, total_chars, total_chapters, status, created_at, updated_at
         FROM books ORDER BY updated_at DESC",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok(Book {
            id: row.get(0)?,
            title: row.get(1)?,
            file_path: row.get(2)?,
            file_hash: row.get(3)?,
            total_chars: row.get(4)?,
            total_chapters: row.get(5)?,
            status: row.get(6)?,
            created_at: row.get(7)?,
            updated_at: row.get(8)?,
        })
    })?;
    let mut books = Vec::new();
    for row in rows {
        books.push(row?);
    }
    Ok(books)
}

pub fn update_book_status(conn: &Connection, book_id: &str, status: &str) -> Result<()> {
    conn.execute(
        "UPDATE books SET status = ?1, updated_at = ?2 WHERE id = ?3",
        params![status, chrono::Utc::now().timestamp(), book_id],
    )?;
    Ok(())
}

// ==================== 章节操作 ====================

pub fn insert_chapters(conn: &Connection, chapters: &[Chapter]) -> Result<()> {
    let tx = conn.unchecked_transaction()?;
    {
        let mut stmt = tx.prepare(
            "INSERT INTO chapters (id, book_id, idx, title, content, char_count, byte_offset_start, byte_offset_end, split_confidence)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        )?;
        for ch in chapters {
            stmt.execute(params![
                ch.id,
                ch.book_id,
                ch.idx,
                ch.title,
                ch.content,
                ch.char_count,
                ch.byte_offset_start,
                ch.byte_offset_end,
                ch.split_confidence,
            ])?;
        }
    }
    tx.commit()?;
    Ok(())
}

pub fn get_chapter(conn: &Connection, book_id: &str, idx: u32) -> Result<Option<Chapter>> {
    let mut stmt = conn.prepare(
        "SELECT id, book_id, idx, title, content, char_count, byte_offset_start, byte_offset_end, split_confidence
         FROM chapters WHERE book_id = ?1 AND idx = ?2",
    )?;
    let mut rows = stmt.query(params![book_id, idx])?;
    match rows.next()? {
        Some(row) => Ok(Some(Chapter {
            id: row.get(0)?,
            book_id: row.get(1)?,
            idx: row.get(2)?,
            title: row.get(3)?,
            content: row.get(4)?,
            char_count: row.get(5)?,
            byte_offset_start: row.get(6)?,
            byte_offset_end: row.get(7)?,
            split_confidence: row.get(8)?,
        })),
        None => Ok(None),
    }
}

pub fn get_chapters(conn: &Connection, book_id: &str) -> Result<Vec<Chapter>> {
    let mut stmt = conn.prepare(
        "SELECT id, book_id, idx, title, content, char_count, byte_offset_start, byte_offset_end, split_confidence
         FROM chapters WHERE book_id = ?1 ORDER BY idx ASC",
    )?;
    let rows = stmt.query_map(params![book_id], |row| {
        Ok(Chapter {
            id: row.get(0)?,
            book_id: row.get(1)?,
            idx: row.get(2)?,
            title: row.get(3)?,
            content: row.get(4)?,
            char_count: row.get(5)?,
            byte_offset_start: row.get(6)?,
            byte_offset_end: row.get(7)?,
            split_confidence: row.get(8)?,
        })
    })?;
    let mut chapters = Vec::new();
    for row in rows {
        chapters.push(row?);
    }
    Ok(chapters)
}

pub fn get_chapter_count(conn: &Connection, book_id: &str) -> Result<u32> {
    let count: u32 = conn.query_row(
        "SELECT COUNT(*) FROM chapters WHERE book_id = ?1",
        params![book_id],
        |row| row.get(0),
    )?;
    Ok(count)
}

// ==================== 实体操作 ====================

pub fn insert_entity(conn: &Connection, entity: &Entity) -> Result<()> {
    let aliases_json = serde_json::to_string(&entity.aliases)?;
    conn.execute(
        "INSERT INTO entities (id, book_id, canonical_name, type, aliases, first_chapter, last_chapter, importance, status, confidence, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
        params![
            entity.id,
            entity.book_id,
            entity.canonical_name,
            entity.entity_type,
            aliases_json,
            entity.first_chapter,
            entity.last_chapter,
            entity.importance,
            entity.status,
            entity.confidence,
            entity.created_at,
        ],
    )?;
    Ok(())
}

pub fn get_entities(
    conn: &Connection,
    book_id: &str,
    type_filter: Option<&str>,
    max_chapter: Option<u32>,
) -> Result<Vec<Entity>> {
    let mut sql = String::from(
        "SELECT id, book_id, canonical_name, type, aliases, first_chapter, last_chapter, importance, status, confidence, created_at
         FROM entities WHERE book_id = ?1",
    );
    let mut param_idx = 2;
    if type_filter.is_some() {
        sql.push_str(&format!(" AND type = ?{}", param_idx));
        param_idx += 1;
    }
    if max_chapter.is_some() {
        sql.push_str(&format!(" AND first_chapter <= ?{}", param_idx));
    }
    sql.push_str(" ORDER BY importance DESC, first_chapter ASC");

    let mut stmt = conn.prepare(&sql)?;

    let rows = match (type_filter, max_chapter) {
        (Some(t), Some(ch)) => stmt.query_map(params![book_id, t, ch], map_entity_row)?,
        (Some(t), None) => stmt.query_map(params![book_id, t], map_entity_row)?,
        (None, Some(ch)) => stmt.query_map(params![book_id, ch], map_entity_row)?,
        (None, None) => stmt.query_map(params![book_id], map_entity_row)?,
    };

    let mut entities = Vec::new();
    for row in rows {
        entities.push(row?);
    }
    Ok(entities)
}

fn map_entity_row(row: &rusqlite::Row) -> rusqlite::Result<Entity> {
    let aliases_str: String = row.get(4)?;
    let aliases: Vec<String> = serde_json::from_str(&aliases_str).unwrap_or_default();
    Ok(Entity {
        id: row.get(0)?,
        book_id: row.get(1)?,
        canonical_name: row.get(2)?,
        entity_type: row.get(3)?,
        aliases,
        first_chapter: row.get(5)?,
        last_chapter: row.get(6)?,
        importance: row.get(7)?,
        status: row.get(8)?,
        confidence: row.get(9)?,
        created_at: row.get(10)?,
    })
}

pub fn get_entity(conn: &Connection, entity_id: &str) -> Result<Option<Entity>> {
    let mut stmt = conn.prepare(
        "SELECT id, book_id, canonical_name, type, aliases, first_chapter, last_chapter, importance, status, confidence, created_at
         FROM entities WHERE id = ?1",
    )?;
    let mut rows = stmt.query(params![entity_id])?;
    match rows.next()? {
        Some(row) => {
            let aliases_str: String = row.get(4)?;
            let aliases: Vec<String> = serde_json::from_str(&aliases_str).unwrap_or_default();
            Ok(Some(Entity {
                id: row.get(0)?,
                book_id: row.get(1)?,
                canonical_name: row.get(2)?,
                entity_type: row.get(3)?,
                aliases,
                first_chapter: row.get(5)?,
                last_chapter: row.get(6)?,
                importance: row.get(7)?,
                status: row.get(8)?,
                confidence: row.get(9)?,
                created_at: row.get(10)?,
            }))
        }
        None => Ok(None),
    }
}

pub fn insert_entity_attribute(conn: &Connection, attr: &EntityAttribute) -> Result<()> {
    conn.execute(
        "INSERT INTO entity_attributes (id, entity_id, key, value, chapter, quote, confidence, validation)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            attr.id,
            attr.entity_id,
            attr.key,
            attr.value,
            attr.chapter,
            attr.quote,
            attr.confidence,
            attr.validation,
        ],
    )?;
    Ok(())
}

pub fn get_entity_attributes(conn: &Connection, entity_id: &str) -> Result<Vec<EntityAttribute>> {
    let mut stmt = conn.prepare(
        "SELECT id, entity_id, key, value, chapter, quote, confidence, validation
         FROM entity_attributes WHERE entity_id = ?1 ORDER BY chapter",
    )?;
    let rows = stmt.query_map(params![entity_id], |row| {
        Ok(EntityAttribute {
            id: row.get(0)?,
            entity_id: row.get(1)?,
            key: row.get(2)?,
            value: row.get(3)?,
            chapter: row.get(4)?,
            quote: row.get(5)?,
            confidence: row.get(6)?,
            validation: row.get(7)?,
        })
    })?;
    let mut results = Vec::new();
    for row in rows {
        results.push(row?);
    }
    Ok(results)
}

pub fn update_entity_last_chapter(conn: &Connection, entity_id: &str, chapter: u32) -> Result<()> {
    conn.execute(
        "UPDATE entities SET last_chapter = ?1 WHERE id = ?2",
        params![chapter, entity_id],
    )?;
    Ok(())
}

// ==================== 事件操作 ====================

pub fn insert_event(conn: &Connection, event: &Event) -> Result<()> {
    conn.execute(
        "INSERT INTO events (id, book_id, chapter, title, description, type, quote, quote_validation, confidence, importance)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            event.id,
            event.book_id,
            event.chapter,
            event.title,
            event.description,
            event.event_type,
            event.quote,
            event.quote_validation,
            event.confidence,
            event.importance,
        ],
    )?;
    Ok(())
}

pub fn get_events(conn: &Connection, book_id: &str, max_chapter: Option<u32>) -> Result<Vec<Event>> {
    let sql = match max_chapter {
        Some(_) => {
            "SELECT id, book_id, chapter, title, description, type, quote, quote_validation, confidence, importance
             FROM events WHERE book_id = ?1 AND chapter <= ?2 ORDER BY chapter ASC"
        }
        None => {
            "SELECT id, book_id, chapter, title, description, type, quote, quote_validation, confidence, importance
             FROM events WHERE book_id = ?1 ORDER BY chapter ASC"
        }
    };

    let mut stmt = conn.prepare(sql)?;
    let rows = match max_chapter {
        Some(ch) => stmt.query_map(params![book_id, ch], map_event_row)?,
        None => stmt.query_map(params![book_id], map_event_row)?,
    };

    let mut events = Vec::new();
    for row in rows {
        events.push(row?);
    }
    Ok(events)
}

pub fn get_events_by_entity(conn: &Connection, entity_id: &str) -> Result<Vec<Event>> {
    let mut stmt = conn.prepare(
        "SELECT e.id, e.book_id, e.chapter, e.title, e.description, e.type, e.quote, e.quote_validation, e.confidence, e.importance
         FROM events e
         INNER JOIN event_participants ep ON e.id = ep.event_id
         WHERE ep.entity_id = ?1
         ORDER BY e.chapter ASC",
    )?;
    let rows = stmt.query_map(params![entity_id], map_event_row)?;
    let mut events = Vec::new();
    for row in rows {
        events.push(row?);
    }
    Ok(events)
}

fn map_event_row(row: &rusqlite::Row) -> rusqlite::Result<Event> {
    Ok(Event {
        id: row.get(0)?,
        book_id: row.get(1)?,
        chapter: row.get(2)?,
        title: row.get(3)?,
        description: row.get(4)?,
        event_type: row.get(5)?,
        quote: row.get(6)?,
        quote_validation: row.get(7)?,
        confidence: row.get(8)?,
        importance: row.get(9)?,
    })
}

// ==================== 开环操作 ====================

pub fn insert_open_loop(conn: &Connection, loop_item: &OpenLoop) -> Result<()> {
    let related_ids_json = serde_json::to_string(&loop_item.related_entity_ids)?;
    conn.execute(
        "INSERT INTO open_loops (id, book_id, topic, anchor_quote, opened_chapter, last_touched_chapter, status, priority, mention_count, closed_chapter, closed_quote, related_entity_ids)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
        params![
            loop_item.id,
            loop_item.book_id,
            loop_item.topic,
            loop_item.anchor_quote,
            loop_item.opened_chapter,
            loop_item.last_touched_chapter,
            loop_item.status,
            loop_item.priority,
            loop_item.mention_count,
            loop_item.closed_chapter,
            loop_item.closed_quote,
            related_ids_json,
        ],
    )?;
    Ok(())
}

pub fn get_active_loops(conn: &Connection, book_id: &str) -> Result<Vec<OpenLoop>> {
    let mut stmt = conn.prepare(
        "SELECT id, book_id, topic, anchor_quote, opened_chapter, last_touched_chapter, status, priority, mention_count, closed_chapter, closed_quote, related_entity_ids
         FROM open_loops WHERE book_id = ?1 AND status = 'active'
         ORDER BY last_touched_chapter DESC",
    )?;
    let rows = stmt.query_map(params![book_id], map_loop_row)?;
    let mut loops = Vec::new();
    for row in rows {
        loops.push(row?);
    }
    Ok(loops)
}

pub fn update_loop_status(conn: &Connection, loop_id: &str, status: &str) -> Result<()> {
    conn.execute(
        "UPDATE open_loops SET status = ?1 WHERE id = ?2",
        params![status, loop_id],
    )?;
    Ok(())
}

pub fn touch_loop(conn: &Connection, loop_id: &str, chapter: u32) -> Result<()> {
    conn.execute(
        "UPDATE open_loops SET last_touched_chapter = ?1, mention_count = mention_count + 1 WHERE id = ?2",
        params![chapter, loop_id],
    )?;
    Ok(())
}

fn map_loop_row(row: &rusqlite::Row) -> rusqlite::Result<OpenLoop> {
    let related_str: String = row.get(11)?;
    let related_entity_ids: Vec<String> = serde_json::from_str(&related_str).unwrap_or_default();
    Ok(OpenLoop {
        id: row.get(0)?,
        book_id: row.get(1)?,
        topic: row.get(2)?,
        anchor_quote: row.get(3)?,
        opened_chapter: row.get(4)?,
        last_touched_chapter: row.get(5)?,
        status: row.get(6)?,
        priority: row.get(7)?,
        mention_count: row.get(8)?,
        closed_chapter: row.get(9)?,
        closed_quote: row.get(10)?,
        related_entity_ids,
    })
}

// ==================== 抽取任务操作 ====================

pub fn insert_extraction_task(conn: &Connection, task: &ExtractionTask) -> Result<()> {
    conn.execute(
        "INSERT INTO extraction_tasks (id, book_id, pass, chapter_idx, status, error_msg, started_at, finished_at, retry_count)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            task.id,
            task.book_id,
            task.pass,
            task.chapter_idx,
            task.status,
            task.error_msg,
            task.started_at,
            task.finished_at,
            task.retry_count,
        ],
    )?;
    Ok(())
}

pub fn update_task_status(conn: &Connection, task_id: &str, status: &str, error: Option<&str>) -> Result<()> {
    let now = chrono::Utc::now().timestamp();
    match status {
        "running" => {
            conn.execute(
                "UPDATE extraction_tasks SET status = ?1, started_at = ?2, error_msg = ?3 WHERE id = ?4",
                params![status, now, error, task_id],
            )?;
        }
        "completed" | "failed" => {
            conn.execute(
                "UPDATE extraction_tasks SET status = ?1, finished_at = ?2, error_msg = ?3 WHERE id = ?4",
                params![status, now, error, task_id],
            )?;
        }
        _ => {
            conn.execute(
                "UPDATE extraction_tasks SET status = ?1, error_msg = ?2 WHERE id = ?3",
                params![status, error, task_id],
            )?;
        }
    }
    Ok(())
}

pub fn get_extraction_progress(conn: &Connection, book_id: &str) -> Result<ExtractionProgress> {
    let total_tasks: u32 = conn.query_row(
        "SELECT COUNT(*) FROM extraction_tasks WHERE book_id = ?1",
        params![book_id],
        |row| row.get(0),
    )?;

    let completed_tasks: u32 = conn.query_row(
        "SELECT COUNT(*) FROM extraction_tasks WHERE book_id = ?1 AND status = 'completed'",
        params![book_id],
        |row| row.get(0),
    )?;

    let failed_tasks: u32 = conn.query_row(
        "SELECT COUNT(*) FROM extraction_tasks WHERE book_id = ?1 AND status = 'failed'",
        params![book_id],
        |row| row.get(0),
    )?;

    let current: Option<(String, Option<u32>)> = conn
        .query_row(
            "SELECT pass, chapter_idx FROM extraction_tasks WHERE book_id = ?1 AND status = 'running' LIMIT 1",
            params![book_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .ok();

    Ok(ExtractionProgress {
        book_id: book_id.to_string(),
        total_tasks,
        completed_tasks,
        failed_tasks,
        current_pass: current.as_ref().map(|(p, _)| p.clone()),
        current_chapter: current.and_then(|(_, c)| c),
    })
}

// ==================== 全文搜索 ====================

pub fn search_fulltext(conn: &Connection, book_id: &str, query: &str) -> Result<Vec<SearchResult>> {
    let mut stmt = conn.prepare(
        "SELECT c.idx, c.title, snippet(chapters_fts, 0, '<b>', '</b>', '...', 32) as snip, rank
         FROM chapters_fts
         INNER JOIN chapters c ON chapters_fts.rowid = c.rowid
         WHERE chapters_fts MATCH ?1 AND c.book_id = ?2
         ORDER BY rank
         LIMIT 20",
    )?;
    let rows = stmt.query_map(params![query, book_id], |row| {
        Ok(SearchResult {
            chapter_idx: row.get(0)?,
            chapter_title: row.get(1)?,
            snippet: row.get(2)?,
            score: row.get(3)?,
        })
    })?;
    let mut results = Vec::new();
    for row in rows {
        results.push(row?);
    }
    Ok(results)
}
