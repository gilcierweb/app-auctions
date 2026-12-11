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
use std::time::Duration;

use actix_web::body::to_bytes;
use actix_web::http::StatusCode;
use actix_web::{App, test, web};
use bigdecimal::BigDecimal;
use deadpool::managed::Pool;
use deadpool_redis::{Config as RedisConfig, Runtime};
use diesel::{ExpressionMethods, QueryDsl};
use diesel_async::pooled_connection::AsyncDieselConnectionManager;
use diesel_async::{AsyncConnection, AsyncPgConnection, RunQueryDsl};
use futures::channel::oneshot;
use serde_json::{Value, json};
use time::OffsetDateTime;
use uuid::Uuid;

use backend::config::test_config::test_config;
use backend::controllers::{
    auctions_controller, conversations_controller, finance_controller, keys_controller,
    messages_controller, notifications_controller, reports_controller, social_controller,
    ws_controller,
};
use backend::db::schema::{auction_bids, auctions, user_keys, wallets};
use backend::middleware::auth::{JwtAuth, JwtAuthConfig, create_token, domain_public_routes};
use backend::models::auction::NewAuction;
use backend::models::auction_bid::NewAuctionBid;
use backend::models::profile::NewProfile;
use backend::repositories::AppContainer;
use backend::repositories::auctions_repository::AUCTION_STATUS_OPEN;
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

fn token_with_role(subject: Uuid, profile_id: Uuid, role: i32) -> String {
    let config = test_config();
    create_token(
        subject,
        profile_id,
        role,
        &config.jwt_secret,
        3600,
        &config.jwt_audience,
    )
    .expect("failed to mint the test token")
}

fn token(subject: Uuid, profile_id: Uuid) -> String {
    token_with_role(subject, profile_id, 3)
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

/// Serializes the tests that close due auctions: the close is global, so two
/// of them running in parallel against the same database would close each
/// other's auctions.
static CLOSE_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

fn decimal(value: &Value) -> f64 {
    match value {
        Value::String(text) => text.parse().expect("decimal string"),
        other => other.as_f64().expect("decimal number"),
    }
}

#[actix_web::test]
async fn editing_an_auction_keeps_its_coordinates() {
    let db = TestDb::new().await;
    let app = domain_app!(db);
    let (seller_id, seller_profile) = subject(&db).await;
    let seller = token(seller_id, seller_profile);

    let resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/auctions")
            .insert_header(bearer(&seller))
            .set_json(json!({
                "title": format!("Mapa {}", &Uuid::new_v4().to_string()[..8]),
                "start_at": "2026-01-01T00:00:00Z",
                "end_at": "2027-01-01T00:00:00Z",
                "starting_price": "100.00",
                "min_increment": "10.00",
                "lat": "1.23",
                "lng": "4.56",
            }))
            .to_request(),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::CREATED);
    let created = body_json(resp).await;
    let auction_id = created["id"].as_str().expect("auction id").to_string();

    // The edit form sends no coordinates: the stored ones must survive.
    let resp = test::call_service(
        &app,
        test::TestRequest::patch()
            .uri(&format!("/api/v1/auctions/{auction_id}"))
            .insert_header(bearer(&seller))
            .set_json(json!({
                "title": format!("Mapa editado {}", &Uuid::new_v4().to_string()[..8]),
                "start_at": "2026-01-01T00:00:00Z",
                "end_at": "2027-01-01T00:00:00Z",
                "starting_price": "100.00",
                "min_increment": "10.00",
            }))
            .to_request(),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::OK);
    let updated = body_json(resp).await;
    assert!((decimal(&updated["lat"]) - 1.23).abs() < 1e-6);
    assert!((decimal(&updated["lng"]) - 4.56).abs() < 1e-6);
}

