use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct FeatureFlag {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub enabled: bool,
    pub owner: Option<String>,
    pub rollout_percentage: u8,
    pub removal_plan: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "VARCHAR")]
#[serde(rename_all = "snake_case")]
pub enum FeatureFlagStatus {
    Active,
    Disabled,
    ScheduledRemoval,
}

#[derive(Debug, Clone, Serialize, Deserialize, validator::Validate)]
pub struct CreateFeatureFlagInput {
    pub tenant_id: Uuid,
    #[validate(length(min = 1, max = 255))]
    pub name: String,
    #[validate(length(max = 1000))]
    pub description: Option<String>,
    #[serde(default)]
    pub enabled: bool,
    pub owner: Option<String>,
    #[validate(range(min = 0, max = 100))]
    pub rollout_percentage: u8,
    pub removal_plan: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, validator::Validate)]
pub struct UpdateFeatureFlagInput {
    #[validate(length(min = 1, max = 255))]
    pub name: Option<String>,
    #[validate(length(max = 1000))]
    pub description: Option<String>,
    pub enabled: Option<bool>,
    pub owner: Option<String>,
    #[validate(range(min = 0, max = 100))]
    pub rollout_percentage: Option<u8>,
    pub removal_plan: Option<String>,
}
