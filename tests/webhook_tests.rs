use axum::{
    body::Body,
    http::{HeaderValue, StatusCode},
};
use tower::ServiceExt; // for .oneshot

use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};
use hmac::{Hmac, Mac};
use linebot2_rs::config::Config;
use linebot2_rs::line::client::LineClient;
use linebot2_rs::web::{AppState, build_router};
use sha2::Sha256;

#[tokio::test]
async fn webhook_rejects_invalid_signature() {
    let cfg = Config {
        channel_secret: "secret".into(),
        channel_access_token: "token".into(),
        port: 0,
        admin_api_key: None,
    };
    let state = AppState {
        config: cfg.clone(),
        line_client: LineClient::new("token".into()),
        metrics: std::sync::Arc::default(),
    };
    let app = build_router(state);

    let req = axum::http::Request::builder()
        .method("POST")
        .uri("/webhook")
        .header("x-line-signature", "bad")
        .body(Body::from("{}"))
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn webhook_accepts_valid_empty_events() {
    let cfg = Config {
        channel_secret: "secret".into(),
        channel_access_token: "token".into(),
        port: 0,
        admin_api_key: None,
    };
    let state = AppState {
        config: cfg.clone(),
        line_client: LineClient::new("token".into()),
        metrics: std::sync::Arc::default(),
    };
    let app = build_router(state);

    let body = br#"{"events":[],"destination":"Uxxx"}"#;
    type HmacSha256 = Hmac<Sha256>;
    let mut mac = HmacSha256::new_from_slice(cfg.channel_secret.as_bytes()).unwrap();
    mac.update(body);
    let sig = BASE64.encode(mac.finalize().into_bytes());

    let req = axum::http::Request::builder()
        .method("POST")
        .uri("/webhook")
        .header("x-line-signature", HeaderValue::from_str(&sig).unwrap())
        .body(Body::from(body.to_vec()))
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
}
