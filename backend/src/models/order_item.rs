use bigdecimal::BigDecimal;
use diesel::{AsChangeset, Insertable, Queryable, Selectable};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::db::schema::order_items;

#[derive(Serialize, Deserialize, Debug, Clone, Queryable, Selectable)]
#[diesel(table_name = order_items)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct OrderItem {
    pub id: Uuid,
    pub order_id: Uuid,
    pub auction_id: Uuid,
    pub seller_id: Uuid,
    pub title_snapshot: String,
    pub unit_amount: BigDecimal,
    pub quantity: i32,
    pub line_total: BigDecimal,
    pub metadata: Value,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub created_at: OffsetDateTime,
}

#[derive(Serialize, Deserialize, Debug, Clone, Insertable, AsChangeset)]
#[diesel(table_name = order_items)]
pub struct NewOrderItem {
    pub order_id: Uuid,
    pub auction_id: Uuid,
    pub seller_id: Uuid,
    pub title_snapshot: String,
    pub unit_amount: BigDecimal,
    pub quantity: i32,
    pub line_total: BigDecimal,
    pub metadata: Value,
}
