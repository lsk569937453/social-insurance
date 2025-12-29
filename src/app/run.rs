//! 养老金计算器 CLI 核心逻辑

use crate::logger::log::setup_logger;
use std::io::Write;

// ============== 数据结构 ==============

/// 养老金计算参数
#[derive(Debug, Clone)]
pub struct PensionParams {
    pub contribution_years: f64,
    pub average_wage_index: f64,
    pub personal_account_balance: Option<f64>,
    pub delay_retirement: bool,
    pub delay_months: Option<u32>,
    pub local_avg_wage: Option<f64>,
}

impl Default for PensionParams {
    fn default() -> Self {
        Self {
            contribution_years: 0.0,
            average_wage_index: 1.0,
            personal_account_balance: None,
            delay_retirement: false,
            delay_months: None,
            local_avg_wage: None,
        }
    }
}

/// 养老金计算结果
#[derive(Debug)]
pub struct PensionResult {
    pub basic_pension: f64,
    pub personal_pension: f64,
    pub total_monthly: f64,
    pub total_yearly: f64,
    pub details: PensionDetails,
}

#[derive(Debug)]
pub struct PensionDetails {
    pub local_avg_wage: f64,
    pub indexed_wage: f64,
    pub payout_months: u32,
    pub contribution_years: f64,
    pub average_wage_index: f64,
    pub retirement_age: u32,
}

// ============== 对话状态 ==============

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConversationState {
    Welcome,
    AskingContributionYears,
    AskingAverageWage,
    AskingPersonalAccountBalance,
    AskingDelayRetirement,
    ConfirmingAndCalculating,
    ShowingResult,
}

#[derive(Debug, Clone)]
pub struct ConversationSession {
    pub state: ConversationState,
    pub params: PensionParams,
}

impl Default for ConversationSession {
    fn default() -> Self {
        Self {
            state: ConversationState::Welcome,
            params: PensionParams::default(),
        }
    }
}

// ============== 计算常量 ==============

const PAYOUT_MONTHS_TABLE: &[(u32, u32)] = &[
    (40, 233),
    (41, 230),
    (42, 226),
    (43, 223),
    (44, 220),
    (45, 216),
    (46, 212),
    (47, 208),
    (48, 204),
    (49, 199),
    (50, 195),
    (51, 190),
    (52, 185),
    (53, 180),
    (54, 175),
    (55, 170),
    (56, 164),
    (57, 158),
    (58, 152),
    (59, 145),
    (60, 139),
    (61, 132),
    (62, 125),
    (63, 117),
    (64, 109),
    (65, 101),
    (66, 93),
    (67, 84),
    (68, 75),
    (69, 65),
    (70, 56),
];

const DEFAULT_LOCAL_AVG_WAGE: f64 = 8000.0;
const DEFAULT_PERSONAL_ACCOUNT_RATE: f64 = 0.08;

fn interpolate_payout_months(age: u32) -> u32 {
    let mut lower: Option<(u32, u32)> = None;
    let mut upper: Option<(u32, u32)> = None;

    for &(retire_age, months) in PAYOUT_MONTHS_TABLE {
        if retire_age <= age {
            lower = Some((retire_age, months));
        }
        if retire_age >= age && upper.is_none() {
            upper = Some((retire_age, months));
        }
    }

    match (lower, upper) {
        (Some((l_age, l_months)), Some((u_age, u_months))) => {
            if l_age == u_age {
                l_months
            } else {
                l_months - (l_months - u_months) * (age - l_age) as u32 / (u_age - l_age) as u32
            }
        }
        (Some((_, months)), None) => months,
        (None, Some((_, months))) => months,
        _ => 139,
    }
}

// ============== 养老金计算 ==============

fn calculate_pension(params: &PensionParams) -> PensionResult {
    let local_avg_wage = params.local_avg_wage.unwrap_or(DEFAULT_LOCAL_AVG_WAGE);
    let indexed_wage = local_avg_wage * params.average_wage_index;

    // 基础养老金
    let basic_pension = (local_avg_wage + indexed_wage) / 2.0 * params.contribution_years * 0.01;

    // 个人账户余额
    let personal_balance = params.personal_account_balance.unwrap_or_else(|| {
        local_avg_wage * DEFAULT_PERSONAL_ACCOUNT_RATE * 12.0 * params.contribution_years
    });

    // 退休年龄和计发月数
    let retirement_age = if params.delay_retirement {
        60 + params.delay_months.unwrap_or(0) / 12
    } else {
        60
    };
    let payout_months = interpolate_payout_months(retirement_age);

    let personal_pension = personal_balance / payout_months as f64;
    let total_monthly = basic_pension + personal_pension;
    let total_yearly = total_monthly * 12.0;

    PensionResult {
        basic_pension,
        personal_pension,
        total_monthly,
        total_yearly,
        details: PensionDetails {
            local_avg_wage,
            indexed_wage,
            payout_months,
            contribution_years: params.contribution_years,
            average_wage_index: params.average_wage_index,
            retirement_age,
        },
    }
}

