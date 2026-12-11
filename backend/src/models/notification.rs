use diesel::{AsChangeset, Insertable, Queryable, Selectable};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::db::schema::notifications;

/// A bid landed on the auction of the reader.
pub const TYPE_NEW_BID: i32 = 1;
/// The reader was outbid on an auction.
pub const TYPE_OUTBID: i32 = 2;
/// The reader won an auction.
pub const TYPE_AUCTION_WON: i32 = 3;
/// An auction of the reader ended.
pub const TYPE_AUCTION_ENDED: i32 = 4;

#[derive(Serialize, Deserialize, Debug, Clone, Queryable, Selectable)]
#[diesel(table_name = notifications)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct Notification {
    pub id: Uuid,
    pub user_id: Uuid,
    pub notification_type: i32,
    pub title: String,
    pub payload: Value,
    #[serde(with = "crate::utils::wire_time::option")]
    pub read_at: Option<OffsetDateTime>,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub created_at: OffsetDateTime,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub updated_at: OffsetDateTime,
}

#[derive(Serialize, Deserialize, Debug, Clone, Insertable, AsChangeset)]
#[diesel(table_name = notifications)]
pub struct NewNotification {
    pub user_id: Uuid,
    pub notification_type: i32,
    pub title: String,
    pub payload: Value,
    #[serde(with = "crate::utils::wire_time::option")]
    pub read_at: Option<OffsetDateTime>,
}
