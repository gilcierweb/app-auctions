//! The end-to-end encryption keys of the users.
//!
//! The server never sees a private key: it stores the public bundle of a
//! user and hands it to the peers that want to write to it.

use actix_web::{HttpResponse, get, post, web};
use uuid::Uuid;

use crate::errors::AppResult;
use crate::middleware::auth::AuthUser;
use crate::repositories::container::AppContainer;
use crate::services::e2e_keys_service::{E2eKeysService, KeyBundleResponse, UploadKeysRequest};

// POST /api/v1/keys/upload
/// Uploads the end-to-end encryption bundle of the caller.
#[utoipa::path(
    post,
    path = "/api/v1/keys/upload",
    tag = "keys",
    request_body = UploadKeysRequest,
    responses(
        (status = 200, description = "The keys were stored"),
        (status = 400, description = "Invalid payload"),
        (status = 401, description = "Authentication required"),
        (status = 500, description = "Database error")
    ),
    security(("bearer_auth" = []))
)]
#[post("/keys/upload")]
pub async fn upload_keys(
    container: web::Data<AppContainer>,
    user: AuthUser,
    body: web::Json<UploadKeysRequest>,
) -> AppResult<HttpResponse> {
    E2eKeysService::upload_keys(container.get_ref(), user.claims().sub, body.into_inner()).await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "status": "success",
        "message": t!("keys.uploaded").into_owned()
    })))
}

// GET /api/v1/keys/{user_id}
/// Reads the prekey bundle of a peer.
///
/// The one-time prekey leaves the server once: it is consumed by this read.
#[utoipa::path(
    get,
    path = "/api/v1/keys/{user_id}",
    tag = "keys",
    params(("user_id" = Uuid, Path, description = "The user whose bundle is read")),
    responses(
        (status = 200, description = "The key bundle", body = KeyBundleResponse),
        (status = 401, description = "Authentication required"),
        (status = 404, description = "The user has no keys registered"),
        (status = 500, description = "Database error")
    ),
    security(("bearer_auth" = []))
)]
#[get("/keys/{user_id}")]
pub async fn get_prekey_bundle(
    container: web::Data<AppContainer>,
    user: AuthUser,
    path: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    // The bundle of a peer is only read by an authenticated subject.
    let _ = user;

    let bundle = E2eKeysService::fetch_bundle(container.get_ref(), path.into_inner()).await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "status": "success",
        "data": bundle
    })))
}

/// The key bundles of the users.
pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(upload_keys).service(get_prekey_bundle);
}
