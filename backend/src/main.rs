mod app;
mod config;
mod db;
mod dto;
mod entities;
mod error;
mod handlers;
mod migration;
mod services;

use anyhow::Context;
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    init_tracing();

    let config = config::AppConfig::from_env()?;
    let app = app::build(&config)
        .await
        .context("failed to initialize application state")?;

    let listener = TcpListener::bind(&config.bind_address)
        .await
        .with_context(|| format!("failed to bind {}", config.bind_address))?;

    tracing::info!("backend listening on http://{}", config.bind_address);
    axum::serve(listener, app)
        .await
        .context("axum server exited unexpectedly")
}

fn init_tracing() {
    let env_filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("backend=info,tower_http=info"));

    tracing_subscriber::fmt()
        .with_env_filter(env_filter)
        .with_target(false)
        .compact()
        .init();
}
