//! 对话状态机

use super::models::PensionParams;

/// 对话状态
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConversationState {
    /// 初始欢迎状态
    Welcome,

    /// 询问缴费年限
    AskingContributionYears,

    /// 询问平均缴费工资
    AskingAverageWage,

    /// 询问个人账户余额
    AskingPersonalAccountBalance,

    /// 询问是否延迟退休
    AskingDelayRetirement,

    /// 确认并计算
    ConfirmingAndCalculating,

    /// 显示结果
    ShowingResult,

    /// 完成
    Finished,
}

/// 对话会话
#[derive(Debug, Clone)]
pub struct ConversationSession {
    pub state: ConversationState,
    pub params: PensionParams,
    pub history: Vec<(String, String)>, // (question, answer)
    pub retry_count: u8,
}

impl Default for ConversationSession {
    fn default() -> Self {
        Self {
            state: ConversationState::Welcome,
            params: PensionParams::default(),
            history: Vec::new(),
            retry_count: 0,
        }
    }
}

impl ConversationSession {
    /// 获取当前状态应显示的问题
    pub fn get_current_question(&self) -> String {
        match self.state {
            ConversationState::Welcome => {
                "欢迎使用养老金计算器！\n\
                 我将通过几个简单的问题帮您计算养老金。\n\
                 按 Ctrl+C 可随时退出。\n\
                 \n\
                 让我们从最重要的参数开始："
                    .to_string()
            }
            ConversationState::AskingContributionYears => {
                "问题 1/4：您的累计缴费年限是多少年？\n\
                 \n\
                 示例：\n\
                 - \"30年\" 或 \"30\"\n\
                 - \"25年6个月\" 或 \"25.5\""
                    .to_string()
            }
            ConversationState::AskingAverageWage => {
                "问题 2/4：您的平均缴费工资是多少？\n\
                 \n\
                 您可以回答：\n\
                 - 具体金额，如 \"8000元\"\n\
                 - 相对于当地平均工资的百分比，如 \"100%\" 或 \"1倍\"\n\
                 - \"不太确定\" 使用默认值（当地平均工资）"
                    .to_string()
            }
            ConversationState::AskingPersonalAccountBalance => {
                "问题 3/4：您当前的个人账户余额是多少？\n\
                 \n\
                 如果不确定，可以回答 \"不清楚\" 或 \"跳过\"，\n\
                 系统将使用估算值（假设按当前缴费水平累计）。\n\
                 \n\
                 示例：\"120000元\" 或 \"12万\""
                    .to_string()
            }
            ConversationState::AskingDelayRetirement => {
                "问题 4/4：您是否计划延迟退休？\n\
                 \n\
                 - \"是\" 或 \"延迟\" - 将询问延迟月数\n\
                 - \"否\" - 按60岁正常退休计算"
                    .to_string()
            }
            ConversationState::ConfirmingAndCalculating => {
                let mut confirm = String::from("以下是您提供的信息：\n\n");
                confirm.push_str(&format!(
                    "1. 缴费年限: {} 年\n",
                    self.params.contribution_years
                ));
                confirm.push_str(&format!(
                    "2. 平均缴费工资指数: {:.2}\n",
                    self.params.average_wage_index
                ));

                match self.params.personal_account_balance {
                    Some(balance) => confirm.push_str(&format!(
                        "3. 个人账户余额: {:.2} 元\n",
                        balance
                    )),
                    None => confirm.push_str("3. 个人账户余额: 未提供（将估算）\n"),
                }

                if self.params.delay_retirement {
                    confirm.push_str(&format!(
                        "4. 延迟退休: 是 ({} 个月)\n",
                        self.params.delay_months.unwrap_or(0)
                    ));
                } else {
                    confirm.push_str("4. 延迟退休: 否\n");
                }

                confirm.push_str("\n确认无误请输入 \"是\" 或 \"y\" 开始计算\n");
                confirm.push_str("需要修改请输入 \"重新\" 或 \"r\"");
                confirm
            }
            ConversationState::ShowingResult => "计算完成！".to_string(),
            ConversationState::Finished => "感谢使用！".to_string(),
        }
    }

    /// 重置会话
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// 设置参数并移动到下一个状态
    pub fn advance_with_param(&mut self, state: ConversationState) {
        self.state = state;
        self.retry_count = 0;
    }
}

/// 状态转换结果
#[derive(Debug)]
pub enum TransitionResult {
    /// 继续下一个问题
    NextQuestion(String),

    /// 显示计算结果
    ShowResult(super::models::PensionResult),

    /// 错误信息
    Error(String),

    /// 完成
    Finished,
}
