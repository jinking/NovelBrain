use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Book {
    pub id: String,
    pub title: String,
    pub file_path: String,
    pub file_hash: String,
    pub total_chars: Option<i64>,
    pub total_chapters: i64,
    pub status: String,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Chapter {
    pub id: String,
    pub book_id: String,
    pub idx: u32,
    pub title: Option<String>,
    pub content: String,
    pub char_count: u32,
    pub byte_offset_start: u64,
    pub byte_offset_end: u64,
    pub split_confidence: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entity {
    pub id: String,
    pub book_id: String,
    pub canonical_name: String,
    #[serde(rename = "type")]
    pub entity_type: String,
    pub aliases: Vec<String>,
    pub first_chapter: u32,
    pub last_chapter: Option<u32>,
    pub importance: u32,
    pub status: String,
    pub confidence: String,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityAttribute {
    pub id: String,
    pub entity_id: String,
    pub key: String,
    pub value: String,
    pub chapter: u32,
    pub quote: String,
    pub confidence: String,
    pub validation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Event {
    pub id: String,
    pub book_id: String,
    pub chapter: u32,
    pub title: String,
    pub description: Option<String>,
    #[serde(rename = "type")]
    pub event_type: String,
    pub quote: String,
    pub quote_validation: String,
    pub confidence: String,
    pub importance: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenLoop {
    pub id: String,
    pub book_id: String,
    pub topic: String,
    pub anchor_quote: String,
    pub opened_chapter: u32,
    pub last_touched_chapter: u32,
    pub status: String,
    pub priority: String,
    pub mention_count: u32,
    pub closed_chapter: Option<u32>,
    pub closed_quote: Option<String>,
    pub related_entity_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractionTask {
    pub id: String,
    pub book_id: String,
    pub pass: String,
    pub chapter_idx: Option<u32>,
    pub status: String,
    pub error_msg: Option<String>,
    pub started_at: Option<i64>,
    pub finished_at: Option<i64>,
    pub retry_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractionProgress {
    pub book_id: String,
    pub total_tasks: u32,
    pub completed_tasks: u32,
    pub failed_tasks: u32,
    pub current_pass: Option<String>,
    pub current_chapter: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub chapter_idx: u32,
    pub chapter_title: Option<String>,
    pub snippet: String,
    pub score: f64,
}
