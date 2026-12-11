use bigdecimal::BigDecimal;
use diesel::{AsChangeset, Insertable, Queryable, QueryableByName, Selectable};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::db::schema::auctions;

#[derive(Serialize, Deserialize, Debug, Clone, Queryable, QueryableByName, Selectable)]
#[diesel(table_name = auctions)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct Auction {
    pub id: Uuid,
    pub owner_id: Uuid,
    pub category_id: Option<Uuid>,
    pub title: String,
    pub slug: String,
    pub description: Option<String>,
    pub status: i32,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub start_at: OffsetDateTime,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub end_at: OffsetDateTime,
    pub starting_price: BigDecimal,
    pub min_increment: BigDecimal,
    pub reserve_price: Option<BigDecimal>,
    pub buy_now_price: Option<BigDecimal>,
    pub currency: String,
    pub location_text: Option<String>,
    pub lat: Option<BigDecimal>,
    pub lng: Option<BigDecimal>,
    pub is_featured: bool,
    pub view_count: i64,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub created_at: OffsetDateTime,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub updated_at: OffsetDateTime,
}

#[derive(Serialize, Deserialize, Debug, Clone, Insertable, AsChangeset)]
#[diesel(table_name = auctions)]
pub struct NewAuction {
    pub owner_id: Uuid,
    pub category_id: Option<Uuid>,
    pub title: String,
    pub slug: String,
    pub description: Option<String>,
    pub status: i32,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub start_at: OffsetDateTime,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub end_at: OffsetDateTime,
    pub starting_price: BigDecimal,
    pub min_increment: BigDecimal,
    pub reserve_price: Option<BigDecimal>,
    pub buy_now_price: Option<BigDecimal>,
    pub currency: String,
    pub location_text: Option<String>,
    pub lat: Option<BigDecimal>,
    pub lng: Option<BigDecimal>,
    pub is_featured: bool,
}