// ============== UI 辅助函数 ==============

fn print_welcome() {
    println!("═══════════════════════════════════════════");
    println!("         养老金交互式计算器 v1.0");
    println!("═══════════════════════════════════════════");
    println!();
    println!("【用户基本信息】");
    println!("  当前年度: 2025");
    println!("  身份证号: 37010119760201001X");
    println!("  参保地区编号: 3751");
    println!("  职工经办机构编号: 37019L01");
    println!();
}

fn print_question(question: &str) {
    println!();
    println!("{}", question);
    print!("> ");
    std::io::stdout().flush().unwrap_or_default();
}

fn print_error(error: &str) {
    println!();
    println!("⚠️  错误: {}", error);
    println!("请重新输入...");
    print!("> ");
    std::io::stdout().flush().unwrap_or_default();
}

fn print_result(result: &PensionResult) {
    println!();
    println!("═══════════════════════════════════════════");
    println!("              养老金计算结果");
    println!("═══════════════════════════════════════════");
    println!();

    println!("【计算详情】");
    println!(
        "  当地上年度月平均工资: ¥{:.2}",
        result.details.local_avg_wage
    );
    println!(
        "  本人指数化月平均工资: ¥{:.2}",
        result.details.indexed_wage
    );
    println!("  缴费年限: {} 年", result.details.contribution_years);
    println!(
        "  平均缴费工资指数: {:.2}",
        result.details.average_wage_index
    );
    println!("  退休年龄: {} 岁", result.details.retirement_age);
    println!("  计发月数: {} 个月", result.details.payout_months);
    println!();

    println!("【养老金组成】");
    println!("  基础养老金: ¥{:.2} /月", result.basic_pension);
    println!("  个人账户养老金: ¥{:.2} /月", result.personal_pension);
    println!();

    println!("【总计】");
    println!("  月领取金额: ¥{:.2}", result.total_monthly);
    println!("  年领取金额: ¥{:.2}", result.total_yearly);
    println!();

    println!("═══════════════════════════════════════════");
    println!();
}

/// 打印政策建模分析结果
fn print_policy_modeling(result: &PolicyModelingResult) {
    println!("───────────────────────────────────────────────");
    println!("              政策建模分析");
    println!("───────────────────────────────────────────────");
    println!();

    println!("【政策名称】");
    println!("  {}", result.policy_name);
    println!();

    println!("【养老金计算模型】");
    println!("  基础养老金公式:");
    println!("    {}", result.pension_model.basic_pension_formula);
    println!("  个人账户养老金公式:");
    println!(
        "    {}",
        result.pension_model.personal_account_pension_formula
    );
    println!();

    println!("【影响因素分析】");
    println!("  ┌─ 人为可控因素:");
    for (param, info) in &result.factors.controllable {
        println!("  │   {}", param);
        println!("  │     含义: {}", info.description);
        if let Some(range) = &info.range {
            println!("  │     范围: [{}, {}]", range[0], range[1]);
        }
        println!("  │     影响: {}", info.effect);
        println!("  │");
    }
    println!("  └─ 不可控因素:");
    for (param, desc) in &result.factors.uncontrollable {
        println!("      {}: {}", param, desc);
    }
    println!();

    println!("【情景测算示例】");
    for (i, scenario) in result.scenarios.iter().enumerate() {
        println!("  {}. {}", i + 1, scenario.scenario_name);
        println!("     输入参数:");
        for (param, value) in &scenario.inputs {
            println!("       {} = {}", param, value);
        }
        println!("     预期效果: {}", scenario.expected_effect);
        println!();
    }

    println!("───────────────────────────────────────────────");
    println!();
}

fn read_input() -> std::io::Result<String> {
    let mut input = String::new();
    std::io::stdin().read_line(&mut input)?;
    Ok(input.trim().to_string())
}

// ============== LLM 集成 ==============

use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;

