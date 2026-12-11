use async_trait::async_trait;
use diesel::QueryResult;
use uuid::Uuid;

/// The generic CRUD shape the domain repositories share.
///
/// The generic controller speaks this trait, so a domain repository that
/// offers the five CRUD methods is usable there without a second interface.
#[async_trait]
pub trait IRepository<M, N>: Send + Sync
where
    M: 'static,
    N: 'static,
{
    async fn all(&self) -> QueryResult<Vec<M>>;
    async fn find(&self, id: &Uuid) -> QueryResult<M>;
    async fn create(&self, item: &N) -> QueryResult<M>;
    async fn update(&self, id: &Uuid, item: &N) -> QueryResult<M>;
    async fn destroy(&self, id: &Uuid) -> QueryResult<usize>;
}
