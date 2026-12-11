use async_trait::async_trait;
use diesel::QueryResult;
use diesel::{ExpressionMethods, OptionalExtension, QueryDsl};
use diesel_async::RunQueryDsl;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::DbPoolExt;
use crate::db::schema::user_keys;
use crate::models::user_key::{KeyType, NewUserKey, UserKey};
use crate::repositories::domain_repository::DomainRepository;

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait IUserKeyRepository: Send + Sync {
    /// Batch insert keys (Identity, Signed, One-Time)
    async fn insert_keys(&self, keys: Vec<NewUserKey>) -> QueryResult<usize>;

    /// Fetch a prekey bundle for a user.
    /// Returns (IdentityKey, SignedPreKey, Option<OneTimePreKey>).
    /// If a OneTimePreKey is provided, it must be marked as used in the database.
    async fn fetch_key_bundle(
        &self,
        user_id: Uuid,
    ) -> QueryResult<Option<(UserKey, UserKey, Option<UserKey>)>>;

    /// Get identity key of a user
    async fn get_identity_key(&self, user_id: Uuid) -> QueryResult<Option<UserKey>>;
}

#[async_trait]
impl IUserKeyRepository for DomainRepository {
    async fn insert_keys(&self, keys: Vec<NewUserKey>) -> diesel::QueryResult<usize> {
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::insert_into(user_keys::table)
                        .values(&keys)
                        .execute(conn)
                        .await
                })
            })
            .await
    }

    async fn fetch_key_bundle(
        &self,
        target_user_id: Uuid,
    ) -> diesel::QueryResult<Option<(UserKey, UserKey, Option<UserKey>)>> {
        self.db
            .run_transaction(move |conn| {
                Box::pin(async move {
                    let identity = user_keys::table
                        .filter(user_keys::user_id.eq(target_user_id))
                        .filter(user_keys::key_type.eq(KeyType::Identity.as_i32()))
                        .order(user_keys::created_at.desc())
                        .first::<UserKey>(conn)
                        .await
                        .optional()?;

                    let Some(identity) = identity else {
                        return Ok(None);
                    };

                    let signed = user_keys::table
                        .filter(user_keys::user_id.eq(target_user_id))
                        .filter(user_keys::key_type.eq(KeyType::SignedPrekey.as_i32()))
                        .order(user_keys::created_at.desc())
                        .first::<UserKey>(conn)
                        .await
                        .optional()?;

                    let Some(signed) = signed else {
                        return Ok(None);
                    };

                    // The one-time prekey is consumed on delivery: the row
                    // lock serializes concurrent readers, and the loser
                    // rechecks `used_at IS NULL` on the updated row (Postgres
                    // re-evaluates the predicate after the lock), so the same
                    // key is never handed out twice.
                    let one_time = user_keys::table
                        .filter(user_keys::user_id.eq(target_user_id))
                        .filter(user_keys::key_type.eq(KeyType::OneTimePrekey.as_i32()))
                        .filter(user_keys::used_at.is_null())
                        .order(user_keys::created_at.asc())
                        .for_update()
                        .first::<UserKey>(conn)
                        .await
                        .optional()?;

                    if let Some(otk) = &one_time {
                        diesel::update(user_keys::table.find(otk.id))
                            .set(user_keys::used_at.eq(Some(OffsetDateTime::now_utc())))
                            .execute(conn)
                            .await?;
                    }

                    Ok(Some((identity, signed, one_time)))
                })
            })
            .await
    }

    async fn get_identity_key(&self, target_user_id: Uuid) -> diesel::QueryResult<Option<UserKey>> {
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    user_keys::table
                        .filter(user_keys::user_id.eq(target_user_id))
                        .filter(user_keys::key_type.eq(KeyType::Identity.as_i32()))
                        .order(user_keys::created_at.desc())
                        .first::<UserKey>(conn)
                        .await
                        .optional()
                })
            })
            .await
    }
}
