use actix_web::web;
use chrono::Utc;
use diesel::{Connection, ExpressionMethods, OptionalExtension, QueryDsl, RunQueryDsl};
use tokio::time::{Duration, MissedTickBehavior};
use uuid::Uuid;

use crate::db::schema::{auction_bids, auctions};
use crate::models::notification::NewNotification;
use crate::repositories::container::AppContainer;
use crate::ws::server::WsMessage;

const AUCTION_STATUS_OPEN: i32 = 1;
const AUCTION_STATUS_CLOSED: i32 = 2;
const SCHEDULER_INTERVAL_SECS: u64 = 30;

/// Info about a closed auction for notifications
struct ClosedAuctionInfo {
    auction_id: Uuid,
    owner_id: Uuid,
    title: String,
    winner_id: Option<Uuid>,
    winning_amount: Option<bigdecimal::BigDecimal>,
}

pub fn spawn_auction_close_scheduler(container: web::Data<AppContainer>) {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(SCHEDULER_INTERVAL_SECS));
        interval.set_missed_tick_behavior(MissedTickBehavior::Skip);

        loop {
            interval.tick().await;
            match close_due_auctions_with_notifications(container.clone()).await {
                Ok((count, auctions_info)) => {
                    if count > 0 {
                        tracing::info!("auction scheduler closed {} auction(s)", count);
                        // Send notifications for each closed auction
                        for info in auctions_info {
                            notify_auction_closed(container.clone(), info).await;
                        }
                    }
                }
                Err(err) => {
                    tracing::error!("auction scheduler error: {err}");
                }
            }
        }
    });
}

async fn close_due_auctions_with_notifications(
    container: web::Data<AppContainer>,
) -> diesel::QueryResult<(usize, Vec<ClosedAuctionInfo>)> {
    let now = Utc::now();

    // First, get auction details before closing them
    let auctions_to_close: Vec<(Uuid, Uuid, String)> = container
        .run(move |conn| {
            auctions::table
                .filter(auctions::status.eq(AUCTION_STATUS_OPEN))
                .filter(auctions::end_at.le(now))
                .select((auctions::id, auctions::owner_id, auctions::title))
                .load(conn)
        })
        .await?;

    if auctions_to_close.is_empty() {
        return Ok((0, vec![]));
    }

    // Collect auction info into owned values to avoid lifetime issues
    let auction_infos: Vec<ClosedAuctionInfo> = auctions_to_close
        .into_iter()
        .map(|(auction_id, owner_id, title)| ClosedAuctionInfo {
            auction_id,
            owner_id,
            title,
            winner_id: None,
            winning_amount: None,
        })
        .collect();

    // Get winner info for each auction in separate calls
    let mut auction_infos_with_winners = Vec::new();
    for info in auction_infos {
        let auction_id = info.auction_id;
        let winner_info: Option<(Uuid, bigdecimal::BigDecimal)> = container
            .run(move |conn| {
                auction_bids::table
                    .filter(auction_bids::auction_id.eq(auction_id))
                    .order((auction_bids::amount.desc(), auction_bids::created_at.desc()))
                    .select((auction_bids::bidder_id, auction_bids::amount))
                    .first(conn)
                    .optional()
            })
            .await?;

        auction_infos_with_winners.push(ClosedAuctionInfo {
            auction_id: info.auction_id,
            owner_id: info.owner_id,
            title: info.title,
            winner_id: winner_info.as_ref().map(|(id, _)| *id),
            winning_amount: winner_info.map(|(_, amount)| amount),
        });
    }

    // Close auctions in a transaction
    let closed_count = container
        .run(move |conn| {
            conn.transaction(|conn| {
                let due_ids: Vec<Uuid> = auctions::table
                    .filter(auctions::status.eq(AUCTION_STATUS_OPEN))
                    .filter(auctions::end_at.le(now))
                    .select(auctions::id)
                    .load(conn)?;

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
        .await?;

    Ok((closed_count, auction_infos_with_winners))
}

async fn notify_auction_closed(container: web::Data<AppContainer>, info: ClosedAuctionInfo) {
    // WebSocket broadcast that auction ended
    let ws_msg = WsMessage::new(
        "auction_ended",
        serde_json::json!({
            "auction_id": info.auction_id,
            "auction_title": info.title,
            "winner_id": info.winner_id,
            "winning_amount": info.winning_amount.as_ref().map(|a| a.to_string()),
        }),
    );
    container.ws_state.broadcast_to_all(ws_msg);

    // Notify the winner (if there is one)
    if let Some(winner_id) = info.winner_id {
        let _ = container
            .notifications
            .create(&NewNotification {
                user_id: winner_id,
                notification_type: 3, // 3 = auction won
                title: "Parabéns! Você venceu o leilão".to_string(),
                payload: serde_json::json!({
                    "auction_id": info.auction_id,
                    "auction_title": info.title,
                    "winning_amount": info.winning_amount.as_ref().map(|a| a.to_string()),
                }),
                read_at: None,
            })
            .await;

        // Real-time notification to winner
        let winner_ws_msg = WsMessage::new(
            "auction_won",
            serde_json::json!({
                "auction_id": info.auction_id,
                "auction_title": info.title,
                "winning_amount": info.winning_amount.as_ref().map(|a| a.to_string()),
            }),
        );
        container.ws_state.send_to_user(winner_id, winner_ws_msg);
    }

    // Notify the owner
    let _ = container
        .notifications
        .create(&NewNotification {
            user_id: info.owner_id,
            notification_type: 4, // 4 = auction ended
            title: if info.winner_id.is_some() {
                "Seu leilão foi encerrado com sucesso".to_string()
            } else {
                "Seu leilão foi encerrado sem lances".to_string()
            },
            payload: serde_json::json!({
                "auction_id": info.auction_id,
                "auction_title": info.title,
                "has_winner": info.winner_id.is_some(),
                "winning_amount": info.winning_amount.as_ref().map(|a| a.to_string()),
            }),
            read_at: None,
        })
        .await;

    // Real-time notification to owner
    let owner_ws_msg = WsMessage::new(
        "auction_ended_owner",
        serde_json::json!({
            "auction_id": info.auction_id,
            "auction_title": info.title,
            "has_winner": info.winner_id.is_some(),
            "winning_amount": info.winning_amount.as_ref().map(|a| a.to_string()),
        }),
    );
    container.ws_state.send_to_user(info.owner_id, owner_ws_msg);
}
