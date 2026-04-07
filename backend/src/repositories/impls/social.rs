use diesel::{ExpressionMethods, QueryDsl, RunQueryDsl};
use uuid::Uuid;

use crate::db::schema::{user_blocks, user_follows};
use crate::models::user_block::{NewUserBlock, UserBlock};
use crate::models::user_follow::{NewUserFollow, UserFollow};
use crate::repositories::base::BaseRepo;
use crate::repositories::social_repository::{IUserBlockRepository, IUserFollowRepository};

#[async_trait::async_trait]
impl IUserFollowRepository for BaseRepo {
    async fn create(&self, item: &NewUserFollow) -> diesel::QueryResult<UserFollow> {
        let item = item.clone();
        self.run(move |conn| diesel::insert_into(user_follows::table).values(&item).get_result(conn))
            .await
    }

    async fn remove(&self, follower_id: Uuid, followed_id: Uuid) -> diesel::QueryResult<usize> {
        self.run(move |conn| {
            diesel::delete(
                user_follows::table
                    .filter(user_follows::follower_id.eq(follower_id))
                    .filter(user_follows::followed_id.eq(followed_id)),
            )
            .execute(conn)
        })
        .await
    }

    async fn list_followers(&self, user_id: Uuid) -> diesel::QueryResult<Vec<UserFollow>> {
        self.run(move |conn| {
            user_follows::table
                .filter(user_follows::followed_id.eq(user_id))
                .order(user_follows::created_at.desc())
                .load(conn)
        })
        .await
    }

    async fn list_following(&self, user_id: Uuid) -> diesel::QueryResult<Vec<UserFollow>> {
        self.run(move |conn| {
            user_follows::table
                .filter(user_follows::follower_id.eq(user_id))
                .order(user_follows::created_at.desc())
                .load(conn)
        })
        .await
    }
}

#[async_trait::async_trait]
impl IUserBlockRepository for BaseRepo {
    async fn create(&self, item: &NewUserBlock) -> diesel::QueryResult<UserBlock> {
        let item = item.clone();
        self.run(move |conn| diesel::insert_into(user_blocks::table).values(&item).get_result(conn))
            .await
    }

    async fn remove(&self, blocker_id: Uuid, blocked_id: Uuid) -> diesel::QueryResult<usize> {
        self.run(move |conn| {
            diesel::delete(
                user_blocks::table
                    .filter(user_blocks::blocker_id.eq(blocker_id))
                    .filter(user_blocks::blocked_id.eq(blocked_id)),
            )
            .execute(conn)
        })
        .await
    }

    async fn is_blocked(&self, blocker_id: Uuid, blocked_id: Uuid) -> diesel::QueryResult<bool> {
        use diesel::dsl::exists;
        use diesel::select;
        self.run(move |conn| {
            select(exists(
                user_blocks::table
                    .filter(user_blocks::blocker_id.eq(blocker_id))
                    .filter(user_blocks::blocked_id.eq(blocked_id)),
            ))
            .get_result(conn)
        })
        .await
    }
}
