use diesel::{AsChangeset, Insertable, Queryable, Selectable};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::db::schema::auction_images;

#[derive(Serialize, Deserialize, Debug, Clone, Queryable, Selectable)]
#[diesel(table_name = auction_images)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct AuctionImage {
    pub id: Uuid,
    pub auction_id: Uuid,
    pub storage_provider: i32,
    pub url: String,
    pub sort_order: i32,
    pub is_primary: bool,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub created_at: OffsetDateTime,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub updated_at: OffsetDateTime,
}

#[derive(Serialize, Deserialize, Debug, Clone, Insertable, AsChangeset)]
#[diesel(table_name = auction_images)]
pub struct NewAuctionImage {
    pub auction_id: Uuid,
    pub storage_provider: i32,
    pub url: String,
    pub sort_order: i32,
    pub is_primary: bool,
}
