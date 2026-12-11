//! The notifications of a user and the preferences that drive them.

use actix_web::{HttpResponse, delete, get, patch, put, web};
use serde::Deserialize;
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::errors::{AppError, AppResult};
use crate::middleware::auth::AuthUser;
use crate::models::notification_preference::NewNotificationPreference;
use crate::repositories::container::AppContainer;

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpsertNotificationPreferenceRequest {
    pub channel: i32,
    pub event_type: i32,
    pub is_enabled: bool,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct DeleteNotificationPreferenceRequest {
    pub channel: i32,
    pub event_type: i32,
}

// GET /api/v1/notifications
/// Lists the notifications of the caller with the unread count.
#[utoipa::path(
    get,
    path = "/api/v1/notifications",
    tag = "notifications",
    responses(
        (status = 200, description = "The notifications and the unread count"),
        (status = 401, description = "Authentication required"),
        (status = 500, description = "Database error")
    ),
    security(("bearer_auth" = []))
)]
#[get("/notifications")]
pub async fn list_notifications(
    user: AuthUser,
    container: web::Data<AppContainer>,
) -> AppResult<HttpResponse> {
    let notifications = container
        .notifications
        .list_by_user(user.claims().sub)
        .await
        .map_err(AppError::Database)?;

    let unread_count = notifications
        .iter()
        .filter(|notification| notification.read_at.is_none())
        .count();

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "notifications": notifications,
        "unread_count": unread_count
    })))
}

// PATCH /api/v1/notifications/{id}/read
/// Marks a notification of the caller as read.
#[utoipa::path(
    patch,
    path = "/api/v1/notifications/{id}/read",
    tag = "notifications",
    params(("id" = Uuid, Path, description = "The notification id")),
    responses(
        (status = 200, description = "The notification was marked as read"),
        (status = 401, description = "Authentication required"),
        (status = 403, description = "The notification belongs to another user"),
        (status = 500, description = "Database error")
    ),
    security(("bearer_auth" = []))
)]
#[patch("/notifications/{id}/read")]
pub async fn mark_notification_as_read(
    user: AuthUser,
    container: web::Data<AppContainer>,
    path: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    let id = path.into_inner();

    // A notification of another user is not the caller's to read.
    let mine = container
        .notifications
        .list_by_user(user.claims().sub)
        .await
        .map_err(AppError::Database)?
        .into_iter()
        .any(|notification| notification.id == id);
    if !mine {
        return Err(AppError::Forbidden(t!("users.not_authorized").into_owned()));
    }

    container
        .notifications
        .mark_as_read(id)
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(serde_json::json!({ "read": true })))
}

// GET /api/v1/notification-preferences
/// Lists the notification preferences of the caller.
#[utoipa::path(
    get,
    path = "/api/v1/notification-preferences",
    tag = "notifications",
    responses(
        (status = 200, description = "The preferences of the caller"),
        (status = 401, description = "Authentication required"),
        (status = 500, description = "Database error")
    ),
    security(("bearer_auth" = []))
)]
#[get("/notification-preferences")]
pub async fn list_notification_preferences(
    user: AuthUser,
    container: web::Data<AppContainer>,
) -> AppResult<HttpResponse> {
    let preferences = container
        .notification_preferences
        .list_by_user(user.claims().sub)
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(preferences))
}

// PUT /api/v1/notification-preferences
/// Creates or updates one notification preference of the caller.
#[utoipa::path(
    put,
    path = "/api/v1/notification-preferences",
    tag = "notifications",
    request_body = UpsertNotificationPreferenceRequest,
    responses(
        (status = 200, description = "The stored preference"),
        (status = 400, description = "Invalid payload"),
        (status = 401, description = "Authentication required"),
        (status = 500, description = "Database error")
    ),
    security(("bearer_auth" = []))
)]
#[put("/notification-preferences")]
pub async fn upsert_notification_preference(
    user: AuthUser,
    container: web::Data<AppContainer>,
    body: web::Json<UpsertNotificationPreferenceRequest>,
) -> AppResult<HttpResponse> {
    let body = body.into_inner();
    let preference = container
        .notification_preferences
        .upsert(&NewNotificationPreference {
            user_id: user.claims().sub,
            channel: body.channel,
            event_type: body.event_type,
            is_enabled: body.is_enabled,
            updated_at: OffsetDateTime::now_utc(),
        })
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(preference))
}

// DELETE /api/v1/notification-preferences
/// Removes one notification preference of the caller.
#[utoipa::path(
    delete,
    path = "/api/v1/notification-preferences",
    tag = "notifications",
    request_body = DeleteNotificationPreferenceRequest,
    responses(
        (status = 204, description = "Preference removed"),
        (status = 400, description = "Invalid payload"),
        (status = 401, description = "Authentication required"),
        (status = 500, description = "Database error")
    ),
    security(("bearer_auth" = []))
)]
#[delete("/notification-preferences")]
pub async fn delete_notification_preference(
    user: AuthUser,
    container: web::Data<AppContainer>,
    body: web::Json<DeleteNotificationPreferenceRequest>,
) -> AppResult<HttpResponse> {
    container
        .notification_preferences
        .delete(user.claims().sub, body.channel, body.event_type)
        .await
        .map_err(AppError::Database)?;

    Ok(HttpResponse::NoContent().finish())
}

/// The notifications and their preferences.
pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(list_notifications)
        .service(mark_notification_as_read)
        .service(list_notification_preferences)
        .service(upsert_notification_preference)
        .service(delete_notification_preference);
}
