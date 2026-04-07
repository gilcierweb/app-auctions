#![allow(dead_code)]

use actix_web::{HttpResponse, web};
use uuid::Uuid;

use crate::{errors::AppError, middleware::auth::AuthUser, repositories::container::AppContainer};

#[derive(serde::Serialize)]
pub struct ProfileResponse {
    pub id: Uuid,
    pub user_id: Uuid,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub nickname: Option<String>,
    pub bio: Option<String>,
    pub avatar_url: Option<String>,
    pub status: bool,
    pub social_network: serde_json::Value,
}

#[derive(serde::Deserialize)]
pub struct UpdateProfileRequest {
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub nickname: Option<String>,
    pub bio: Option<String>,
    pub avatar_url: Option<String>,
}

fn decode_profile_field(value: &Option<Vec<u8>>) -> Option<String> {
    value
        .as_ref()
        .map(|bytes| String::from_utf8_lossy(bytes).to_string())
}

/// GET /api/v1/profile
#[actix_web::get("/profile")]
pub async fn get_profile(
    user: AuthUser,
    container: web::Data<AppContainer>,
) -> Result<HttpResponse, AppError> {
    let user_id = user.claims().sub;

    let profile = container
        .profiles
        .find_by_user_id(&user_id)
        .await
        .map_err(AppError::Database)?
        .ok_or_else(|| AppError::NotFound(t!("users.profile_not_found").into_owned()))?;

    Ok(HttpResponse::Ok().json(ProfileResponse {
        id: profile.id,
        user_id: profile.user_id,
        first_name: decode_profile_field(&profile.first_name_enc),
        last_name: decode_profile_field(&profile.last_name_enc),
        nickname: profile.nickname,
        bio: profile.bio,
        avatar_url: profile.avatar_url,
        status: profile.status,
        social_network: profile.social_network,
    }))
}

/// PATCH /api/v1/profile
#[actix_web::patch("/profile")]
pub async fn update_profile(
    user: AuthUser,
    body: web::Json<UpdateProfileRequest>,
    container: web::Data<AppContainer>,
) -> Result<HttpResponse, AppError> {
    let user_id = user.claims().sub;

    let profile = container
        .profiles
        .find_by_user_id(&user_id)
        .await
        .map_err(AppError::Database)?
        .ok_or_else(|| AppError::NotFound(t!("users.profile_not_found").into_owned()))?;

    let new_profile = crate::models::profile::NewProfile {
        user_id: profile.user_id,
        first_name_enc: body
            .first_name
            .as_ref()
            .map(|value| value.as_bytes().to_vec())
            .or_else(|| profile.first_name_enc.clone()),
        last_name_enc: body
            .last_name
            .as_ref()
            .map(|value| value.as_bytes().to_vec())
            .or_else(|| profile.last_name_enc.clone()),
        phone_enc: profile.phone_enc.clone(),
        nickname: body.nickname.clone().or(profile.nickname.clone()),
        bio: body.bio.clone().or(profile.bio.clone()),
        birthday: profile.birthday,
        avatar_url: body.avatar_url.clone().or(profile.avatar_url.clone()),
        status: profile.status,
        social_network: profile.social_network.clone(),
    };

    let _ = container
        .profiles
        .update(&profile.id, &new_profile)
        .await
        .map_err(AppError::Database)?;

    Ok(HttpResponse::Ok().json(serde_json::json!({"message": t!("users.profile_updated")})))
}
