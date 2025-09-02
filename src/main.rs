mod config;
mod line;
mod web;

use axum::serve;
use std::net::SocketAddr;
use tokio::net::TcpListener;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // init logging
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let cfg = config::Config::from_env()?;
    let state = web::AppState {
        line_client: line::client::LineClient::new(cfg.channel_access_token.clone()),
        config: cfg.clone(),
        metrics: std::sync::Arc::default(),
    };

    let app = web::build_router(state);

    let addr = SocketAddr::from(([0, 0, 0, 0], cfg.port));
    tracing::info!(%addr, "starting server");
    let listener = TcpListener::bind(addr).await?;
    serve(listener, app).await?;

    Ok(())
}
