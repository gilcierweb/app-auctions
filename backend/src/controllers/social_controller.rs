use actix_web::{HttpResponse, delete, get, post, web};
use chrono::Utc;
use uuid::Uuid;

use crate::errors::{AppError, AppResult};
use crate::middleware::auth::AuthUser;
use crate::models::user_block::NewUserBlock;
use crate::models::user_follow::NewUserFollow;
use crate::repositories::container::AppContainer;

#[derive(Debug, serde::Deserialize)]
pub struct BlockUserRequest {
    pub reason: Option<String>,
}

#[post("/users/{id}/follow")]
pub async fn follow_user(
    user: AuthUser,
    container: web::Data<AppContainer>,
    path: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    let created = container
        .user_follows
        .create(&NewUserFollow {
            follower_id: user.claims().sub,
            followed_id: path.into_inner(),
            created_at: Utc::now(),
        })
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Created().json(created))
}

#[delete("/users/{id}/follow")]
pub async fn unfollow_user(
    user: AuthUser,
    container: web::Data<AppContainer>,
    path: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    container
        .user_follows
        .remove(user.claims().sub, path.into_inner())
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::NoContent().finish())
}

#[get("/users/{id}/followers")]
pub async fn list_followers(
    _user: AuthUser,
    container: web::Data<AppContainer>,
    path: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    let data = container
        .user_follows
        .list_followers(path.into_inner())
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(data))
}

#[get("/users/{id}/following")]
pub async fn list_following(
    _user: AuthUser,
    container: web::Data<AppContainer>,
    path: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    let data = container
        .user_follows
        .list_following(path.into_inner())
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(data))
}

#[post("/users/{id}/block")]
pub async fn block_user(
    user: AuthUser,
    container: web::Data<AppContainer>,
    path: web::Path<Uuid>,
    body: web::Json<BlockUserRequest>,
) -> AppResult<HttpResponse> {
    let created = container
        .user_blocks
        .create(&NewUserBlock {
            blocker_id: user.claims().sub,
            blocked_id: path.into_inner(),
            reason: body.reason.clone(),
            created_at: Utc::now(),
        })
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Created().json(created))
}

#[delete("/users/{id}/block")]
pub async fn unblock_user(
    user: AuthUser,
    container: web::Data<AppContainer>,
    path: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    container
        .user_blocks
        .remove(user.claims().sub, path.into_inner())
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::NoContent().finish())
}
