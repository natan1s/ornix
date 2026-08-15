use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Release {
    pub id: Uuid,
    pub version: String,
    pub channel: ReleaseChannel,
    pub core_version: String,
    pub modules: serde_json::Value,
    pub schema_version: String,
    pub minimum_agent_version: Option<String>,
    pub release_notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "VARCHAR")]
#[serde(rename_all = "lowercase")]
pub enum ReleaseChannel {
    Stable,
    Beta,
    Alpha,
    Nightly,
}

#[derive(Debug, Clone, Serialize, Deserialize, validator::Validate)]
pub struct CreateReleaseInput {
    #[validate(length(min = 1, max = 50))]
    pub version: String,
    pub channel: ReleaseChannel,
    #[validate(length(min = 1, max = 50))]
    pub core_version: String,
    #[serde(default)]
    pub modules: serde_json::Value,
    #[validate(length(min = 1, max = 50))]
    pub schema_version: String,
    pub minimum_agent_version: Option<String>,
    pub release_notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, validator::Validate)]
pub struct UpdateReleaseInput {
    #[validate(length(min = 1, max = 50))]
    pub version: Option<String>,
    pub channel: Option<ReleaseChannel>,
    #[validate(length(min = 1, max = 50))]
    pub core_version: Option<String>,
    pub modules: Option<serde_json::Value>,
    #[validate(length(min = 1, max = 50))]
    pub schema_version: Option<String>,
    pub minimum_agent_version: Option<Option<String>>,
    pub release_notes: Option<String>,
}
