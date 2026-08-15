use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// The RBAC (Role-Based Access Control) model.
///
/// This represents the full permission model for a tenant, including
/// all roles, their permissions, and user-role assignments.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RbacModel {
    /// The tenant this model belongs to.
    pub tenant_id: Uuid,
    /// All roles defined in this model.
    pub roles: Vec<RoleDefinition>,
    /// All permissions available in this model.
    pub permissions: Vec<PermissionDefinition>,
    /// User-role assignments.
    pub assignments: Vec<RoleAssignment>,
}

/// A role definition with its associated permissions.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoleDefinition {
    /// The role ID.
    pub id: Uuid,
    /// The role name (e.g., "admin", "viewer").
    pub name: String,
    /// Whether this is a system role that cannot be modified.
    pub is_system: bool,
    /// Permission IDs assigned to this role.
    pub permission_ids: Vec<Uuid>,
}

/// A permission definition.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PermissionDefinition {
    /// The permission ID.
    pub id: Uuid,
    /// The permission name (e.g., "inventory:read", "sales:write").
    pub name: String,
    /// The module this permission belongs to.
    pub module: String,
    /// The action this permission allows.
    pub action: String,
    /// Human-readable description.
    pub description: Option<String>,
}

/// A role assignment linking a user to a role.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoleAssignment {
    /// The user ID.
    pub user_id: Uuid,
    /// The role ID.
    pub role_id: Uuid,
}

/// A permission check request.
#[derive(Debug, Clone)]
pub struct PermissionCheck {
    /// The user requesting access.
    pub user_id: Uuid,
    /// The tenant context.
    pub tenant_id: Uuid,
    /// The permission being checked.
    pub permission: String,
    /// The resource being accessed (optional, for resource-level checks).
    pub resource_type: Option<String>,
    /// The specific resource ID (optional).
    pub resource_id: Option<Uuid>,
    /// Additional context for the permission check.
    pub context: PermissionContext,
}

impl PermissionCheck {
    /// Create a simple permission check for a module:action.
    pub fn new(user_id: Uuid, tenant_id: Uuid, permission: &str) -> Self {
        Self {
            user_id,
            tenant_id,
            permission: permission.to_string(),
            resource_type: None,
            resource_id: None,
            context: PermissionContext::default(),
        }
    }

    /// Create a permission check with a specific resource.
    pub fn for_resource(
        user_id: Uuid,
        tenant_id: Uuid,
        permission: &str,
        resource_type: &str,
        resource_id: Uuid,
    ) -> Self {
        Self {
            user_id,
            tenant_id,
            permission: permission.to_string(),
            resource_type: Some(resource_type.to_string()),
            resource_id: Some(resource_id),
            context: PermissionContext::default(),
        }
    }
}

/// Additional context for a permission evaluation.
#[derive(Debug, Clone, Default)]
pub struct PermissionContext {
    /// The organization context (for org-scoped permissions).
    pub organization_id: Option<Uuid>,
    /// Whether the check is for a system-level operation.
    pub is_system_operation: bool,
    /// Arbitrary key-value context for custom rules.
    pub attributes: std::collections::HashMap<String, String>,
}

/// Result of a permission check.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PermissionCheckResult {
    /// Whether the permission is granted.
    pub allowed: bool,
    /// The reason for the decision.
    pub reason: DecisionReason,
    /// The roles that contributed to the decision.
    pub matching_roles: Vec<String>,
}

/// The reason behind a permission decision.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DecisionReason {
    /// Explicitly granted through a role.
    Granted,
    /// No matching role or permission found.
    NoMatchingPermission,
    /// User is a system admin with full access.
    SystemAdmin,
    /// Denied by an explicit deny rule.
    ExplicitDeny,
    /// Tenant is suspended.
    TenantSuspended,
}

/// Built-in system roles.
pub const SYSTEM_ROLE_ADMIN: &str = "system_admin";
pub const SYSTEM_ROLE_VIEWER: &str = "system_viewer";

/// Check if a role name is a system role.
pub fn is_system_role(role_name: &str) -> bool {
    matches!(role_name, SYSTEM_ROLE_ADMIN | SYSTEM_ROLE_VIEWER)
}
