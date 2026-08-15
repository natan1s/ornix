use uuid::Uuid;

use crate::cache::PermissionCache;
use crate::model::{
    DecisionReason, PermissionCheck, PermissionCheckResult, RbacModel, SYSTEM_ROLE_ADMIN,
};
use crate::PermissionResult;

/// Trait for evaluating permissions.
///
/// Implementations may use different strategies for permission evaluation,
/// such as direct RBAC lookup, ABAC (Attribute-Based Access Control),
/// or hybrid approaches.
pub trait PermissionEvaluator: Send + Sync {
    /// Evaluate whether a user has a specific permission.
    fn evaluate(&self, check: PermissionCheck) -> PermissionResult<PermissionCheckResult>;

    /// Evaluate multiple permissions at once.
    fn evaluate_batch(
        &self,
        checks: Vec<PermissionCheck>,
    ) -> PermissionResult<Vec<PermissionCheckResult>> {
        checks.into_iter().map(|c| self.evaluate(c)).collect()
    }

    /// Check if a user is a system admin.
    fn is_system_admin(&self, user_id: Uuid, tenant_id: Uuid) -> PermissionResult<bool>;
}

/// Default RBAC-based permission evaluator.
pub struct RbacEvaluator {
    /// The RBAC model for the tenant.
    model: RbacModel,
    /// Permission cache for performance.
    cache: PermissionCache,
}

impl RbacEvaluator {
    /// Create a new RBAC evaluator with the given model.
    pub fn new(model: RbacModel) -> Self {
        Self {
            model,
            cache: PermissionCache::new(),
        }
    }

    /// Load the evaluator from the cache, or build from the model.
    pub fn with_cache(mut self, cache: PermissionCache) -> Self {
        self.cache = cache;
        self
    }

    /// Get all permissions for a user based on their roles.
    fn get_user_permissions(&self, user_id: Uuid) -> Vec<String> {
        let mut permissions = Vec::new();

        for assignment in &self.model.assignments {
            if assignment.user_id != user_id {
                continue;
            }

            if let Some(role) = self
                .model
                .roles
                .iter()
                .find(|r| r.id == assignment.role_id)
            {
                // System admin gets all permissions
                if role.name == SYSTEM_ROLE_ADMIN {
                    return self
                        .model
                        .permissions
                        .iter()
                        .map(|p| p.name.clone())
                        .collect();
                }

                for perm_id in &role.permission_ids {
                    if let Some(perm) = self
                        .model
                        .permissions
                        .iter()
                        .find(|p| &p.id == perm_id)
                    {
                        permissions.push(perm.name.clone());
                    }
                }
            }
        }

        permissions
    }

    /// Get the role names for a user.
    fn get_user_roles(&self, user_id: Uuid) -> Vec<String> {
        self.model
            .assignments
            .iter()
            .filter(|a| a.user_id == user_id)
            .filter_map(|a| {
                self.model
                    .roles
                    .iter()
                    .find(|r| r.id == a.role_id)
                    .map(|r| r.name.clone())
            })
            .collect()
    }
}

impl PermissionEvaluator for RbacEvaluator {
    fn evaluate(&self, check: PermissionCheck) -> PermissionResult<PermissionCheckResult> {
        // Check cache first
        if let Some(cached) = self.cache.check_permission(check.user_id, &check.permission) {
            return Ok(PermissionCheckResult {
                allowed: cached,
                reason: if cached {
                    DecisionReason::Granted
                } else {
                    DecisionReason::NoMatchingPermission
                },
                matching_roles: self.get_user_roles(check.user_id),
            });
        }

        let user_permissions = self.get_user_permissions(check.user_id);
        let roles = self.get_user_roles(check.user_id);

        // Check if user is a system admin
        if roles.iter().any(|r| r == SYSTEM_ROLE_ADMIN) {
            return Ok(PermissionCheckResult {
                allowed: true,
                reason: DecisionReason::SystemAdmin,
                matching_roles: roles,
            });
        }

        // Check if the requested permission is in the user's permissions
        let allowed = user_permissions
            .iter()
            .any(|p| p == &check.permission || permission_matches(p, &check.permission));

        let reason = if allowed {
            DecisionReason::Granted
        } else {
            DecisionReason::NoMatchingPermission
        };

        Ok(PermissionCheckResult {
            allowed,
            reason,
            matching_roles: roles,
        })
    }

    fn is_system_admin(&self, user_id: Uuid, _tenant_id: Uuid) -> PermissionResult<bool> {
        let roles = self.get_user_roles(user_id);
        Ok(roles.iter().any(|r| r == SYSTEM_ROLE_ADMIN))
    }
}

/// Check if a permission pattern matches a requested permission.
///
/// Supports wildcard patterns like "inventory:*" matching "inventory:read".
fn permission_matches(pattern: &str, permission: &str) -> bool {
    if pattern == permission {
        return true;
    }

    let pattern_parts: Vec<&str> = pattern.split(':').collect();
    let perm_parts: Vec<&str> = permission.split(':').collect();

    if pattern_parts.len() != perm_parts.len() {
        return false;
    }

    pattern_parts
        .iter()
        .zip(perm_parts.iter())
        .all(|(p, q)| p == q || *p == "*")
}
