use anyhow::Result;
use serde::Deserialize;
use std::env::var;

#[derive(Deserialize, Debug, Clone)]
pub struct Config {
    pub host: String,
    pub port: u16,
    pub rust_log: String,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        dotenvy::dotenv().ok();

        let config = Config {
            host: var("HOST").unwrap_or_else(|_| "127.0.0.1".to_string()),
            port: var("PORT").unwrap_or_else(|_| "3000".to_string()).parse()?,
            rust_log: var("RUST_LOG").unwrap_or_else(|_| "info".to_string()),
        };

        Ok(config)
    }

    pub fn addr(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }
}