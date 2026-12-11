//! Integration tests of the auction lifecycle.
//!
//! The stack is the production domain one: `JwtAuth` with the method-aware
//! public routes. A seller opens an auction, a bidder bids (and is refused
//! below the minimum), the bidder buys it now, the order appears in its list
//! and the seller reads the notifications the bids produced.
//!
//! Prerequisites:
//! - Postgres running at DATABASE_URL_TEST
//! - Migrations applied: `diesel migration run --database-url $DATABASE_URL_TEST`

use std::sync::Arc;

use actix_web::body::to_bytes;
use actix_web::http::StatusCode;
use actix_web::{App, test, web};
use deadpool::managed::Pool;
use deadpool_redis::{Config as RedisConfig, Runtime};
use diesel_async::pooled_connection::AsyncDieselConnectionManager;
use diesel_async::{AsyncPgConnection, RunQueryDsl};
use serde_json::{Value, json};
use uuid::Uuid;

use backend::config::test_config::test_config;
use backend::controllers::{
    auctions_controller, conversations_controller, finance_controller, keys_controller,
    messages_controller, notifications_controller, reports_controller, social_controller,
    ws_controller,
};
use backend::middleware::auth::{JwtAuth, JwtAuthConfig, create_token, domain_public_routes};
use backend::models::profile::NewProfile;
use backend::repositories::AppContainer;
use backend::security::SecurityService;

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

/// Creates a user with its profile and returns (user id, profile id).
async fn subject(db: &TestDb) -> (Uuid, Uuid) {
    let mut conn = db.pool().get().await.expect("Failed to get connection");

    #[derive(diesel::QueryableByName)]
    struct IdRow {
        #[diesel(sql_type = diesel::sql_types::Uuid)]
        id: Uuid,
    }

    let config = test_config();
    let security =
        SecurityService::from_config(&config).expect("failed to build the security service");
    let email = format!("{}@example.com", Uuid::new_v4());
    let protected_email = security
        .protect_email(&email)
        .expect("email protection failed");

    let user = diesel::sql_query(
        "INSERT INTO users (email_blind_index, email_encrypted, encryption_key_version) \
         VALUES ($1, $2, $3) RETURNING id",
    )
    .bind::<diesel::sql_types::Bytea, _>(&protected_email.blind_index)
    .bind::<diesel::sql_types::Bytea, _>(&protected_email.encrypted)
    .bind::<diesel::sql_types::Integer, _>(protected_email.key_version)
    .get_result::<IdRow>(&mut *conn)
    .await
    .expect("user insert failed");

    let mut profile = NewProfile::for_user(user.id, protected_email.key_version);
    profile.nickname = Some(format!("user-{}", &user.id.to_string()[..8]));
    diesel::insert_into(backend::db::schema::profiles::table)
        .values(&profile)
        .execute(&mut *conn)
        .await
        .expect("profile insert failed");

    #[derive(diesel::QueryableByName)]
    struct ProfileIdRow {
        #[diesel(sql_type = diesel::sql_types::Uuid)]
        id: Uuid,
    }
    let profile_id = diesel::sql_query("SELECT id FROM profiles WHERE user_id = $1")
        .bind::<diesel::sql_types::Uuid, _>(user.id)
        .get_result::<ProfileIdRow>(&mut *conn)
        .await
        .expect("profile lookup failed")
        .id;

    (user.id, profile_id)
}

fn token(subject: Uuid, profile_id: Uuid) -> String {
    let config = test_config();
    create_token(
        subject,
        profile_id,
        3,
        &config.jwt_secret,
        3600,
        &config.jwt_audience,
    )
    .expect("failed to mint the test token")
}

fn bearer(token: &str) -> (&'static str, String) {
    ("Authorization", format!("Bearer {token}"))
}

async fn body_json(response: actix_web::dev::ServiceResponse) -> Value {
    let bytes = to_bytes(response.into_body()).await.expect("body read");
    serde_json::from_slice(&bytes).expect("valid json body")
}

