use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use uuid::Uuid;
use validator::Validate;

use crate::{
    error::ApiError,
    models::task::{CreateTaskRequest, TaskResponse},
    services::task_service,
    state::SharedState,
};

pub async fn create_task(
    State(_state): State<SharedState>,
    Json(payload): Json<CreateTaskRequest>,
) ->Result<(StatusCode, Json<TaskResponse>), ApiError> {
    // Validate input
    payload.validate().map_err(|e| ApiError::ValidationError(e.to_string()))?;

    tracing::info!("Creating task: {}", payload.name);

    let task = task_service::create_task(payload)?;
    let response = TaskResponse::from(task);

    Ok((StatusCode::CREATED, Json(response)))
}

pub async fn get_task(
    State(_state): State<SharedState>,
    Path(id): Path<Uuid>,
) -> Result<Json<TaskResponse>, ApiError> {
    tracing::info!("Getting task: {}", id);

    let task = task_service::get_task(id)?;
    let response = TaskResponse::from(task);

    Ok(Json(response))
}

pub async fn delete_task(
    State(_state): State<SharedState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    tracing::info!("Deleting task: {}", id);

    let _ = task_service::delete_task(id)?;
    
    Ok(StatusCode::OK)
}

pub async fn list_task(
    State(_state): State<SharedState>,
) -> Result<(StatusCode, Json<Vec<TaskResponse>>), ApiError> {
    tracing::info!("Listing task");

    let tasks = task_service::list_task()?;

    Ok((StatusCode::OK, Json(tasks.into_iter().map(TaskResponse::from).collect())))
}