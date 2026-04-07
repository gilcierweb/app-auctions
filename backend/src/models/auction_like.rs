use chrono::{DateTime, Utc};
use diesel::{AsChangeset, Insertable, Queryable, Selectable};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::db::schema::auction_likes;

#[derive(Serialize, Deserialize, Debug, Clone, Queryable, Selectable)]
#[diesel(table_name = auction_likes)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct AuctionLike {
    pub user_id: Uuid,
    pub auction_id: Uuid,
    pub created_at: DateTime<Utc>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Insertable, AsChangeset)]
#[diesel(table_name = auction_likes)]
pub struct NewAuctionLike {
    pub user_id: Uuid,
    pub auction_id: Uuid,
    pub created_at: DateTime<Utc>,
}
