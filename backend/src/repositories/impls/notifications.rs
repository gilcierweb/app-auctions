use chrono::Utc;
use diesel::{ExpressionMethods, QueryDsl, RunQueryDsl};
use uuid::Uuid;

use crate::db::schema::{notification_preferences, notifications};
use crate::models::notification::{NewNotification, Notification};
use crate::models::notification_preference::{NewNotificationPreference, NotificationPreference};
use crate::repositories::base::BaseRepo;
use crate::repositories::notifications_repository::{
    INotificationPreferenceRepository, INotificationRepository,
};

#[async_trait::async_trait]
impl INotificationRepository for BaseRepo {
    async fn create(&self, item: &NewNotification) -> diesel::QueryResult<Notification> {
        let item = item.clone();
        self.run(move |conn| {
            diesel::insert_into(notifications::table)
                .values(&item)
                .get_result(conn)
        })
        .await
    }

    async fn list_by_user(&self, user_id: Uuid) -> diesel::QueryResult<Vec<Notification>> {
        self.run(move |conn| {
            notifications::table
                .filter(notifications::user_id.eq(user_id))
                .order(notifications::created_at.desc())
                .load(conn)
        })
        .await
    }

    async fn mark_as_read(&self, id: Uuid) -> diesel::QueryResult<usize> {
        self.run(move |conn| {
            diesel::update(notifications::table.find(id))
                .set(notifications::read_at.eq(Some(Utc::now())))
                .execute(conn)
        })
        .await
    }
}

#[async_trait::async_trait]
impl INotificationPreferenceRepository for BaseRepo {
    async fn upsert(
        &self,
        item: &NewNotificationPreference,
    ) -> diesel::QueryResult<NotificationPreference> {
        let item = item.clone();
        self.run(move |conn| {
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
        })
        .await
    }

    async fn list_by_user(&self, user_id: Uuid) -> diesel::QueryResult<Vec<NotificationPreference>> {
        self.run(move |conn| {
            notification_preferences::table
                .filter(notification_preferences::user_id.eq(user_id))
                .load(conn)
        })
        .await
    }
}
