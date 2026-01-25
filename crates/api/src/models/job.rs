// use chrono::{DateTime, Utc};
// use serde::{Deserialize, Serialize};
// use serde_json::Value;
// use uuid::Uuid;

// /// Job that can be queued
// #[derive(Debug, Clone, Deserialize, Serialize)]
// pub struct Job {
//     pub id: Uuid,
//     pub task_id: Uuid,
//     pub job_type: JobType,
//     pub payload: Value,
//     pub max_retries: u32,
//     pub retry_count: u32,
//     pub created_at: DateTime<Utc>,
// }

// #[derive(Debug, Clone, Serialize, Deserialize)]
// #[serde(tag = "type", rename_all = "snake_case")]
// pub enum JobType {
//     ProcessTask,
//     SendNotification { email: String },
//     GenerateReport { format: String },
//     CleanupOldTasks { days: u32 },
// }

// impl Job {
//     pub fn new(task_id: Uuid, job_type: JobType, payload: Value) -> Self {
//         Self {
//             id: Uuid::new_v4(),
//             task_id, 
//             job_type,
//             payload,
//             max_retries: 3,
//             retry_count: 0,
//             created_at: Utc::now(),
//         }
//     }

//     pub fn can_retry(&self) -> bool {
//         self.retry_count < self.max_retries
//     }

//     pub fn increment_retry(&mut self) {
//         self.retry_count += 1;
//     }
// }

// /// Job result after processing
// #[derive(Debug, Clone, Serialize, Deserialize)]
// pub struct JobResult {
//     pub job_id: Uuid,
//     pub success: bool,
//     pub error: Option<String>,
//     pub duration_ms: u64,
//     pub compledted_at: DateTime<Utc>,
// }