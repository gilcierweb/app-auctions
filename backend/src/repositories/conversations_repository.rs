use async_trait::async_trait;
use diesel::QueryResult;
use diesel::{ExpressionMethods, OptionalExtension, QueryDsl};
use diesel_async::RunQueryDsl;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::DbPoolExt;
use crate::db::schema::{conversation_members, conversations, message_receipts, messages};
use crate::models::conversation::{Conversation, NewConversation};
use crate::models::conversation_member::{ConversationMember, NewConversationMember};
use crate::models::message::{Message, NewMessage};
use crate::repositories::domain_repository::DomainRepository;

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait IConversationRepository: Send + Sync {
    async fn create(&self, item: &NewConversation) -> QueryResult<Conversation>;
    async fn find_by_user(&self, user_id: Uuid) -> QueryResult<Vec<Conversation>>;
    async fn find_existing_direct_conversation(
        &self,
        user1_id: Uuid,
        user2_id: Uuid,
    ) -> QueryResult<Option<Conversation>>;
}

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait IConversationMemberRepository: Send + Sync {
    async fn create(&self, item: &NewConversationMember) -> QueryResult<ConversationMember>;
    async fn find_by_conversation(
        &self,
        conversation_id: Uuid,
    ) -> QueryResult<Vec<ConversationMember>>;
    async fn find(
        &self,
        conversation_id: Uuid,
        user_id: Uuid,
    ) -> QueryResult<Option<ConversationMember>>;
}

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait IMessageRepository: Send + Sync {
    async fn create(
        &self,
        conversation_id: Uuid,
        sender_id: Uuid,
        ciphertext: Vec<u8>,
        iv: String,
        message_type: i32,
        reply_to_id: Option<Uuid>,
    ) -> QueryResult<Message>;
    async fn find_by_conversation(
        &self,
        conversation_id: Uuid,
        before: Option<Uuid>,
        limit: i64,
    ) -> QueryResult<Vec<Message>>;
    async fn find_by_id(&self, id: Uuid) -> QueryResult<Option<Message>>;
    async fn soft_delete(&self, id: Uuid) -> QueryResult<()>;
    async fn update_receipt(&self, message_id: Uuid, user_id: Uuid, status: i32)
    -> QueryResult<()>;
}

#[async_trait::async_trait]
impl IConversationRepository for DomainRepository {
    async fn create(&self, item: &NewConversation) -> diesel::QueryResult<Conversation> {
        let item = item.clone();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::insert_into(conversations::table)
                        .values(&item)
                        .get_result(conn)
                        .await
                })
            })
            .await
    }

    async fn find_by_user(&self, user_id: Uuid) -> diesel::QueryResult<Vec<Conversation>> {
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    conversations::table
                        .filter(
                            conversations::id.eq_any(
                                conversation_members::table
                                    .filter(conversation_members::user_id.eq(user_id))
                                    .select(conversation_members::conversation_id),
                            ),
                        )
                        .load::<Conversation>(conn)
                        .await
                })
            })
            .await
    }

    async fn find_existing_direct_conversation(
        &self,
        user1_id: Uuid,
        user2_id: Uuid,
    ) -> diesel::QueryResult<Option<Conversation>> {
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    // A direct conversation is one both users belong to.
                    conversations::table
                        .filter(conversations::conversation_type.eq(1))
                        .filter(
                            conversations::id.eq_any(
                                conversation_members::table
                                    .filter(conversation_members::user_id.eq(user1_id))
                                    .select(conversation_members::conversation_id),
                            ),
                        )
                        .filter(
                            conversations::id.eq_any(
                                conversation_members::table
                                    .filter(conversation_members::user_id.eq(user2_id))
                                    .select(conversation_members::conversation_id),
                            ),
                        )
                        .first::<Conversation>(conn)
                        .await
                        .optional()
                })
            })
            .await
    }
}