#[actix_web::test]
async fn a_member_cannot_delete_another_members_message() {
    let db = TestDb::new().await;
    let app = domain_app!(db);
    let (sender_id, sender_profile) = subject(&db).await;
    let (member_id, member_profile) = subject(&db).await;
    let sender = token(sender_id, sender_profile);
    let member = token(member_id, member_profile);

    let resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/conversations")
            .insert_header(bearer(&sender))
            .set_json(json!({ "participant_user_id": member_id }))
            .to_request(),
    )
    .await;
    assert!(resp.status().is_success());
    let conversation = body_json(resp).await;
    let conversation_id = conversation["id"].as_str().expect("conversation id");

    let resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri(&format!("/api/v1/conversations/{conversation_id}/messages"))
            .insert_header(bearer(&sender))
            .set_json(json!({ "ciphertext": [1, 2, 3], "iv": "iv", "message_type": 1 }))
            .to_request(),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::CREATED);
    let message = body_json(resp).await;
    let message_id = message["id"].as_str().expect("message id");

    // A member of the conversation cannot delete a message they did not send.
    let resp = test::call_service(
        &app,
        test::TestRequest::delete()
            .uri(&format!(
                "/api/v1/conversations/{conversation_id}/messages/{message_id}"
            ))
            .insert_header(bearer(&member))
            .to_request(),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);

    // The sender can.
    let resp = test::call_service(
        &app,
        test::TestRequest::delete()
            .uri(&format!(
                "/api/v1/conversations/{conversation_id}/messages/{message_id}"
            ))
            .insert_header(bearer(&sender))
            .to_request(),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::NO_CONTENT);
}

#[actix_web::test]
async fn a_withdrawal_requires_the_callers_wallet_and_balance() {
    let db = TestDb::new().await;
    let app = domain_app!(db);
    let (holder_id, holder_profile) = subject(&db).await;
    let (other_id, other_profile) = subject(&db).await;
    let holder = token(holder_id, holder_profile);
    let other = token(other_id, other_profile);

    // GET /wallet opens the wallet on first read.
    let resp = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/wallet")
            .insert_header(bearer(&holder))
            .to_request(),
    )
    .await;
    // 201 when the first read creates the wallet.
    assert!(resp.status().is_success());
    let wallet = body_json(resp).await;
    let wallet_id = wallet["id"].as_str().expect("wallet id").to_string();

    let resp = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/wallet")
            .insert_header(bearer(&other))
            .to_request(),
    )
    .await;
    assert!(resp.status().is_success());
    let other_wallet = body_json(resp).await;
    let other_wallet_id = other_wallet["id"].as_str().expect("wallet id").to_string();

    // Filing against another wallet is refused.
    let resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/withdrawals")
            .insert_header(bearer(&holder))
            .set_json(json!({ "wallet_id": other_wallet_id, "amount": "5.00" }))
            .to_request(),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);

    // More than the available balance is refused.
    let resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/withdrawals")
            .insert_header(bearer(&holder))
            .set_json(json!({ "wallet_id": wallet_id, "amount": "5.00" }))
            .to_request(),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);

    // With the funds available, the request is accepted.
    let mut conn = db.pool().get().await.expect("connection");
    diesel::update(wallets::table.find(Uuid::parse_str(&wallet_id).expect("wallet uuid")))
        .set(wallets::available_balance.eq("10.00".parse::<BigDecimal>().expect("decimal")))
        .execute(&mut *conn)
        .await
        .expect("fund wallet");
    drop(conn);

    let resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/withdrawals")
            .insert_header(bearer(&holder))
            .set_json(json!({ "wallet_id": wallet_id, "amount": "5.00" }))
            .to_request(),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::CREATED);
}

#[actix_web::test]
async fn only_an_admin_records_wallet_ledger_rows() {
    let db = TestDb::new().await;
    let app = domain_app!(db);
    let (user_id, profile_id) = subject(&db).await;
    let viewer = token(user_id, profile_id);
    let admin = token_with_role(user_id, profile_id, 1);

    let resp = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/wallet")
            .insert_header(bearer(&viewer))
            .to_request(),
    )
    .await;
    assert!(resp.status().is_success());

    let record = |auth: &str| {
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/wallet/transactions")
                .insert_header(bearer(auth))
                .set_json(json!({ "amount": "1.00" }))
                .to_request(),
        )
    };

    let resp = record(&viewer).await;
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);

    let resp = record(&admin).await;
    assert_eq!(resp.status(), StatusCode::CREATED);
}

