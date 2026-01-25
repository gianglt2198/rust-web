use sqlx::PgPool;
use std::sync::Arc;

use crate::{
    repositories::{task_repository::PgTaskRepository, TaskRepository},
    // services::queue_service::QueueService,
};

/// Application state shared cross handlers
#[derive(Debug, Clone)]
pub struct AppState {
    pub task_repo: Arc<dyn TaskRepository>,
    // pub queue: Arc<QueueService>,
}

impl AppState {
    pub fn new(db: PgPool) -> Self {
        let task_repo = Arc::new(PgTaskRepository::new(db.clone()));
        Self { task_repo,  }
    }
}

// Type alias for convenience
pub type SharedState = Arc<AppState>;
