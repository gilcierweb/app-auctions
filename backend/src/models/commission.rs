use bigdecimal::BigDecimal;
use chrono::{DateTime, Utc};
use diesel::{AsChangeset, Insertable, Queryable, Selectable};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::db::schema::commissions;

#[derive(Serialize, Deserialize, Debug, Clone, Queryable, Selectable)]
#[diesel(table_name = commissions)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct Commission {
    pub id: Uuid,
    pub order_id: Uuid,
    pub rate: BigDecimal,
    pub amount: BigDecimal,
    pub created_at: DateTime<Utc>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Insertable, AsChangeset)]
#[diesel(table_name = commissions)]
pub struct NewCommission {
    pub order_id: Uuid,
    pub rate: BigDecimal,
    pub amount: BigDecimal,
}
