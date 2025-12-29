//! 会话管理器

use super::state_machine::{ConversationSession, ConversationState, TransitionResult};
use super::llm::schema::LLMParsedInput;
use super::calculator::pension::calculate_pension;
use super::calculator::constants::DEFAULT_LOCAL_AVG_WAGE;

pub struct SessionManager {
    session: ConversationSession,
    default_local_avg_wage: Option<f64>,
}

impl SessionManager {
    pub fn new(default_local_avg_wage: Option<f64>) -> Self {
        let mut session = ConversationSession::default();
        if let Some(wage) = default_local_avg_wage {
            session.params.local_avg_wage = Some(wage);
        }

        Self {
            session,
            default_local_avg_wage,
        }
    }

    pub fn get_current_session(&self) -> &ConversationSession {
        &self.session
    }

    pub fn transition_to(&mut self, state: ConversationState) {
        self.session.state = state;
        self.session.retry_count = 0;
    }

    pub fn reset(&mut self) {
        self.session = ConversationSession::default();
        if let Some(wage) = self.default_local_avg_wage {
            self.session.params.local_avg_wage = Some(wage);
        }
    }

    pub fn process_with_llm(&mut self, parsed: &LLMParsedInput) -> TransitionResult {
        use ConversationState::*;

        match self.session.state {
            AskingContributionYears => {
                if let Some(years) = parsed.params.contribution_years {
                    if years > 0.0 && years <= 60.0 {
                        self.session.params.contribution_years = years;
                        self.session.history.push((
                            "缴费年限".to_string(),
                            format!("{}年", years),
                        ));
                        self.transition_to(AskingAverageWage);
                        TransitionResult::NextQuestion(String::new())
                    } else {
                        TransitionResult::Error(
                            "缴费年限应在 0-60 年之间".to_string(),
                        )
                    }
                } else if parsed.skip.unwrap_or(false) {
                    TransitionResult::Error("缴费年限是必须的参数".to_string())
                } else {
                    TransitionResult::Error(
                        "无法识别缴费年限，请如：\"30年\" 或 \"25.5\"".to_string(),
                    )
                }
            }

            AskingAverageWage => {
                if parsed.skip.unwrap_or(false) {
                    // 使用默认值
                    self.session.params.average_wage_index = 1.0;
                    self.transition_to(AskingPersonalAccountBalance);
                    return TransitionResult::NextQuestion(
                        "已使用默认工资指数（1.0，即当地平均工资）".to_string(),
                    );
                }

                if let Some(amount) = parsed.params.average_wage_amount {
                    // 计算工资指数（假设当地平均工资为默认值）
                    let local_wage = self
                        .session
                        .params
                        .local_avg_wage
                        .unwrap_or(DEFAULT_LOCAL_AVG_WAGE);
                    self.session.params.average_wage_index = amount / local_wage;
                    self.transition_to(AskingPersonalAccountBalance);
                    TransitionResult::NextQuestion(String::new())
                } else if let Some(index) = parsed.params.average_wage_index {
                    self.session.params.average_wage_index = index.clamp(0.5, 3.0);
                    self.transition_to(AskingPersonalAccountBalance);
                    TransitionResult::NextQuestion(String::new())
                } else {
                    TransitionResult::Error(
                        "无法识别工资信息，请如：\"8000元\" 或 \"100%\" 或 \"1倍\"".to_string(),
                    )
                }
            }

            AskingPersonalAccountBalance => {
                if let Some(balance) = parsed.params.personal_account_balance {
                    self.session.params.personal_account_balance = Some(balance);
                    self.transition_to(AskingDelayRetirement);
                    TransitionResult::NextQuestion(String::new())
                } else if parsed.skip.unwrap_or(false) {
                    // 将在计算时使用估算值
                    self.transition_to(AskingDelayRetirement);
                    TransitionResult::NextQuestion("将在计算时估算个人账户余额".to_string())
                } else {
                    TransitionResult::Error(
                        "无法识别余额信息，请如：\"12万\" 或 \"120000\"".to_string(),
                    )
                }
            }

            AskingDelayRetirement => {
                if let Some(months) = parsed.params.delay_months {
                    if months > 0 {
                        self.session.params.delay_retirement = true;
                        self.session.params.delay_months = Some(months);
                    } else {
                        self.session.params.delay_retirement = false;
                    }
                    self.transition_to(ConfirmingAndCalculating);
                    TransitionResult::NextQuestion(String::new())
                } else {
                    // 没有延迟
                    self.session.params.delay_retirement = false;
                    self.transition_to(ConfirmingAndCalculating);
                    TransitionResult::NextQuestion(String::new())
                }
            }

            ConfirmingAndCalculating => {
                if parsed.confirmed.unwrap_or(false) {
                    // 执行计算
                    let result = calculate_pension(&self.session.params);
                    self.transition_to(ShowingResult);
                    TransitionResult::ShowResult(result)
                } else if parsed.restart.unwrap_or(false) {
                    self.reset();
                    self.transition_to(AskingContributionYears);
                    TransitionResult::NextQuestion("重新开始...".to_string())
                } else {
                    TransitionResult::Error(
                        "请确认：输入 \"是\" 继续计算，或 \"重新\" 修改输入".to_string(),
                    )
                }
            }

            _ => TransitionResult::Finished,
        }
    }
}
