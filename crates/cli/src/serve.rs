//! Local HTTP API: `POST /describe` (raw image bytes) and `GET /health`.

use std::sync::Arc;

use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use serde::Deserialize;
use vision_cactus::CactusBackend;
use vision_core::{Backend, CoreError, Frame};

use crate::config::Config;

struct AppState {
    backend: CactusBackend,
    cfg: Config,
}

#[derive(Debug, Deserialize, Default)]
struct DescribeQuery {
    language: Option<String>,
    form: Option<String>,
}

pub async fn run(port: u16, cfg: Config, backend: CactusBackend) -> Result<(), CoreError> {
    let state = Arc::new(AppState { backend, cfg });
    let app = Router::new()
        .route("/health", get(health))
        .route("/describe", post(describe))
        .with_state(state);

    let addr = std::net::SocketAddr::from(([127, 0, 0, 1], port));
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .map_err(|e| CoreError::Other(format!("cannot bind {addr}: {e}")))?;
    println!("aivision API listening on http://{addr}  (POST /describe, GET /health)");
    axum::serve(listener, app)
        .await
        .map_err(|e| CoreError::Other(e.to_string()))
}

async fn health(State(st): State<Arc<AppState>>) -> impl IntoResponse {
    Json(serde_json::json!({
        "ok": true,
        "backend": st.backend.name(),
        "engine": st.backend.engine_version(),
    }))
}

async fn describe(
    State(st): State<Arc<AppState>>,
    Query(q): Query<DescribeQuery>,
    body: axum::body::Bytes,
) -> Response {
    let form = match q.form.as_deref() {
        None => None,
        Some(s) => match serde_json::from_str(s) {
            Ok(v) => Some(v),
            Err(e) => return (StatusCode::BAD_REQUEST, format!("bad form JSON: {e}")).into_response(),
        },
    };
    let frame = match decode(&body) {
        Ok(f) => f,
        Err(e) => return (StatusCode::BAD_REQUEST, format!("bad image: {e}")).into_response(),
    };
    let opts = crate::build_options(&st.cfg, q.language.as_deref(), form);
    match st.backend.describe(&frame, &opts) {
        Ok(result) => match serde_json::to_value(&result) {
            Ok(v) => (StatusCode::OK, Json(v)).into_response(),
            Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
        },
        Err(e) => (StatusCode::BAD_REQUEST, format!("describe failed: {e}")).into_response(),
    }
}

fn decode(bytes: &[u8]) -> Result<Frame, CoreError> {
    let img = image::load_from_memory(bytes)
        .map_err(|e| CoreError::Image(e.to_string()))?
        .to_rgb8();
    let (w, h) = (img.width(), img.height());
    Frame::new(w, h, img.into_raw())
}
