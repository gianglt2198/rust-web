mod config;
mod processor;
mod worker;

use anyhow::{Ok, Result};
use sqlx::PgPool;
use std::sync::Arc;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::{
    config::Config,
    worker::Worker,
};


#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::registry().with(
        tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "task_queue_worker=debug,tower_http=debug".into()),
    ).with(tracing_subscriber::fmt::layer().json()).init();

    tracing::info!("Starting task queue worker...");

    let cfg = Config::from_env()?;

    let db = PgPool::connect(&cfg.database_url).await?;
    tracing::info!("Connected to database");

    let worker = Worker::new(cfg.redis_url.clone(), Arc::new(db), cfg.worker_count)?;

    worker.run().await?;

    Ok(())
}
