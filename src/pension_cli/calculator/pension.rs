//! 养老金计算核心逻辑

use super::super::models::{PensionDetails, PensionParams, PensionResult};
use super::constants::*;

/// 计算养老金
pub fn calculate_pension(params: &PensionParams) -> PensionResult {
    // 1. 确定基础参数
    let local_avg_wage = params.local_avg_wage.unwrap_or(DEFAULT_LOCAL_AVG_WAGE);

    // 2. 计算本人指数化月平均缴费工资
    let indexed_wage = local_avg_wage * params.average_wage_index;

    // 3. 计算基础养老金
    // 基础养老金 = (当地上年度在岗职工月平均工资 + 本人指数化月平均缴费工资) ÷ 2 × 缴费年限 × 1%
    let basic_pension = (local_avg_wage + indexed_wage) / 2.0 * params.contribution_years * 0.01;

    // 4. 确定个人账户余额
    let personal_balance = params.personal_account_balance.unwrap_or_else(|| {
        // 估算：假设按平均工资的8%缴费，缴费年限为当前年限
        local_avg_wage * DEFAULT_PERSONAL_ACCOUNT_RATE * 12.0 * params.contribution_years
    });

    // 5. 确定计发月数
    let retirement_age = if params.delay_retirement {
        60 + params.delay_months.unwrap_or(0) / 12
    } else {
        60
    };
    let payout_months = interpolate_payout_months(retirement_age);

    // 6. 计算个人账户养老金
    let personal_pension = personal_balance / payout_months as f64;

    // 7. 过渡性养老金（简化版，假设为0，实际需要根据各地政策）
    let transitional_pension = 0.0;

    // 8. 合计
    let total_monthly = basic_pension + personal_pension + transitional_pension;
    let total_yearly = total_monthly * 12.0;

    PensionResult {
        basic_pension,
        personal_pension,
        transitional_pension,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_calculation() {
        let params = PensionParams {
            contribution_years: 30.0,
            average_wage_index: 1.0,
            personal_account_balance: Some(120000.0),
            delay_retirement: false,
            delay_months: None,
            local_avg_wage: Some(8000.0),
        };

        let result = calculate_pension(&params);

        // 基础养老金 = (8000 + 8000) / 2 * 30 * 0.01 = 2400
        assert!((result.basic_pension - 2400.0).abs() < 0.01);

        // 个人账户养老金 = 120000 / 139 ≈ 863.31
        assert!((result.personal_pension - 863.31).abs() < 1.0);

        // 总额 = 2400 + 863.31 ≈ 3263.31
        assert!((result.total_monthly - 3263.31).abs() < 1.0);
    }

    #[test]
    fn test_with_estimated_balance() {
        let params = PensionParams {
            contribution_years: 25.0,
            average_wage_index: 0.8,
            personal_account_balance: None, // 使用估算
            delay_retirement: false,
            delay_months: None,
            local_avg_wage: Some(8000.0),
        };

        let result = calculate_pension(&params);

        // 估算余额 = 8000 * 0.08 * 12 * 25 = 192000
        assert!(result.total_monthly > 0.0);
        assert_eq!(result.details.retirement_age, 60);
    }

    #[test]
    fn test_with_delay_retirement() {
        let params = PensionParams {
            contribution_years: 30.0,
            average_wage_index: 1.0,
            personal_account_balance: Some(120000.0),
            delay_retirement: true,
            delay_months: Some(36), // 延迟3年
            local_avg_wage: Some(8000.0),
        };

        let result = calculate_pension(&params);

        // 退休年龄 = 63岁，计发月数应该更少
        assert_eq!(result.details.retirement_age, 63);
        assert!(result.details.payout_months < 139);
    }
}
