// types - TypeScript 类型定义

// 书籍状态
export type BookStatus = 'imported' | 'splitting' | 'extracting' | 'ready' | 'error';

// 切分质量
export type SplitQuality = 'High' | 'Medium' | 'Low' | 'Failed';

// 实体类型
export type EntityType = 'character' | 'location' | 'faction' | 'item' | 'skill' | 'concept';

// 事件类型
export type EventType = 'milestone' | 'battle' | 'breakthrough' | 'acquire' | 'death' | 'romance' | 'revelation' | 'conspiracy';

// 置信度
export type Confidence = 'high' | 'medium' | 'low';

// Quote 验证状态
export type QuoteValidation = 'verified' | 'near_verified' | 'summarized' | 'suspicious' | 'stitched' | 'not_found';

// 书籍
export interface Book {
  id: string;
  title: string;
  file_path: string;
  file_hash: string;
  total_chars: number | null;
  total_chapters: number;
  status: BookStatus;
  created_at: number;
  updated_at: number;
}

// 切分警告
export interface SplitWarning {
  type: 'ShortChapter' | 'LongChapter' | 'LowConfidence' | 'GapInIndex';
  idx?: number;
  chars?: number;
  title?: string;
  confidence?: number;
  expected?: number;
  found?: number;
}

// 切分结果
export interface SplitResult {
  chapters: RawChapter[];
  quality: SplitQuality;
  warnings: SplitWarning[];
  total_chars: number;
}

// 原始章节
export interface RawChapter {
  idx: number;
  title: string | null;
  content: string;
  char_count: number;
  byte_offset_start: number;
  byte_offset_end: number;
  split_confidence: number;
}

// 实体
export interface Entity {
  id: string;
  book_id: string;
  canonical_name: string;
  type: EntityType;
  aliases: string[];
  first_chapter: number;
  last_chapter: number | null;
  importance: number;
  status: string;
  confidence: Confidence;
  created_at: number;
}

// 实体属性
export interface EntityAttribute {
  id: string;
  entity_id: string;
  key: string;
  value: string;
  chapter: number;
  quote: string;
  confidence: Confidence;
  validation: QuoteValidation;
}

// 事件
export interface BookEvent {
  id: string;
  book_id: string;
  chapter: number;
  title: string;
  description: string | null;
  type: EventType;
  quote: string;
  quote_validation: QuoteValidation;
  confidence: Confidence;
  importance: number;
}

// 抽取进度
export interface ExtractionProgress {
  book_id: string;
  total_tasks: number;
  completed_tasks: number;
  failed_tasks: number;
  current_pass: string | null;
  current_chapter: number | null;
}

// LLM 配置
export interface LLMConfig {
  provider: string;
  base_url: string;
  api_key: string;
  model: string;
  max_concurrent: number;
  timeout_secs: number;
  max_retries: number;
}
