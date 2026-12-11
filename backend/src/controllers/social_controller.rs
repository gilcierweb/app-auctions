//! The social graph: who follows whom and who blocked whom.

use actix_web::{HttpResponse, delete, get, post, web};
use serde::Deserialize;
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::errors::{AppError, AppResult};
use crate::middleware::auth::AuthUser;
use crate::models::user_block::NewUserBlock;
use crate::models::user_follow::NewUserFollow;
use crate::repositories::container::AppContainer;

#[derive(Debug, Deserialize, ToSchema)]
pub struct BlockUserRequest {
    pub reason: Option<String>,
}

// POST /api/v1/users/{id}/follow
/// Follows a user on behalf of the caller.
#[utoipa::path(
    post,
    path = "/api/v1/users/{id}/follow",
    tag = "social",
    params(("id" = Uuid, Path, description = "The followed user id")),
    responses(
        (status = 201, description = "The created follow"),
        (status = 401, description = "Authentication required"),
        (status = 500, description = "Database error")
    ),
    security(("bearer_auth" = []))
)]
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
            created_at: OffsetDateTime::now_utc(),
        })
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Created().json(created))
}

// DELETE /api/v1/users/{id}/follow
/// Stops following a user.
#[utoipa::path(
    delete,
    path = "/api/v1/users/{id}/follow",
    tag = "social",
    params(("id" = Uuid, Path, description = "The followed user id")),
    responses(
        (status = 204, description = "Follow removed"),
        (status = 401, description = "Authentication required"),
        (status = 500, description = "Database error")
    ),
    security(("bearer_auth" = []))
)]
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

// GET /api/v1/users/{id}/followers
/// Lists the followers of a user.
#[utoipa::path(
    get,
    path = "/api/v1/users/{id}/followers",
    tag = "social",
    params(("id" = Uuid, Path, description = "The user id")),
    responses(
        (status = 200, description = "The followers"),
        (status = 401, description = "Authentication required"),
        (status = 500, description = "Database error")
    ),
    security(("bearer_auth" = []))
)]
#[get("/users/{id}/followers")]
pub async fn list_followers(
    _user: AuthUser,
    container: web::Data<AppContainer>,
    path: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    let followers = container
        .user_follows
        .list_followers(path.into_inner())
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(followers))
}

// GET /api/v1/users/{id}/following
/// Lists the users a user follows.
#[utoipa::path(
    get,
    path = "/api/v1/users/{id}/following",
    tag = "social",
    params(("id" = Uuid, Path, description = "The user id")),
    responses(
        (status = 200, description = "The followed users"),
        (status = 401, description = "Authentication required"),
        (status = 500, description = "Database error")
    ),
    security(("bearer_auth" = []))
)]
#[get("/users/{id}/following")]
pub async fn list_following(
    _user: AuthUser,
    container: web::Data<AppContainer>,
    path: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    let following = container
        .user_follows
        .list_following(path.into_inner())
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(following))
}

// POST /api/v1/users/{id}/block
/// Blocks a user on behalf of the caller.
#[utoipa::path(
    post,
    path = "/api/v1/users/{id}/block",
    tag = "social",
    params(("id" = Uuid, Path, description = "The blocked user id")),
    request_body = BlockUserRequest,
    responses(
        (status = 201, description = "The created block"),
        (status = 400, description = "Invalid payload"),
        (status = 401, description = "Authentication required"),
        (status = 500, description = "Database error")
    ),
    security(("bearer_auth" = []))
)]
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
            created_at: OffsetDateTime::now_utc(),
        })
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Created().json(created))
}

// DELETE /api/v1/users/{id}/block
/// Unblocks a user.
#[utoipa::path(
    delete,
    path = "/api/v1/users/{id}/block",
    tag = "social",
    params(("id" = Uuid, Path, description = "The blocked user id")),
    responses(
        (status = 204, description = "Block removed"),
        (status = 401, description = "Authentication required"),
        (status = 500, description = "Database error")
    ),
    security(("bearer_auth" = []))
)]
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

// GET /api/v1/users/{id}/blocked
/// Lists the users blocked by a user.
///
/// Requires an administrator or the user itself.
#[utoipa::path(
    get,
    path = "/api/v1/users/{id}/blocked",
    tag = "social",
    params(("id" = Uuid, Path, description = "The user id")),
    responses(
        (status = 200, description = "The blocked users"),
        (status = 401, description = "Authentication required"),
        (status = 403, description = "Administrator or the user itself required"),
        (status = 500, description = "Database error")
    ),
    security(("bearer_auth" = []))
)]
#[get("/users/{id}/blocked")]
pub async fn list_blocked(
    user: AuthUser,
    container: web::Data<AppContainer>,
    path: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    let user_id = path.into_inner();

    if user.claims().sub != user_id && !user.is_admin() {
        return Err(AppError::Forbidden(t!("users.not_authorized").into_owned()));
    }

    let blocked = container
        .user_blocks
        .list_by_blocker(user_id)
        .await
        .map_err(AppError::Database)?;

    Ok(HttpResponse::Ok().json(blocked))
}

/// The follows and the blocks.
pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(follow_user)
        .service(unfollow_user)
        .service(list_followers)
        .service(list_following)
        .service(block_user)
        .service(unblock_user)
        .service(list_blocked);
}
