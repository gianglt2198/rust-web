use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use uuid::Uuid;
use validator::Validate;
use tracing::instrument;

use crate::{
    error::ApiError,
    models::{
        query::TaskQuery,
        task::{CreateTaskRequest, TaskResponse, UpdateTaskRequest},
        PaginatedResponse,
    },
    services::task_service,
    state::SharedState,
};

#[instrument(name="create_task")]
pub async fn create_task(
    State(state): State<SharedState>,
    Json(payload): Json<CreateTaskRequest>,
) -> Result<(StatusCode, Json<TaskResponse>), ApiError> {
    // Validate input
    payload
        .validate()
        .map_err(|e| ApiError::ValidationError(e.to_string()))?;

    tracing::info!("Creating task: {}", payload.name);

    let task = task_service::create_task(state.task_repo.as_ref(), payload).await?;
    let response = TaskResponse::from(task);

    Ok((StatusCode::CREATED, Json(response)))
}

#[instrument(name="get_task")]
pub async fn get_task(
    State(state): State<SharedState>,
    Path(id): Path<Uuid>,
) -> Result<Json<TaskResponse>, ApiError> {
    tracing::info!("Getting task: {}", id);

    let task = task_service::get_task(state.task_repo.as_ref(), id).await?;
    let response = TaskResponse::from(task);

    Ok(Json(response))
}

#[instrument(name="delete_task")]
pub async fn delete_task(
    State(state): State<SharedState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    tracing::info!("Deleting task: {}", id);

    task_service::delete_task(state.task_repo.as_ref(), id).await?;

    Ok(StatusCode::NO_CONTENT)
}

// pub async fn list_task(
//     State(state): State<SharedState>,
// ) -> Result<Json<Vec<TaskResponse>>, ApiError> {
//     tracing::info!("Listing tasks");

//     let tasks = task_service::list_task(state.task_repo.as_ref()).await?;

//     Ok(Json(tasks.into_iter().map(TaskResponse::from).collect()))
// }

#[instrument(name="query_tasks")]
pub async fn query_tasks(
    State(state): State<SharedState>,
    Query(query): Query<TaskQuery>,
) -> Result<Json<PaginatedResponse<TaskResponse>>, ApiError> {
    query
        .validate()
        .map_err(|e| ApiError::ValidationError(e.to_string()))?;

    tracing::info!(
        "Querying tasks: status={:?}, priority={:?}, limit={:?}, offset={:?}",
        query.status,
        query.priority,
        query.limit,
        query.offset
    );

    let result = task_service::query_tasks(state.task_repo.as_ref(), query).await?;

    let response = PaginatedResponse {
        data: result.data.into_iter().map(TaskResponse::from).collect(),
        meta: result.meta,
    };

    Ok(Json(response))
}

#[instrument(name="update_task")]
pub async fn update_task(
    State(state): State<SharedState>,
    Path(id): Path<Uuid>,
    Json(update): Json<UpdateTaskRequest>,
) -> Result<Json<TaskResponse>, ApiError> {
    tracing::info!("Update task: {}", id);

    let task = task_service::update_task(state.task_repo.as_ref(), id, update).await?;

    Ok(Json(TaskResponse::from(task)))
}
