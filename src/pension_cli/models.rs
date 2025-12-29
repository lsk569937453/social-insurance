//! 核心数据结构定义

use serde::{Deserialize, Serialize};

/// 养老金计算所需的所有参数
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PensionParams {
    /// 缴费年限（年）
    pub contribution_years: f64,

    /// 平均缴费工资指数（相对于当地平均工资的比例，0.5-3.0）
    pub average_wage_index: f64,

    /// 个人账户当前余额（元），可选
    pub personal_account_balance: Option<f64>,

    /// 是否延迟退休
    pub delay_retirement: bool,

    /// 延迟退休月数（如果 delay_retirement 为 true）
    pub delay_months: Option<u32>,

    /// 当地上年度在岗职工月平均工资（元），可使用默认值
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
            local_avg_wage: None, // 使用默认值 8000
        }
    }
}

/// 养老金计算结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PensionResult {
    /// 基础养老金（月）
    pub basic_pension: f64,

    /// 个人账户养老金（月）
    pub personal_pension: f64,

    /// 过渡性养老金（如适用）
    pub transitional_pension: f64,

    /// 养老金总额（月）
    pub total_monthly: f64,

    /// 年度养老金
    pub total_yearly: f64,

    /// 计算详情（用于展示）
    pub details: PensionDetails,
}

/// 养老金计算详情
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PensionDetails {
    /// 当地上年度在岗职工月平均工资
    pub local_avg_wage: f64,

    /// 本人指数化月平均缴费工资
    pub indexed_wage: f64,

    /// 计发月数
    pub payout_months: u32,

    /// 缴费年限
    pub contribution_years: f64,

    /// 平均缴费工资指数
    pub average_wage_index: f64,

    /// 退休年龄
    pub retirement_age: u32,
}