const API_URL: &str = "https://open.bigmodel.cn/api/paas/v4/chat/completions";
const MODEL: &str = "glm-4.7";
const TIMEOUT_SECS: u64 = 300;

#[derive(Debug, Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<ChatMessage>,
    temperature: f32,
    top_p: f32,
    stream: bool,
}

#[derive(Debug, Serialize, Clone, Deserialize)]
struct ChatMessage {
    role: String,
    content: String,
}

#[derive(Debug, Deserialize)]
struct ChatResponse {
    choices: Vec<Choice>,
}

#[derive(Debug, Deserialize)]
struct Choice {
    message: ChatMessage,
}

#[derive(Debug, Deserialize, Serialize)]
struct LLMParsedInput {
    #[serde(flatten)]
    params: LLMParsedParams,
    confirmed: Option<bool>,
    restart: Option<bool>,
    skip: Option<bool>,
    intent: String,
}

#[derive(Debug, Deserialize, Serialize)]
struct LLMParsedParams {
    contribution_years: Option<f64>,
    average_wage_amount: Option<f64>,
    average_wage_index: Option<f64>,
    personal_account_balance: Option<f64>,
    delay_months: Option<u32>,
}

// ============== 政策建模数据结构 ==============

#[derive(Debug, Deserialize, Serialize)]
struct PolicyModelingResult {
    policy_name: String,
    pension_model: PensionModel,
    factors: Factors,
    scenarios: Vec<Scenario>,
}

#[derive(Debug, Deserialize, Serialize)]
struct PensionModel {
    basic_pension_formula: String,
    personal_account_pension_formula: String,
}

#[derive(Debug, Deserialize, Serialize)]
struct Factors {
    controllable: std::collections::HashMap<String, FactorInfo>,
    uncontrollable: std::collections::HashMap<String, String>,
}

#[derive(Debug, Deserialize, Serialize)]
struct FactorInfo {
    description: String,
    range: Option<Vec<f64>>,
    effect: String,
}

#[derive(Debug, Deserialize, Serialize)]
struct Scenario {
    scenario_name: String,
    inputs: std::collections::HashMap<String, serde_json::Value>,
    expected_effect: String,
}

struct LLMClient {
    client: Client,
    api_key: String,
}

impl LLMClient {
    fn new() -> Result<Self, String> {
        let api_key =
            std::env::var("ZHIPU_API_KEY").map_err(|_| "ZHIPU_API_KEY not set".to_string())?;

        let client = Client::builder()
            .timeout(Duration::from_secs(TIMEOUT_SECS))
            .build()
            .map_err(|e| format!("Failed to create HTTP client: {}", e))?;

        Ok(Self { client, api_key })
    }

    async fn parse_input(
        &self,
        user_input: &str,
        current_state: ConversationState,
        context: &str,
    ) -> Result<LLMParsedInput, String> {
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
            temperature: 0.1,
            top_p: 0.9,
            stream: false,
        };
        info!("request :{:?}", request);
        let response = self
            .client
            .post(API_URL)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .json(&request)
            .send()
            .await
            .map_err(|e| format!("API request failed: {}", e))?;

        if !response.status().is_success() {
            let status = response.status();
            let error_text = response.text().await.unwrap_or_default();
            return Err(format!("Status {}: {}", status, error_text));
        }
        let response_text = response
            .text()
            .await
            .map_err(|_e| "Failed to read response".to_string())?;
        info!("answer:{}", response_text);
        let chat_response: ChatResponse = serde_json::from_str(&response_text)
            .map_err(|_e| "Failed to parse response".to_string())?;

        let content = chat_response
            .choices
            .first()
            .map(|c| c.message.content.clone())
            .ok_or_else(|| "No response content".to_string())?;

        // 提取 JSON：去除 markdown 代码块标记
        let json_str = extract_json_from_markdown(&content);

