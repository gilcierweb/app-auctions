use actix_web::{HttpResponse, get, patch, post, web};
use chrono::Utc;
use uuid::Uuid;

use crate::errors::{AppError, AppResult};
use crate::middleware::auth::AuthUser;
use crate::models::report::NewReport;
use crate::repositories::container::AppContainer;

#[derive(Debug, serde::Deserialize)]
pub struct CreateReportRequest {
    pub target_type: i32,
    pub target_id: Uuid,
    pub reason: String,
    pub details: Option<String>,
}

#[derive(Debug, serde::Deserialize)]
pub struct ListReportsQuery {
    pub status: Option<i32>,
}

#[derive(Debug, serde::Deserialize)]
pub struct UpdateReportRequest {
    pub status: i32,
}

#[post("/reports")]
pub async fn create_report(
    user: AuthUser,
    container: web::Data<AppContainer>,
    body: web::Json<CreateReportRequest>,
) -> AppResult<HttpResponse> {
    let report = container
        .reports
        .create(&NewReport {
            reporter_id: user.claims().sub,
            target_type: body.target_type,
            target_id: body.target_id,
            reason: body.reason.clone(),
            details: body.details.clone(),
            status: 1,
            resolved_by: None,
            resolved_at: None,
        })
        .await
        .map_err(AppError::Database)?;

    Ok(HttpResponse::Created().json(report))
}

#[get("/admin/reports")]
pub async fn list_reports(
    user: AuthUser,
    container: web::Data<AppContainer>,
    query: web::Query<ListReportsQuery>,
) -> AppResult<HttpResponse> {
    if !user.claims().is_admin() {
        return Err(AppError::Forbidden(t!("users.not_authorized").into_owned()));
    }

    let items = if let Some(status) = query.status {
        container
            .reports
            .list_by_status(status)
            .await
            .map_err(AppError::Database)?
    } else {
        container.reports.all().await.map_err(AppError::Database)?
    };

    Ok(HttpResponse::Ok().json(items))
}

#[patch("/admin/reports/{id}")]
pub async fn update_report_status(
    user: AuthUser,
    container: web::Data<AppContainer>,
    path: web::Path<Uuid>,
    body: web::Json<UpdateReportRequest>,
) -> AppResult<HttpResponse> {
    if !user.claims().is_admin() {
        return Err(AppError::Forbidden(t!("users.not_authorized").into_owned()));
    }

    let id = path.into_inner();
    let current = container.reports.find(&id).await.map_err(AppError::Database)?;

    let updated = container
        .reports
        .update(
            &id,
            &NewReport {
                reporter_id: current.reporter_id,
                target_type: current.target_type,
                target_id: current.target_id,
                reason: current.reason,
                details: current.details,
                status: body.status,
                resolved_by: Some(user.claims().sub),
                resolved_at: Some(Utc::now()),
            },
        )
        .await
        .map_err(AppError::Database)?;

    Ok(HttpResponse::Ok().json(updated))
}
