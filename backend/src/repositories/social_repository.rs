use async_trait::async_trait;
use diesel::QueryResult;
use diesel::{ExpressionMethods, QueryDsl};
use diesel_async::RunQueryDsl;
use uuid::Uuid;

use crate::DbPoolExt;
use crate::db::schema::{user_blocks, user_follows};
use crate::models::user_block::{NewUserBlock, UserBlock};
use crate::models::user_follow::{NewUserFollow, UserFollow};
use crate::repositories::domain_repository::DomainRepository;

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait IUserFollowRepository: Send + Sync {
    async fn create(&self, item: &NewUserFollow) -> QueryResult<UserFollow>;
    async fn remove(&self, follower_id: Uuid, followed_id: Uuid) -> QueryResult<usize>;
    async fn list_followers(&self, user_id: Uuid) -> QueryResult<Vec<UserFollow>>;
    async fn list_following(&self, user_id: Uuid) -> QueryResult<Vec<UserFollow>>;
}

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait IUserBlockRepository: Send + Sync {
    async fn create(&self, item: &NewUserBlock) -> QueryResult<UserBlock>;
    async fn remove(&self, blocker_id: Uuid, blocked_id: Uuid) -> QueryResult<usize>;
    async fn is_blocked(&self, blocker_id: Uuid, blocked_id: Uuid) -> QueryResult<bool>;
    async fn list_by_blocker(&self, blocker_id: Uuid) -> QueryResult<Vec<UserBlock>>;
}

#[async_trait::async_trait]
impl IUserFollowRepository for DomainRepository {
    async fn create(&self, item: &NewUserFollow) -> diesel::QueryResult<UserFollow> {
        let item = item.clone();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::insert_into(user_follows::table)
                        .values(&item)
                        .get_result(conn)
                        .await
                })
            })
            .await
    }

    async fn remove(&self, follower_id: Uuid, followed_id: Uuid) -> diesel::QueryResult<usize> {
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::delete(
                        user_follows::table
                            .filter(user_follows::follower_id.eq(follower_id))
                            .filter(user_follows::followed_id.eq(followed_id)),
                    )
                    .execute(conn)
                    .await
                })
            })
            .await
    }

    async fn list_followers(&self, user_id: Uuid) -> diesel::QueryResult<Vec<UserFollow>> {
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    user_follows::table
                        .filter(user_follows::followed_id.eq(user_id))
                        .order(user_follows::created_at.desc())
                        .load(conn)
                        .await
                })
            })
            .await
    }

    async fn list_following(&self, user_id: Uuid) -> diesel::QueryResult<Vec<UserFollow>> {
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    user_follows::table
                        .filter(user_follows::follower_id.eq(user_id))
                        .order(user_follows::created_at.desc())
                        .load(conn)
                        .await
                })
            })
            .await
    }
}

#[async_trait::async_trait]
impl IUserBlockRepository for DomainRepository {
    async fn create(&self, item: &NewUserBlock) -> diesel::QueryResult<UserBlock> {
        let item = item.clone();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::insert_into(user_blocks::table)
                        .values(&item)
                        .get_result(conn)
                        .await
                })
            })
            .await
    }

    async fn remove(&self, blocker_id: Uuid, blocked_id: Uuid) -> diesel::QueryResult<usize> {
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::delete(
                        user_blocks::table
                            .filter(user_blocks::blocker_id.eq(blocker_id))
                            .filter(user_blocks::blocked_id.eq(blocked_id)),
                    )
                    .execute(conn)
                    .await
                })
            })
            .await
    }

    async fn is_blocked(&self, blocker_id: Uuid, blocked_id: Uuid) -> diesel::QueryResult<bool> {
        use diesel::dsl::exists;
        use diesel::select;
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    select(exists(
                        user_blocks::table
                            .filter(user_blocks::blocker_id.eq(blocker_id))
                            .filter(user_blocks::blocked_id.eq(blocked_id)),
                    ))
                    .get_result(conn)
                    .await
                })
            })
            .await
    }

    async fn list_by_blocker(&self, blocker_id: Uuid) -> diesel::QueryResult<Vec<UserBlock>> {
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    user_blocks::table
                        .filter(user_blocks::blocker_id.eq(blocker_id))
                        .order(user_blocks::created_at.desc())
                        .load(conn)
                        .await
                })
            })
            .await
    }
}
