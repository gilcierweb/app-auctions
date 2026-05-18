use actix_web::{HttpRequest, HttpResponse, get};

use crate::middleware::security_context::extract_security_context;

#[get("/health")]
pub async fn health_check(req: HttpRequest) -> HttpResponse {
    if let Err(err) = extract_security_context(&req) {
        return HttpResponse::Unauthorized().json(serde_json::json!({
            "error": err.to_string()
        }));
    }

    HttpResponse::Ok().json(serde_json::json!({
        "status": t!("health.status"),
        "version": env!("CARGO_PKG_VERSION"),
        "timestamp": chrono::Utc::now().to_rfc3339()
    }))
}
