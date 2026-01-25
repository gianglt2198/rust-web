use anyhow::{Context, Result};
use async_trait::async_trait;
use chrono::Utc;
use serde_json::Value;
use sqlx::PgPool;
use std::sync::Arc;
use uuid::Uuid;

// Re-use Job types from API crate
// Note: You'll need to make these types shared (move to a common crate or re-define)
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Job {
    pub id: Uuid,
    pub task_id: Uuid,
    pub job_type: JobType,
    pub payload: Value,
    pub max_retries: u32,
    pub retry_count: u32,
    pub created_at: chrono::DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum JobType {
    ProcessTask,
    SendNotification { email: String },
    GenerateReport { format: String },
    CleanupOldTasks { days: u32 },
}

impl Job {
    pub fn can_retry(&self) -> bool {
        self.retry_count < self.max_retries
    }

    pub fn increment_retry(&mut self) {
        self.retry_count += 1;
    }
}

#[async_trait]
pub trait JobProcessor: Send + Sync {
    async fn process(&self, job: &Job) -> Result<()>;
}

pub struct TaskProcessor {
    db: Arc<PgPool>,
}

impl TaskProcessor {
    pub fn new(db: Arc<PgPool>) -> Self {
        Self { db }
    }

    async fn process_task(&self, task_id: Uuid) -> Result<()> {
        tracing::info!(task_id = %task_id, "Processing Task....");

        // anyhow::bail!("Random failure for testing");
        // if rand::random::<f32>() < 0.3 {
        //     // 30% failure rate
        //     anyhow::bail!("Random failure for testing");
        // }

        let _ = sqlx::query!(
            r#"
            UPDATE tasks 
            SET status = 'processing',
                updated_at = NOW()
            WHERE id = $1 
            "#,
            task_id
        )
        .execute(self.db.as_ref())
        .await
        .context("Failed to update task into processing")?;

        // Simulate work
        tokio::time::sleep(tokio::time::Duration::from_secs(10)).await;

        // Update to completed
        sqlx::query!(
            r#"
            UPDATE tasks
            SET status = 'completed',
                updated_at = NOW(),
                completed_at = NOW()
            WHERE id = $1
            "#,
            task_id
        )
        .execute(self.db.as_ref())
        .await
        .context("Failed to update task status to completed")?;

        tracing::info!(task_id = %task_id, "Task completed");
        Ok(())
    }

    /// Send notification
    async fn send_notification(&self, email: &str, _payload: &Value) -> Result<()> {
        tracing::info!(email = email, "Sending notification");

        // Simulate sending email
        tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;

        tracing::info!(email = email, "Notification sent");
        Ok(())
    }

    /// Generate report
    async fn generate_report(&self, format: &str, _payload: &Value) -> Result<()> {
        tracing::info!(format = format, "Generating report");

        // Simulate report generation
        tokio::time::sleep(tokio::time::Duration::from_secs(3)).await;

        tracing::info!(format = format, "Report generated");
        Ok(())
    }

    /// Cleanup old tasks
    async fn cleanup_old_tasks(&self, days: u32) -> Result<()> {
        tracing::info!(days = days, "Cleaning up old tasks");

        let deleted = sqlx::query!(
            r#"
            DELETE FROM tasks
            WHERE status = 'completed'
              AND completed_at < NOW() - INTERVAL '1 day' * $1
            "#,
            days as i32
        )
        .execute(self.db.as_ref())
        .await
        .context("Failed to cleanup old tasks")?;

        tracing::info!(
            days = days,
            count = deleted.rows_affected(),
            "Cleanup completed"
        );

        Ok(())
    }
}

#[async_trait]
impl JobProcessor for TaskProcessor {
    async fn process(&self, job: &Job) -> Result<()> {
        tracing::info!(
            job_id = %job.id,
            task_id = %job.task_id,
            job_type = ?job.job_type,
            retry_count = job.retry_count,
            "Processing job"
        );

        let start = std::time::Instant::now();
        let result = match &job.job_type {
            JobType::ProcessTask => self.process_task(job.task_id.clone()).await,
            JobType::SendNotification { email } => {
                self.send_notification(email, &job.payload).await
            }
            JobType::GenerateReport { format } => self.generate_report(format, &job.payload).await,
            JobType::CleanupOldTasks { days } => self.cleanup_old_tasks(*days).await,
        };

        let duration = start.elapsed();

        match result {
            Ok(_) => {
                tracing::info!(job_id = %job.id, duration_ms = duration.as_millis(), "Job completed successfully");
                Ok(())
            }
            Err(e) => {
                tracing::error!(
                    job_id = %job.id,
                    error = %e,
                    duration_ms = duration.as_millis(),
                    "Job failed"
                );
                Err(e)
            }
        }
    }
}
