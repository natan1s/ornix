use ornix_domain::audit::{AuditEvent, CreateAuditEventInput};
use sqlx::PgPool;
use uuid::Uuid;

use super::{RepositoryError, RepositoryResult};

/// Repository for audit event operations.
pub struct AuditRepository {
    pool: PgPool,
}

impl AuditRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn find_by_id(&self, id: Uuid) -> RepositoryResult<AuditEvent> {
        let event = sqlx::query_as::<_, AuditEvent>(
            r#"SELECT id, tenant_id, actor_id, action, resource_type, resource_id,
                      before_state, after_state, request_id, ip_address, created_at
               FROM audit_events WHERE id = $1"#,
        )
        .bind(id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => RepositoryError::NotFound(format!("AuditEvent {id}")),
            other => RepositoryError::Database(other),
        })?;
        Ok(event)
    }

    pub async fn find_by_tenant(
        &self,
        tenant_id: Uuid,
        limit: i64,
        offset: i64,
    ) -> RepositoryResult<Vec<AuditEvent>> {
        let events = sqlx::query_as::<_, AuditEvent>(
            r#"SELECT id, tenant_id, actor_id, action, resource_type, resource_id,
                      before_state, after_state, request_id, ip_address, created_at
               FROM audit_events
               WHERE tenant_id = $1
               ORDER BY created_at DESC LIMIT $2 OFFSET $3"#,
        )
        .bind(tenant_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::Database)?;
        Ok(events)
    }

    pub async fn find_by_actor(
        &self,
        actor_id: Uuid,
        limit: i64,
        offset: i64,
    ) -> RepositoryResult<Vec<AuditEvent>> {
        let events = sqlx::query_as::<_, AuditEvent>(
            r#"SELECT id, tenant_id, actor_id, action, resource_type, resource_id,
                      before_state, after_state, request_id, ip_address, created_at
               FROM audit_events
               WHERE actor_id = $1
               ORDER BY created_at DESC LIMIT $2 OFFSET $3"#,
        )
        .bind(actor_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::Database)?;
        Ok(events)
    }

    pub async fn create(&self, input: CreateAuditEventInput) -> RepositoryResult<AuditEvent> {
        let event = sqlx::query_as::<_, AuditEvent>(
            r#"INSERT INTO audit_events (id, tenant_id, actor_id, action, resource_type,
                      resource_id, before_state, after_state, request_id, ip_address)
               VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
               RETURNING id, tenant_id, actor_id, action, resource_type, resource_id,
                         before_state, after_state, request_id, ip_address, created_at"#,
        )
        .bind(Uuid::now_v7())
        .bind(input.tenant_id)
        .bind(input.actor_id)
        .bind(&input.action)
        .bind(&input.resource_type)
        .bind(input.resource_id)
        .bind(&input.before_state)
        .bind(&input.after_state)
        .bind(&input.request_id)
        .bind(&input.ip_address)
        .fetch_one(&self.pool)
        .await
        .map_err(RepositoryError::Database)?;
        Ok(event)
    }
}
