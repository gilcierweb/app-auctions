use diesel::{AsChangeset, Insertable, Queryable, Selectable};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::db::schema::payment_webhook_events;

#[derive(Serialize, Deserialize, Debug, Clone, Queryable, Selectable)]
#[diesel(table_name = payment_webhook_events)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct PaymentWebhookEvent {
    pub id: Uuid,
    pub provider: i32,
    pub event_id: String,
    pub event_type: String,
    pub payload: Value,
    #[serde(with = "crate::utils::wire_time::option")]
    pub processed_at: Option<OffsetDateTime>,
    pub status: i32,
    pub error_message: Option<String>,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub created_at: OffsetDateTime,
}

#[derive(Serialize, Deserialize, Debug, Clone, Insertable, AsChangeset)]
#[diesel(table_name = payment_webhook_events)]
pub struct NewPaymentWebhookEvent {
    pub provider: i32,
    pub event_id: String,
    pub event_type: String,
    pub payload: Value,
    #[serde(with = "crate::utils::wire_time::option")]
    pub processed_at: Option<OffsetDateTime>,
    pub status: i32,
    pub error_message: Option<String>,
}
