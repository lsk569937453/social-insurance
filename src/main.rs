mod app;
mod common;
mod config;
mod error;
mod logger;

use crate::app::run::main_with_error;

#[macro_use]
extern crate tracing;

#[tokio::main]
async fn main() {
    if let Err(e) = main_with_error().await {
        error!("{}", e);
    }
}
