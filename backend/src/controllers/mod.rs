pub mod auctions_controller;
pub mod audit_logs_controller;
pub mod auth_controller;
pub mod conversations_controller;
pub mod finance_controller;
pub mod generic_controller;
pub mod health_controller;
pub mod keys_controller;
pub mod messages_controller;
pub mod metrics_controller;
pub mod notifications_controller;
pub mod permissions_controller;
pub mod profile_controller;
pub mod reports_controller;
pub mod roles_controller;
pub mod social_controller;
pub mod upload_controller;
pub mod users_controller;
pub mod webhooks_controller;
pub mod ws_controller;

use actix_web::HttpResponse;
use diesel::QueryResult;
use serde::Serialize;

use crate::errors::{AppError, AppResult};

/// Turns the result of a read into its response.
///
/// A missing record answers 404 and every other failure answers 500 with the
/// message of the error envelope of the platform — the raw cause never
/// reaches the client.
pub(crate) fn handle_result<T: Serialize>(result: QueryResult<T>) -> AppResult<HttpResponse> {
    match result {
        Ok(data) => Ok(HttpResponse::Ok().json(data)),
        Err(diesel::result::Error::NotFound) => Err(AppError::NotFound("Resource".to_string())),
        Err(error) => Err(AppError::Database(error)),
    }
}

/// Turns the result of a write into its response.
pub(crate) fn handle_result_created<T: Serialize>(
    result: QueryResult<T>,
) -> AppResult<HttpResponse> {
    match result {
        Ok(data) => Ok(HttpResponse::Created().json(data)),
        Err(diesel::result::Error::NotFound) => Err(AppError::NotFound("Resource".to_string())),
        Err(error) => Err(AppError::Database(error)),
    }
}

/// Turns the result of a delete into its response.
pub(crate) fn handle_result_no_content(result: QueryResult<usize>) -> AppResult<HttpResponse> {
    match result {
        Ok(_) => Ok(HttpResponse::NoContent().finish()),
        Err(diesel::result::Error::NotFound) => Err(AppError::NotFound("Resource".to_string())),
        Err(error) => Err(AppError::Database(error)),
    }
}
