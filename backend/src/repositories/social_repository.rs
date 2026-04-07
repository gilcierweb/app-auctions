use async_trait::async_trait;
use diesel::QueryResult;
use uuid::Uuid;

use crate::models::user_block::{NewUserBlock, UserBlock};
use crate::models::user_follow::{NewUserFollow, UserFollow};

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
}
