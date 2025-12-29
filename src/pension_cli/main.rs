//! 交互式养老金计算器 CLI 主入口

mod calculator;
mod llm;
mod models;
mod session;
mod state_machine;
mod ui;

use anyhow::Result;
use clap::Parser;
use std::io::Write;

use llm::client::LLMClient;
use session::SessionManager;
use state_machine::{ConversationState, TransitionResult};
use ui::terminal::TerminalUI;

/// 交互式养老金计算器
#[derive(Debug, Parser)]
#[command(name = "pension-cli")]
#[command(about = "交互式养老金计算器", long_about = None)]
#[command(version)]
struct Cli {
    /// 启用详细输出
    #[arg(short, long)]
    verbose: bool,

    /// 指定当地平均工资（元）
    #[arg(short, long)]
    local_avg_wage: Option<f64>,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    // 检查 API Key
    let api_key_set = std::env::var("ZHIPU_API_KEY").is_ok();
    if !api_key_set {
        eprintln!("错误: 环境变量 ZHIPU_API_KEY 未设置");
        eprintln!();
        eprintln!("请先设置环境变量：");
        eprintln!("  Windows CMD:   set ZHIPU_API_KEY=your_key_here");
        eprintln!("  Windows PowerShell: $env:ZHIPU_API_KEY=\"your_key_here\"");
        eprintln!("  Linux/Mac:     export ZHIPU_API_KEY=your_key_here");
        eprintln!();
        eprintln!("获取 API Key: https://open.bigmodel.cn/");
        return Ok(());
    }

    // 初始化组件
    let ui = TerminalUI::new();
    let llm_client = LLMClient::new()?;
    let mut session_manager = SessionManager::new(cli.local_avg_wage);

    // 开始交互循环
    ui.print_welcome();

    loop {
        let session = session_manager.get_current_session();
        let question = session.get_current_question();

        // 特殊处理初始状态
        if session.state == ConversationState::Welcome {
            ui.print_info(&question);
            session_manager.transition_to(ConversationState::AskingContributionYears);
            continue;
        }

        ui.print_question(&question);

        let user_input = ui.read_input()?;

        // 处理退出命令
        if matches!(user_input.to_lowercase().as_str(), "quit" | "exit" | "q") {
            println!();
            println!("感谢使用，再见！");
            break;
        }

        // 调用 LLM 解析输入
        ui.print_loading();
        let context = format!("{:?}", session.params);
        let parse_result = llm_client
            .parse_input(&user_input, session.state, &context)
            .await;
        ui.clear_loading();

        match parse_result {
            Ok(parsed) => {
                match session_manager.process_with_llm(&parsed) {
                    TransitionResult::NextQuestion(msg) => {
                        if !msg.is_empty() {
                            println!("\n{}", msg);
                        }
                    }
                    TransitionResult::ShowResult(result) => {
                        ui.print_result(&result);

                        // 询问是否继续
                        print!("\n是否重新计算？(y/n): ");
                        std::io::stdout().flush()?;
                        let again = ui.read_input()?;

                        if matches!(again.to_lowercase().as_str(), "y" | "yes" | "是") {
                            session_manager.reset();
                        } else {
                            break;
                        }
                    }
                    TransitionResult::Error(err) => {
                        ui.print_error(&err);
                    }
                    TransitionResult::Finished => {
                        break;
                    }
                }
            }
            Err(e) => {
                ui.print_error(&format!("解析失败: {}", e));
                println!("提示: 请尝试用更简洁的方式描述，如：\"30年\" 或 \"8000元\"");
            }
        }
    }

    Ok(())
}
