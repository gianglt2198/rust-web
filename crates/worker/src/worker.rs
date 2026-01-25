use anyhow::Result;
use deadpool_redis::{Config, Pool, Runtime};
use redis::AsyncCommands;
use sqlx::PgPool;
use std::sync::Arc;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

use crate::processor::{Job, JobProcessor, TaskProcessor};

const QUEUE_KEY: &str = "taskqueue:jobs";
const PROCESSING_KEY: &str = "taskqueue:processing";
const DEAD_LETTER_KEY: &str = "taskqueue:failed";

pub struct Worker {
    redis_pool: Pool,
    processor: Arc<dyn JobProcessor>,
    semaphore: Arc<Semaphore>,
}

impl Worker {
    pub fn new(redis_url: String, db: Arc<PgPool>, worker_count: usize) -> Result<Self> {
        let cfg = Config::from_url(redis_url);
        let redis_pool = cfg.create_pool(Some(Runtime::Tokio1))?;

        let processor = Arc::new(TaskProcessor::new(db));
        let semaphore = Arc::new(Semaphore::new(worker_count));

        Ok(Self {
            redis_pool,
            processor,
            semaphore,
        })
    }

    pub async fn run(&self) -> Result<()> {
        let (shutdown_tx, mut shutdown_rx) = tokio::sync::mpsc::channel::<()>(1);

        tokio::spawn(async move {
            tokio::signal::ctrl_c()
                .await
                .expect("Failed to listen ctrl+c");
            tracing::warn!("Shutdown signal received");
            let _ = shutdown_tx.send(()).await;
        });

        let recovery_pool = self.redis_pool.clone();
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(tokio::time::Duration::from_secs(30)).await;

                if let Err(e) = Self::recover_stuck_jobs(&recovery_pool).await {
                    tracing::error!("Job recovery failed: {:?}", e);
                }
            }
        });

        let mut tasks = JoinSet::new();

        loop {
            tokio::select! {
                _ = shutdown_rx.recv() => {
                    tracing::warn!("Shutting down worker ...");
                    break;
                }

                permit = self.semaphore.clone().acquire_owned() => {
                    let permit = permit?;

                    match self.dequeue_job().await {
                        Ok(Some(job)) => {
                            let processor = self.processor.clone();
                            let redis_pool = self.redis_pool.clone();

                            tasks.spawn(async move {
                                let result = processor.process(&job).await;

                                match result {
                                    Ok(_) => {
                                        if let Err(e) = Self::mark_completed(&redis_pool, &job).await {
                                            tracing::error!("Failed to mark job as completed: {:?}", e);
                                        };
                                    },
                                    Err(e) => {
                                               if let Err(e) = Self::handle_failure(&redis_pool, job, e.to_string()).await {
                                            tracing::error!("Failed to handle job failure: {:?}", e);
                                        }
                                    }
                                };

                                drop(permit);
                            });
                        }
                        Ok(None) => {
                            drop(permit);
                            tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
                        },
                        Err(e) => {
                            tracing::error!("Failed to dequeue job: {:?}", e);
                            drop(permit);
                            tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
                        }
                    }
                }
            }
        }

        // Wait for all tasks to complete
        tracing::info!("Waiting for {} running jobs to complete...", tasks.len());
        while let Some(result) = tasks.join_next().await {
            if let Err(e) = result {
                tracing::error!("Task error: {:?}", e);
            }
        }

        Ok(())
    }

    /// Dequeue job from Redis
    async fn dequeue_job(&self) -> Result<Option<Job>> {
        let mut conn = self.redis_pool.get().await?;

        // BRPOP with 1 second timeout
        let result: Option<(String, Vec<u8>)> = conn.brpop(QUEUE_KEY, 1 as f64).await?;

        if let Some((_, job_bytes)) = result {
            let job: Job = serde_cbor::from_slice(&job_bytes)?;

            // Mark as processing
            Self::mark_processing(&self.redis_pool, &job).await?;

            Ok(Some(job))
        } else {
            Ok(None)
        }
    }

    /// Mark job as processing
    async fn mark_processing(pool: &Pool, job: &Job) -> Result<()> {
        let mut conn = pool.get().await?;
        let job_bytes = serde_cbor::to_vec(job)?;

        let score = chrono::Utc::now().timestamp();
        let () = conn.zadd(PROCESSING_KEY, job_bytes, score).await?;

        Ok(())
    }

    /// Mark job as completed
    async fn mark_completed(pool: &Pool, job: &Job) -> Result<()> {
        let mut conn = pool.get().await?;

        // Find and remove from processing set
        let processing_jobs: Vec<(Vec<u8>, f64)> =
            conn.zrange_withscores(PROCESSING_KEY, 0, -1).await?;

        for (job_bytes, _) in processing_jobs {
            if let Ok(processing_job) = serde_cbor::from_slice::<Job>(&job_bytes) {
                if processing_job.id == job.id {
                    let () = conn.zrem(PROCESSING_KEY, job_bytes).await?;
                    break;
                }
            }
        }

        Ok(())
    }

    /// Handle job failure
    async fn handle_failure(pool: &Pool, mut job: Job, error: String) -> Result<()> {
        job.increment_retry();

        // Remove from processing
        Self::mark_completed(pool, &job).await?;

        if job.can_retry() {
            // Calculate exponential backoff delay
            let delay_seconds = 2_u64.pow(job.retry_count);

            tracing::warn!(
                job_id = %job.id,
                retry_count = job.retry_count,
                delay_seconds = delay_seconds,
                "Retrying job with backoff"
            );

            // Re-enqueue after delay
            let pool = pool.clone();
            tokio::spawn(async move {
                tokio::time::sleep(tokio::time::Duration::from_secs(delay_seconds)).await;

                if let Err(e) = Self::enqueue_job(&pool, &job).await {
                    tracing::error!("Failed to re-enqueue job: {:?}", e);
                }
            });
        } else {
            // Move to dead letter queue
            Self::move_to_dlq(pool, &job, &error).await?;
        }

        Ok(())
    }

    /// Enqueue job
    async fn enqueue_job(pool: &Pool, job: &Job) -> Result<()> {
        let mut conn = pool.get().await?;
        let job_bytes = serde_cbor::to_vec(job)?;
        let () = conn.lpush(QUEUE_KEY, job_bytes).await?;
        Ok(())
    }

    /// Move to dead letter queue
    async fn move_to_dlq(pool: &Pool, job: &Job, error: &str) -> Result<()> {
        let mut conn = pool.get().await?;

        #[derive(serde::Serialize)]
        struct FailedJob {
            job: Job,
            error: String,
            failed_at: chrono::DateTime<chrono::Utc>,
        }

        let failed_job = FailedJob {
            job: job.clone(),
            error: error.to_string(),
            failed_at: chrono::Utc::now(),
        };

        let failed_bytes = serde_cbor::to_vec(&failed_job)?;
        let () = conn.lpush(DEAD_LETTER_KEY, failed_bytes).await?;

        tracing::error!(
            job_id = %job.id,
            error = error,
            "Job moved to dead letter queue"
        );

        Ok(())
    }

    /// Recover jobs stuck in processing for too long
    async fn recover_stuck_jobs(pool: &Pool) -> Result<()> {
        let mut conn = pool.get().await?;

        let now = chrono::Utc::now().timestamp();
        let timeout_threshold = now - 300; // 5 minutes

        // Get jobs stuck in processing
        let stuck_jobs: Vec<(Vec<u8>, f64)> = conn
            .zrangebyscore_withscores(PROCESSING_KEY, "-inf", timeout_threshold)
            .await?;

        if stuck_jobs.is_empty() {
            return Ok(());
        }

        tracing::warn!(count = stuck_jobs.len(), "Found stuck jobs, recovering...");

        for (job_bytes, score) in stuck_jobs {
            if let Ok(job) = serde_cbor::from_slice::<Job>(&job_bytes) {
                tracing::warn!(
                    job_id = %job.id,
                    stuck_duration_seconds = now - score as i64,
                    "Recovering stuck job"
                );

                // Remove from processing
                let () = conn.zrem(PROCESSING_KEY, &job_bytes).await?;

                // Re-enqueue (will be retried)
                Self::enqueue_job(pool, &job).await?;
            }
        }

        Ok(())
    }
}
