use uuid::Uuid;

use crate::context::TenantContext;
use crate::TenantError;
use crate::TenantResult;

/// Trait for resolving tenant context from various authentication sources.
///
/// Implementations may resolve from JWT claims, session data, API keys,
/// or other sources.
pub trait TenantResolver: Send + Sync {
    /// Resolve the tenant context from the given token string.
    fn resolve_from_token(&self, token: &str) -> TenantResult<TenantContext>;

    /// Resolve the tenant context from a session ID.
    fn resolve_from_session(&self, session_id: Uuid) -> TenantResult<TenantContext>;

    /// Resolve the tenant context from a tenant slug (e.g., subdomain).
    fn resolve_from_slug(&self, slug: &str) -> TenantResult<TenantContext>;
}

/// Default resolver that resolves tenants from JWT claims.
pub struct JwtTenantResolver {
    /// The JWT secret for decoding tokens.
    pub jwt_secret: String,
}

impl TenantResolver for JwtTenantResolver {
    fn resolve_from_token(&self, token: &str) -> TenantResult<TenantContext> {
        // In production, decode the JWT and extract the tenant_id claim.
        // This is a structural stub.
        use jsonwebtoken::{decode, DecodingKey, Validation, Algorithm};

        let validation = Validation::new(Algorithm::HS256);
        let token_data = decode::<serde_json::Value>(
            token,
            &DecodingKey::from_secret(self.jwt_secret.as_bytes()),
            &validation,
        )
        .map_err(|_| TenantError::ContextMissing)?;

        let tenant_id = token_data
            .claims
            .get("tenant_id")
            .and_then(|v| v.as_str())
            .ok_or(TenantError::ContextMissing)?
            .parse::<Uuid>()
            .map_err(|_| TenantError::ContextMissing)?;

        let tenant_slug = token_data
            .claims
            .get("tenant_slug")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown")
            .to_string();

        Ok(TenantContext::new_shared(tenant_id, tenant_slug))
    }

    fn resolve_from_session(&self, _session_id: Uuid) -> TenantResult<TenantContext> {
        // In production, look up the session in the database and
        // extract the tenant_id from the session record.
        Err(TenantError::ContextMissing)
    }

    fn resolve_from_slug(&self, _slug: &str) -> TenantResult<TenantContext> {
        // In production, look up the tenant by slug in the database.
        Err(TenantError::ContextMissing)
    }
}

/// Subdomain-based tenant resolver.
///
/// Resolves the tenant from the request's hostname subdomain
/// (e.g., `acme.ornix.app` → tenant slug `acme`).
pub struct SubdomainTenantResolver {
    /// The base domain (e.g., "ornix.app").
    pub base_domain: String,
}

impl SubdomainTenantResolver {
    /// Extract the subdomain from a hostname.
    pub fn extract_subdomain(&self, hostname: &str) -> Option<String> {
        let suffix = format!(".{}", self.base_domain);
        if hostname.ends_with(&suffix) {
            Some(hostname.trim_end_matches(&suffix).to_string())
        } else {
            None
        }
    }
}

impl TenantResolver for SubdomainTenantResolver {
    fn resolve_from_token(&self, _token: &str) -> TenantResult<TenantContext> {
        Err(TenantError::ContextMissing)
    }

    fn resolve_from_session(&self, _session_id: Uuid) -> TenantResult<TenantContext> {
        Err(TenantError::ContextMissing)
    }

    fn resolve_from_slug(&self, slug: &str) -> TenantResult<TenantContext> {
        // In production, validate the slug against the database.
        let tenant_id = uuid::Uuid::now_v7(); // Placeholder
        Ok(TenantContext::new_shared(tenant_id, slug.to_string()))
    }
}
