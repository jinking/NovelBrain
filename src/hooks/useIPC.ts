// useIPC - Tauri IPC 调用
import { invoke } from '@tauri-apps/api/core';

// 书籍相关
export async function listBooks() {
  return await invoke<any[]>('list_books');
}

export async function importBook(filePath: string) {
  return await invoke<any>('import_book', { filePath });
}

export async function confirmSplit(bookId: string) {
  return await invoke<void>('confirm_split', { bookId });
}

export async function startExtraction(bookId: string, mode: string) {
  return await invoke<void>('start_extraction', { bookId, mode });
}

export async function getExtractionProgress(bookId: string) {
  return await invoke<any>('get_extraction_progress', { bookId });
}

// 实体相关
export async function getEntities(bookId: string, typeFilter?: string, progress?: number) {
  return await invoke<any[]>('get_entities', { bookId, typeFilter, progress });
}

export async function getEntityDetail(entityId: string, progress?: number) {
  return await invoke<any>('get_entity_detail', { entityId, progress });
}

// 事件相关
export async function getEvents(bookId: string, maxChapter?: number) {
  return await invoke<any[]>('get_events', { bookId, maxChapter });
}

// 章节相关
export async function getChapter(bookId: string, idx: number) {
  return await invoke<any>('get_chapter', { bookId, idx });
}

// 查询
export async function queryKB(bookId: string, question: string, progress?: number) {
  return await invoke<any>('query_kb', { bookId, question, progress });
}

export async function searchFulltext(bookId: string, keyword: string) {
  return await invoke<any[]>('search_fulltext', { bookId, keyword });
}

// LLM 配置
export async function getLLMConfig() {
  return await invoke<any>('get_llm_config');
}

export async function setLLMConfig(config: any) {
  return await invoke<void>('set_llm_config', { config });
}

export async function testLLMConnection() {
  return await invoke<string>('test_llm_connection');
}