#[actix_web::test]
async fn concurrent_key_bundles_never_share_a_one_time_prekey() {
    let db = TestDb::new().await;
    let app = domain_app!(db);
    let (user_id, profile_id) = subject(&db).await;
    let auth = token(user_id, profile_id);

    let resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/keys/upload")
            .insert_header(bearer(&auth))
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

    let otk_id: Uuid = {
        let mut conn = db.pool().get().await.expect("connection");
        user_keys::table
            .filter(user_keys::user_id.eq(user_id))
            .filter(user_keys::used_at.is_null())
            .select(user_keys::id)
            .first(&mut *conn)
            .await
            .expect("the uploaded prekey")
    };

    // Hold the one-time prekey row locked while two bundle reads run: both
    // reads select the key, and only the row lock decides who consumes it.
    let pool = db.pool().clone();
    let (locked_tx, locked_rx) = oneshot::channel::<()>();
    let (release_tx, release_rx) = oneshot::channel::<()>();
    let holder = tokio::spawn(async move {
        let mut conn = pool.get().await.expect("holder connection");
        conn.transaction::<(), diesel::result::Error, _>(async move |conn| {
            user_keys::table
                .find(otk_id)
                .select(user_keys::id)
                .for_update()
                .first::<Uuid>(conn)
                .await?;
            locked_tx.send(()).expect("locked signal");
            release_rx.await.expect("release signal");
            Ok(())
        })
        .await
        .expect("holder transaction");
    });
    locked_rx.await.expect("the prekey is locked");

    let read = || {
        test::call_service(
            &app,
            test::TestRequest::get()
                .uri(&format!("/api/v1/keys/{user_id}"))
                .insert_header(bearer(&auth))
                .to_request(),
        )
    };
    let requests = async { tokio::join!(read(), read()) };
    let release = async {
        tokio::time::sleep(Duration::from_millis(300)).await;
        release_tx.send(()).expect("release");
    };
    let ((first, second), ()) = tokio::join!(requests, release);
    holder.await.expect("holder task");

    let first = body_json(first).await;
    let second = body_json(second).await;
    let handed_out = [first, second]
        .iter()
        .filter(|bundle| !bundle["data"]["one_time_prekey"].is_null())
        .count();
    assert_eq!(handed_out, 1, "the one-time prekey leaves exactly once");
}

#[actix_web::test]
async fn a_bid_committing_during_the_close_is_the_winner() {
    let _close = CLOSE_LOCK.lock().await;
    let db = TestDb::new().await;
    let (seller_id, _) = subject(&db).await;
    let (early_id, _) = subject(&db).await;
    let (late_id, _) = subject(&db).await;
    let config = test_config();
    let container = AppContainer::new(db.pool().clone(), redis_pool(), config);

    let auction = container
        .auctions
        .create(&NewAuction {
            owner_id: seller_id,
            category_id: None,
            title: format!("Corrida {}", &Uuid::new_v4().to_string()[..8]),
            slug: format!("corrida-{}", Uuid::new_v4()),
            description: None,
            status: AUCTION_STATUS_OPEN,
            start_at: OffsetDateTime::now_utc() - time::Duration::hours(2),
            end_at: OffsetDateTime::now_utc() - time::Duration::hours(1),
            starting_price: "100.00".parse().expect("decimal"),
            min_increment: "10.00".parse().expect("decimal"),
            reserve_price: None,
            buy_now_price: None,
            currency: "USD".to_string(),
            location_text: None,
            lat: None,
            lng: None,
            is_featured: false,
        })
        .await
        .expect("auction");
    let auction_id = auction.id;

    // The early bid is the only committed one when the close starts.
    let mut conn = db.pool().get().await.expect("connection");
    diesel::insert_into(auction_bids::table)
        .values(&NewAuctionBid {
            auction_id,
            bidder_id: early_id,
            amount: "100.00".parse().expect("decimal"),
            is_winning: false,
        })
        .execute(&mut *conn)
        .await
        .expect("early bid");
    drop(conn);

    // A bid transaction holds the auction row while the close runs.
    let pool = db.pool().clone();
    let (locked_tx, locked_rx) = oneshot::channel::<()>();
    let (release_tx, release_rx) = oneshot::channel::<()>();
    let holder = tokio::spawn(async move {
        let mut conn = pool.get().await.expect("holder connection");
        conn.transaction::<(), diesel::result::Error, _>(async move |conn| {
            auctions::table
                .find(auction_id)
                .for_update()
                .select(auctions::id)
                .first::<Uuid>(conn)
                .await?;
            locked_tx.send(()).expect("locked signal");
            release_rx.await.expect("release signal");
            diesel::insert_into(auction_bids::table)
                .values(&NewAuctionBid {
                    auction_id,
                    bidder_id: late_id,
                    amount: "200.00".parse().expect("decimal"),
                    is_winning: false,
                })
                .execute(conn)
                .await?;
            Ok(())
        })
        .await
        .expect("holder transaction");
    });
    locked_rx.await.expect("the auction is locked");

    let close = async {
        container
            .auctions
            .close_due_auctions(OffsetDateTime::now_utc())
            .await
            .expect("close")
    };
    let release = async {
        tokio::time::sleep(Duration::from_millis(300)).await;
        release_tx.send(()).expect("release");
    };
    let (closed, ()) = tokio::join!(close, release);
    holder.await.expect("holder task");

    let entry = closed
        .iter()
        .find(|entry| entry.auction_id == auction_id)
        .expect("the auction was closed");
    assert_eq!(
        entry.winner_id,
        Some(late_id),
        "the highest committed bid wins"
    );
}

