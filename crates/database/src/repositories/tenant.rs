use ornix_domain::tenant::{CreateTenantInput, Tenant, TenantStatus, UpdateTenantInput};
use sqlx::PgPool;
use uuid::Uuid;

use super::{RepositoryError, RepositoryResult};

/// Repository for tenant CRUD operations.
pub struct TenantRepository {
    pool: PgPool,
}

impl TenantRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn find_by_id(&self, id: Uuid) -> RepositoryResult<Tenant> {
        let tenant = sqlx::query_as::<_, Tenant>(
            "SELECT id, name, slug, status, settings, created_at, updated_at FROM tenants WHERE id = $1",
        )
        .bind(id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => RepositoryError::NotFound(format!("Tenant {id}")),
            other => RepositoryError::Database(other),
        })?;
        Ok(tenant)
    }

    pub async fn find_by_slug(&self, slug: &str) -> RepositoryResult<Tenant> {
        let tenant = sqlx::query_as::<_, Tenant>(
            "SELECT id, name, slug, status, settings, created_at, updated_at FROM tenants WHERE slug = $1",
        )
        .bind(slug)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => RepositoryError::NotFound(format!("Tenant with slug '{slug}'")),
            other => RepositoryError::Database(other),
        })?;
        Ok(tenant)
    }

    pub async fn create(&self, input: CreateTenantInput) -> RepositoryResult<Tenant> {
        let tenant = sqlx::query_as::<_, Tenant>(
            r#"INSERT INTO tenants (id, name, slug, status, settings)
               VALUES ($1, $2, $3, $4, $5)
               RETURNING id, name, slug, status, settings, created_at, updated_at"#,
        )
        .bind(Uuid::now_v7())
        .bind(&input.name)
        .bind(&input.slug)
        .bind(TenantStatus::Active)
        .bind(&input.settings)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| match e {
            sqlx::Error::Database(db_err) if db_err.is_unique_violation() => {
                RepositoryError::Duplicate(format!("Tenant slug '{}' already exists", input.slug))
            },
            other => RepositoryError::Database(other),
        })?;
        Ok(tenant)
    }

    pub async fn update(&self, id: Uuid, input: UpdateTenantInput) -> RepositoryResult<Tenant> {
        let tenant = sqlx::query_as::<_, Tenant>(
            r#"UPDATE tenants SET
               name = COALESCE($2, name),
               status = COALESCE($3, status),
               settings = COALESCE($4, settings),
               updated_at = NOW()
               WHERE id = $1
               RETURNING id, name, slug, status, settings, created_at, updated_at"#,
        )
        .bind(id)
        .bind(&input.name)
        .bind(&input.status)
        .bind(&input.settings)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => RepositoryError::NotFound(format!("Tenant {id}")),
            other => RepositoryError::Database(other),
        })?;
        Ok(tenant)
    }

    pub async fn delete(&self, id: Uuid) -> RepositoryResult<()> {
        let result = sqlx::query("DELETE FROM tenants WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(RepositoryError::Database)?;

        if result.rows_affected() == 0 {
            return Err(RepositoryError::NotFound(format!("Tenant {id}")));
        }
        Ok(())
    }
}
