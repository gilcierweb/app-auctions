//! The reports the users open and the moderators resolve.

use actix_web::{HttpResponse, get, patch, post, web};
use serde::Deserialize;
use time::OffsetDateTime;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::errors::{AppError, AppResult};
use crate::middleware::auth::AuthUser;
use crate::models::report::NewReport;
use crate::repositories::container::AppContainer;

/// The status of a report nobody resolved yet.
const REPORT_STATUS_OPEN: i32 = 1;

/// Refuses the request when the subject is not an administrator.
fn require_admin(user: &AuthUser) -> AppResult<()> {
    if user.is_admin() {
        Ok(())
    } else {
        Err(AppError::Forbidden(t!("users.not_authorized").into_owned()))
    }
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateReportRequest {
    pub target_type: i32,
    pub target_id: Uuid,
    pub reason: String,
    pub details: Option<String>,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct ListReportsQuery {
    pub status: Option<i32>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateReportRequest {
    pub status: i32,
}

// POST /api/v1/reports
/// Opens a report against a target.
#[utoipa::path(
    post,
    path = "/api/v1/reports",
    tag = "reports",
    request_body = CreateReportRequest,
    responses(
        (status = 201, description = "The created report"),
        (status = 400, description = "Invalid payload"),
        (status = 401, description = "Authentication required"),
        (status = 500, description = "Database error")
    ),
    security(("bearer_auth" = []))
)]
#[post("/reports")]
pub async fn create_report(
    user: AuthUser,
    container: web::Data<AppContainer>,
    body: web::Json<CreateReportRequest>,
) -> AppResult<HttpResponse> {
    let body = body.into_inner();
    let report = container
        .reports
        .create(&NewReport {
            reporter_id: user.claims().sub,
            target_type: body.target_type,
            target_id: body.target_id,
            reason: body.reason.clone(),
            details: body.details.clone(),
            status: REPORT_STATUS_OPEN,
            resolved_by: None,
            resolved_at: None,
        })
        .await
        .map_err(AppError::Database)?;

    Ok(HttpResponse::Created().json(report))
}

// GET /api/v1/admin/reports
/// Lists the reports, optionally filtered by status.
///
/// Requires an administrator.
#[utoipa::path(
    get,
    path = "/api/v1/admin/reports",
    tag = "reports",
    params(ListReportsQuery),
    responses(
        (status = 200, description = "The reports"),
        (status = 401, description = "Authentication required"),
        (status = 403, description = "Administrator required"),
        (status = 500, description = "Database error")
    ),
    security(("bearer_auth" = []))
)]
#[get("/reports")]
pub async fn list_reports(
    user: AuthUser,
    container: web::Data<AppContainer>,
    query: web::Query<ListReportsQuery>,
) -> AppResult<HttpResponse> {
    require_admin(&user)?;

    let items = match query.status {
        Some(status) => container
            .reports
            .list_by_status(status)
            .await
            .map_err(AppError::Database)?,
        None => container.reports.all().await.map_err(AppError::Database)?,
    };

    Ok(HttpResponse::Ok().json(items))
}

// PATCH /api/v1/admin/reports/{id}
/// Resolves a report.
///
/// Requires an administrator.
#[utoipa::path(
    patch,
    path = "/api/v1/admin/reports/{id}",
    tag = "reports",
    params(("id" = Uuid, Path, description = "The report id")),
    request_body = UpdateReportRequest,
    responses(
        (status = 200, description = "The updated report"),
        (status = 400, description = "Invalid payload"),
        (status = 401, description = "Authentication required"),
        (status = 403, description = "Administrator required"),
        (status = 404, description = "Report not found"),
        (status = 500, description = "Database error")
    ),
    security(("bearer_auth" = []))
)]
#[patch("/reports/{id}")]
pub async fn update_report_status(
    user: AuthUser,
    container: web::Data<AppContainer>,
    path: web::Path<Uuid>,
    body: web::Json<UpdateReportRequest>,
) -> AppResult<HttpResponse> {
    require_admin(&user)?;

    let id = path.into_inner();
    let current = container
        .reports
        .find(&id)
        .await
        .map_err(|error| AppError::from_diesel(error, "Report"))?;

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
                resolved_at: Some(OffsetDateTime::now_utc()),
            },
        )
        .await
        .map_err(AppError::Database)?;

    Ok(HttpResponse::Ok().json(updated))
}

/// The reports a user opens.
pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(create_report);
}

/// The moderation endpoints, mounted under `/admin`.
pub fn admin_config(cfg: &mut web::ServiceConfig) {
    cfg.service(list_reports).service(update_report_status);
}
