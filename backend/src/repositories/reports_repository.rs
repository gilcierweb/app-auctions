use async_trait::async_trait;
use diesel::QueryResult;
use uuid::Uuid;

use crate::models::report::{NewReport, Report};

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait IReportRepository: Send + Sync {
    async fn all(&self) -> QueryResult<Vec<Report>>;
    async fn find(&self, id: &Uuid) -> QueryResult<Report>;
    async fn create(&self, item: &NewReport) -> QueryResult<Report>;
    async fn update(&self, id: &Uuid, item: &NewReport) -> QueryResult<Report>;
    async fn destroy(&self, id: &Uuid) -> QueryResult<usize>;
    async fn list_by_status(&self, status: i32) -> QueryResult<Vec<Report>>;
}

crate::impl_repository_for_trait!(IReportRepository, Report, NewReport);
