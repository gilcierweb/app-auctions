use diesel::{ExpressionMethods, QueryDsl, RunQueryDsl};
use uuid::Uuid;

use crate::db::schema::reports;
use crate::models::report::{NewReport, Report};
use crate::repositories::base::BaseRepo;
use crate::repositories::reports_repository::IReportRepository;

#[async_trait::async_trait]
impl IReportRepository for BaseRepo {
    async fn all(&self) -> diesel::QueryResult<Vec<Report>> {
        self.run(move |conn| reports::table.load(conn)).await
    }

    async fn find(&self, id: &Uuid) -> diesel::QueryResult<Report> {
        let id = *id;
        self.run(move |conn| reports::table.find(id).first(conn))
            .await
    }

    async fn create(&self, item: &NewReport) -> diesel::QueryResult<Report> {
        let item = item.clone();
        self.run(move |conn| diesel::insert_into(reports::table).values(&item).get_result(conn))
            .await
    }

    async fn update(&self, id: &Uuid, item: &NewReport) -> diesel::QueryResult<Report> {
        let id = *id;
        let item = item.clone();
        self.run(move |conn| diesel::update(reports::table.find(id)).set(&item).get_result(conn))
            .await
    }

    async fn destroy(&self, id: &Uuid) -> diesel::QueryResult<usize> {
        let id = *id;
        self.run(move |conn| diesel::delete(reports::table.find(id)).execute(conn))
            .await
    }

    async fn list_by_status(&self, status: i32) -> diesel::QueryResult<Vec<Report>> {
        self.run(move |conn| {
            reports::table
                .filter(reports::status.eq(status))
                .order(reports::created_at.desc())
                .load(conn)
        })
        .await
    }
}
