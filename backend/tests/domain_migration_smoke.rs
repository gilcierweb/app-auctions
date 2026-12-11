//! Smoke test for the auction-domain migrations.
//!
//! Prerequisites: Postgres at DATABASE_URL_TEST with the migrations applied.
//!
//! The domain migrations run after the boilerplate ones and reference the
//! boilerplate `users` table, so this test proves the boundary: a row written
//! to `users` is referenceable by the domain tables, and the money columns
//! keep the NUMERIC(14,2) precision.

use backend::DbPoolExt;
use backend::db::database::DBPool;
use diesel::prelude::*;
use diesel_async::RunQueryDsl;
use diesel_async::pooled_connection::AsyncDieselConnectionManager;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

use backend::db::schema::{auction_bids, auction_categories, auctions, users};

/// NUMERIC(14,2) as the domain stores it: two decimal places, no float.
fn money(value: &str) -> bigdecimal::BigDecimal {
    value.parse().expect("a decimal amount")
}

fn database_url() -> String {
    std::env::var("DATABASE_URL_TEST")
        .unwrap_or_else(|_| "postgres://postgres:postgres@localhost:5432/test_db".to_string())
}

fn pool() -> DBPool {
    let manager =
        AsyncDieselConnectionManager::<diesel_async::AsyncPgConnection>::new(database_url());
    deadpool::managed::Pool::builder(manager)
        .max_size(2)
        .build()
        .expect("Failed to create pool")
}

#[tokio::test]
async fn a_domain_row_references_the_boilerplate_user_and_keeps_its_precision() {
    let pool = pool();

    pool.run(|conn| {
        Box::pin(async move {
            let now = OffsetDateTime::now_utc();

            let user_id = Uuid::new_v4();
            diesel::insert_into(users::table)
                .values((
                    users::id.eq(user_id),
                    users::email_blind_index.eq(Uuid::new_v4().as_bytes().to_vec()),
                    users::email_encrypted.eq(Uuid::new_v4().as_bytes().to_vec()),
                    users::encrypted_password.eq("unusable-test-hash"),
                    users::created_at.eq(now),
                    users::updated_at.eq(now),
                ))
                .execute(conn)
                .await
                .expect("insert the boilerplate user");

            let category_id = Uuid::new_v4();
            diesel::insert_into(auction_categories::table)
                .values((
                    auction_categories::id.eq(category_id),
                    auction_categories::name.eq("Smoke category"),
                    auction_categories::slug.eq(format!("smoke-{}", Uuid::new_v4())),
                    auction_categories::is_active.eq(true),
                    auction_categories::created_at.eq(now),
                    auction_categories::updated_at.eq(now),
                ))
                .execute(conn)
                .await
                .expect("insert the category");

            let auction_id = Uuid::new_v4();
            diesel::insert_into(auctions::table)
                .values((
                    auctions::id.eq(auction_id),
                    auctions::owner_id.eq(user_id),
                    auctions::category_id.eq(Some(category_id)),
                    auctions::title.eq("Smoke auction"),
                    auctions::slug.eq(format!("smoke-{}", Uuid::new_v4())),
                    auctions::status.eq(1),
                    auctions::start_at.eq(now),
                    auctions::end_at.eq(now + Duration::hours(1)),
                    auctions::starting_price.eq(money("100.00")),
                    auctions::min_increment.eq(money("5.00")),
                    auctions::currency.eq("USD"),
                    auctions::created_at.eq(now),
                    auctions::updated_at.eq(now),
                ))
                .execute(conn)
                .await
                .expect("insert the auction");

            let bid_id = Uuid::new_v4();
            diesel::insert_into(auction_bids::table)
                .values((
                    auction_bids::id.eq(bid_id),
                    auction_bids::auction_id.eq(auction_id),
                    auction_bids::bidder_id.eq(user_id),
                    auction_bids::amount.eq(money("105.00")),
                    auction_bids::is_winning.eq(true),
                    auction_bids::created_at.eq(now),
                    auction_bids::updated_at.eq(now),
                ))
                .execute(conn)
                .await
                .expect("insert the bid");

            let (owner_id, amount): (Uuid, bigdecimal::BigDecimal) = auction_bids::table
                .inner_join(auctions::table)
                .filter(auction_bids::id.eq(bid_id))
                .select((auctions::owner_id, auction_bids::amount))
                .first(conn)
                .await
                .expect("read the bid back");

            assert_eq!(owner_id, user_id);
            assert_eq!(amount, money("105.00"));

            diesel::delete(auction_bids::table.filter(auction_bids::id.eq(bid_id)))
                .execute(conn)
                .await
                .expect("delete the bid");
            diesel::delete(auctions::table.filter(auctions::id.eq(auction_id)))
                .execute(conn)
                .await
                .expect("delete the auction");
            diesel::delete(
                auction_categories::table.filter(auction_categories::id.eq(category_id)),
            )
            .execute(conn)
            .await
            .expect("delete the category");
            diesel::delete(users::table.filter(users::id.eq(user_id)))
                .execute(conn)
                .await
                .expect("delete the user");

            Ok(())
        })
    })
    .await
    .expect("the domain migration smoke test writes and reads back its rows");
}
