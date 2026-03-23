use std::sync::Arc;

use sqlx::PgPool;

use crate::{config::AppConfig, storage::db};

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<AppConfig>,
    pub db: PgPool,
}

impl AppState {
    pub async fn new(config: AppConfig) -> anyhow::Result<Self> {
        let db = db::create_pool(&config.database).await?;

        Ok(Self {
            config: Arc::new(config),
            db,
        })
    }
}
