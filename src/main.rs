mod cli;
mod error;
mod render;
mod server;
mod template;

use std::sync::Arc;

use clap::Parser;

use crate::cli::Cli;
use crate::server::{AppState, create_router};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    let path = cli.path.canonicalize()?;
    let is_file = path.is_file();

    let state = Arc::new(AppState {
        base_path: path.clone(),
        is_file,
    });

    let app = create_router(state);
    let addr = format!("{}:{}", cli.bind, cli.port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;

    let url = format!("http://{}:{}", cli.bind, cli.port);
    eprintln!("Serving {} at {}", path.display(), url);

    if !cli.no_browser {
        let _ = open::that(&url);
    }

    axum::serve(listener, app).await?;
    Ok(())
}
