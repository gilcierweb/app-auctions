use actix_web::{HttpResponse, get, patch, put, web};
use chrono::Utc;
use uuid::Uuid;

use crate::errors::{AppError, AppResult};
use crate::middleware::auth::AuthUser;
use crate::models::notification_preference::NewNotificationPreference;
use crate::repositories::container::AppContainer;

#[derive(Debug, serde::Deserialize)]
pub struct UpsertNotificationPreferenceRequest {
    pub channel: i32,
    pub event_type: i32,
    pub is_enabled: bool,
}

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
    
    let unread_count = notifications.iter().filter(|n| n.read_at.is_none()).count();
    
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "notifications": notifications,
        "unread_count": unread_count
    })))
}

#[patch("/notifications/{id}/read")]
pub async fn mark_notification_as_read(
    user: AuthUser,
    container: web::Data<AppContainer>,
    path: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    let id = path.into_inner();

    // Ensure the notification belongs to the current user.
    let mine = container
        .notifications
        .list_by_user(user.claims().sub)
        .await
        .map_err(AppError::Database)?
        .into_iter()
        .any(|n| n.id == id);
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

#[get("/notification-preferences")]
pub async fn list_notification_preferences(
    user: AuthUser,
    container: web::Data<AppContainer>,
) -> AppResult<HttpResponse> {
    let prefs = container
        .notification_preferences
        .list_by_user(user.claims().sub)
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(prefs))
}

#[put("/notification-preferences")]
pub async fn upsert_notification_preference(
    user: AuthUser,
    container: web::Data<AppContainer>,
    body: web::Json<UpsertNotificationPreferenceRequest>,
) -> AppResult<HttpResponse> {
    let pref = container
        .notification_preferences
        .upsert(&NewNotificationPreference {
            user_id: user.claims().sub,
            channel: body.channel,
            event_type: body.event_type,
            is_enabled: body.is_enabled,
            updated_at: Utc::now(),
        })
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(pref))
}