        serde_json::from_str(&json_str).map_err(|e| format!("Failed to parse JSON: {}", e))
    }

    /// 政策建模分析
    async fn policy_modeling(&self) -> Result<PolicyModelingResult, String> {
        let request = ChatRequest {
            model: MODEL.to_string(),
            messages: vec![
                ChatMessage {
                    role: "system".to_string(),
                    content: POLICY_MODELING_PROMPT.to_string(),
                },
                ChatMessage {
                    role: "user".to_string(),
                    content: POLICY_MODELING_TASK.to_string(),
                },
            ],
            temperature: 0.3,
            top_p: 0.9,
            stream: false,
        };

        info!("policy modeling request: {:?}", request);

        let response = self
            .client
            .post(API_URL)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .json(&request)
            .send()
            .await
            .map_err(|e| {
                error!("{}", e);
                format!("API request failed: {}", e)
            })?;

        if !response.status().is_success() {
            let status = response.status();
            let error_text = response.text().await.unwrap_or_default();
            return Err(format!("Status {}: {}", status, error_text));
        }

        let response_text = response
            .text()
            .await
            .map_err(|_e| "Failed to read response".to_string())?;
        info!("policy modeling answer: {}", response_text);

        let chat_response: ChatResponse = serde_json::from_str(&response_text)
            .map_err(|_e| "Failed to parse response".to_string())?;

        let content = chat_response
            .choices
            .first()
            .map(|c| c.message.content.clone())
            .ok_or_else(|| "No response content".to_string())?;

        // 提取 JSON：去除 markdown 代码块标记
        let json_str = extract_json_from_markdown(&content);

        serde_json::from_str(&json_str).map_err(|e| format!("Failed to parse JSON: {}", e))
    }
}

/// 从 markdown 代码块中提取纯 JSON
fn extract_json_from_markdown(content: &str) -> String {
    let content = content.trim();

    // 如果包含 ```json 和 ```，提取中间的内容
    if let Some(start) = content.find("```json") {
        let start = start + 7; // 跳过 ```json
        let rest = &content[start..];

        if let Some(end) = rest.find("```") {
            return rest[..end].trim().to_string();
        }
    }

    // 如果包含 ``` 和 ```，提取中间的内容
    if let Some(start) = content.find("```") {
        let start = start + 3; // 跳过 ```
        let rest = &content[start..];

        if let Some(end) = rest.find("```") {
            return rest[..end].trim().to_string();
        }
    }

    // 如果没有代码块标记，直接返回原内容
    content.to_string()
}

const PROMPT_SYSTEM: &str = r#"
你是一个专业的养老金计算助手，擅长理解用户的自然语言输入，
并将其提取为结构化的养老金计算参数。

## JSON 返回格式
{
  "contribution_years": 数字或null,
  "average_wage_amount": 数字或null,
  "average_wage_index": 数字或null,
  "personal_account_balance": 数字或null,
  "delay_months": 数字或null,
  "confirmed": true/false/null,
  "restart": true/false/null,
  "skip": true/false/null,
  "intent": "简短描述用户意图"
}

## 用户意图识别
- 用户说"是"、"对"、"确认" -> confirmed = true
- 用户说"重新"、"修改" -> restart = true
- 用户说"跳过"、"不清楚" -> skip = true
"#;

// ============== 政策建模提示词 ==============

const POLICY_MODELING_PROMPT: &str = r#"
你是一名中国社会保障与精算政策建模专家。

你的任务是基于养老金政策文本，完成"政策 → 模型 → 参数空间 → 示例测算"的建模工作。
必须返回有效的 JSON 格式，不要添加任何解释性文字。
"#;

const POLICY_MODELING_TASK: &str = r#"
【任务目标】
请基于以下养老金政策文本，完成政策建模分析。

【政策文本】
《国务院关于建立统一的企业职工基本养老保险制度的决定》（国发〔1997〕26号）规定：
实施后参加工作、缴费年限累计满15年的人员，退休后按月发给基本养老金。
基本养老金由基础养老金和个人账户养老金组成。
退休时的基础养老金月标准以当地上年度在岗职工月平均工资和本人指数化月平均缴费工资的平均值为基数，
缴费每满1年发给1%。
个人账户养老金月标准为个人账户储存额除以计发月数，
计发月数根据退休时城镇人口平均预期寿命、本人退休年龄、利息等因素确定。

【你的任务】
1. 抽取所有"影响退休后基本养老金金额"的因素
2. 区分哪些因素是"个人行为可控因素"，哪些是"政策或环境因素"
3. 构建参数化养老金模型
4. 明确每个可控参数的含义、合法范围、对养老金的影响方向
5. 给出至少 2 个示例情景，展示不同个人决策组合下的养老金差异

【强制约束】
- 不允许引入政策文本中不存在的新制度或新参数
- 不允许修改 1% / 年、计发月数逻辑等法定规则
- 模型必须可用于程序计算
- 示例必须使用符号或假定数值

