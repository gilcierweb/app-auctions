use actix_web::web;
use chrono::Utc;
use diesel::{Connection, ExpressionMethods, OptionalExtension, QueryDsl, RunQueryDsl};
use tokio::time::{Duration, MissedTickBehavior};
use uuid::Uuid;

use crate::db::schema::{auction_bids, auctions};
use crate::repositories::container::AppContainer;

const AUCTION_STATUS_OPEN: i32 = 1;
const AUCTION_STATUS_CLOSED: i32 = 2;
const SCHEDULER_INTERVAL_SECS: u64 = 30;

pub fn spawn_auction_close_scheduler(container: web::Data<AppContainer>) {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(SCHEDULER_INTERVAL_SECS));
        interval.set_missed_tick_behavior(MissedTickBehavior::Skip);

        loop {
            interval.tick().await;
            match close_due_auctions(container.clone()).await {
                Ok(closed) if closed > 0 => {
                    tracing::info!("auction scheduler closed {} auction(s)", closed);
                }
                Ok(_) => {}
                Err(err) => {
                    tracing::error!("auction scheduler error: {err}");
                }
            }
        }
    });
}

async fn close_due_auctions(container: web::Data<AppContainer>) -> diesel::QueryResult<usize> {
    container
        .run(move |conn| {
            conn.transaction(|conn| {
                let now = Utc::now();

                let due_ids: Vec<Uuid> = auctions::table
                    .filter(auctions::status.eq(AUCTION_STATUS_OPEN))
                    .filter(auctions::end_at.le(now))
                    .select(auctions::id)
                    .load(conn)?;

                if due_ids.is_empty() {
                    return Ok(0);
                }

                for auction_id in &due_ids {
                    let highest_id = auction_bids::table
                        .filter(auction_bids::auction_id.eq(*auction_id))
                        .order((auction_bids::amount.desc(), auction_bids::created_at.desc()))
                        .select(auction_bids::id)
                        .first::<Uuid>(conn)
                        .optional()?;

                    diesel::update(
                        auction_bids::table.filter(auction_bids::auction_id.eq(*auction_id)),
                    )
                    .set(auction_bids::is_winning.eq(false))
                    .execute(conn)?;

                    if let Some(bid_id) = highest_id {
                        diesel::update(auction_bids::table.find(bid_id))
                            .set(auction_bids::is_winning.eq(true))
                            .execute(conn)?;
                    }
                }

                let closed = diesel::update(auctions::table.filter(auctions::id.eq_any(&due_ids)))
                    .set((auctions::status.eq(AUCTION_STATUS_CLOSED), auctions::updated_at.eq(now)))
                    .execute(conn)?;

                Ok(closed)
            })
        })
        .await
}
