use async_trait::async_trait;
use forge_domain::Job;
use uuid::Uuid;

#[derive(Debug, Clone, Copy)]
pub struct Page {
    pub limit: u32,
    pub offset: u32,
}

#[derive(Debug, thiserror::Error)]
#[error("job repository failure")]
pub struct RepositoryError(#[source] Box<dyn std::error::Error + Send + Sync>);

impl RepositoryError {
    pub fn new(source: impl std::error::Error + Send + Sync + 'static) -> Self {
        Self(Box::new(source))
    }
}

#[async_trait]
pub trait JobRepository: Send + Sync {
    async fn insert(&self, job: &Job) -> Result<(), RepositoryError>;
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Job>, RepositoryError>;
    async fn list(&self, page: Page) -> Result<Vec<Job>, RepositoryError>;
    async fn update(&self, job: &Job) -> Result<(), RepositoryError>;
}
