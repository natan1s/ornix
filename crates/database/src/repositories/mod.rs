pub mod audit;
pub mod role;
pub mod session;
pub mod tenant;
pub mod user;

/// Generic result type for repository operations.
pub type RepositoryResult<T> = Result<T, RepositoryError>;

/// Error type for repository operations.
#[derive(Debug, thiserror::Error)]
pub enum RepositoryError {
    #[error("Entity not found: {0}")]
    NotFound(String),

    #[error("Duplicate entry: {0}")]
    Duplicate(String),

    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("Concurrency conflict: {0}")]
    ConcurrencyConflict(String),
}

/// Common trait for repository operations.
#[async_trait::async_trait]
pub trait Repository<Entity, CreateInput, UpdateInput>: Send + Sync {
    async fn find_by_id(&self, id: uuid::Uuid) -> RepositoryResult<Entity>;
    async fn find_all(&self, limit: i64, offset: i64) -> RepositoryResult<Vec<Entity>>;
    async fn create(&self, input: CreateInput) -> RepositoryResult<Entity>;
    async fn update(&self, id: uuid::Uuid, input: UpdateInput) -> RepositoryResult<Entity>;
    async fn delete(&self, id: uuid::Uuid) -> RepositoryResult<()>;
}
