use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Module {
    pub id: Uuid,
    pub name: String,
    pub version: String,
    pub description: Option<String>,
    pub compatible_core_version: String,
    pub dependencies: serde_json::Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "VARCHAR")]
#[serde(rename_all = "lowercase")]
pub enum ModuleStatus {
    Active,
    Deprecated,
    Beta,
}

#[derive(Debug, Clone, Serialize, Deserialize, validator::Validate)]
pub struct CreateModuleInput {
    #[validate(length(min = 1, max = 255))]
    pub name: String,
    #[validate(length(min = 1, max = 50))]
    pub version: String,
    #[validate(length(max = 1000))]
    pub description: Option<String>,
    #[validate(length(min = 1, max = 50))]
    pub compatible_core_version: String,
    #[serde(default)]
    pub dependencies: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, validator::Validate)]
pub struct UpdateModuleInput {
    #[validate(length(min = 1, max = 50))]
    pub version: Option<String>,
    #[validate(length(max = 1000))]
    pub description: Option<String>,
    #[validate(length(min = 1, max = 50))]
    pub compatible_core_version: Option<String>,
    pub dependencies: Option<serde_json::Value>,
}
