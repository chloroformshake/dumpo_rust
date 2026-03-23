-- Enable UUID generation
CREATE EXTENSION IF NOT EXISTS "pgcrypto";

CREATE TABLE IF NOT EXISTS files (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    filename TEXT NOT NULL,
    s3_key TEXT NOT NULL,
    size_bytes BIGINT NOT NULL,
    expiry_timestamp TIMESTAMPTZ NOT NULL,
    uploader_ip_hash TEXT NOT NULL,
    country_code VARCHAR(2) NOT NULL,
    geohash VARCHAR(16) NOT NULL,
    upload_time TIMESTAMPTZ NOT NULL DEFAULT now(),
    views INT NOT NULL DEFAULT 0
);

CREATE INDEX IF NOT EXISTS idx_files_expiry_timestamp ON files (expiry_timestamp);
CREATE INDEX IF NOT EXISTS idx_files_country_code ON files (country_code);
CREATE INDEX IF NOT EXISTS idx_files_geohash ON files (geohash);
