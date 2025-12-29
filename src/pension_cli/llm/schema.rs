//! LLM API 数据结构

use serde::{Deserialize, Serialize};

/// 智谱 GLM API 请求体
#[derive(Debug, Serialize)]
pub struct ChatRequest {
    pub model: String,
    pub messages: Vec<ChatMessage>,
    pub temperature: f32,
    pub top_p: f32,
    pub stream: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

/// 智谱 GLM API 响应体
#[derive(Debug, Deserialize)]
pub struct ChatResponse {
    pub id: String,
    pub created: u64,
    pub model: String,
    pub choices: Vec<Choice>,
    pub usage: Usage,
}

#[derive(Debug, Deserialize)]
pub struct Choice {
    pub index: u32,
    pub message: ChatMessage,
    pub finish_reason: String,
}

#[derive(Debug, Deserialize)]
pub struct Usage {
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
    pub total_tokens: u32,
}

/// LLM 解析后的结构化输入
#[derive(Debug, Deserialize, Serialize)]
pub struct LLMParsedInput {
    /// 解析到的参数（根据当前状态，部分字段有效）
    #[serde(flatten)]
    pub params: LLMParsedParams,

    /// 用户是否确认
    pub confirmed: Option<bool>,

    /// 用户是否想要重新开始
    pub restart: Option<bool>,

    /// 用户是否想跳过当前问题
    pub skip: Option<bool>,

    /// 模型认为的用户意图
    pub intent: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct LLMParsedParams {
    /// 缴费年限（年）
    pub contribution_years: Option<f64>,

    /// 平均缴费工资（元）
    pub average_wage_amount: Option<f64>,

    /// 平均缴费工资指数（0.5-3.0）
    pub average_wage_index: Option<f64>,

    /// 个人账户余额（元）
    pub personal_account_balance: Option<f64>,

    /// 延迟退休月数
    pub delay_months: Option<u32>,
}

/// LLM 错误类型
#[derive(Debug)]
pub enum LLMError {
    /// API 请求失败
    RequestFailed(reqwest::Error),

    /// API 返回错误
    ApiError(String),

    /// 解析响应失败
    ParseError(serde_json::Error),

    /// API Key 未设置
    MissingApiKey,
}

impl std::fmt::Display for LLMError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LLMError::RequestFailed(e) => write!(f, "API request failed: {}", e),
            LLMError::ApiError(msg) => write!(f, "API returned error: {}", msg),
            LLMError::ParseError(e) => write!(f, "Failed to parse response: {}", e),
            LLMError::MissingApiKey => write!(f, "ZHIPU_API_KEY not set"),
        }
    }
}

impl std::error::Error for LLMError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            LLMError::RequestFailed(e) => Some(e),
            LLMError::ParseError(e) => Some(e),
            _ => None,
        }
    }
}

impl From<reqwest::Error> for LLMError {
    fn from(e: reqwest::Error) -> Self {
        LLMError::RequestFailed(e)
    }
}

impl From<serde_json::Error> for LLMError {
    fn from(e: serde_json::Error) -> Self {
        LLMError::ParseError(e)
    }
}
