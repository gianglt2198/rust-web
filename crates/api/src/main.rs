mod config;
mod db;
mod error;
mod middlewares;
mod models;
mod observability;
mod repositories;
mod routes;
mod services;
mod state;

use anyhow::{Ok, Result};
use opentelemetry::trace::TracerProvider;
use tower_http::{
    cors::{Any, CorsLayer},
    trace::TraceLayer,
};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::{middlewares::request_id, observability::tracer};

#[tokio::main]
async fn main() -> Result<()> {
    // Load configuration
    let config = config::Config::from_env()?;

    let tracer_provider = tracer::init_tracer(config.clone());
    let trace = tracer_provider.tracer(config.service_name.clone());
    let tracer_layer = tracing_opentelemetry::layer().with_tracer(trace);

    // Initialzie tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| config.rust_log.clone().into()),
        )
        .with(tracing_subscriber::fmt::layer().json())
        .with(tracer_layer)
        .init();

    tracing::info!("Starting Task Queue API");
    tracing::info!("Configuration: {:?}", config);

    let db_pool = db::create_pool(
        &config.db.url,
        config.db.max_connections,
        config.db.min_connections,
        config.database_acquire_timeout(),
    )
    .await?;

    // Run migrations
    db::run_migrations(&db_pool).await?;

    // let queue = Arc::new(QueueService::new(&config.redis_url)?);
    // tracing::info!("Connected to Redis");

    // Initialize application state
    let state = std::sync::Arc::new(state::AppState::new(db_pool));

    // Configure CORS
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_headers(Any)
        .allow_methods(Any);

    // Build router
    let app = routes::create_router(state)
    .layer(axum::middleware::from_fn(middlewares::tracing::tracing_middleware))
        .layer(axum::middleware::from_fn(request_id::request_id_middleware))
        .layer(cors)
        .layer(TraceLayer::new_for_http().on_request(
            |request: &axum::http::Request<_>, _span: &tracing::Span| {
                tracing::info!(uri=%request.uri(), method=%request.method(), "request received");
            },
        ).on_response(|response: &axum::http::Response<_>, latency: std::time::Duration, _span: &tracing::Span| {
             tracing::info!(status=%response.status(), latency=?latency, "response sent");
        }));

    // Start server
    let listener = tokio::net::TcpListener::bind(&config.addr()).await?;
    tracing::info!("Server listening on {}", config.addr());

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    tracing::info!("Server shut down gracefully");

    Ok(())
}

/// Handle graceful shutdown Ctrl+C
async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("Failed to install Ctrl+C handler")
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("Failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {
            tracing::info!("Received Ctrl+C, shutting down...");
        },
        _ = terminate => {
            tracing::info!("Received terminate signal, shutting down...");
        },
    };
}
