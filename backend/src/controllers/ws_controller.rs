//! The token that opens a WebSocket.
//!
//! The handshake of the socket carries the token in the `auth.` subprotocol
//! header, so the token is minted for the socket alone (`token_use = "ws"`)
//! and never works as an access token.

use actix_web::{HttpResponse, get, web};
use serde::Serialize;
use utoipa::ToSchema;

use crate::errors::AppResult;
use crate::middleware::auth::AuthUser;
use crate::repositories::container::AppContainer;

#[derive(Serialize, ToSchema)]
pub struct WsTokenResponse {
    pub token: String,
}

// GET /api/v1/ws/token
/// Mints the short-lived token that opens the WebSocket.
///
/// The token is minted for the socket alone (`token_use = "ws"`) and never
/// works as an access token.
#[utoipa::path(
    get,
    path = "/api/v1/ws/token",
    tag = "ws",
    responses(
        (status = 200, description = "The WebSocket token", body = WsTokenResponse),
        (status = 401, description = "Authentication required"),
        (status = 500, description = "The credential version is unavailable")
    ),
    security(("bearer_auth" = []))
)]
#[get("/ws/token")]
pub async fn get_ws_token(
    user: AuthUser,
    container: web::Data<AppContainer>,
) -> AppResult<HttpResponse> {
    let user_id = user.claims().sub;
    let profile_id = user.claims().profile_id;
    let role = user.claims().role;

    let credential_version = container
        .access_token_blacklist
        .credential_version(&user_id)
        .await
        .map_err(|error| {
            tracing::error!(
                event = "auth.credential_version_unavailable",
                user_id = %user_id,
                error = %error,
                "Credential version unavailable; failing closed"
            );
            crate::errors::AppError::Internal("Failed to verify session revocation".to_string())
        })?
        .unwrap_or(0);

    #[allow(clippy::get_first)]
    let active_kid = container
        .config
        .jwt_secrets
        .get(0)
        .map(|key| key.kid.as_str());

    let token = crate::middleware::auth::create_token_with_kid_and_credential_version(
        user_id,
        profile_id,
        role,
        &container.config.jwt_secret,
        container.config.jwt_access_expiry_secs,
        crate::middleware::auth::WEBSOCKET_TOKEN_USE,
        active_kid,
        &container.config.jwt_audience,
        Some(credential_version),
    )?;

    Ok(HttpResponse::Ok().json(WsTokenResponse { token }))
}

/// The token of the WebSocket.
pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(get_ws_token);
}
