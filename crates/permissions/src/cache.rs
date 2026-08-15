use std::collections::HashMap;
use uuid::Uuid;

/// In-memory cache for user permissions.
///
/// This cache stores the computed permission sets for users to avoid
/// repeated database lookups during permission evaluation. It should
/// be invalidated when roles or permissions change.
#[derive(Debug, Clone, Default)]
pub struct PermissionCache {
    /// Cached permission sets keyed by user ID.
    /// Each entry maps permission names to whether they are granted.
    cache: HashMap<Uuid, UserPermissionCache>,
    /// Time-to-live for cache entries in seconds.
    ttl_secs: u64,
}

/// Per-user permission cache entry.
#[derive(Debug, Clone)]
struct UserPermissionCache {
    /// Permission name → granted.
    permissions: HashMap<String, bool>,
    /// When this cache entry was created.
    cached_at: std::time::Instant,
    /// Role names for this user.
    roles: Vec<String>,
}

impl PermissionCache {
    /// Create a new empty permission cache.
    pub fn new() -> Self {
        Self {
            cache: HashMap::new(),
            ttl_secs: 300, // 5 minutes default
        }
    }

    /// Create a cache with a custom TTL.
    pub fn with_ttl(ttl_secs: u64) -> Self {
        Self {
            cache: HashMap::new(),
            ttl_secs,
        }
    }

    /// Get the user's permissions from the cache.
    ///
    /// Returns the list of permission names if the user's cache entry
    /// exists and has not expired.
    pub fn get_user_permissions(&self, user_id: Uuid) -> Option<Vec<String>> {
        let entry = self.cache.get(&user_id)?;
        if entry.cached_at.elapsed().as_secs() > self.ttl_secs {
            return None;
        }
        Some(
            entry
                .permissions
                .iter()
                .filter(|(_, &granted)| granted)
                .map(|(name, _)| name.clone())
                .collect(),
        )
    }

    /// Get the user's roles from the cache.
    pub fn get_user_roles(&self, user_id: Uuid) -> Option<Vec<String>> {
        let entry = self.cache.get(&user_id)?;
        if entry.cached_at.elapsed().as_secs() > self.ttl_secs {
            return None;
        }
        Some(entry.roles.clone())
    }

    /// Check a single permission for a user from the cache.
    ///
    /// Returns `Some(true)` if the permission is granted, `Some(false)` if
    /// explicitly denied, or `None` if not in the cache.
    pub fn check_permission(&self, user_id: Uuid, permission: &str) -> Option<bool> {
        let entry = self.cache.get(&user_id)?;
        if entry.cached_at.elapsed().as_secs() > self.ttl_secs {
            return None;
        }
        entry.permissions.get(permission).copied()
    }

    /// Store a user's permissions in the cache.
    pub fn set_user_permissions(
        &mut self,
        user_id: Uuid,
        permissions: HashMap<String, bool>,
        roles: Vec<String>,
    ) {
        self.cache.insert(
            user_id,
            UserPermissionCache {
                permissions,
                cached_at: std::time::Instant::now(),
                roles,
            },
        );
    }

    /// Invalidate the cache for a specific user.
    pub fn invalidate_user(&mut self, user_id: Uuid) {
        self.cache.remove(&user_id);
    }

    /// Invalidate the entire permission cache.
    ///
    /// This should be called when any role or permission definition changes,
    /// as it may affect multiple users.
    pub fn invalidate(&mut self) {
        self.cache.clear();
    }

    /// Invalidate cache entries for all users with a specific role.
    ///
    /// This should be called when a role's permissions are modified.
    pub fn invalidate_role(&mut self, role_name: &str) {
        self.cache
            .retain(|_, entry| !entry.roles.iter().any(|r| r == role_name));
    }

    /// Get the number of cached entries.
    pub fn len(&self) -> usize {
        self.cache.len()
    }

    /// Check if the cache is empty.
    pub fn is_empty(&self) -> bool {
        self.cache.is_empty()
    }
}
