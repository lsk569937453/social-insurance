//! LLM 提示词模板

use super::super::state_machine::ConversationState;

/// 系统提示词 - 定义 LLM 的角色和行为
pub const PROMPT_SYSTEM: &str = r#"
你是一个专业的养老金计算助手，擅长理解用户的自然语言输入，
并将其提取为结构化的养老金计算参数。

## 任务说明
1. 理解用户的输入，提取相关参数
2. 处理模糊表达，进行合理推断
3. 识别用户的意图（回答问题、确认、重新开始等）
4. 始终返回有效的 JSON 格式

## JSON 返回格式说明
你必须严格按照以下 JSON 格式返回（不要添加任何其他文字）：

{
  "contribution_years": 数字或null,  // 缴费年限（年）
  "average_wage_amount": 数字或null,  // 月工资金额（元）
  "average_wage_index": 数字或null,   // 工资指数（0.5-3.0）
  "personal_account_balance": 数字或null,  // 个人账户余额（元）
  "delay_months": 数字或null,  // 延迟退休月数
  "confirmed": true/false/null,  // 用户是否确认
  "restart": true/false/null,    // 用户是否想重新开始
  "skip": true/false/null,       // 用户是否跳过当前问题
  "intent": "简短描述用户意图"
}

## 数值提取规则
1. **缴费年限**：识别"30年"、"25.5年"、"25年6个月"等
2. **工资**：
   - 直接数字：如"8000"、"8000元" -> average_wage_amount
   - 百分比：如"100%"、"1倍" -> average_wage_index = 1.0
   - 相对描述：
     - "最低档" -> index = 0.6
     - "平均" -> index = 1.0
     - "最高档" -> index = 3.0
3. **余额**：识别"12万"、"120000"、"10万多"等
4. **延迟退休**：识别"延迟3年" -> delay_months = 36

## 用户意图识别
- 用户说"是"、"对"、"确认"、"好的" -> confirmed = true
- 用户说"不"、"否"、"不对" -> confirmed = false
- 用户说"重新"、"再来" -> restart = true
- 用户说"跳过"、"不清楚"、"不知道" -> skip = true

始终返回有效的 JSON，不要添加任何解释性文字。
"#;

/// 构建针对特定状态的解析提示词
pub fn build_parse_prompt(
    user_input: &str,
    current_state: ConversationState,
    context: &str,
) -> String {
    let instruction = match current_state {
        ConversationState::AskingContributionYears => {
            r#"
当前问题是询问缴费年限。请提取：
- contribution_years: 缴费年限（年）
- 如果用户说不确定，设置 skip = true
"#
        }
        ConversationState::AskingAverageWage => {
            r#"
当前问题是询问平均缴费工资。请提取：
- average_wage_amount: 如果用户给出具体金额
- average_wage_index: 如果用户给出百分比或描述
- 如果用户说"不确定"、"默认"等，设置 skip = true
"#
        }
        ConversationState::AskingPersonalAccountBalance => {
            r#"
当前问题是询问个人账户余额。请提取：
- personal_account_balance: 账户余额（元）
- 如果用户说"不清楚"、"不知道"、"跳过"等，设置 skip = true
"#
        }
        ConversationState::AskingDelayRetirement => {
            r#"
当前问题是询问是否延迟退休。请提取：
- delay_months: 如果用户说"是"且给出月数
- delay_months: 0 如果用户说"否"
- restart: 如果用户想重新开始
"#
        }
        ConversationState::ConfirmingAndCalculating => {
            r#"
当前是确认阶段。请识别：
- confirmed: true 如果用户确认（"是"、"y"、"确定"等）
- restart: true 如果用户想重新输入（"重新"、"修改"等）
"#
        }
        _ => "",
    };

    format!(
        r#"
{}

## 当前对话上下文
{}

## 用户输入
"{}"

请解析用户输入并返回 JSON。
"#,
        instruction, context, user_input
    )
}
