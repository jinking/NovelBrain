use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LLMConfig {
    pub provider: String,       // "deepseek" / "openai" / "ollama"
    pub base_url: String,       // API 基础 URL
    pub api_key: String,        // API Key (Ollama 可为空)
    pub model: String,          // 模型名称
    pub max_concurrent: usize,  // 最大并发数
    pub timeout_secs: u64,      // 单次请求超时(秒)
    pub max_retries: u32,       // 最大重试次数
}

impl Default for LLMConfig {
    fn default() -> Self {
        Self {
            provider: "deepseek".to_string(),
            base_url: "https://api.deepseek.com/v1".to_string(),
            api_key: String::new(),
            model: "deepseek-chat".to_string(),
            max_concurrent: 8,
            timeout_secs: 60,
            max_retries: 3,
        }
    }
}

impl LLMConfig {
    /// 预设配置：DeepSeek
    pub fn deepseek(api_key: &str) -> Self {
        Self {
            provider: "deepseek".to_string(),
            base_url: "https://api.deepseek.com/v1".to_string(),
            api_key: api_key.to_string(),
            model: "deepseek-chat".to_string(),
            ..Default::default()
        }
    }

    /// 预设配置：OpenAI
    pub fn openai(api_key: &str) -> Self {
        Self {
            provider: "openai".to_string(),
            base_url: "https://api.openai.com/v1".to_string(),
            api_key: api_key.to_string(),
            model: "gpt-4o-mini".to_string(),
            ..Default::default()
        }
    }

    /// 预设配置：Ollama (本地)
    pub fn ollama(model: &str) -> Self {
        Self {
            provider: "ollama".to_string(),
            base_url: "http://localhost:11434/v1".to_string(),
            api_key: String::new(),
            model: model.to_string(),
            max_concurrent: 2,  // 本地模型并发低
            timeout_secs: 120,  // 本地模型可能更慢
            ..Default::default()
        }
    }

    /// 获取完整的 chat completions URL
    pub fn chat_url(&self) -> String {
        format!("{}/chat/completions", self.base_url.trim_end_matches('/'))
    }
}
