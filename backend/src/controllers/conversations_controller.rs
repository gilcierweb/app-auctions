//! The conversations of the chat.
//!
//! A conversation holds its members; every message of it is read and written
//! only by a member.

use actix_web::{HttpResponse, delete, get, post, web};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::errors::{AppError, AppResult};
use crate::middleware::auth::AuthUser;
use crate::models::conversation::NewConversation;
use crate::models::conversation_member::NewConversationMember;
use crate::repositories::container::AppContainer;
use crate::security::SecurityService;
use crate::ws::WsRedisState;
use crate::ws::server::WsMessage;

/// The conversation type of a conversation between two people.
const CONVERSATION_TYPE_DIRECT: i32 = 1;

/// The role of the member that opened the conversation.
const MEMBER_ROLE_OWNER: i32 = 1;

/// The role of the member that was invited.
const MEMBER_ROLE_MEMBER: i32 = 3;

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct ConversationResponse {
    pub id: Uuid,
    pub conversation_type: String,
    pub name: Option<String>,
    pub avatar_url: Option<String>,
    pub created_by: Uuid,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub created_at: OffsetDateTime,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub updated_at: OffsetDateTime,
    pub members: Option<Vec<ConversationMemberResponse>>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct ConversationMemberResponse {
    pub conversation_id: Uuid,
    pub user_id: Uuid,
    pub role: i32,
}

impl From<crate::models::conversation_member::ConversationMember> for ConversationMemberResponse {
    fn from(member: crate::models::conversation_member::ConversationMember) -> Self {
        Self {
            conversation_id: member.conversation_id,
            user_id: member.user_id,
            role: member.role,
        }
    }
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateConversationBody {
    pub participant_user_id: Option<Uuid>,
    pub participant_email: Option<String>,
    pub conversation_type: Option<i32>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct SendMessageBody {
    pub ciphertext: Vec<u8>,
    pub iv: String,
    pub message_type: i32,
}

/// The name of the conversation type, as the client reads it.
fn conversation_type_name(conversation_type: i32) -> String {
    if conversation_type == CONVERSATION_TYPE_DIRECT {
        "direct".to_string()
    } else {
        "group".to_string()
    }
}

/// The members of a conversation.
async fn members_of(
    container: &AppContainer,
    conversation_id: Uuid,
) -> AppResult<Vec<ConversationMemberResponse>> {
    let members = container
        .conversation_members
        .find_by_conversation(conversation_id)
        .await
        .map_err(AppError::Database)?;

    Ok(members.into_iter().map(Into::into).collect())
}

/// Refuses the request when the subject is not a member of the conversation.
async fn require_member(
    container: &AppContainer,
    conversation_id: Uuid,
    user_id: Uuid,
) -> AppResult<()> {
    let member = container
        .conversation_members
        .find(conversation_id, user_id)
        .await
        .map_err(AppError::Database)?;

    if member.is_none() {
        return Err(AppError::Forbidden(
            t!("conversations.not_member").into_owned(),
        ));
    }

    Ok(())
}

/// Finds the user an email names.
///
/// The email of a user is encrypted: the search runs over the blind index,
/// the same value the register flow stored.
async fn user_by_email(container: &AppContainer, email: &str) -> AppResult<Uuid> {
    let security = SecurityService::from_config(container.config.as_ref())
        .map_err(|_| AppError::Internal("Failed to read the encryption keys".to_string()))?;
    let index = security.email_blind_index(email)?;

    container
        .users
        .find_by_email(&index)
        .await
        .map_err(AppError::Database)?
        .map(|user| user.id)
        .ok_or_else(|| AppError::NotFound(t!("users.not_found").into_owned()))
}

// GET /api/v1/conversations
/// Lists the conversations of the caller with their members.
#[utoipa::path(
    get,
    path = "/api/v1/conversations",
    tag = "conversations",
    responses(
        (status = 200, description = "The conversations of the caller", body = [ConversationResponse]),
        (status = 401, description = "Authentication required"),
        (status = 500, description = "Database error")
    ),
    security(("bearer_auth" = []))
)]
#[get("/conversations")]
pub async fn list_conversations(
    user: AuthUser,
    container: web::Data<AppContainer>,
) -> AppResult<HttpResponse> {
    let user_id = user.claims().sub;

    let conversations = container
        .conversations
        .find_by_user(user_id)
        .await
        .map_err(AppError::Database)?;

    let mut response = Vec::with_capacity(conversations.len());
    for conversation in conversations {
        response.push(ConversationResponse {
            id: conversation.id,
            conversation_type: conversation_type_name(conversation.conversation_type),
            name: None,
            avatar_url: conversation.avatar_url,
            created_by: conversation.created_by,
            created_at: conversation.created_at,
            updated_at: conversation.updated_at,
            members: Some(members_of(container.get_ref(), conversation.id).await?),
        });
    }

    Ok(HttpResponse::Ok().json(response))
}

// POST /api/v1/conversations
/// Opens a conversation with a participant.
///
/// A direct conversation between two people exists once: the second request
/// answers the conversation already open.
#[utoipa::path(
    post,
    path = "/api/v1/conversations",
    tag = "conversations",
    request_body = CreateConversationBody,
    responses(
        (status = 201, description = "The created conversation", body = ConversationResponse),
        (status = 200, description = "The direct conversation already open", body = ConversationResponse),
        (status = 400, description = "Neither a participant id nor an email was sent"),
        (status = 401, description = "Authentication required"),
        (status = 404, description = "The participant email names no user"),
        (status = 500, description = "Database error")
    ),
    security(("bearer_auth" = []))
)]
#[post("/conversations")]
pub async fn create_conversation(
    user: AuthUser,
    body: web::Json<CreateConversationBody>,
    container: web::Data<AppContainer>,
) -> AppResult<HttpResponse> {
    let user_id = user.claims().sub;
    let body = body.into_inner();

    let participant_id = match (body.participant_user_id, body.participant_email) {
        (Some(id), _) => id,
        (None, Some(email)) => user_by_email(container.get_ref(), &email).await?,
        (None, None) => {
            return Err(AppError::BadRequest(
                t!("conversations.participant_required").into_owned(),
            ));
        },
    };

    let conversation_type = body.conversation_type.unwrap_or(CONVERSATION_TYPE_DIRECT);

    // A direct conversation between two people exists once: the second
    // request answers the conversation that is already open.
    if conversation_type == CONVERSATION_TYPE_DIRECT
        && let Some(existing) = container
            .conversations
            .find_existing_direct_conversation(user_id, participant_id)
            .await
            .map_err(AppError::Database)?
    {
        return Ok(HttpResponse::Ok().json(ConversationResponse {
            id: existing.id,
            conversation_type: conversation_type_name(existing.conversation_type),
            name: None,
            avatar_url: existing.avatar_url,
            created_by: existing.created_by,
            created_at: existing.created_at,
            updated_at: existing.updated_at,
            members: Some(members_of(container.get_ref(), existing.id).await?),
        }));
    }

    let now = OffsetDateTime::now_utc();
    let conversation = container
        .conversations
        .create(&NewConversation {
            id: Uuid::new_v4(),
            conversation_type,
            name_enc: None,
            avatar_url: None,
            created_by: user_id,
            created_at: now,
            updated_at: now,
        })
        .await
        .map_err(AppError::Database)?;

    for (member_id, role) in [
        (user_id, MEMBER_ROLE_OWNER),
        (participant_id, MEMBER_ROLE_MEMBER),
    ] {
        container
            .conversation_members
            .create(&NewConversationMember {
                conversation_id: conversation.id,
                user_id: member_id,
                role,
                joined_at: now,
                last_read_at: None,
                created_at: now,
                updated_at: now,
            })
            .await
            .map_err(AppError::Database)?;
    }

    Ok(HttpResponse::Created().json(ConversationResponse {
        id: conversation.id,
        conversation_type: conversation_type_name(conversation.conversation_type),
        name: None,
        avatar_url: conversation.avatar_url,
        created_by: conversation.created_by,
        created_at: conversation.created_at,
        updated_at: conversation.updated_at,
        members: Some(vec![
            ConversationMemberResponse {
                conversation_id: conversation.id,
                user_id,
                role: MEMBER_ROLE_OWNER,
            },
            ConversationMemberResponse {
                conversation_id: conversation.id,
                user_id: participant_id,
                role: MEMBER_ROLE_MEMBER,
            },
        ]),
    }))
}

