use bigdecimal::BigDecimal;
use diesel::{AsChangeset, Insertable, Queryable, Selectable};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::db::schema::payments;

#[derive(Serialize, Deserialize, Debug, Clone, Queryable, Selectable)]
#[diesel(table_name = payments)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct Payment {
    pub id: Uuid,
    pub order_id: Uuid,
    pub provider: i32,
    pub provider_ref: String,
    pub amount: BigDecimal,
    pub currency: String,
    pub status: i32,
    #[serde(with = "crate::utils::wire_time::option")]
    pub paid_at: Option<OffsetDateTime>,
    pub raw_payload: Option<Value>,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub created_at: OffsetDateTime,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub updated_at: OffsetDateTime,
}

#[derive(Serialize, Deserialize, Debug, Clone, Insertable, AsChangeset)]
#[diesel(table_name = payments)]
pub struct NewPayment {
    pub order_id: Uuid,
    pub provider: i32,
    pub provider_ref: String,
    pub amount: BigDecimal,
    pub currency: String,
    pub status: i32,
    #[serde(with = "crate::utils::wire_time::option")]
    pub paid_at: Option<OffsetDateTime>,
    pub raw_payload: Option<Value>,
}