【输出格式（必须严格遵守 JSON）】
{
  "policy_name": "政策名称",
  "pension_model": {
    "basic_pension_formula": "基础养老金公式",
    "personal_account_pension_formula": "个人账户养老金公式"
  },
  "factors": {
    "controllable": {
      "参数名": {
        "description": "含义说明",
        "range": [最小值, 最大值],
        "effect": "增加/减少/非线性"
      }
    },
    "uncontrollable": {
      "参数名": "含义说明"
    }
  },
  "scenarios": [
    {
      "scenario_name": "情景名称",
      "inputs": {
        "参数名": "示例值"
      },
      "expected_effect": "对养老金水平的定性影响说明"
    }
  ]
}
"#;

fn build_parse_prompt(user_input: &str, current_state: ConversationState, context: &str) -> String {
    let instruction = match current_state {
        ConversationState::AskingContributionYears => {
            "当前问题是询问缴费年限。请提取 contribution_years。"
        }
        ConversationState::AskingAverageWage => {
            "当前问题是询问平均缴费工资。请提取 average_wage_amount 或 average_wage_index。"
        }
        ConversationState::AskingPersonalAccountBalance => {
            "当前问题是询问个人账户余额。请提取 personal_account_balance。"
        }
        ConversationState::AskingDelayRetirement => {
            "当前问题是询问是否延迟退休。请提取 delay_months。"
        }
        ConversationState::ConfirmingAndCalculating => {
            "当前是确认阶段。请识别 confirmed 或 restart。"
        }
        _ => "",
    };

    format!(
        "{}\n\n## 上下文\n{}\n\n## 用户输入\n{}",
        instruction, context, user_input
    )
}

// ============== 主入口 ==============

pub async fn main_with_error() -> Result<(), anyhow::Error> {
    let _logger = setup_logger()?;

    // 检查 API Key
    if std::env::var("ZHIPU_API_KEY").is_err() {
        eprintln!("错误: 环境变量 ZHIPU_API_KEY 未设置");
        eprintln!();
        eprintln!("请先设置环境变量：");
        eprintln!("  Windows PowerShell: $env:ZHIPU_API_KEY=\"your_key_here\"");
        eprintln!("  Linux/Mac: export ZHIPU_API_KEY=your_key_here");
        eprintln!();
        eprintln!("获取 API Key: https://open.bigmodel.cn/");
        return Ok(());
    }

    let llm_client = LLMClient::new().map_err(|e| anyhow::anyhow!(e))?;
    let mut session = ConversationSession::default();

    print_welcome();

    // 运行政策建模分析
    print!("正在生成政策建模分析...");
    std::io::stdout().flush().unwrap_or_default();

    match llm_client.policy_modeling().await {
        Ok(model_result) => {
            print!("\r\x1b[2K");
            std::io::stdout().flush().unwrap_or_default();
            print_policy_modeling(&model_result);
        }
        Err(e) => {
            print!("\r\x1b[2K");
            std::io::stdout().flush().unwrap_or_default();
            println!("⚠️  政策建模分析失败: {}", e);
            println!("将继续进行养老金计算...\n");
        }
    }

    session.state = ConversationState::AskingContributionYears;

    loop {
        let question = get_question_for_state(&session);
        print_question(&question);

        let user_input = read_input()?;

        if matches!(user_input.to_lowercase().as_str(), "quit" | "exit" | "q") {
            println!();
            println!("感谢使用，再见！");
            break;
        }

        print!("正在分析...");
        std::io::stdout().flush().unwrap_or_default();

        let context = format!("{:?}", session.params);
        let parse_result = llm_client
            .parse_input(&user_input, session.state, &context)
            .await;

        print!("\r\x1b[2K");
        std::io::stdout().flush().unwrap_or_default();

        match parse_result {
            Ok(parsed) => match process_input(&mut session, &parsed) {
                ProcessResult::Continue => {}
                ProcessResult::ShowResult(result) => {
                    print_result(&result);

                    print!("\n是否重新计算？(y/n): ");
                    std::io::stdout().flush()?;
                    let again = read_input()?;

                    if matches!(again.to_lowercase().as_str(), "y" | "yes" | "是") {
                        session = ConversationSession::default();
                        session.state = ConversationState::AskingContributionYears;
                    } else {
                        break;
                    }
                }
                ProcessResult::Error(err) => {
                    print_error(&err);
                }
            },
            Err(e) => {
                print_error(&format!("解析失败: {}", e));
            }
        }
    }

    Ok(())
}

enum ProcessResult {
    Continue,
    ShowResult(PensionResult),
    Error(String),
}

