use ornix_domain::session::{CreateSessionInput, Session, SessionStatus};
use sqlx::PgPool;
use uuid::Uuid;

use super::{RepositoryError, RepositoryResult};

/// Repository for session CRUD operations.
pub struct SessionRepository {
    pool: PgPool,
}

impl SessionRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn find_by_id(&self, id: Uuid) -> RepositoryResult<Session> {
        let session = sqlx::query_as::<_, Session>(
            r#"SELECT id, user_id, tenant_id, device_id, ip_address, user_agent,
                      status, expires_at, created_at, updated_at
               FROM sessions WHERE id = $1"#,
        )
        .bind(id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => RepositoryError::NotFound(format!("Session {id}")),
            other => RepositoryError::Database(other),
        })?;
        Ok(session)
    }

    pub async fn find_active_by_user(&self, user_id: Uuid) -> RepositoryResult<Vec<Session>> {
        let sessions = sqlx::query_as::<_, Session>(
            r#"SELECT id, user_id, tenant_id, device_id, ip_address, user_agent,
                      status, expires_at, created_at, updated_at
               FROM sessions
               WHERE user_id = $1 AND status = 'active' AND expires_at > NOW()
               ORDER BY created_at DESC"#,
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::Database)?;
        Ok(sessions)
    }

    pub async fn create(&self, input: CreateSessionInput) -> RepositoryResult<Session> {
        let session = sqlx::query_as::<_, Session>(
            r#"INSERT INTO sessions (id, user_id, tenant_id, device_id, ip_address, user_agent, status, expires_at)
               VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
               RETURNING id, user_id, tenant_id, device_id, ip_address, user_agent,
                         status, expires_at, created_at, updated_at"#,
        )
        .bind(Uuid::now_v7())
        .bind(input.user_id)
        .bind(input.tenant_id)
        .bind(&input.device_id)
        .bind(&input.ip_address)
        .bind(&input.user_agent)
        .bind(SessionStatus::Active)
        .bind(input.expires_at)
        .fetch_one(&self.pool)
        .await
        .map_err(RepositoryError::Database)?;
        Ok(session)
    }

    pub async fn revoke(&self, id: Uuid) -> RepositoryResult<()> {
        let result = sqlx::query(
            "UPDATE sessions SET status = 'revoked', updated_at = NOW() WHERE id = $1 AND status = 'active'",
        )
        .bind(id)
        .execute(&self.pool)
        .await
        .map_err(RepositoryError::Database)?;

        if result.rows_affected() == 0 {
            return Err(RepositoryError::NotFound(format!("Active session {id}")));
        }
        Ok(())
    }

    pub async fn revoke_all_for_user(&self, user_id: Uuid) -> RepositoryResult<u64> {
        let result = sqlx::query(
            "UPDATE sessions SET status = 'revoked', updated_at = NOW() WHERE user_id = $1 AND status = 'active'",
        )
        .bind(user_id)
        .execute(&self.pool)
        .await
        .map_err(RepositoryError::Database)?;
        Ok(result.rows_affected())
    }
}
