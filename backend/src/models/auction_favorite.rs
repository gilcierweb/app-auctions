use diesel::{AsChangeset, Insertable, Queryable, Selectable};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::db::schema::auction_favorites;

#[derive(Serialize, Deserialize, Debug, Clone, Queryable, Selectable)]
#[diesel(table_name = auction_favorites)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct AuctionFavorite {
    pub user_id: Uuid,
    pub auction_id: Uuid,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub created_at: OffsetDateTime,
}

#[derive(Serialize, Deserialize, Debug, Clone, Insertable, AsChangeset)]
#[diesel(table_name = auction_favorites)]
pub struct NewAuctionFavorite {
    pub user_id: Uuid,
    pub auction_id: Uuid,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub created_at: OffsetDateTime,
}
