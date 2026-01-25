pub mod task_repository;

use async_trait::async_trait;
use uuid::Uuid;
use std::fmt::Debug;

use crate::{
    error::ApiError,
    models::{
        query::TaskQuery,
        task::{CreateTaskRequest, Task},
        PaginatedResponse,
    },
};

/// Task repository trait (interface)
#[async_trait]

pub trait TaskRepository: Send + Sync + Debug  {
    async fn count(&self, query: &TaskQuery) -> Result<i64, ApiError>;
    async fn create(&self, request: CreateTaskRequest) -> Result<Task, ApiError>;
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Task>, ApiError>;
    // async fn find_all(&self) -> Result<Vec<Task>, ApiError>;
    async fn find_with_query(&self, query: TaskQuery) -> Result<PaginatedResponse<Task>, ApiError>;
    async fn update(&self, task: Task) -> Result<Task, ApiError>;
    async fn delete(&self, id: Uuid) -> Result<bool, ApiError>;

    async fn health_check(&self) -> Result<(), ApiError>;
}
