use diesel::{AsChangeset, Insertable, Queryable, Selectable};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::db::schema::invoices;

#[derive(Serialize, Deserialize, Debug, Clone, Queryable, Selectable)]
#[diesel(table_name = invoices)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct Invoice {
    pub id: Uuid,
    pub order_id: Uuid,
    pub invoice_number: String,
    pub pdf_url: Option<String>,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub issued_at: OffsetDateTime,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub created_at: OffsetDateTime,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub updated_at: OffsetDateTime,
}

#[derive(Serialize, Deserialize, Debug, Clone, Insertable, AsChangeset)]
#[diesel(table_name = invoices)]
pub struct NewInvoice {
    pub order_id: Uuid,
    pub invoice_number: String,
    pub pdf_url: Option<String>,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub issued_at: OffsetDateTime,
}
