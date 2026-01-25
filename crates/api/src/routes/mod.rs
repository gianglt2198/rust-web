pub mod health;
pub mod stats;
pub mod tasks;

use crate::state::SharedState;
use axum::{
    routing::{delete, get, patch, post},
    Router,
};

pub fn create_router(state: SharedState) -> Router {
    Router::new()
        // Health checks (no authentication)
        .route("/health/live", get(health::liveness))
        .route("/health/ready", get(health::readiness))
        .route("/health", get(health::health_check))
        .nest("/api/v1", api_v1_routes())
        // .route("/api/v1/stats/queue", get(stats::get_queue_stats))
        .with_state(state)
}

fn api_v1_routes() -> Router<SharedState> {
    Router::new()
        .route("/tasks", get(tasks::query_tasks))
        .route("/tasks", post(tasks::create_task))
        .route("/tasks/:id", get(tasks::get_task))
        .route("/tasks/:id", delete(tasks::delete_task))
        .route("/tasks/:id", patch(tasks::update_task))
}
