// llm - LLM 适配层模块，负责对接各类大语言模型 API（OpenAI、本地模型等）

pub mod config;
pub mod provider;
pub mod prompt;
pub mod token;

pub use config::LLMConfig;
pub use provider::{LLMClient, LLMResponse, ChatMessage};
pub use prompt::{STATIC_SYSTEM_PROMPT, PASS1_ENTITY_TEMPLATE, PASS3_EVENT_TEMPLATE};
pub use token::{estimate_tokens, truncate_to_token_budget};
