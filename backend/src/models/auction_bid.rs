use bigdecimal::BigDecimal;
use chrono::{DateTime, Utc};
use diesel::{AsChangeset, Insertable, Queryable, Selectable};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::db::schema::auction_bids;

#[derive(Serialize, Deserialize, Debug, Clone, Queryable, Selectable)]
#[diesel(table_name = auction_bids)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct AuctionBid {
    pub id: Uuid,
    pub auction_id: Uuid,
    pub bidder_id: Uuid,
    pub amount: BigDecimal,
    pub is_winning: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Insertable, AsChangeset)]
#[diesel(table_name = auction_bids)]
pub struct NewAuctionBid {
    pub auction_id: Uuid,
    pub bidder_id: Uuid,
    pub amount: BigDecimal,
    pub is_winning: bool,
}