// GET /api/v1/conversations/{conversation_id}/messages
/// Lists the latest messages of a conversation of the caller.
#[utoipa::path(
    get,
    path = "/api/v1/conversations/{conversation_id}/messages",
    tag = "conversations",
    params(("conversation_id" = Uuid, Path, description = "The conversation id")),
    responses(
        (status = 200, description = "The messages of the conversation"),
        (status = 401, description = "Authentication required"),
        (status = 403, description = "The caller is not a member"),
        (status = 500, description = "Database error")
    ),
    security(("bearer_auth" = []))
)]
#[get("/conversations/{conversation_id}/messages")]
pub async fn get_conversation_messages(
    user: AuthUser,
    path: web::Path<Uuid>,
    container: web::Data<AppContainer>,
) -> AppResult<HttpResponse> {
    let user_id = user.claims().sub;
    let conversation_id = path.into_inner();

    require_member(container.get_ref(), conversation_id, user_id).await?;

    let messages = container
        .messages
        .find_by_conversation(conversation_id, None, 50)
        .await
        .map_err(AppError::Database)?;

    let response: Vec<crate::controllers::messages_controller::MessageResponse> =
        messages.into_iter().map(Into::into).collect();

    Ok(HttpResponse::Ok().json(response))
}

// POST /api/v1/conversations/{conversation_id}/messages
/// Sends an encrypted message to a conversation of the caller.
#[utoipa::path(
    post,
    path = "/api/v1/conversations/{conversation_id}/messages",
    tag = "conversations",
    params(("conversation_id" = Uuid, Path, description = "The conversation id")),
    request_body = SendMessageBody,
    responses(
        (status = 201, description = "The stored message"),
        (status = 400, description = "Invalid payload"),
        (status = 401, description = "Authentication required"),
        (status = 403, description = "The caller is not a member"),
        (status = 500, description = "Database error")
    ),
    security(("bearer_auth" = []))
)]
#[post("/conversations/{conversation_id}/messages")]
pub async fn send_message(
    user: AuthUser,
    path: web::Path<Uuid>,
    body: web::Json<SendMessageBody>,
    container: web::Data<AppContainer>,
    ws_state: web::Data<WsRedisState>,
) -> AppResult<HttpResponse> {
    let sender_id = user.claims().sub;
    let conversation_id = path.into_inner();

    require_member(container.get_ref(), conversation_id, sender_id).await?;

    let message = container
        .messages
        .create(
            conversation_id,
            sender_id,
            body.ciphertext.clone(),
            body.iv.clone(),
            body.message_type,
            None,
        )
        .await
        .map_err(AppError::Database)?;

    let response = crate::controllers::messages_controller::MessageResponse::from(message);

    // The room of a conversation is named after its id.
    let ws_message = WsMessage::new(
        "new_message",
        serde_json::json!({
            "conversation_id": conversation_id,
            "message_id": response.id,
            "sender_id": response.sender_id,
            "ciphertext": response.ciphertext,
            "iv": response.iv,
            "message_type": response.message_type,
            "reply_to_id": response.reply_to_id,
            "created_at": response.created_at,
        }),
    );
    let _ = ws_state
        .broadcast_to_room(&conversation_id.to_string(), &ws_message)
        .await;

    Ok(HttpResponse::Created().json(response))
}

