//! 智谱 GLM API 客户端

use super::prompts::*;
use super::schema::*;
use reqwest::Client;
use std::time::Duration;

const API_URL: &str = "https://open.bigmodel.cn/api/paas/v4/chat/completions";
const MODEL: &str = "glm-4-flash"; // 或 glm-4-plus
const TIMEOUT_SECS: u64 = 30;

pub struct LLMClient {
    client: Client,
    api_key: String,
}

impl LLMClient {
    pub fn new() -> Result<Self, LLMError> {
        let api_key = std::env::var("ZHIPU_API_KEY").map_err(|_| LLMError::MissingApiKey)?;

        let client = Client::builder()
            .timeout(Duration::from_secs(TIMEOUT_SECS))
            .build()?;

        Ok(Self { client, api_key })
    }

    /// 解析用户输入为结构化数据
    pub async fn parse_input(
        &self,
        user_input: &str,
        current_state: super::super::state_machine::ConversationState,
        context: &str,
    ) -> Result<LLMParsedInput, LLMError> {
        let prompt = build_parse_prompt(user_input, current_state, context);

        let request = ChatRequest {
            model: MODEL.to_string(),
            messages: vec![
                ChatMessage {
                    role: "system".to_string(),
                    content: PROMPT_SYSTEM.to_string(),
                },
                ChatMessage {
                    role: "user".to_string(),
                    content: prompt,
                },
            ],
            temperature: 0.1, // 低温度，追求精确解析
            top_p: 0.9,
            stream: false,
        };

        let response = self
            .client
            .post(API_URL)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .json(&request)
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status();
            let error_text = response.text().await.unwrap_or_default();
            return Err(LLMError::ApiError(format!(
                "Status {}: {}",
                status, error_text
            )));
        }
        info!("response is :{}", response.text);
        let chat_response: ChatResponse = response.json().await?;

        // 提取并解析返回的 JSON
        let content = chat_response
            .choices
            .first()
            .map(|c| c.message.content.clone())
            .ok_or_else(|| LLMError::ApiError("No response content".to_string()))?;

        let parsed: LLMParsedInput = serde_json::from_str(&content)?;
        Ok(parsed)
    }
}
