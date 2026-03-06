mod cli;
mod error;
mod render;
mod server;
mod template;

use std::sync::Arc;

use clap::Parser;
use notify::Watcher;
use tokio::sync::broadcast;

use crate::cli::Cli;
use crate::server::{AppState, create_router};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    let path = cli.path.canonicalize()?;
    let is_file = path.is_file();

    let (reload_tx, _) = broadcast::channel::<()>(16);
    let tx = reload_tx.clone();
    let mut watcher = notify::recommended_watcher(move |res: Result<notify::Event, _>| {
        if let Ok(event) = res {
            if event.kind.is_modify() || event.kind.is_create() || event.kind.is_remove() {
                let _ = tx.send(());
            }
        }
    })?;

    let watch_path = if is_file {
        path.parent().unwrap_or(&path).to_path_buf()
    } else {
        path.clone()
    };
    watcher.watch(&watch_path, notify::RecursiveMode::Recursive)?;

    let state = Arc::new(AppState {
        base_path: path.clone(),
        is_file,
        reload_tx,
    });

    let app = create_router(state);
    let addr = format!("{}:{}", cli.bind, cli.port);
    let listener = match tokio::net::TcpListener::bind(&addr).await {
        Ok(l) => l,
        Err(_) => {
            let fallback = format!("{}:0", cli.bind);
            tokio::net::TcpListener::bind(&fallback).await?
        }
    };
    let actual_port = listener.local_addr()?.port();

    let url = format!("http://{}:{}", cli.bind, actual_port);
    eprintln!("Serving {} at {}", path.display(), url);

    if !cli.no_browser {
        let _ = open::that(&url);
    }

    axum::serve(listener, app).await?;
    drop(watcher);
    Ok(())
}
