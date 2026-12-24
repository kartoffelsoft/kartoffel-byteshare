mod app;
mod log;
mod storage;

use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Subcommand)]
pub enum Command {
    Send {
        #[arg(long, value_name = "TARGET")]
        to: Option<String>,

        #[arg(value_name = "PATH", required_unless_present = "text", num_args = 1..)]
        paths: Vec<PathBuf>,
    },
}

#[derive(Parser)]
#[command(name = "byte-share-cli", version, about, after_help = HELP_SECTIONS)]
pub struct Args {
    #[arg(long, env = "BYTESHARE_ID")]
    pub id: Option<u32>,

    #[arg(long, env = "BYTESHARE_ALIAS")]
    pub alias: Option<String>,

    #[arg(long, env = "BYTESHARE_HTTP_PORT")]
    pub http_port: Option<u16>,

    #[arg(long, env = "BYTESHARE_DISCOVERY_PORT")]
    pub discovery_port: Option<u16>,

    #[arg(long, env = "BYTESHARE_DESTINATION")]
    pub destination: Option<PathBuf>,

    #[command(subcommand)]
    pub command: Option<Command>,
}

const HELP_SECTIONS: &str = "";

fn main() -> anyhow::Result<()> {
    log::new()?;
    tracing::info!("Start byteshare-cli...");

    let args = Args::parse();
    tokio::runtime::Runtime::new()?.block_on(app::run(args))
}
