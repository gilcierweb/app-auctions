use bigdecimal::BigDecimal;
use diesel::{AsChangeset, Insertable, Queryable, Selectable};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::db::schema::withdrawals;

#[derive(Serialize, Deserialize, Debug, Clone, Queryable, Selectable)]
#[diesel(table_name = withdrawals)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct Withdrawal {
    pub id: Uuid,
    pub user_id: Uuid,
    pub wallet_id: Uuid,
    pub amount: BigDecimal,
    pub status: i32,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub requested_at: OffsetDateTime,
    #[serde(with = "crate::utils::wire_time::option")]
    pub processed_at: Option<OffsetDateTime>,
    pub processed_by: Option<Uuid>,
    pub notes: Option<String>,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub created_at: OffsetDateTime,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub updated_at: OffsetDateTime,
}

#[derive(Serialize, Deserialize, Debug, Clone, Insertable, AsChangeset)]
#[diesel(table_name = withdrawals)]
pub struct NewWithdrawal {
    pub user_id: Uuid,
    pub wallet_id: Uuid,
    pub amount: BigDecimal,
    pub status: i32,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub requested_at: OffsetDateTime,
    #[serde(with = "crate::utils::wire_time::option")]
    pub processed_at: Option<OffsetDateTime>,
    pub processed_by: Option<Uuid>,
    pub notes: Option<String>,
}