#[actix_web::test]
async fn a_receipt_needs_the_conversation_membership() {
    let db = TestDb::new().await;
    let app = domain_app!(db);
    let (sender_id, sender_profile) = subject(&db).await;
    let (member_id, member_profile) = subject(&db).await;
    let (outsider_id, outsider_profile) = subject(&db).await;
    let sender = token(sender_id, sender_profile);
    let member = token(member_id, member_profile);
    let outsider = token(outsider_id, outsider_profile);

    let resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/conversations")
            .insert_header(bearer(&sender))
            .set_json(json!({ "participant_user_id": member_id }))
            .to_request(),
    )
    .await;
    assert!(resp.status().is_success());
    let conversation = body_json(resp).await;
    let conversation_id = conversation["id"].as_str().expect("conversation id");

    let resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri(&format!("/api/v1/conversations/{conversation_id}/messages"))
            .insert_header(bearer(&sender))
            .set_json(json!({ "ciphertext": [1, 2, 3], "iv": "iv", "message_type": 1 }))
            .to_request(),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::CREATED);
    let message = body_json(resp).await;
    let message_id = message["id"].as_str().expect("message id");

    let receipt = |auth: &str| {
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri(&format!(
                    "/api/v1/messages/{conversation_id}/{message_id}/receipts"
                ))
                .insert_header(bearer(auth))
                .set_json(json!({ "status": "read" }))
                .to_request(),
        )
    };

    // A member records its receipt...
    let resp = receipt(&member).await;
    assert_eq!(resp.status(), StatusCode::OK);

    // ...an outsider cannot.
    let resp = receipt(&outsider).await;
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);
}

#[actix_web::test]
async fn an_order_cannot_be_placed_for_itself_and_derives_its_total() {
    let db = TestDb::new().await;
    let app = domain_app!(db);
    let (buyer_id, buyer_profile) = subject(&db).await;
    let (seller_id, _) = subject(&db).await;
    let buyer = token(buyer_id, buyer_profile);

    // Buying from yourself is refused before the database check.
    let resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/orders")
            .insert_header(bearer(&buyer))
            .set_json(json!({
                "seller_id": buyer_id,
                "subtotal_amount": "100.00",
            }))
            .to_request(),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);

    // The total is the subtotal minus the discount plus the fee.
    let resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/orders")
            .insert_header(bearer(&buyer))
            .set_json(json!({
                "seller_id": seller_id,
                "subtotal_amount": "100.00",
                "discount_amount": "10.00",
                "fee_amount": "5.00",
            }))
            .to_request(),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::CREATED);
    let order = body_json(resp).await;
    assert!((decimal(&order["total_amount"]) - 95.0).abs() < 1e-9);
    assert_eq!(
        order["buyer_id"].as_str(),
        Some(buyer_id.to_string().as_str())
    );
}

