use bigdecimal::BigDecimal;
use chrono::{DateTime, Utc};
use diesel::{AsChangeset, Insertable, Queryable, Selectable};
use serde::{Deserialize, Serialize};
use serde_json::Value;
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
    pub paid_at: Option<DateTime<Utc>>,
    pub raw_payload: Option<Value>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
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
    pub paid_at: Option<DateTime<Utc>>,
    pub raw_payload: Option<Value>,
}
