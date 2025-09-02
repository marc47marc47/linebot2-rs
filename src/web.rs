use axum::body::Body;
use axum::{
    Json, Router,
    extract::State,
    http::{HeaderMap, Request, StatusCode, header::HeaderName},
    middleware::{self, Next},
    response::IntoResponse,
    routing::{get, post},
};
use bytes::Bytes;
use serde::Deserialize;
use serde_json::json;
use std::{
    sync::Arc,
    sync::atomic::{AtomicU64, Ordering},
};
use tracing::{info, warn};

use crate::config::Config;
use crate::line::{client::LineClient, models::WebhookRequest, verify::verify_signature};

#[derive(Clone)]
pub struct AppState {
    pub config: Config,
    pub line_client: LineClient,
    pub metrics: Arc<Metrics>,
}

#[derive(Default)]
pub struct Metrics {
    pub requests: AtomicU64,
    pub errors: AtomicU64,
}

pub fn build_router(state: AppState) -> Router {
    Router::new()
        .route("/healthz", get(healthz))
        .route("/webhook", post(webhook))
        .route("/admin/push", post(admin_push))
        .route("/metrics", get(metrics))
        .with_state(state)
        .layer(middleware::from_fn(request_id_mw))
}

async fn healthz() -> impl IntoResponse {
    (StatusCode::OK, Json(json!({"status": "ok"})))
}

async fn webhook(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> impl IntoResponse {
    // metrics
    state.metrics.requests.fetch_add(1, Ordering::Relaxed);

    let sig = headers
        .get("x-line-signature")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");

    let valid = verify_signature(&state.config.channel_secret, &body, sig);
    let rid = headers
        .get("x-request-id")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    if !valid {
        warn!(%rid, "invalid_signature");
        state.metrics.errors.fetch_add(1, Ordering::Relaxed);
        return (StatusCode::UNAUTHORIZED, "invalid signature").into_response();
    }

    let parsed: WebhookRequest = match serde_json::from_slice(&body) {
        Ok(v) => v,
        Err(_) => {
            state.metrics.errors.fetch_add(1, Ordering::Relaxed);
            return (StatusCode::BAD_REQUEST, "invalid json").into_response();
        }
    };

    // Minimal handler: reply text for text message events
    let mut count = 0u32;
    for ev in parsed.events {
        if let crate::line::models::Event::Message(m) = ev
            && let (Some(token), Some(crate::line::models::Message::Text(t))) =
                (m.reply_token.as_deref(), m.message)
            && let Some(text) = t.text.as_deref()
        {
            count += 1;
            info!(%rid, event_type = "message.text", "handle_event");
            let _ = state
                .line_client
                .reply_text(token, &format!("echo: {}", text))
                .await;
        }
    }
    info!(%rid, handled_events = count);
    StatusCode::OK.into_response()
}

#[derive(Deserialize)]
struct PushBody {
    to: String,
    text: String,
}

async fn admin_push(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<PushBody>,
) -> impl IntoResponse {
    state.metrics.requests.fetch_add(1, Ordering::Relaxed);
    let Some(expected) = state.config.admin_api_key.as_deref() else {
        return (StatusCode::NOT_FOUND, "disabled").into_response();
    };
    let provided = headers
        .get("x-api-key")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let rid = headers
        .get("x-request-id")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    if provided != expected {
        state.metrics.errors.fetch_add(1, Ordering::Relaxed);
        warn!(%rid, "invalid_api_key");
        return (StatusCode::UNAUTHORIZED, "invalid api key").into_response();
    }

    match state.line_client.push_text(&body.to, &body.text).await {
        Ok(_) => {
            info!(%rid, to = %body.to, "pushed");
            StatusCode::OK.into_response()
        }
        Err(_) => {
            state.metrics.errors.fetch_add(1, Ordering::Relaxed);
            (StatusCode::BAD_GATEWAY, "push failed").into_response()
        }
    }
}

async fn metrics(State(state): State<AppState>) -> impl IntoResponse {
    let req = state.metrics.requests.load(Ordering::Relaxed);
    let err = state.metrics.errors.load(Ordering::Relaxed);
    (
        StatusCode::OK,
        Json(json!({"requests": req, "errors": err})),
    )
}

async fn request_id_mw(mut req: Request<Body>, next: Next) -> impl IntoResponse {
    let hdr = HeaderName::from_static("x-request-id");
    let rid = req
        .headers()
        .get(&hdr)
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string())
        .unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
    // put into request header if not present
    let _ = req.headers_mut().insert(
        hdr.clone(),
        rid.parse().unwrap_or_else(|_| "invalid".parse().unwrap()),
    );
    let mut resp = next.run(req).await;
    // echo back in response
    let _ = resp.headers_mut().insert(
        hdr,
        rid.parse().unwrap_or_else(|_| "invalid".parse().unwrap()),
    );
    resp
}