#[actix_web::test]
async fn a_duplicate_favorite_or_like_is_a_conflict() {
    let db = TestDb::new().await;
    let app = domain_app!(db);
    let (seller_id, seller_profile) = subject(&db).await;
    let (fan_id, fan_profile) = subject(&db).await;
    let seller = token(seller_id, seller_profile);
    let fan = token(fan_id, fan_profile);

    let resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/auctions")
            .insert_header(bearer(&seller))
            .set_json(json!({
                "title": format!("Favorito {}", &Uuid::new_v4().to_string()[..8]),
                "start_at": "2026-01-01T00:00:00Z",
                "end_at": "2027-01-01T00:00:00Z",
                "starting_price": "100.00",
                "min_increment": "10.00",
            }))
            .to_request(),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::CREATED);
    let auction = body_json(resp).await;
    let auction_id = auction["id"].as_str().expect("auction id");

    for (action, route) in [("favorite", "favorite"), ("like", "like")] {
        let send = || {
            test::call_service(
                &app,
                test::TestRequest::post()
                    .uri(&format!("/api/v1/auctions/{auction_id}/{route}"))
                    .insert_header(bearer(&fan))
                    .to_request(),
            )
        };
        assert_eq!(send().await.status(), StatusCode::CREATED, "{action} once");
        assert_eq!(
            send().await.status(),
            StatusCode::CONFLICT,
            "{action} twice"
        );
    }
}

#[actix_web::test]
async fn the_invoice_is_issued_once_and_an_unknown_order_is_a_404() {
    let db = TestDb::new().await;
    let app = domain_app!(db);
    let (buyer_id, buyer_profile) = subject(&db).await;
    let (seller_id, _) = subject(&db).await;
    let buyer = token(buyer_id, buyer_profile);

    let resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/orders")
            .insert_header(bearer(&buyer))
            .set_json(json!({ "seller_id": seller_id, "subtotal_amount": "100.00" }))
            .to_request(),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::CREATED);
    let order = body_json(resp).await;
    let order_id = order["id"].as_str().expect("order id");

    let invoice = || {
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri(&format!("/api/v1/orders/{order_id}/invoice"))
                .insert_header(bearer(&buyer))
                .to_request(),
        )
    };
    let resp = invoice().await;
    assert_eq!(resp.status(), StatusCode::CREATED);
    let first = body_json(resp).await;
    let resp = invoice().await;
    assert_eq!(resp.status(), StatusCode::OK);
    let second = body_json(resp).await;
    assert_eq!(first["id"], second["id"]);

    // A missing order is a 404, not a database error.
    let resp = test::call_service(
        &app,
        test::TestRequest::get()
            .uri(&format!("/api/v1/orders/{}", Uuid::new_v4()))
            .insert_header(bearer(&buyer))
            .to_request(),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}

#[actix_web::test]
async fn nearby_search_validates_coordinates_and_skips_ended_auctions() {
    let db = TestDb::new().await;
    let app = domain_app!(db);
    let (seller_id, seller_profile) = subject(&db).await;
    let seller = token(seller_id, seller_profile);

    let open = |title: String, end_at: &'static str, start_at: &'static str| {
        test::TestRequest::post()
            .uri("/api/v1/auctions")
            .insert_header(bearer(&seller))
            .set_json(json!({
                "title": title,
                "start_at": start_at,
                "end_at": end_at,
                "starting_price": "100.00",
                "min_increment": "10.00",
                "lat": "10.0",
                "lng": "10.0",
            }))
            .to_request()
    };

    let resp = test::call_service(
        &app,
        open(
            format!("Aberto {}", &Uuid::new_v4().to_string()[..8]),
            "2027-01-01T00:00:00Z",
            "2026-01-01T00:00:00Z",
        ),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::CREATED);
    let open_id = body_json(resp).await["id"]
        .as_str()
        .expect("auction id")
        .to_string();

    let resp = test::call_service(
        &app,
        open(
            format!("Encerrado {}", &Uuid::new_v4().to_string()[..8]),
            "2020-01-01T00:00:00Z",
            "2019-01-01T00:00:00Z",
        ),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::CREATED);
    let ended_id = body_json(resp).await["id"]
        .as_str()
        .expect("auction id")
        .to_string();

    // A latitude outside the valid range is a client error, not a database one.
    let resp = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/auctions/nearby?lat=999&lng=10&radius_km=100")
            .to_request(),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);

    let resp = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/auctions/nearby?lat=10&lng=10&radius_km=100")
            .to_request(),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::OK);
    let body = body_json(resp).await;
    let ids: Vec<&str> = body["data"]
        .as_array()
        .expect("data array")
        .iter()
        .filter_map(|auction| auction["id"].as_str())
        .collect();
    assert!(
        ids.contains(&open_id.as_str()),
        "the open auction is listed"
    );
    assert!(
        !ids.contains(&ended_id.as_str()),
        "the ended auction is not"
    );
}

