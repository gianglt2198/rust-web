use anyhow::Result;
use serde::Deserialize;
use std::env::var;
use std::time::Duration;

#[derive(Deserialize, Debug, Clone)]
pub struct Config {
    pub service_name: String,
    pub _environment: String,
    pub host: String,
    pub port: u16,
    pub rust_log: String,
    pub db: DatabaseConfig,
    pub _redis_url: String,
}

#[derive(Deserialize, Debug, Clone)]

pub struct DatabaseConfig {
    pub url: String,
    pub max_connections: u32,
    pub min_connections: u32,
    pub acquire_timeout_seconds: u64,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        dotenvy::dotenv().ok();

        let config = Config {
            service_name: var("SERVICE_NAME").unwrap_or_else(|_| "task_queue_server".to_string()),
            _environment: var("ENV").unwrap_or_else(|_| "development".to_string()),
            host: var("HOST").unwrap_or_else(|_| "127.0.0.1".to_string()),
            port: var("PORT").unwrap_or_else(|_| "3000".to_string()).parse()?,
            rust_log: var("RUST_LOG").unwrap_or_else(|_| "info".to_string()),
            db: DatabaseConfig {
                url: var("DATABASE_URL")?,
                max_connections: var("DATABASE_MAX_CONNECTIONS")
                    .unwrap_or_else(|_| "5".to_string())
                    .parse()?,
                min_connections: var("DATABASE_MIN_CONNECTIONS")
                    .unwrap_or_else(|_| "1".to_string())
                    .parse()?,
                acquire_timeout_seconds: var("DATABASE_ACQUIRE_TIMEOUT_SECONDS")
                    .unwrap_or_else(|_| "30".to_string())
                    .parse()?,
            },
            _redis_url: var("REDIS_URL").unwrap_or_else(|_| "redis://localhost:6379".to_string()),
        };

        Ok(config)
    }

    pub fn addr(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }

    pub fn database_acquire_timeout(&self) -> Duration {
        Duration::from_secs(self.db.acquire_timeout_seconds)
    }
}