macro_rules! domain_app {
    ($db:expr) => {{
        let config = Arc::new(test_config());
        let redis = redis_pool();
        let container = web::Data::new(AppContainer::new(
            $db.pool().clone(),
            redis.clone(),
            (*config).clone(),
        ));
        let ws_state = web::Data::new(backend::ws::WsRedisState::new(
            redis.clone(),
            backend::ws::WsLimits::default(),
        ));

        test::init_service(
            App::new().app_data(container).app_data(ws_state).service(
                web::scope("/api/v1")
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
        )
        .await
    }};
}

#[actix_web::test]
async fn an_auction_is_opened_bid_and_bought() {
    let db = TestDb::new().await;
    let app = domain_app!(db);
    let (seller_id, seller_profile) = subject(&db).await;
    let (bidder_id, bidder_profile) = subject(&db).await;
    let seller = token(seller_id, seller_profile);
    let bidder = token(bidder_id, bidder_profile);

    // The seller opens an auction inside its window.
    let resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/auctions")
            .insert_header(bearer(&seller))
            .set_json(json!({
                "title": format!("Relógio antigo {}", &Uuid::new_v4().to_string()[..8]),
                "start_at": "2026-01-01T00:00:00Z",
                "end_at": "2027-01-01T00:00:00Z",
                "starting_price": "100.00",
                "min_increment": "10.00",
                "buy_now_price": "500.00",
            }))
            .to_request(),
    )
    .await;
    if resp.status() != StatusCode::CREATED {
        let status = resp.status();
        let body = body_json(resp).await;
        panic!("auction creation failed: {status} {body}");
    }
    let auction = body_json(resp).await;
    let auction_id = auction["id"].as_str().expect("auction id");

    // The first bid opens at the starting price.
    let resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri(&format!("/api/v1/auctions/{auction_id}/bids"))
            .insert_header(bearer(&bidder))
            .set_json(json!({ "amount": "100.00" }))
            .to_request(),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::CREATED);

    // A bid below the highest bid plus the minimum increment is refused.
    let resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri(&format!("/api/v1/auctions/{auction_id}/bids"))
            .insert_header(bearer(&bidder))
            .set_json(json!({ "amount": "105.00" }))
            .to_request(),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::UNPROCESSABLE_ENTITY);

    // Buying it now closes the auction and opens the order.
    let resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri(&format!("/api/v1/auctions/{auction_id}/buy-now"))
            .insert_header(bearer(&bidder))
            .to_request(),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::CREATED);
    let purchase = body_json(resp).await;
    let total = purchase["order"]["total_amount"]
        .as_str()
        .expect("the total is a decimal string");
    assert_eq!(total.parse::<f64>().expect("a decimal"), 500.0);

    // The order is in the buyer's list.
    let resp = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/orders/me")
            .insert_header(bearer(&bidder))
            .to_request(),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::OK);
    let orders = body_json(resp).await;
    assert!(orders.as_array().is_some_and(|orders| !orders.is_empty()));

    // A closed auction accepts no more bids.
    let resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri(&format!("/api/v1/auctions/{auction_id}/bids"))
            .insert_header(bearer(&bidder))
            .set_json(json!({ "amount": "600.00" }))
            .to_request(),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);

    // The seller was told about the bid.
    let resp = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/notifications")
            .insert_header(bearer(&seller))
            .to_request(),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::OK);
    let notifications = body_json(resp).await;
    assert!(
        notifications["unread_count"].as_i64().unwrap_or(0) >= 1,
        "the seller has an unread notification"
    );
}

#[actix_web::test]
async fn the_key_bundle_is_uploaded_and_consumed_once() {
    let db = TestDb::new().await;
    let app = domain_app!(db);
    let (user_id, profile_id) = subject(&db).await;
    let token = token(user_id, profile_id);

    let resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/keys/upload")
            .insert_header(bearer(&token))
            .set_json(json!({
                "identity_key": "identity",
                "signed_prekey": "signed",
                "signed_signature": "signature",
                "one_time_prekeys": ["otk-1"],
            }))
            .to_request(),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::OK);

    // The first read hands out the one-time prekey...
    let resp = test::call_service(
        &app,
        test::TestRequest::get()
            .uri(&format!("/api/v1/keys/{user_id}"))
            .insert_header(bearer(&token))
            .to_request(),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::OK);
    let bundle = body_json(resp).await;
    assert_eq!(bundle["data"]["identity_key"], "identity");
    assert_eq!(bundle["data"]["one_time_prekey"], "otk-1");

    // ...and the second read has no unused one left.
    let resp = test::call_service(
        &app,
        test::TestRequest::get()
            .uri(&format!("/api/v1/keys/{user_id}"))
            .insert_header(bearer(&token))
            .to_request(),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::OK);
    let bundle = body_json(resp).await;
    assert!(bundle["data"]["one_time_prekey"].is_null());
}

#[actix_web::test]
async fn the_websocket_token_is_minted_for_a_session() {
    let db = TestDb::new().await;
    let app = domain_app!(db);
    let (user_id, profile_id) = subject(&db).await;
    let token = token(user_id, profile_id);

    let resp = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/ws/token")
            .insert_header(bearer(&token))
            .to_request(),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::OK);
    let body = body_json(resp).await;
    assert!(
        body["token"]
            .as_str()
            .is_some_and(|token| !token.is_empty())
    );
}
