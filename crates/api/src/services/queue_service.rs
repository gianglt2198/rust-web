// use anyhow::Result;
// use chrono::{DateTime, Utc};
// use deadpool_redis::{Config, Pool, Runtime};
// use redis::AsyncCommands;
// use serde::{Deserialize, Serialize};
// use uuid::Uuid;

// use crate::models::job::Job;

// const QUEUE_KEY: &str = "taskqueue:jobs";
// const PROCESSING_KEY: &str = "taskqueue:processing";
// const DEAD_LETTER_KEY: &str = "taskqueue:failed";


// pub type DebuggedPool = Pool;

// pub struct QueueService {
//     pool: Pool,
// }

// impl QueueService {
//     pub fn new(redis_url: &str) -> Result<Self> {
//         let cfg = Config::from_url(redis_url);
//         let pool = cfg.create_pool(Some(Runtime::Tokio1))?;
//         Ok(Self { pool })
//     }

//     /// Pub job to enqueue
//     pub async fn enqueue(&self, job: Job) -> Result<()> {
//         let mut conn = self.pool.get().await?;

//         let job_bytes = serde_cbor::to_vec(&job)?;

//         // Push to Redis list (LPUSH = left push, RPOP = right pop → FIFO)
//         let () = conn.lpush(QUEUE_KEY, job_bytes).await?;

//         tracing::info!(job_id = %job.id, task_id = %job.task_id, "Job enqueued");

//         Ok(())
//     }

//     pub async fn dequeue(&self, timeout_second: u64) -> Result<Option<Job>> {
//         let mut conn = self.pool.get().await?;

//         // BRPOP = blocking right pop (waits if queue empty)
//         let result: Option<(String, Vec<u8>)> =
//             conn.brpop(QUEUE_KEY, timeout_second as f64).await?;

//         if let Some((_, job_bytes)) = result {
//             let job: Job = serde_cbor::from_slice(&job_bytes)?;

//             self.mark_processing(&job).await?;

//             tracing::info!(job_id = %job.id, "Job dequeue");
//             return Ok(Some(job));
//         }

//         Ok(None)
//     }

//     async fn mark_processing(&self, job: &Job) -> Result<()> {
//         let mut conn = self.pool.get().await?;
//         let job_bytes = serde_cbor::to_vec(&job)?;

//         let score = chrono::Utc::now().timestamp();
//         let () = conn.zadd(PROCESSING_KEY, job_bytes, score).await?;

//         Ok(())
//     }

//     /// Mark job as completed (remove from processing)
//     async fn mark_completed(&self, job_id: Uuid) -> Result<()> {
//         let mut conn = self.pool.get().await?;

//         let processing_jobs: Vec<(Vec<u8>, f64)> =
//             conn.zrange_withscores(PROCESSING_KEY, 0, -1).await?;

//         for (job_bytes, _score) in processing_jobs {
//             if let Ok(job) = serde_cbor::from_slice::<Job>(&job_bytes) {
//                 if job.id == job_id {
//                     let () = conn.zrem(PROCESSING_KEY, job_bytes).await?;
//                     tracing::info!(job_id = %job_id, "Job completed");
//                     break;
//                 }
//             }
//         }

//         Ok(())
//     }

//     /// Move job to dead letter queue
//     async fn move_to_dlq(&self, job: &Job, error: &str) -> Result<()> {
//         let mut conn = self.pool.get().await?;

//         #[derive(Serialize)]
//         struct FailedJob {
//             job: Job,
//             error: String,
//             failed_at: DateTime<Utc>,
//         }

//         let failed_job = FailedJob {
//             job: job.clone(),
//             error: error.to_string(),
//             failed_at: Utc::now(),
//         };

//         let failed_bytes = serde_cbor::to_vec(&failed_job)?;
//         let () = conn.lpush(DEAD_LETTER_KEY, failed_bytes).await?;

//         tracing::error!(job_id = %job.id, "Job moved to dead letter queue");
//         Ok(())
//     }

//     /// Retry job (re-enqueue with incremented retry count)
//     pub async fn retry_job(&self, mut job: Job) -> Result<()> {
//         job.increment_retry();

//         if job.can_retry() {
//             tracing::warn!(job_id = %job.id, retry_count = %job.retry_count, "Retrying job");
//             self.enqueue(job).await?;
//         } else {
//             self.move_to_dlq(&job, "Max retries exceeded").await?;
//         }

//         Ok(())
//     }

//     /// Get queue stats
//     pub async fn get_stats(&self) -> Result<QueueStats> {
//         let mut conn = self.pool.get().await?;

//         let pending: usize = conn.llen(QUEUE_KEY).await?;
//         let processing: usize = conn.zcard(PROCESSING_KEY).await?;
//         let failed: usize = conn.llen(DEAD_LETTER_KEY).await?;

//         Ok(QueueStats {
//             pending,
//             processing,
//             failed,
//         })
//     }

//     /// Health check - ping Redis
//     pub async fn health_check(&self) -> Result<()> {
//         let mut conn = self.pool.get().await?;
//         redis::cmd("PING")
//             .query_async::<_, String>(&mut *conn)
//             .await?;
//         Ok(())
//     }
// }

// #[derive(Debug, Serialize, Deserialize)]
// pub struct QueueStats {
//     pub pending: usize,
//     pub processing: usize,
//     pub failed: usize,
// }