#[actix_web::test]
async fn a_bid_below_the_reserve_does_not_win_the_close() {
    let _close = CLOSE_LOCK.lock().await;
    let db = TestDb::new().await;
    let (seller_id, _) = subject(&db).await;
    let (bidder_id, _) = subject(&db).await;
    let config = test_config();
    let container = AppContainer::new(db.pool().clone(), redis_pool(), config);

    let auction = |reserve: Option<&str>| {
        let container = &container;
        let reserve = reserve.map(|value| value.parse().expect("decimal"));
        async move {
            container
                .auctions
                .create(&NewAuction {
                    owner_id: seller_id,
                    category_id: None,
                    title: format!("Reserva {}", &Uuid::new_v4().to_string()[..8]),
                    slug: format!("reserva-{}", Uuid::new_v4()),
                    description: None,
                    status: AUCTION_STATUS_OPEN,
                    start_at: OffsetDateTime::now_utc() - time::Duration::hours(2),
                    end_at: OffsetDateTime::now_utc() - time::Duration::hours(1),
                    starting_price: "100.00".parse().expect("decimal"),
                    min_increment: "10.00".parse().expect("decimal"),
                    reserve_price: reserve,
                    buy_now_price: None,
                    currency: "USD".to_string(),
                    location_text: None,
                    lat: None,
                    lng: None,
                    is_featured: false,
                })
                .await
                .expect("auction")
        }
    };
    let below = auction(Some("500.00")).await;
    let reached = auction(Some("500.00")).await;

    let mut conn = db.pool().get().await.expect("connection");
    for (auction_id, amount) in [(below.id, "100.00"), (reached.id, "600.00")] {
        diesel::insert_into(auction_bids::table)
            .values(&NewAuctionBid {
                auction_id,
                bidder_id,
                amount: amount.parse().expect("decimal"),
                is_winning: false,
            })
            .execute(&mut *conn)
            .await
            .expect("bid");
    }
    drop(conn);

    let closed = container
        .auctions
        .close_due_auctions(OffsetDateTime::now_utc())
        .await
        .expect("close");

    let below = closed
        .iter()
        .find(|entry| entry.auction_id == below.id)
        .expect("closed below");
    assert_eq!(
        below.winner_id, None,
        "a bid below the reserve does not win"
    );
    let reached = closed
        .iter()
        .find(|entry| entry.auction_id == reached.id)
        .expect("closed reached");
    assert_eq!(reached.winner_id, Some(bidder_id), "the reserve is reached");
}

#[actix_web::test]
async fn tracking_a_view_moves_the_counter() {
    let db = TestDb::new().await;
    let app = domain_app!(db);
    let (seller_id, seller_profile) = subject(&db).await;
    let (viewer_id, viewer_profile) = subject(&db).await;
    let seller = token(seller_id, seller_profile);
    let viewer = token(viewer_id, viewer_profile);

    let resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/auctions")
            .insert_header(bearer(&seller))
            .set_json(json!({
                "title": format!("Vista {}", &Uuid::new_v4().to_string()[..8]),
                "start_at": "2026-01-01T00:00:00Z",
                "end_at": "2027-01-01T00:00:00Z",
                "starting_price": "100.00",
                "min_increment": "10.00",
            }))
            .to_request(),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::CREATED);
    let auction_id = body_json(resp).await["id"]
        .as_str()
        .expect("auction id")
        .to_string();

    let resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri(&format!("/api/v1/auctions/{auction_id}/views"))
            .insert_header(bearer(&viewer))
            .set_json(json!({}))
            .to_request(),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::CREATED);

    let resp = test::call_service(
        &app,
        test::TestRequest::get()
            .uri(&format!("/api/v1/auctions/{auction_id}"))
            .to_request(),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::OK);
    let auction = body_json(resp).await;
    let auction = auction.get("data").unwrap_or(&auction);
    assert_eq!(auction["view_count"].as_i64(), Some(1));
}
