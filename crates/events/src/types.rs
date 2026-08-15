use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Metadata attached to every domain event for tracing and auditing.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventMetadata {
    /// Unique identifier for this event occurrence.
    pub event_id: Uuid,
    /// The tenant that produced this event.
    pub tenant_id: Uuid,
    /// The user or service that triggered the event.
    pub actor_id: Option<Uuid>,
    /// A correlation ID for distributed tracing.
    pub correlation_id: Option<Uuid>,
    /// When this event was produced.
    pub timestamp: chrono::DateTime<chrono::Utc>,
    /// The version of the event schema.
    pub schema_version: u32,
}

impl EventMetadata {
    /// Create new metadata for a tenant-scoped event.
    pub fn new(tenant_id: Uuid) -> Self {
        Self {
            event_id: Uuid::now_v7(),
            tenant_id,
            actor_id: None,
            correlation_id: None,
            timestamp: chrono::Utc::now(),
            schema_version: 1,
        }
    }

    /// Set the actor (user/service) that triggered this event.
    pub fn with_actor(mut self, actor_id: Uuid) -> Self {
        self.actor_id = Some(actor_id);
        self
    }

    /// Set the correlation ID for distributed tracing.
    pub fn with_correlation_id(mut self, correlation_id: Uuid) -> Self {
        self.correlation_id = Some(correlation_id);
        self
    }
}

/// All domain events in the Ornix system.
///
/// Each variant carries the minimal data needed to describe what happened.
/// Full aggregate state should be fetched from the read model if needed.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum DomainEvent {
    // ── User & Auth ──
    UserCreated {
        user_id: Uuid,
        email: String,
        display_name: String,
    },
    UserUpdated {
        user_id: Uuid,
        changes: serde_json::Value,
    },
    UserDeactivated {
        user_id: Uuid,
    },

    // ── Tenant ──
    TenantCreated {
        name: String,
        slug: String,
    },
    TenantSuspended {
        reason: String,
    },
    TenantReactivated {},

    // ── ERP: Invoice ──
    InvoiceCreated {
        invoice_id: Uuid,
        amount_cents: i64,
        currency: String,
    },
    InvoicePaid {
        invoice_id: Uuid,
        paid_at: chrono::DateTime<chrono::Utc>,
    },

    // ── ERP: Order ──
    OrderConfirmed {
        order_id: Uuid,
        total_cents: i64,
    },
    OrderShipped {
        order_id: Uuid,
        tracking_number: String,
    },

    // ── ERP: Stock ──
    StockAdjusted {
        product_id: Uuid,
        warehouse_id: Uuid,
        quantity_delta: i64,
        reason: String,
    },

    // ── File Sharing ──
    FileShared {
        file_id: Uuid,
        shared_with_user_id: Uuid,
    },
    FileDownloaded {
        file_id: Uuid,
        downloaded_by: Uuid,
    },
    FileDeleted {
        file_id: Uuid,
    },

    // ── Deployment ──
    DeploymentStarted {
        deployment_id: Uuid,
        target_version: String,
        channel: String,
    },
    DeploymentCompleted {
        deployment_id: Uuid,
        success: bool,
    },

    // ── Agent ──
    AgentRegistered {
        agent_id: Uuid,
        hostname: String,
        version: String,
    },
    AgentHeartbeat {
        agent_id: Uuid,
        status: String,
    },

    // ── Module ──
    ModuleEnabled {
        module_id: String,
    },
    ModuleDisabled {
        module_id: String,
    },

    // ── Role & Permission ──
    RoleAssigned {
        user_id: Uuid,
        role_id: Uuid,
    },
    PermissionGranted {
        user_id: Uuid,
        permission: String,
    },
}

impl DomainEvent {
    /// Return the event type string (e.g., "user.created").
    pub fn event_type(&self) -> &'static str {
        match self {
            DomainEvent::UserCreated { .. } => "user.created",
            DomainEvent::UserUpdated { .. } => "user.updated",
            DomainEvent::UserDeactivated { .. } => "user.deactivated",
            DomainEvent::TenantCreated { .. } => "tenant.created",
            DomainEvent::TenantSuspended { .. } => "tenant.suspended",
            DomainEvent::TenantReactivated { .. } => "tenant.reactivated",
            DomainEvent::InvoiceCreated { .. } => "invoice.created",
            DomainEvent::InvoicePaid { .. } => "invoice.paid",
            DomainEvent::OrderConfirmed { .. } => "order.confirmed",
            DomainEvent::OrderShipped { .. } => "order.shipped",
            DomainEvent::StockAdjusted { .. } => "stock.adjusted",
            DomainEvent::FileShared { .. } => "file.shared",
            DomainEvent::FileDownloaded { .. } => "file.downloaded",
            DomainEvent::FileDeleted { .. } => "file.deleted",
            DomainEvent::DeploymentStarted { .. } => "deployment.started",
            DomainEvent::DeploymentCompleted { .. } => "deployment.completed",
            DomainEvent::AgentRegistered { .. } => "agent.registered",
            DomainEvent::AgentHeartbeat { .. } => "agent.heartbeat",
            DomainEvent::ModuleEnabled { .. } => "module.enabled",
            DomainEvent::ModuleDisabled { .. } => "module.disabled",
            DomainEvent::RoleAssigned { .. } => "role.assigned",
            DomainEvent::PermissionGranted { .. } => "permission.granted",
        }
    }

    /// Return the aggregate type for this event.
    pub fn aggregate_type(&self) -> &'static str {
        match self {
            DomainEvent::UserCreated { .. }
            | DomainEvent::UserUpdated { .. }
            | DomainEvent::UserDeactivated { .. } => "user",
            DomainEvent::TenantCreated { .. }
            | DomainEvent::TenantSuspended { .. }
            | DomainEvent::TenantReactivated { .. } => "tenant",
            DomainEvent::InvoiceCreated { .. } | DomainEvent::InvoicePaid { .. } => "invoice",
            DomainEvent::OrderConfirmed { .. } | DomainEvent::OrderShipped { .. } => "order",
            DomainEvent::StockAdjusted { .. } => "stock",
            DomainEvent::FileShared { .. }
            | DomainEvent::FileDownloaded { .. }
            | DomainEvent::FileDeleted { .. } => "file",
            DomainEvent::DeploymentStarted { .. } | DomainEvent::DeploymentCompleted { .. } => {
                "deployment"
            }
            DomainEvent::AgentRegistered { .. } | DomainEvent::AgentHeartbeat { .. } => "agent",
            DomainEvent::ModuleEnabled { .. } | DomainEvent::ModuleDisabled { .. } => "module",
            DomainEvent::RoleAssigned { .. } | DomainEvent::PermissionGranted { .. } => "rbac",
        }
    }
}
