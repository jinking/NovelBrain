use anyhow::{Result, anyhow};
use reqwest::Client;
use serde::{Serialize, Deserialize};
use std::sync::Arc;
use tokio::sync::Semaphore;
use tokio::time::{sleep, Duration};

use super::config::LLMConfig;

/// OpenAI 兼容的请求格式
#[derive(Debug, Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<ChatMessage>,
    temperature: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_tokens: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    response_format: Option<ResponseFormat>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Serialize)]
struct ResponseFormat {
    #[serde(rename = "type")]
    format_type: String,
}

/// OpenAI 兼容的响应格式
#[derive(Debug, Deserialize)]
struct ChatResponse {
    choices: Vec<Choice>,
    usage: Option<Usage>,
}

#[derive(Debug, Deserialize)]
struct Choice {
    message: ChatMessage,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Usage {
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
    pub total_tokens: u32,
}

/// LLM 调用结果
#[derive(Debug, Clone)]
pub struct LLMResponse {
    pub content: String,
    pub usage: Option<Usage>,
}

/// LLM 客户端
pub struct LLMClient {
    config: LLMConfig,
    client: Client,
    semaphore: Arc<Semaphore>,
}

impl LLMClient {
    pub fn new(config: LLMConfig) -> Self {
        let semaphore = Arc::new(Semaphore::new(config.max_concurrent));
        let client = Client::builder()
            .timeout(Duration::from_secs(config.timeout_secs))
            .build()
            .expect("Failed to build HTTP client");

        Self {
            config,
            client,
            semaphore,
        }
    }

    /// 更新配置（重建客户端）
    pub fn update_config(&mut self, config: LLMConfig) {
        self.semaphore = Arc::new(Semaphore::new(config.max_concurrent));
        self.client = Client::builder()
            .timeout(Duration::from_secs(config.timeout_secs))
            .build()
            .expect("Failed to build HTTP client");
        self.config = config;
    }

    /// 获取当前配置
    pub fn config(&self) -> &LLMConfig {
        &self.config
    }

    /// 核心调用方法：发送 system + user prompt，获取回复
    pub async fn call(&self, system_prompt: &str, user_prompt: &str) -> Result<LLMResponse> {
        let messages = vec![
            ChatMessage {
                role: "system".to_string(),
                content: system_prompt.to_string(),
            },
            ChatMessage {
                role: "user".to_string(),
                content: user_prompt.to_string(),
            },
        ];

        self.call_with_messages(&messages, None).await
    }

    /// 带 JSON 模式的调用
    pub async fn call_json(&self, system_prompt: &str, user_prompt: &str) -> Result<LLMResponse> {
        let messages = vec![
            ChatMessage {
                role: "system".to_string(),
                content: system_prompt.to_string(),
            },
            ChatMessage {
                role: "user".to_string(),
                content: user_prompt.to_string(),
            },
        ];

        self.call_with_messages(&messages, Some("json_object")).await
    }

    /// 带限流和重试的调用
    async fn call_with_messages(
        &self,
        messages: &[ChatMessage],
        response_format: Option<&str>,
    ) -> Result<LLMResponse> {
        // 获取 semaphore permit（限流）
        let _permit = self.semaphore.acquire().await
            .map_err(|e| anyhow!("Semaphore error: {}", e))?;

        let mut last_error = None;

        for attempt in 0..self.config.max_retries {
            if attempt > 0 {
                // 指数退避
                let delay = Duration::from_millis(1000 * 2u64.pow(attempt));
                log::warn!("LLM call retry #{}, waiting {:?}", attempt, delay);
                sleep(delay).await;
            }

            match self.do_request(messages, response_format).await {
                Ok(response) => return Ok(response),
                Err(e) => {
                    log::error!("LLM call attempt {} failed: {}", attempt + 1, e);
                    last_error = Some(e);
                }
            }
        }

        Err(last_error.unwrap_or_else(|| anyhow!("LLM call failed after retries")))
    }

    /// 实际的 HTTP 请求
    async fn do_request(
        &self,
        messages: &[ChatMessage],
        response_format: Option<&str>,
    ) -> Result<LLMResponse> {
        let request = ChatRequest {
            model: self.config.model.clone(),
            messages: messages.to_vec(),
            temperature: 0.1,  // 抽取任务用低温度
            max_tokens: Some(4096),
            response_format: response_format.map(|f| ResponseFormat {
                format_type: f.to_string(),
            }),
        };

        let mut req_builder = self.client
            .post(&self.config.chat_url())
            .json(&request);

        // 添加 Authorization header（Ollama 不需要）
        if !self.config.api_key.is_empty() {
            req_builder = req_builder.header(
                "Authorization",
                format!("Bearer {}", self.config.api_key),
            );
        }

        let response = req_builder.send().await?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            return Err(anyhow!("LLM API error {}: {}", status, body));
        }

        let chat_response: ChatResponse = response.json().await?;

        let content = chat_response.choices
            .first()
            .map(|c| c.message.content.clone())
            .unwrap_or_default();

        Ok(LLMResponse {
            content,
            usage: chat_response.usage,
        })
    }

    /// 测试连接是否可用
    pub async fn test_connection(&self) -> Result<String> {
        let response = self.call(
            "You are a helpful assistant.",
            "Say 'OK' in one word.",
        ).await?;
        Ok(response.content)
    }

    /// 调用并解析 JSON 响应
    pub async fn call_and_parse<T: serde::de::DeserializeOwned>(
        &self,
        system_prompt: &str,
        user_prompt: &str,
    ) -> Result<T> {
        let response = self.call_json(system_prompt, user_prompt).await?;

        // 尝试解析 JSON
        let content = response.content.trim();

        // 处理可能被 markdown code block 包裹的情况
        let json_str = if content.starts_with("```json") {
            content.trim_start_matches("```json").trim_end_matches("```").trim()
        } else if content.starts_with("```") {
            content.trim_start_matches("```").trim_end_matches("```").trim()
        } else {
            content
        };

        serde_json::from_str(json_str)
            .map_err(|e| anyhow!("Failed to parse LLM JSON response: {}. Raw: {}", e, json_str))
    }
}
