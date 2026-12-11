use async_trait::async_trait;
use diesel::QueryResult;
use diesel::{ExpressionMethods, QueryDsl};
use diesel_async::RunQueryDsl;
use uuid::Uuid;

use crate::DbPoolExt;
use crate::db::schema::reports;
use crate::models::report::{NewReport, Report};
use crate::repositories::domain_repository::DomainRepository;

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

#[async_trait::async_trait]
impl IReportRepository for DomainRepository {
    async fn all(&self) -> diesel::QueryResult<Vec<Report>> {
        self.db
            .run(move |conn| Box::pin(async move { reports::table.load(conn).await }))
            .await
    }

    async fn find(&self, id: &Uuid) -> diesel::QueryResult<Report> {
        let id = *id;
        self.db
            .run(move |conn| Box::pin(async move { reports::table.find(id).first(conn).await }))
            .await
    }

    async fn create(&self, item: &NewReport) -> diesel::QueryResult<Report> {
        let item = item.clone();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::insert_into(reports::table)
                        .values(&item)
                        .get_result(conn)
                        .await
                })
            })
            .await
    }

    async fn update(&self, id: &Uuid, item: &NewReport) -> diesel::QueryResult<Report> {
        let id = *id;
        let item = item.clone();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::update(reports::table.find(id))
                        .set(&item)
                        .get_result(conn)
                        .await
                })
            })
            .await
    }

    async fn destroy(&self, id: &Uuid) -> diesel::QueryResult<usize> {
        let id = *id;
        self.db
            .run(move |conn| {
                Box::pin(async move { diesel::delete(reports::table.find(id)).execute(conn).await })
            })
            .await
    }

    async fn list_by_status(&self, status: i32) -> diesel::QueryResult<Vec<Report>> {
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    reports::table
                        .filter(reports::status.eq(status))
                        .order(reports::created_at.desc())
                        .load(conn)
                        .await
                })
            })
            .await
    }
}
