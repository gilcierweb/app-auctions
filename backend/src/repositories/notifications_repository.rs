use async_trait::async_trait;
use diesel::QueryResult;
use diesel::{ExpressionMethods, QueryDsl};
use diesel_async::RunQueryDsl;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::DbPoolExt;
use crate::db::schema::{notification_preferences, notifications};
use crate::models::notification::{NewNotification, Notification};
use crate::models::notification_preference::{NewNotificationPreference, NotificationPreference};
use crate::repositories::domain_repository::DomainRepository;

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
    async fn upsert(&self, item: &NewNotificationPreference)
    -> QueryResult<NotificationPreference>;
    async fn list_by_user(&self, user_id: Uuid) -> QueryResult<Vec<NotificationPreference>>;
    async fn delete(&self, user_id: Uuid, channel: i32, event_type: i32) -> QueryResult<usize>;
}

#[async_trait::async_trait]
impl INotificationRepository for DomainRepository {
    async fn create(&self, item: &NewNotification) -> diesel::QueryResult<Notification> {
        let item = item.clone();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::insert_into(notifications::table)
                        .values(&item)
                        .get_result(conn)
                        .await
                })
            })
            .await
    }

    async fn list_by_user(&self, user_id: Uuid) -> diesel::QueryResult<Vec<Notification>> {
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    notifications::table
                        .filter(notifications::user_id.eq(user_id))
                        .order(notifications::created_at.desc())
                        .load(conn)
                        .await
                })
            })
            .await
    }

    async fn mark_as_read(&self, id: Uuid) -> diesel::QueryResult<usize> {
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::update(notifications::table.find(id))
                        .set(notifications::read_at.eq(Some(OffsetDateTime::now_utc())))
                        .execute(conn)
                        .await
                })
            })
            .await
    }
}

#[async_trait::async_trait]
impl INotificationPreferenceRepository for DomainRepository {
    async fn upsert(
        &self,
        item: &NewNotificationPreference,
    ) -> diesel::QueryResult<NotificationPreference> {
        let item = item.clone();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::insert_into(notification_preferences::table)
                        .values(&item)
                        .on_conflict((
                            notification_preferences::user_id,
                            notification_preferences::channel,
                            notification_preferences::event_type,
                        ))
                        .do_update()
                        .set((
                            notification_preferences::is_enabled.eq(item.is_enabled),
                            notification_preferences::updated_at.eq(item.updated_at),
                        ))
                        .get_result(conn)
                        .await
                })
            })
            .await
    }

    async fn list_by_user(
        &self,
        user_id: Uuid,
    ) -> diesel::QueryResult<Vec<NotificationPreference>> {
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    notification_preferences::table
                        .filter(notification_preferences::user_id.eq(user_id))
                        .load(conn)
                        .await
                })
            })
            .await
    }

    async fn delete(
        &self,
        user_id: Uuid,
        channel: i32,
        event_type: i32,
    ) -> diesel::QueryResult<usize> {
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::delete(
                        notification_preferences::table
                            .filter(notification_preferences::user_id.eq(user_id))
                            .filter(notification_preferences::channel.eq(channel))
                            .filter(notification_preferences::event_type.eq(event_type)),
                    )
                    .execute(conn)
                    .await
                })
            })
            .await
    }
}
