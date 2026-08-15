use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Agent {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub node_id: Uuid,
    pub device_id: Option<String>,
    pub status: AgentStatus,
    pub version: Option<String>,
    pub hostname: Option<String>,
    pub os_info: Option<String>,
    pub last_heartbeat_at: Option<DateTime<Utc>>,
    pub registered_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "VARCHAR")]
#[serde(rename_all = "lowercase")]
pub enum AgentStatus {
    Registered,
    Healthy,
    Updating,
    Degraded,
    Offline,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize, validator::Validate)]
pub struct CreateAgentInput {
    pub tenant_id: Uuid,
    pub node_id: Uuid,
    pub device_id: Option<String>,
    pub version: Option<String>,
    pub hostname: Option<String>,
    pub os_info: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateAgentInput {
    pub status: Option<AgentStatus>,
    pub version: Option<String>,
    pub hostname: Option<String>,
    pub os_info: Option<String>,
    pub last_heartbeat_at: Option<DateTime<Utc>>,
}