#[async_trait::async_trait]
impl IConversationMemberRepository for DomainRepository {
    async fn create(
        &self,
        item: &NewConversationMember,
    ) -> diesel::QueryResult<ConversationMember> {
        let item = item.clone();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::insert_into(conversation_members::table)
                        .values(&item)
                        .get_result(conn)
                        .await
                })
            })
            .await
    }

    async fn find_by_conversation(
        &self,
        conversation_id: Uuid,
    ) -> diesel::QueryResult<Vec<ConversationMember>> {
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    conversation_members::table
                        .filter(conversation_members::conversation_id.eq(conversation_id))
                        .load::<ConversationMember>(conn)
                        .await
                })
            })
            .await
    }

    async fn find(
        &self,
        conversation_id: Uuid,
        user_id: Uuid,
    ) -> diesel::QueryResult<Option<ConversationMember>> {
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    conversation_members::table
                        .filter(conversation_members::conversation_id.eq(conversation_id))
                        .filter(conversation_members::user_id.eq(user_id))
                        .first(conn)
                        .await
                        .optional()
                })
            })
            .await
    }
}

#[async_trait::async_trait]
impl IMessageRepository for DomainRepository {
    async fn create(
        &self,
        conversation_id: Uuid,
        sender_id: Uuid,
        ciphertext: Vec<u8>,
        iv: String,
        message_type: i32,
        reply_to_id: Option<Uuid>,
    ) -> diesel::QueryResult<Message> {
        let now = OffsetDateTime::now_utc();
        let new_msg = NewMessage {
            id: Uuid::new_v4(),
            conversation_id,
            sender_id,
            ciphertext,
            iv,
            message_type,
            reply_to_id,
            created_at: now,
            updated_at: now,
            deleted_at: None,
        };
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::insert_into(messages::table)
                        .values(&new_msg)
                        .get_result(conn)
                        .await
                })
            })
            .await
    }

    async fn find_by_conversation(
        &self,
        conversation_id: Uuid,
        before: Option<Uuid>,
        limit: i64,
    ) -> diesel::QueryResult<Vec<Message>> {
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    let mut query = messages::table
                        .filter(messages::conversation_id.eq(conversation_id))
                        .filter(messages::deleted_at.is_null())
                        .order(messages::created_at.desc())
                        .limit(limit)
                        .into_boxed();

                    // The cursor is the message the caller last saw: its
                    // timestamp bounds the page.
                    if let Some(before_id) = before
                        && let Ok(cursor_msg) =
                            messages::table.find(before_id).first::<Message>(conn).await
                    {
                        query = query.filter(messages::created_at.lt(cursor_msg.created_at));
                    }

                    query.load(conn).await
                })
            })
            .await
    }

    async fn find_by_id(&self, id: Uuid) -> diesel::QueryResult<Option<Message>> {
        self.db
            .run(move |conn| {
                Box::pin(async move { messages::table.find(id).first(conn).await.optional() })
            })
            .await
    }

    async fn soft_delete(&self, id: Uuid) -> diesel::QueryResult<()> {
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::update(messages::table.find(id))
                        .set((
                            messages::ciphertext.eq(vec![]),
                            messages::deleted_at.eq(Some(OffsetDateTime::now_utc())),
                        ))
                        .execute(conn)
                        .await
                })
            })
            .await?;
        Ok(())
    }

    async fn update_receipt(
        &self,
        message_id: Uuid,
        user_id: Uuid,
        status: i32,
    ) -> diesel::QueryResult<()> {
        let now = OffsetDateTime::now_utc();

        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::insert_into(message_receipts::table)
                        .values((
                            message_receipts::message_id.eq(message_id),
                            message_receipts::user_id.eq(user_id),
                            message_receipts::status.eq(status),
                            message_receipts::delivered_at.eq(Some(now)),
                            message_receipts::created_at.eq(now),
                            message_receipts::updated_at.eq(now),
                        ))
                        .on_conflict((message_receipts::message_id, message_receipts::user_id))
                        .do_update()
                        .set((
                            message_receipts::status.eq(status),
                            message_receipts::read_at.eq(if status == 2 {
                                Some(now)
                            } else {
                                None
                            }),
                        ))
                        .execute(conn)
                        .await
                })
            })
            .await?;
        Ok(())
    }
}
