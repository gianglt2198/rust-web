mod config;
mod error;
mod models;
mod routes;
mod services;
mod state;

use anyhow::{Ok, Result};
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> Result<()> {
    // Load configuration
    let config = config::Config::from_env()?;
    // Initialzie tracing
    tracing_subscriber::registry().with(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| config.rust_log.clone().into())).with(tracing_subscriber::fmt::layer()).init();

    tracing::info!("Starting Task Queue API");
    tracing::info!("Configuration: {:?}", config);

    // Initialize application state
    let state = std::sync::Arc::new(state::AppState::new());

    // Build router
    let app = routes::create_router(state).layer(TraceLayer::new_for_http());

    // Start server 
    let listener = tokio::net::TcpListener::bind(&config.addr()).await?;
    tracing::info!("Server listening on {}", config.addr());

    axum::serve(listener, app).await?;

    Ok(())
}
