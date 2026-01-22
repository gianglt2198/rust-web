use axum::{http::StatusCode, Json};
use serde_json::{json, Value};

/// Health check endpoint
pub async fn health_check() -> (StatusCode, Json<Value>) {
    tracing::debug!("Health check called");

    (
        StatusCode::OK,
        Json(json!({
            "status": "healthy",
            "service": "task-queue-api",
            "version": env!("CARGO_PKG_VERSION"),
        })),
    )
}