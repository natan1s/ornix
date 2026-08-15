use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Artifact {
    pub id: Uuid,
    pub release_id: Uuid,
    pub platform: Platform,
    pub architecture: Architecture,
    pub object_key: String,
    pub checksum_sha256: String,
    pub signature: Option<String>,
    pub size_bytes: i64,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "VARCHAR")]
#[serde(rename_all = "lowercase")]
pub enum Platform {
    Linux,
    Windows,
    MacOS,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "VARCHAR")]
#[serde(rename_all = "lowercase")]
pub enum Architecture {
    X86_64,
    Aarch64,
    Armv7,
}

#[derive(Debug, Clone, Serialize, Deserialize, validator::Validate)]
pub struct CreateArtifactInput {
    pub release_id: Uuid,
    pub platform: Platform,
    pub architecture: Architecture,
    #[validate(length(min = 1))]
    pub object_key: String,
    #[validate(length(min = 64, max = 64))]
    pub checksum_sha256: String,
    pub signature: Option<String>,
    pub size_bytes: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateArtifactInput {
    pub object_key: Option<String>,
    pub checksum_sha256: Option<String>,
    pub signature: Option<String>,
    pub size_bytes: Option<i64>,
}
