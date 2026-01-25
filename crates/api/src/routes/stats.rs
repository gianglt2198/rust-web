// use axum::{extract::State, Json};
// use serde::Serialize;

// use crate::{error::ApiError, state::SharedState};

// #[derive(Serialize)]
// pub struct QueueStatsResponse {
//     pub pending: usize,
//     pub processing: usize,
//     pub failed: usize,
// }

// pub async fn get_queue_stats(
//     State(state): State<SharedState>,
// ) -> Result<Json<QueueStatsResponse>, ApiError> {
//     let stats = state
//         .queue
//         .get_stats()
//         .await
//         .map_err(|_| ApiError::InternalError)?;

//     Ok(Json(QueueStatsResponse {
//         pending: stats.pending,
//         processing: stats.processing,
//         failed: stats.failed,
//     }))
// }