fn get_question_for_state(session: &ConversationSession) -> String {
    match session.state {
        ConversationState::AskingContributionYears => {
            "问题 1/4：您的累计缴费年限是多少年？\n\n示例：\"30年\" 或 \"25.5\"".to_string()
        }
        ConversationState::AskingAverageWage => {
            "问题 2/4：您的平均缴费工资是多少？\n\n可以回答具体金额如\"8000元\"，或百分比如\"100%\"，或\"不确定\"使用默认值".to_string()
        }
        ConversationState::AskingPersonalAccountBalance => {
            "问题 3/4：您当前的个人账户余额是多少？\n\n可以说\"不清楚\"跳过，或如\"120000元\"".to_string()
        }
        ConversationState::AskingDelayRetirement => {
            "问题 4/4：您是否计划延迟退休？\n\n回答\"是\"或\"否\"".to_string()
        }
        ConversationState::ConfirmingAndCalculating => {
            format!(
                "以下是您提供的信息：\n\n\
                 1. 缴费年限: {} 年\n\
                 2. 平均缴费工资指数: {:.2}\n\
                 3. 个人账户余额: {}\n\
                 4. 延迟退休: {}\n\n\
                 确认请输入\"是\"，重新输入\"重新\"",
                session.params.contribution_years,
                session.params.average_wage_index,
                match session.params.personal_account_balance {
                    Some(b) => format!("¥{:.2}", b),
                    None => "未提供".to_string(),
                },
                if session.params.delay_retirement {
                    format!("是 ({}个月)", session.params.delay_months.unwrap_or(0))
                } else {
                    "否".to_string()
                }
            )
        }
        _ => String::new(),
    }
}

fn process_input(session: &mut ConversationSession, parsed: &LLMParsedInput) -> ProcessResult {
    use ConversationState::*;

    match session.state {
        AskingContributionYears => {
            if let Some(years) = parsed.params.contribution_years {
                if years > 0.0 && years <= 60.0 {
                    session.params.contribution_years = years;
                    session.state = AskingAverageWage;
                    ProcessResult::Continue
                } else {
                    ProcessResult::Error("缴费年限应在 0-60 年之间".to_string())
                }
            } else {
                ProcessResult::Error("无法识别缴费年限".to_string())
            }
        }

        AskingAverageWage => {
            if parsed.skip.unwrap_or(false) {
                session.params.average_wage_index = 1.0;
                session.state = AskingPersonalAccountBalance;
                println!("\n使用默认工资指数（1.0）");
                return ProcessResult::Continue;
            }

            if let Some(amount) = parsed.params.average_wage_amount {
                let local_wage = session
                    .params
                    .local_avg_wage
                    .unwrap_or(DEFAULT_LOCAL_AVG_WAGE);
                session.params.average_wage_index = amount / local_wage;
                session.state = AskingPersonalAccountBalance;
                ProcessResult::Continue
            } else if let Some(index) = parsed.params.average_wage_index {
                session.params.average_wage_index = index.clamp(0.5, 3.0);
                session.state = AskingPersonalAccountBalance;
                ProcessResult::Continue
            } else {
                ProcessResult::Error("无法识别工资信息".to_string())
            }
        }

        AskingPersonalAccountBalance => {
            if let Some(balance) = parsed.params.personal_account_balance {
                session.params.personal_account_balance = Some(balance);
                session.state = AskingDelayRetirement;
                ProcessResult::Continue
            } else if parsed.skip.unwrap_or(false) {
                session.state = AskingDelayRetirement;
                println!("\n将在计算时估算个人账户余额");
                ProcessResult::Continue
            } else {
                ProcessResult::Error("无法识别余额信息".to_string())
            }
        }

        AskingDelayRetirement => {
            if let Some(months) = parsed.params.delay_months {
                session.params.delay_retirement = months > 0;
                session.params.delay_months = if months > 0 { Some(months) } else { None };
            }
            session.state = ConfirmingAndCalculating;
            ProcessResult::Continue
        }

        ConfirmingAndCalculating => {
            if parsed.confirmed.unwrap_or(false) {
                let result = calculate_pension(&session.params);
                ProcessResult::ShowResult(result)
            } else if parsed.restart.unwrap_or(false) {
                *session = ConversationSession::default();
                session.state = AskingContributionYears;
                println!("\n重新开始...");
                ProcessResult::Continue
            } else {
                ProcessResult::Error("请输入\"是\"确认或\"重新\"修改".to_string())
            }
        }

        _ => ProcessResult::Error("未知状态".to_string()),
    }
}
