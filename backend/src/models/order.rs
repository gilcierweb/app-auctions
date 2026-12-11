use bigdecimal::BigDecimal;
use diesel::{AsChangeset, Insertable, Queryable, Selectable};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::db::schema::orders;

#[derive(Serialize, Deserialize, Debug, Clone, Queryable, Selectable)]
#[diesel(table_name = orders)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct Order {
    pub id: Uuid,
    pub buyer_id: Uuid,
    pub seller_id: Uuid,
    pub subtotal_amount: BigDecimal,
    pub discount_amount: BigDecimal,
    pub fee_amount: BigDecimal,
    pub total_amount: BigDecimal,
    pub currency: String,
    pub status: i32,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub created_at: OffsetDateTime,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub updated_at: OffsetDateTime,
}

#[derive(Serialize, Deserialize, Debug, Clone, Insertable, AsChangeset)]
#[diesel(table_name = orders)]
pub struct NewOrder {
    pub buyer_id: Uuid,
    pub seller_id: Uuid,
    pub subtotal_amount: BigDecimal,
    pub discount_amount: BigDecimal,
    pub fee_amount: BigDecimal,
    pub total_amount: BigDecimal,
    pub currency: String,
    pub status: i32,
}
