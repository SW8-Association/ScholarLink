//! `mock-camdx`: simulated CamDX security server, ministry services and
//! CamDigiKey on port 3001 (see `.env.example`).

use std::sync::Arc;

use anyhow::Context;
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

use mock_camdx::{AppState, MockConfig, Seed, router};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("info,mock_camdx=debug,tower_http=info")),
        )
        .init();

    let config = MockConfig::from_env().map_err(anyhow::Error::msg)?;
    let seed = Seed::load(config.seed_path.as_deref()).context("loading seed/personas.json")?;
    let addr = ("0.0.0.0", config.port);
    tracing::info!(
        port = config.port,
        personas = seed.personas.len(),
        latency_ms = ?config.latency_ms,
        "mock-camdx: CamDX (X-Road) and CamDigiKey simulation"
    );
    let state = Arc::new(AppState::new(config, seed));
    let listener = TcpListener::bind(addr)
        .await
        .context("binding the mock-camdx port")?;
    axum::serve(listener, router(state))
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await
        .context("serving mock-camdx")?;
    Ok(())
}
