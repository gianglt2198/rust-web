use uuid::Uuid;

use crate::{
    error::ApiError,
    models::{
        // job::{Job, JobType},
        query::TaskQuery,
        task::{CreateTaskRequest, Task, UpdateTaskRequest},
        PaginatedResponse,
    },
    repositories::TaskRepository,
    // services::queue_service::QueueService,
};

#[tracing::instrument(name = "create_task", fields(component = "service"))]
pub async fn create_task(
    repo: &dyn TaskRepository,
    // queue: &QueueService,
    request: CreateTaskRequest,
) -> Result<Task, ApiError> {
    let task = repo.create(request).await?;

    // Enqueue background job
    // let job = Job::new(
    //     task.id,
    //     JobType::ProcessTask,
    //     serde_json::json!({
    //         "task_id": task.id,
    //         "name": task.name,
    //     }),
    // );

    // queue.enqueue(job).await.map_err(|e| {
    //     tracing::error!("Failed to enqueue job: {:?}", e);
    //     ApiError::InternalError
    // })?;

    Ok(task)
}

#[tracing::instrument(name = "get_task", fields(component = "service"))]
pub async fn get_task(repo: &dyn TaskRepository, id: Uuid) -> Result<Task, ApiError> {
    repo.find_by_id(id)
        .await?
        .ok_or_else(|| ApiError::NotFound(format!("Task {} not found", id)))
}

#[tracing::instrument(name = "delete_task", fields(component = "service"))]
pub async fn delete_task(repo: &dyn TaskRepository, id: Uuid) -> Result<(), ApiError> {
    let deleted = repo.delete(id).await?;
    if !deleted {
        return Err(ApiError::NotFound(format!("Task {} not found", id)));
    }
    Ok(())
}

// pub async fn list_task(repo: &dyn TaskRepository) -> Result<Vec<Task>, ApiError> {
//     repo.find_all().await
// }

#[tracing::instrument(name = "query_tasks", fields(component = "service"))]
pub async fn query_tasks(
    repo: &dyn TaskRepository,
    query: TaskQuery,
) -> Result<PaginatedResponse<Task>, ApiError> {
    repo.find_with_query(query).await
}

#[tracing::instrument(name = "update_task", fields(component = "service"))]
pub async fn update_task(
    repo: &dyn TaskRepository,
    id: Uuid,
    update: UpdateTaskRequest,
) -> Result<Task, ApiError> {
    let mut task = repo
        .find_by_id(id)
        .await?
        .ok_or_else(|| ApiError::NotFound(format!("Task {} not found", id)))?;

    // Update fields
    if let Some(status) = update.status {
        task.status = status;
    }
    if let Some(priority) = update.priority {
        task.priority = priority;
    }
    // Save to database
    repo.update(task).await
}
