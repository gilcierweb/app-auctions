//! Integration tests of the auction domain routes.
//!
//! Mounts the production domain stack (`JwtAuth` with the method-aware
//! public routes) and proves three things per path: the public read is open,
//! the write of the same path needs a token, and an unknown id is a 404
//! rather than a missing route.
//!
//! Prerequisites:
//! - Postgres running at DATABASE_URL_TEST
//! - Migrations applied: `diesel migration run --database-url $DATABASE_URL_TEST`

use std::sync::Arc;

use actix_web::http::StatusCode;
use actix_web::{App, test, web};
use deadpool::managed::Pool;
use deadpool_redis::{Config as RedisConfig, Runtime};
use diesel_async::AsyncPgConnection;
use diesel_async::pooled_connection::AsyncDieselConnectionManager;
use uuid::Uuid;

use backend::config::test_config::test_config;
use backend::controllers::{
    auctions_controller, conversations_controller, finance_controller, keys_controller,
    messages_controller, notifications_controller, reports_controller, social_controller,
    ws_controller,
};
use backend::middleware::auth::{JwtAuth, JwtAuthConfig, create_token, domain_public_routes};
use backend::repositories::AppContainer;

struct TestDb {
    pool: Pool<AsyncDieselConnectionManager<AsyncPgConnection>>,
}

impl TestDb {
    async fn new() -> Self {
        let manager = AsyncDieselConnectionManager::<AsyncPgConnection>::new(database_url());
        let pool = Pool::builder(manager)
            .max_size(4)
            .build()
            .expect("Failed to create pool");
        Self { pool }
    }

    fn pool(&self) -> &Pool<AsyncDieselConnectionManager<AsyncPgConnection>> {
        &self.pool
    }
}

fn database_url() -> String {
    std::env::var("DATABASE_URL_TEST")
        .unwrap_or_else(|_| "postgres://postgres:postgres@localhost:5432/test_db".to_string())
}

fn redis_pool() -> deadpool_redis::Pool {
    let redis_url =
        std::env::var("REDIS_URL_TEST").unwrap_or_else(|_| "redis://127.0.0.1:6379".to_string());
    let mut cfg = RedisConfig::from_url(&redis_url);
    cfg.pool = Some(deadpool_redis::PoolConfig::new(5));
    cfg.create_pool(Some(Runtime::Tokio1))
        .expect("Failed to create Redis pool")
}

/// A bearer token for a subject with the given presentation role.
fn token(subject: Uuid, role: i32) -> String {
    let config = test_config();
    create_token(
        subject,
        Uuid::new_v4(),
        role,
        &config.jwt_secret,
        3600,
        &config.jwt_audience,
    )
    .expect("failed to mint the test token")
}

fn bearer(token: &str) -> (&'static str, String) {
    ("Authorization", format!("Bearer {token}"))
}

/// The production domain stack, without the API key and rate limit layers.
macro_rules! domain_app {
    ($db:expr) => {{
        let config = Arc::new(test_config());
        let redis = redis_pool();
        let container = web::Data::new(AppContainer::new(
            $db.pool().clone(),
            redis.clone(),
            (*config).clone(),
        ));

        test::init_service(
            App::new()
                .app_data(container)
                .service(
                    web::scope("/api/v1")
                        // The moderation endpoints are registered before the
                        // prefix-less domain scope, exactly like the router.
                        .service(
                            web::scope("/admin")
                                .wrap(JwtAuth::new(JwtAuthConfig::new(vec![])))
                                .configure(reports_controller::admin_config),
                        )
                        .service(
                            web::scope("")
                                .wrap(JwtAuth::new(JwtAuthConfig::new(domain_public_routes())))
                                .configure(auctions_controller::config)
                                .configure(finance_controller::config)
                                .configure(conversations_controller::config)
                                .configure(messages_controller::config)
                                .configure(notifications_controller::config)
                                .configure(social_controller::config)
                                .configure(keys_controller::config)
                                .configure(ws_controller::config)
                                .configure(reports_controller::config),
                        ),
                ),
        )
        .await
    }};
}

#[actix_web::test]
async fn browsing_is_public_and_bidding_needs_a_token() {
    let db = TestDb::new().await;
    let app = domain_app!(db);

    let resp = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/auctions")
            .to_request(),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::OK, "the catalogue is public");

    let err = test::try_call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/auctions")
            .to_request(),
    )
    .await
    .expect_err("the write of the same path needs a token");
    assert_eq!(
        err.as_response_error().status_code(),
        StatusCode::UNAUTHORIZED
    );

    let auction_id = Uuid::new_v4();
    let resp = test::call_service(
        &app,
        test::TestRequest::get()
            .uri(&format!("/api/v1/auctions/{auction_id}/bids"))
            .to_request(),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::OK, "the bids are public");

    let err = test::try_call_service(
        &app,
        test::TestRequest::post()
            .uri(&format!("/api/v1/auctions/{auction_id}/bids"))
            .to_request(),
    )
    .await
    .expect_err("bidding needs a token");
    assert_eq!(
        err.as_response_error().status_code(),
        StatusCode::UNAUTHORIZED
    );
}

#[actix_web::test]
async fn an_authenticated_read_reaches_its_handler() {
    let db = TestDb::new().await;
    let app = domain_app!(db);
    let token = token(Uuid::new_v4(), 3);

    let resp = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/notifications")
            .insert_header(bearer(&token))
            .to_request(),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::OK);

    let err = test::try_call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/notifications")
            .to_request(),
    )
    .await
    .expect_err("reading the notifications needs a token");
    assert_eq!(
        err.as_response_error().status_code(),
        StatusCode::UNAUTHORIZED
    );
}

#[actix_web::test]
async fn a_registered_route_with_an_unknown_id_is_a_404() {
    let db = TestDb::new().await;
    let app = domain_app!(db);

    let resp = test::call_service(
        &app,
        test::TestRequest::get()
            .uri(&format!("/api/v1/auctions/{}", Uuid::new_v4()))
            .to_request(),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);

    let err = test::try_call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/definitely-not-a-route")
            .to_request(),
    )
    .await
    .expect_err("the authenticated scope answers before the 404");
    assert_eq!(
        err.as_response_error().status_code(),
        StatusCode::UNAUTHORIZED
    );
}

#[actix_web::test]
async fn the_moderation_routes_live_under_admin() {
    let db = TestDb::new().await;
    let app = domain_app!(db);

    let err = test::try_call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/admin/reports")
            .to_request(),
    )
    .await
    .expect_err("moderation needs a token");
    assert_eq!(
        err.as_response_error().status_code(),
        StatusCode::UNAUTHORIZED
    );

    let viewer = token(Uuid::new_v4(), 3);
    let resp = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/admin/reports")
            .insert_header(bearer(&viewer))
            .to_request(),
    )
    .await;
    assert_eq!(
        resp.status(),
        StatusCode::FORBIDDEN,
        "a viewer is not an administrator"
    );
}
