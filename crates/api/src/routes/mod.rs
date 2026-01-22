pub mod health;
pub mod tasks;

use axum::{
    routing::{get, post, delete},
    Router
};
use crate::state::SharedState;

pub fn create_router(state: SharedState) -> Router {
    Router::new()
    .route("/health", get(health::health_check))
    .nest("/api/v1", api_v1_routes())
    .with_state(state)
}

fn api_v1_routes() -> Router<SharedState> {
    Router::new()
    .route("/tasks", get(tasks::list_task))
    .route("/tasks", post(tasks::create_task))
    .route("/tasks/:id", get(tasks::get_task))
    .route("/tasks/:id", delete(tasks::delete_task))
}