use bigdecimal::BigDecimal;
use diesel::{AsChangeset, Insertable, Queryable, Selectable};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::db::schema::wallet_transactions;

#[derive(Serialize, Deserialize, Debug, Clone, Queryable, Selectable)]
#[diesel(table_name = wallet_transactions)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct WalletTransaction {
    pub id: Uuid,
    pub wallet_id: Uuid,
    pub transaction_type: i32,
    pub amount: BigDecimal,
    pub reference_type: Option<i32>,
    pub reference_id: Option<Uuid>,
    pub metadata: Value,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub created_at: OffsetDateTime,
}

#[derive(Serialize, Deserialize, Debug, Clone, Insertable, AsChangeset)]
#[diesel(table_name = wallet_transactions)]
pub struct NewWalletTransaction {
    pub wallet_id: Uuid,
    pub transaction_type: i32,
    pub amount: BigDecimal,
    pub reference_type: Option<i32>,
    pub reference_id: Option<Uuid>,
    pub metadata: Value,
}
