use async_trait::async_trait;
use diesel::QueryResult;
use uuid::Uuid;

use crate::models::notification::{NewNotification, Notification};
use crate::models::notification_preference::{NewNotificationPreference, NotificationPreference};

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait INotificationRepository: Send + Sync {
    async fn create(&self, item: &NewNotification) -> QueryResult<Notification>;
    async fn list_by_user(&self, user_id: Uuid) -> QueryResult<Vec<Notification>>;
    async fn mark_as_read(&self, id: Uuid) -> QueryResult<usize>;
}

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait INotificationPreferenceRepository: Send + Sync {
    async fn upsert(
        &self,
        item: &NewNotificationPreference,
    ) -> QueryResult<NotificationPreference>;
    async fn list_by_user(&self, user_id: Uuid) -> QueryResult<Vec<NotificationPreference>>;
}
