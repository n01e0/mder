use std::path::PathBuf;

use clap::Parser;

#[derive(Parser)]
#[command(version, about = "Offline GitHub Flavored Markdown previewer")]
pub struct Cli {
    #[arg(default_value = ".")]
    pub path: PathBuf,

    #[arg(short, long, default_value_t = 6419)]
    pub port: u16,

    #[arg(long)]
    pub no_browser: bool,

    #[arg(short, long, default_value = "127.0.0.1")]
    pub bind: String,
}
