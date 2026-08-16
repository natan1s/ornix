use ornix_domain::user::{CreateUserInput, UpdateUserInput, User, UserStatus};
use sqlx::PgPool;
use uuid::Uuid;

use super::{RepositoryError, RepositoryResult};

/// Repository for user CRUD operations.
pub struct UserRepository {
    pool: PgPool,
}

impl UserRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn find_by_id(&self, id: Uuid) -> RepositoryResult<User> {
        let user = sqlx::query_as::<_, User>(
            r#"SELECT id, tenant_id, email, display_name, avatar_url, status,
                      last_login_at, created_at, updated_at
               FROM users WHERE id = $1"#,
        )
        .bind(id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => RepositoryError::NotFound(format!("User {id}")),
            other => RepositoryError::Database(other),
        })?;
        Ok(user)
    }

    pub async fn find_by_email(&self, tenant_id: Uuid, email: &str) -> RepositoryResult<User> {
        let user = sqlx::query_as::<_, User>(
            r#"SELECT id, tenant_id, email, display_name, avatar_url, status,
                      last_login_at, created_at, updated_at
               FROM users WHERE tenant_id = $1 AND email = $2"#,
        )
        .bind(tenant_id)
        .bind(email)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => {
                RepositoryError::NotFound(format!("User with email '{email}'"))
            },
            other => RepositoryError::Database(other),
        })?;
        Ok(user)
    }

    pub async fn find_by_tenant(
        &self,
        tenant_id: Uuid,
        limit: i64,
        offset: i64,
    ) -> RepositoryResult<Vec<User>> {
        let users = sqlx::query_as::<_, User>(
            r#"SELECT id, tenant_id, email, display_name, avatar_url, status,
                      last_login_at, created_at, updated_at
               FROM users WHERE tenant_id = $1
               ORDER BY created_at DESC LIMIT $2 OFFSET $3"#,
        )
        .bind(tenant_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::Database)?;
        Ok(users)
    }

    pub async fn create(&self, input: CreateUserInput) -> RepositoryResult<User> {
        let user = sqlx::query_as::<_, User>(
            r#"INSERT INTO users (id, tenant_id, email, display_name, avatar_url, status)
               VALUES ($1, $2, $3, $4, $5, $6)
               RETURNING id, tenant_id, email, display_name, avatar_url, status,
                         last_login_at, created_at, updated_at"#,
        )
        .bind(Uuid::now_v7())
        .bind(input.tenant_id)
        .bind(&input.email)
        .bind(&input.display_name)
        .bind(&input.avatar_url)
        .bind(UserStatus::Invited)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| match e {
            sqlx::Error::Database(db_err) if db_err.is_unique_violation() => {
                RepositoryError::Duplicate(format!("User email '{}' already exists", input.email))
            },
            other => RepositoryError::Database(other),
        })?;
        Ok(user)
    }

    pub async fn update(&self, id: Uuid, input: UpdateUserInput) -> RepositoryResult<User> {
        let user = sqlx::query_as::<_, User>(
            r#"UPDATE users SET
               email = COALESCE($2, email),
               display_name = COALESCE($3, display_name),
               avatar_url = COALESCE($4, avatar_url),
               status = COALESCE($5, status),
               updated_at = NOW()
               WHERE id = $1
               RETURNING id, tenant_id, email, display_name, avatar_url, status,
                         last_login_at, created_at, updated_at"#,
        )
        .bind(id)
        .bind(&input.email)
        .bind(&input.display_name)
        .bind(&input.avatar_url)
        .bind(&input.status)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => RepositoryError::NotFound(format!("User {id}")),
            other => RepositoryError::Database(other),
        })?;
        Ok(user)
    }

    pub async fn update_last_login(&self, id: Uuid) -> RepositoryResult<()> {
        sqlx::query("UPDATE users SET last_login_at = NOW(), updated_at = NOW() WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(RepositoryError::Database)?;
        Ok(())
    }
}