// DELETE /api/v1/conversations/{conversation_id}/messages/{message_id}
/// Soft-deletes a message of a conversation of the caller.
#[utoipa::path(
    delete,
    path = "/api/v1/conversations/{conversation_id}/messages/{message_id}",
    tag = "conversations",
    params(
        ("conversation_id" = Uuid, Path, description = "The conversation id"),
        ("message_id" = Uuid, Path, description = "The message id")
    ),
    responses(
        (status = 204, description = "Message deleted"),
        (status = 401, description = "Authentication required"),
        (status = 403, description = "The caller is not a member"),
        (status = 500, description = "Database error")
    ),
    security(("bearer_auth" = []))
)]
#[delete("/conversations/{conversation_id}/messages/{message_id}")]
pub async fn delete_message(
    user: AuthUser,
    path: web::Path<(Uuid, Uuid)>,
    container: web::Data<AppContainer>,
) -> AppResult<HttpResponse> {
    let user_id = user.claims().sub;
    let (conversation_id, message_id) = path.into_inner();

    require_member(container.get_ref(), conversation_id, user_id).await?;

    let message = container
        .messages
        .find_by_id(message_id)
        .await
        .map_err(AppError::Database)?
        .ok_or_else(|| AppError::NotFound(t!("messages.not_found").into_owned()))?;

    if message.conversation_id != conversation_id || message.sender_id != user_id {
        return Err(AppError::Forbidden(
            t!("messages.delete_unauthorized").into_owned(),
        ));
    }

    container
        .messages
        .soft_delete(message_id)
        .await
        .map_err(AppError::Database)?;

    Ok(HttpResponse::NoContent().finish())
}

/// The conversations and the messages written through them.
pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(list_conversations)
        .service(create_conversation)
        .service(get_conversation_messages)
        .service(send_message)
        .service(delete_message);
}
