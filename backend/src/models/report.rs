use diesel::{AsChangeset, Insertable, Queryable, Selectable};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::db::schema::reports;

#[derive(Serialize, Deserialize, Debug, Clone, Queryable, Selectable)]
#[diesel(table_name = reports)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct Report {
    pub id: Uuid,
    pub reporter_id: Uuid,
    pub target_type: i32,
    pub target_id: Uuid,
    pub reason: String,
    pub details: Option<String>,
    pub status: i32,
    pub resolved_by: Option<Uuid>,
    #[serde(with = "crate::utils::wire_time::option")]
    pub resolved_at: Option<OffsetDateTime>,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub created_at: OffsetDateTime,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub updated_at: OffsetDateTime,
}

#[derive(Serialize, Deserialize, Debug, Clone, Insertable, AsChangeset)]
#[diesel(table_name = reports)]
pub struct NewReport {
    pub reporter_id: Uuid,
    pub target_type: i32,
    pub target_id: Uuid,
    pub reason: String,
    pub details: Option<String>,
    pub status: i32,
    pub resolved_by: Option<Uuid>,
    #[serde(with = "crate::utils::wire_time::option")]
    pub resolved_at: Option<OffsetDateTime>,
}
