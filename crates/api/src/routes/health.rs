use axum::{extract::State, http::StatusCode, Json};
use serde::Serialize;
use serde_json::{json, Value};

use crate::{error::ApiError, state::SharedState};

#[derive(Debug, Serialize)]
pub struct HealthResponse {
    pub status: String,
    pub version: String,
    pub checks: HealthChecks,
}

#[derive(Debug, Serialize)]
pub struct HealthChecks {
    pub database: CheckStatus,
    // pub redis: CheckStatus,
}

#[derive(Debug, Serialize)]
pub struct CheckStatus {
    pub status: String,
    pub message: Option<String>,
    pub response_time_ms: u64,
}

/// Liveness probe - is the service running?
pub async fn liveness() -> StatusCode {
    StatusCode::OK
}

/// Readiness probe - is the service ready to accept traffic?
pub async fn readiness(State(state): State<SharedState>) -> Result<Json<HealthResponse>, ApiError> {
    let start = std::time::Instant::now();

    // Check database
    let db_check = check_database(state.task_repo.as_ref()).await;

    // Check redis
    // let redis_check = check_redis(state.queue.as_ref()).await;

    let duration = start.elapsed();

    // Determine overall status
    let overall_status = if db_check.status == "healthy" {
        "healthy"
    } else {
        "unhealthy"
    };

    let response = HealthResponse {
        status: overall_status.to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        checks: HealthChecks {
            database: db_check,
            // redis: redis_check,
        },
    };

    if overall_status == "unhealthy" {
        tracing::error!(
            duration_ms = duration.as_millis(),
            "Health check failed: {:?}",
            response
        );
        return Err(ApiError::ServiceUnavailable);
    }

    tracing::debug!(duration_ms = duration.as_millis(), "Health check passed");

    Ok(Json(response))
}

async fn check_database(repo: &dyn crate::repositories::TaskRepository) -> CheckStatus {
    let start = std::time::Instant::now();

    // Try a simple query
    match tokio::time::timeout(std::time::Duration::from_secs(2), repo.health_check()).await {
        Ok(Ok(_)) => CheckStatus {
            status: "healthy".to_string(),
            message: None,
            response_time_ms: start.elapsed().as_millis() as u64,
        },
        Ok(Err(e)) => CheckStatus {
            status: "unhealthy".to_string(),
            message: Some(format!("Database error: {}", e)),
            response_time_ms: start.elapsed().as_millis() as u64,
        },
        Err(_) => CheckStatus {
            status: "unhealthy".to_string(),
            message: Some("Database timeout".to_string()),
            response_time_ms: 2000,
        },
    }
}

// async fn check_redis(queue: &crate::services::queue_service::QueueService) -> CheckStatus {
//     let start = std::time::Instant::now();

//     match tokio::time::timeout(std::time::Duration::from_secs(2), queue.health_check()).await {
//         Ok(Ok(_)) => CheckStatus {
//             status: "healthy".to_string(),
//             message: None,
//             response_time_ms: start.elapsed().as_millis() as u64,
//         },
//         Ok(Err(e)) => CheckStatus {
//             status: "unhealthy".to_string(),
//             message: Some(format!("Redis error: {}", e)),
//             response_time_ms: start.elapsed().as_millis() as u64,
//         },
//         Err(_) => CheckStatus {
//             status: "unhealthy".to_string(),
//             message: Some("Redis timeout".to_string()),
//             response_time_ms: 2000,
//         },
//     }
// }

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
