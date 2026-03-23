use figment::{Figment, providers::{Env, Serialized}};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub server: ServerConfig,
    pub database: DatabaseConfig,
    pub s3: S3Config,
    pub upload: UploadConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    /// Comma-separated list of allowed origins for CORS.
    pub cors_allow_origins: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseConfig {
    pub url: String,
    pub max_connections: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct S3Config {
    pub bucket: String,
    pub region: String,
    /// Optional custom endpoint for MinIO/R2.
    pub endpoint: Option<String>,
    pub presign_expiry_seconds: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UploadConfig {
    pub max_size_bytes: u64,
    pub ttl_hours: i64,
}

impl AppConfig {
    pub fn load() -> anyhow::Result<Self> {
        let defaults = AppConfig {
            server: ServerConfig {
                host: "0.0.0.0".to_string(),
                port: 3000,
                cors_allow_origins: "*".to_string(),
            },
            database: DatabaseConfig {
                url: "postgres://postgres:postgres@localhost:5432/geodrop".to_string(),
                max_connections: 10,
            },
            s3: S3Config {
                bucket: "geodrop".to_string(),
                region: "us-east-1".to_string(),
                endpoint: None,
                presign_expiry_seconds: 900,
            },
            upload: UploadConfig {
                max_size_bytes: 100 * 1024 * 1024,
                ttl_hours: 6,
            },
        };

        let cfg: AppConfig = Figment::from(Serialized::defaults(defaults))
            // Environment variables prefixed with GEODROP_, using __ for nesting
            // Example: GEODROP_SERVER__PORT=3000
            .merge(Env::prefixed("GEODROP_").split("__"))
            .extract()?;

        Ok(cfg)
    }
}
