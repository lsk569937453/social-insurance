//! 终端交互界面

use std::io::{self, Write};

use super::super::models::PensionResult;

pub struct TerminalUI {
    // 可以添加颜色支持等
}

impl TerminalUI {
    pub fn new() -> Self {
        Self {}
    }

    /// 打印欢迎信息
    pub fn print_welcome(&self) {
        println!("═══════════════════════════════════════════");
        println!("         养老金交互式计算器 v1.0");
        println!("═══════════════════════════════════════════");
        println!();
    }

    /// 打印问题
    pub fn print_question(&self, question: &str) {
        println!();
        println!("{}", question);
        print!("> ");
        io::stdout().flush().unwrap_or_default();
    }

    /// 打印错误信息
    pub fn print_error(&self, error: &str) {
        println!();
        println!("⚠️  错误: {}", error);
        println!("请重新输入...");
        print!("> ");
        io::stdout().flush().unwrap_or_default();
    }

    /// 打印计算结果
    pub fn print_result(&self, result: &PensionResult) {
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
        if result.transitional_pension > 0.0 {
            println!("  过渡性养老金: ¥{:.2} /月", result.transitional_pension);
        }
        println!();

        println!("【总计】");
        println!("  月领取金额: ¥{:.2}", result.total_monthly);
        println!("  年领取金额: ¥{:.2}", result.total_yearly);
        println!();

        println!("═══════════════════════════════════════════");
        println!();
    }

    /// 读取用户输入
    pub fn read_input(&self) -> io::Result<String> {
        let mut input = String::new();
        io::stdin().read_line(&mut input)?;
        Ok(input.trim().to_string())
    }

    /// 打印提示信息
    pub fn print_info(&self, info: &str) {
        println!("ℹ️  {}", info);
    }

    /// 打印加载中提示
    pub fn print_loading(&self) {
        print!("正在分析您的输入...");
        io::stdout().flush().unwrap_or_default();
    }

    /// 清除加载提示
    pub fn clear_loading(&self) {
        print!("\r\x1b[2K"); // 清除当前行
        io::stdout().flush().unwrap_or_default();
    }
}

impl Default for TerminalUI {
    fn default() -> Self {
        Self::new()
    }
}
