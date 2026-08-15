use uuid::Uuid;
use chrono::{DateTime, Utc};

use crate::AuthError;
use crate::AuthResult;

/// Manages user sessions — creation, validation, and revocation.
pub struct SessionManager {
    /// Default session lifetime in seconds.
    pub default_lifetime_secs: i64,
    /// Maximum concurrent sessions per user.
    pub max_sessions_per_user: u32,
}

impl SessionManager {
    /// Create a new session manager with default settings.
    pub fn new() -> Self {
        Self {
            default_lifetime_secs: 3600,       // 1 hour
            max_sessions_per_user: 5,
        }
    }

    /// Create a new session for the given user.
    pub fn create_session(
        &self,
        user_id: Uuid,
        tenant_id: Uuid,
        device_id: Option<String>,
        ip_address: Option<String>,
        user_agent: Option<String>,
    ) -> SessionParams {
        let now = Utc::now();
        SessionParams {
            user_id,
            tenant_id,
            device_id,
            ip_address,
            user_agent,
            expires_at: now + chrono::Duration::seconds(self.default_lifetime_secs),
        }
    }

    /// Validate a session — check that it is active and not expired.
    pub fn validate_session(
        &self,
        session: &ornix_domain::session::Session,
    ) -> AuthResult<()> {
        if matches!(session.status, ornix_domain::session::SessionStatus::Revoked) {
            return Err(AuthError::SessionRevoked);
        }

        if matches!(session.status, ornix_domain::session::SessionStatus::Expired) {
            return Err(AuthError::SessionExpired);
        }

        if session.expires_at < Utc::now() {
            return Err(AuthError::SessionExpired);
        }

        Ok(())
    }

    /// Revoke a session (marks it as revoked).
    /// This returns a marker — the actual DB update should be done via the repository.
    pub fn revoke_session(&self, session_id: Uuid) -> RevokeSessionMarker {
        RevokeSessionMarker { session_id }
    }
}

impl Default for SessionManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Parameters for creating a new session.
#[derive(Debug, Clone)]
pub struct SessionParams {
    pub user_id: Uuid,
    pub tenant_id: Uuid,
    pub device_id: Option<String>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub expires_at: DateTime<Utc>,
}

/// Marker indicating a session should be revoked in the database.
#[derive(Debug, Clone)]
pub struct RevokeSessionMarker {
    pub session_id: Uuid,
}
