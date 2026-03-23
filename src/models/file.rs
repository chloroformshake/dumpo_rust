use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use time::OffsetDateTime;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct FileRecord {
    pub id: Uuid,
    pub filename: String,
    pub s3_key: String,
    pub size_bytes: i64,
    pub expiry_timestamp: OffsetDateTime,
    pub uploader_ip_hash: String,
    pub country_code: String,
    pub geohash: String,
    pub upload_time: OffsetDateTime,
    pub views: i32,
}
