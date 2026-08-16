use ornix_domain::role::{CreateRoleInput, Role, UpdateRoleInput};
use sqlx::PgPool;
use uuid::Uuid;

use super::{RepositoryError, RepositoryResult};

/// Repository for role CRUD operations.
pub struct RoleRepository {
    pool: PgPool,
}

impl RoleRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn find_by_id(&self, id: Uuid) -> RepositoryResult<Role> {
        let role = sqlx::query_as::<_, Role>(
            r#"SELECT id, tenant_id, name, description, is_system, created_at, updated_at
               FROM roles WHERE id = $1"#,
        )
        .bind(id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => RepositoryError::NotFound(format!("Role {id}")),
            other => RepositoryError::Database(other),
        })?;
        Ok(role)
    }

    pub async fn find_by_tenant(&self, tenant_id: Uuid) -> RepositoryResult<Vec<Role>> {
        let roles = sqlx::query_as::<_, Role>(
            r#"SELECT id, tenant_id, name, description, is_system, created_at, updated_at
               FROM roles WHERE tenant_id = $1 ORDER BY name"#,
        )
        .bind(tenant_id)
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::Database)?;
        Ok(roles)
    }

    pub async fn find_user_roles(&self, user_id: Uuid) -> RepositoryResult<Vec<Role>> {
        let roles = sqlx::query_as::<_, Role>(
            r#"SELECT r.id, r.tenant_id, r.name, r.description, r.is_system, r.created_at, r.updated_at
               FROM roles r
               INNER JOIN user_roles ur ON ur.role_id = r.id
               WHERE ur.user_id = $1"#,
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::Database)?;
        Ok(roles)
    }

    pub async fn create(&self, input: CreateRoleInput) -> RepositoryResult<Role> {
        let role = sqlx::query_as::<_, Role>(
            r#"INSERT INTO roles (id, tenant_id, name, description, is_system)
               VALUES ($1, $2, $3, $4, false)
               RETURNING id, tenant_id, name, description, is_system, created_at, updated_at"#,
        )
        .bind(Uuid::now_v7())
        .bind(input.tenant_id)
        .bind(&input.name)
        .bind(&input.description)
        .fetch_one(&self.pool)
        .await
        .map_err(RepositoryError::Database)?;
        Ok(role)
    }

    pub async fn update(&self, id: Uuid, input: UpdateRoleInput) -> RepositoryResult<Role> {
        let role = sqlx::query_as::<_, Role>(
            r#"UPDATE roles SET
               name = COALESCE($2, name),
               description = COALESCE($3, description),
               updated_at = NOW()
               WHERE id = $1 AND is_system = false
               RETURNING id, tenant_id, name, description, is_system, created_at, updated_at"#,
        )
        .bind(id)
        .bind(&input.name)
        .bind(&input.description)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => {
                RepositoryError::NotFound(format!("Role {id} (or system role cannot be modified)"))
            },
            other => RepositoryError::Database(other),
        })?;
        Ok(role)
    }

    pub async fn assign_to_user(&self, user_id: Uuid, role_id: Uuid) -> RepositoryResult<()> {
        sqlx::query("INSERT INTO user_roles (user_id, role_id) VALUES ($1, $2)")
            .bind(user_id)
            .bind(role_id)
            .execute(&self.pool)
            .await
            .map_err(RepositoryError::Database)?;
        Ok(())
    }

    pub async fn revoke_from_user(&self, user_id: Uuid, role_id: Uuid) -> RepositoryResult<()> {
        sqlx::query("DELETE FROM user_roles WHERE user_id = $1 AND role_id = $2")
            .bind(user_id)
            .bind(role_id)
            .execute(&self.pool)
            .await
            .map_err(RepositoryError::Database)?;
        Ok(())
    }
}
