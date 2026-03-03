use std::convert::Infallible;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::sse::{Event, Sse};
use axum::response::{Html, IntoResponse, Response};
use futures_util::stream::unfold;
use tokio::sync::broadcast;

use crate::error::MderError;
use crate::render::render_markdown;
use crate::template::{wrap_directory_html, wrap_html};

pub struct AppState {
    pub base_path: PathBuf,
    pub is_file: bool,
    pub reload_tx: broadcast::Sender<()>,
}

impl IntoResponse for MderError {
    fn into_response(self) -> Response {
        let status = match &self {
            MderError::PathNotFound(_) => StatusCode::NOT_FOUND,
            MderError::PathTraversal(_) => StatusCode::FORBIDDEN,
            MderError::Io(_) => StatusCode::INTERNAL_SERVER_ERROR,
        };
        (status, self.to_string()).into_response()
    }
}

pub fn create_router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/__mder/events", axum::routing::get(handle_sse))
        .route("/", axum::routing::get(handle_root))
        .route("/{*path}", axum::routing::get(handle_path))
        .with_state(state)
}

async fn handle_sse(
    State(state): State<Arc<AppState>>,
) -> Sse<impl futures_util::Stream<Item = Result<Event, Infallible>>> {
    let rx = state.reload_tx.subscribe();
    let stream = unfold(rx, |mut rx| async move {
        loop {
            match rx.recv().await {
                Ok(()) => {
                    return Some((Ok(Event::default().event("reload").data("reload")), rx));
                }
                Err(broadcast::error::RecvError::Lagged(_)) => continue,
                Err(broadcast::error::RecvError::Closed) => return None,
            }
        }
    });
    Sse::new(stream).keep_alive(
        axum::response::sse::KeepAlive::new()
            .interval(Duration::from_secs(15))
            .text("keep-alive"),
    )
}

async fn handle_root(State(state): State<Arc<AppState>>) -> Result<Html<String>, MderError> {
    if state.is_file {
        serve_file(&state.base_path).await
    } else {
        serve_directory(&state.base_path, &state.base_path).await
    }
}

async fn handle_path(
    State(state): State<Arc<AppState>>,
    axum::extract::Path(path): axum::extract::Path<String>,
) -> Result<Html<String>, MderError> {
    if state.is_file {
        return Err(MderError::PathNotFound(PathBuf::from(path)));
    }

    let target = state.base_path.join(&path);
    let canonical = target
        .canonicalize()
        .map_err(|_| MderError::PathNotFound(target.clone()))?;
    let base_canonical = state
        .base_path
        .canonicalize()
        .map_err(|_| MderError::PathNotFound(state.base_path.clone()))?;

    if !canonical.starts_with(&base_canonical) {
        return Err(MderError::PathTraversal(target));
    }

    if canonical.is_file() {
        serve_file(&canonical).await
    } else if canonical.is_dir() {
        serve_directory(&canonical, &base_canonical).await
    } else {
        Err(MderError::PathNotFound(target))
    }
}

async fn serve_file(path: &Path) -> Result<Html<String>, MderError> {
    let content = tokio::fs::read_to_string(path).await?;
    let title = path.file_name().unwrap_or_default().to_string_lossy();
    let html = render_markdown(&content);
    Ok(Html(wrap_html(&title, &html)))
}

async fn serve_directory(dir: &Path, base: &Path) -> Result<Html<String>, MderError> {
    let mut entries = Vec::new();
    let mut read_dir = tokio::fs::read_dir(dir).await?;

    while let Some(entry) = read_dir.next_entry().await? {
        let path = entry.path();
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();

        if name.starts_with('.') {
            continue;
        }

        let is_dir = path.is_dir();
        if is_dir || name.ends_with(".md") || name.ends_with(".markdown") {
            let relative = path.strip_prefix(base).unwrap_or(&path);
            entries.push((name, format!("/{}", relative.display()), is_dir));
        }
    }
    entries.sort_by(|a, b| match (a.2, b.2) {
        (true, false) => std::cmp::Ordering::Less,
        (false, true) => std::cmp::Ordering::Greater,
        _ => a.0.cmp(&b.0),
    });

    let readme_html = if let Ok(readme) = tokio::fs::read_to_string(dir.join("README.md")).await {
        Some(render_markdown(&readme))
    } else {
        None
    };

    let dir_name = dir.file_name().unwrap_or_default().to_string_lossy();
    Ok(Html(wrap_directory_html(
        &dir_name,
        &entries,
        readme_html.as_deref(),
    )))
}
