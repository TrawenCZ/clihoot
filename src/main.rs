use crate::app::App;
use clap::Parser;
use cli::Cli;
use color_eyre::Result;
use dotenv::dotenv;

mod action;
mod app;
mod cli;
mod components;
mod config;
mod errors;
mod examples;
mod logging;
mod net;
mod structs;
mod styles;
mod traits;
mod tui;
mod utils;

#[tokio::main]
async fn main() -> Result<()> {
    dotenv().ok();
    crate::errors::init()?;
    crate::logging::init()?;

    let args = Cli::parse();
    let mut app = App::new(args.tick_rate, args.frame_rate)?;
    app.run().await?;
    Ok(())
}
