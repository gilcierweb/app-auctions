//! The background task that closes the auctions whose end time passed.
//!
//! Every tick asks the repository to close the due auctions in one
//! transaction, then tells the owner and the winner.

use actix_web::web;
use std::time::Duration;
use time::OffsetDateTime;
use tokio::time::MissedTickBehavior;
use uuid::Uuid;

use crate::models::notification::{self, NewNotification};
use crate::repositories::auctions_repository::ClosedAuction;
use crate::repositories::container::AppContainer;
use crate::ws::WsRedisState;
use crate::ws::server::WsMessage;

/// How often the scheduler looks for auctions to close.
pub const SCHEDULER_INTERVAL: Duration = Duration::from_secs(30);

/// Runs forever, closing the due auctions on every tick.
pub async fn run_auction_close_scheduler(
    container: web::Data<AppContainer>,
    ws_state: WsRedisState,
) {
    let mut interval = tokio::time::interval(SCHEDULER_INTERVAL);
    interval.set_missed_tick_behavior(MissedTickBehavior::Skip);

    loop {
        interval.tick().await;

        match container
            .auctions
            .close_due_auctions(OffsetDateTime::now_utc())
            .await
        {
            Ok(closed) => {
                for auction in closed {
                    notify_auction_closed(&container, &ws_state, auction).await;
                }
            },
            Err(error) => tracing::error!(
                event = "auction_scheduler.close_failed",
                error = %error,
                "Failed to close the due auctions"
            ),
        }
    }
}

/// Tells everyone that the auction ended, then notifies the winner and the
/// owner.
async fn notify_auction_closed(
    container: &AppContainer,
    ws_state: &WsRedisState,
    auction: ClosedAuction,
) {
    let winning_amount = auction
        .winning_amount
        .as_ref()
        .map(|amount| amount.to_string());

    // The winner's display name, when there is a winner and it has one.
    let winner_name = match auction.winner_id {
        Some(winner_id) => container
            .profiles
            .find_by_user_id(&winner_id)
            .await
            .ok()
            .flatten()
            .and_then(|profile| profile.nickname),
        None => None,
    };

    let ended = WsMessage::new(
        "auction_ended",
        serde_json::json!({
            "auction_id": auction.auction_id,
            "auction_title": auction.title,
            "winner_id": auction.winner_id,
            "winning_amount": winning_amount,
            "currency": auction.currency,
        }),
    );
    let _ = ws_state.broadcast_to_all(&ended).await;

    if let Some(winner_id) = auction.winner_id {
        let _ = container
            .notifications
            .create(&NewNotification {
                user_id: winner_id,
                notification_type: notification::TYPE_AUCTION_WON,
                title: t!("notifications.auction_won_title").into_owned(),
                payload: serde_json::json!({
                    "auction_id": auction.auction_id,
                    "auction_title": auction.title,
                    "winning_amount": winning_amount,
                    "currency": auction.currency,
                }),
                read_at: None,
            })
            .await;

        send_to_user(
            container,
            ws_state,
            winner_id,
            WsMessage::new(
                "auction_won",
                serde_json::json!({
                    "auction_id": auction.auction_id,
                    "auction_title": auction.title,
                    "winning_amount": winning_amount,
                    "currency": auction.currency,
                }),
            ),
        )
        .await;
    }

    let owner_title = if auction.winner_id.is_some() {
        t!("notifications.auction_ended_title")
    } else {
        t!("notifications.auction_ended_without_winner_title")
    };
    let _ = container
        .notifications
        .create(&NewNotification {
            user_id: auction.owner_id,
            notification_type: notification::TYPE_AUCTION_ENDED,
            title: owner_title.into_owned(),
            payload: serde_json::json!({
                "auction_id": auction.auction_id,
                "auction_title": auction.title,
                "has_winner": auction.winner_id.is_some(),
                "winner_name": winner_name,
                "winning_amount": winning_amount,
                "currency": auction.currency,
            }),
            read_at: None,
        })
        .await;

    send_to_user(
        container,
        ws_state,
        auction.owner_id,
        WsMessage::new(
            "auction_ended_owner",
            serde_json::json!({
                "auction_id": auction.auction_id,
                "auction_title": auction.title,
                "has_winner": auction.winner_id.is_some(),
                "winner_name": winner_name,
                "winning_amount": winning_amount,
                "currency": auction.currency,
            }),
        ),
    )
    .await;
}

/// Sends a socket message to the profile of a user.
///
/// The socket addresses the profile, not the user: the handler keeps a map
/// keyed by profile id.
async fn send_to_user(
    container: &AppContainer,
    ws_state: &WsRedisState,
    user_id: Uuid,
    message: WsMessage,
) {
    if let Some(profile) = container
        .profiles
        .find_by_user_id(&user_id)
        .await
        .ok()
        .flatten()
    {
        let _ = ws_state.send_to_user(profile.id, &message).await;
    }
}
