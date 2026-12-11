//! The chat messages of a conversation.
//!
//! The ciphertext arrives already encrypted: the server stores and relays it
//! without ever decrypting it.

use actix_web::{HttpResponse, delete, get, post, web};
use base64::{Engine, engine::general_purpose::STANDARD as B64};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::errors::{AppError, AppResult};
use crate::middleware::auth::AuthUser;
use crate::repositories::container::AppContainer;
use crate::ws::WsRedisState;
use crate::ws::server::WsMessage;

/// The wire name of a message type.
///
/// The number is what the database stores; the name is what the client reads.
pub fn message_type_name(message_type: i32) -> &'static str {
    match message_type {
        2 => "image",
        3 => "file",
        4 => "audio",
        _ => "text",
    }
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct ListMessagesQuery {
    pub before: Option<Uuid>,
    pub limit: Option<i64>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct SendMessageRequest {
    pub ciphertext: String,
    pub iv: String,
    pub message_type: i32,
    pub reply_to_id: Option<Uuid>,
}

/// A message as the client reads it: the ciphertext travels base64 encoded.
#[derive(Debug, Serialize, ToSchema)]
pub struct MessageResponse {
    pub id: Uuid,
    pub conversation_id: Uuid,
    pub sender_id: Uuid,
    pub ciphertext: String,
    pub iv: String,
    pub message_type: String,
    pub reply_to_id: Option<Uuid>,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub created_at: OffsetDateTime,
}

impl From<crate::models::message::Message> for MessageResponse {
    fn from(message: crate::models::message::Message) -> Self {
        Self {
            id: message.id,
            conversation_id: message.conversation_id,
            sender_id: message.sender_id,
            ciphertext: B64.encode(&message.ciphertext),
            iv: message.iv,
            message_type: message_type_name(message.message_type).to_string(),
            reply_to_id: message.reply_to_id,
            created_at: message.created_at,
        }
    }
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

// GET /api/v1/messages/{conversation_id}
/// Lists the messages of a conversation of the caller, newest first.
#[utoipa::path(
    get,
    path = "/api/v1/messages/{conversation_id}",
    tag = "messages",
    params(
        ("conversation_id" = Uuid, Path, description = "The conversation id"),
        ListMessagesQuery
    ),
    responses(
        (status = 200, description = "The messages of the conversation", body = [MessageResponse]),
        (status = 401, description = "Authentication required"),
        (status = 403, description = "The caller is not a member"),
        (status = 500, description = "Database error")
    ),
    security(("bearer_auth" = []))
)]
#[get("/messages/{conversation_id}")]
pub async fn list(
    user: AuthUser,
    path: web::Path<Uuid>,
    query: web::Query<ListMessagesQuery>,
    container: web::Data<AppContainer>,
) -> AppResult<HttpResponse> {
    let user_id = user.claims().sub;
    let conversation_id = path.into_inner();
    let limit = query.limit.unwrap_or(50).clamp(1, 100);

    require_member(container.get_ref(), conversation_id, user_id).await?;

    let messages = container
        .messages
        .find_by_conversation(conversation_id, query.before, limit)
        .await
        .map_err(AppError::Database)?;

    let response: Vec<MessageResponse> = messages.into_iter().map(MessageResponse::from).collect();

    Ok(HttpResponse::Ok().json(response))
}

// POST /api/v1/messages/{conversation_id}
/// Sends a base64 ciphertext message to a conversation of the caller.
#[utoipa::path(
    post,
    path = "/api/v1/messages/{conversation_id}",
    tag = "messages",
    params(("conversation_id" = Uuid, Path, description = "The conversation id")),
    request_body = SendMessageRequest,
    responses(
        (status = 201, description = "The stored message", body = MessageResponse),
        (status = 400, description = "The ciphertext is not valid base64"),
        (status = 401, description = "Authentication required"),
        (status = 403, description = "The caller is not a member"),
        (status = 500, description = "Database error")
    ),
    security(("bearer_auth" = []))
)]
#[post("/messages/{conversation_id}")]
pub async fn send(
    user: AuthUser,
    path: web::Path<Uuid>,
    body: web::Json<SendMessageRequest>,
    container: web::Data<AppContainer>,
    ws_state: web::Data<WsRedisState>,
) -> AppResult<HttpResponse> {
    let user_id = user.claims().sub;
    let conversation_id = path.into_inner();

    require_member(container.get_ref(), conversation_id, user_id).await?;

    let ciphertext = B64
        .decode(&body.ciphertext)
        .map_err(|_| AppError::BadRequest(t!("messages.invalid_ciphertext").into_owned()))?;

    let message = container
        .messages
        .create(
            conversation_id,
            user_id,
            ciphertext,
            body.iv.clone(),
            body.message_type,
            body.reply_to_id,
        )
        .await
        .map_err(AppError::Database)?;

    let response = MessageResponse::from(message);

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

// DELETE /api/v1/messages/{conversation_id}/{message_id}
/// Soft-deletes one of the messages of the caller.
#[utoipa::path(
    delete,
    path = "/api/v1/messages/{conversation_id}/{message_id}",
    tag = "messages",
    params(
        ("conversation_id" = Uuid, Path, description = "The conversation id"),
        ("message_id" = Uuid, Path, description = "The message id")
    ),
    responses(
        (status = 200, description = "The message was deleted"),
        (status = 401, description = "Authentication required"),
        (status = 403, description = "The caller did not send the message"),
        (status = 404, description = "Message not found"),
        (status = 500, description = "Database error")
    ),
    security(("bearer_auth" = []))
)]
#[delete("/messages/{conversation_id}/{message_id}")]
pub async fn delete(
    user: AuthUser,
    path: web::Path<(Uuid, Uuid)>,
    container: web::Data<AppContainer>,
) -> AppResult<HttpResponse> {
    let user_id = user.claims().sub;
    let (_conversation_id, message_id) = path.into_inner();

    let message = container
        .messages
        .find_by_id(message_id)
        .await
        .map_err(AppError::Database)?
        .ok_or_else(|| AppError::NotFound(t!("messages.not_found").into_owned()))?;

    if message.sender_id != user_id {
        return Err(AppError::Forbidden(
            t!("messages.delete_unauthorized").into_owned(),
        ));
    }

    container
        .messages
        .soft_delete(message_id)
        .await
        .map_err(AppError::Database)?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "message": t!("messages.deleted").into_owned()
    })))
}

// POST /api/v1/messages/{conversation_id}/{message_id}/receipts
/// Records the delivery or read receipt of a message.
#[utoipa::path(
    post,
    path = "/api/v1/messages/{conversation_id}/{message_id}/receipts",
    tag = "messages",
    params(
        ("conversation_id" = Uuid, Path, description = "The conversation id"),
        ("message_id" = Uuid, Path, description = "The message id")
    ),
    responses(
        (status = 200, description = "The receipt was recorded"),
        (status = 401, description = "Authentication required"),
        (status = 403, description = "The caller is not a member"),
        (status = 404, description = "Message not found in the conversation"),
        (status = 500, description = "Database error")
    ),
    security(("bearer_auth" = []))
)]
#[post("/messages/{conversation_id}/{message_id}/receipts")]
pub async fn update_receipt(
    user: AuthUser,
    path: web::Path<(Uuid, Uuid)>,
    body: web::Json<serde_json::Value>,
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
    if message.conversation_id != conversation_id {
        return Err(AppError::NotFound(t!("messages.not_found").into_owned()));
    }

    let status_name = body
        .get("status")
        .and_then(|value| value.as_str())
        .unwrap_or("delivered");

    let status = match status_name {
        "read" => 2,
        _ => 1,
    };

    container
        .messages
        .update_receipt(message_id, user_id, status)
        .await
        .map_err(AppError::Database)?;

    Ok(HttpResponse::Ok().json(serde_json::json!({ "status": status_name })))
}

/// The messages of a conversation.
pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(list)
        .service(send)
        .service(delete)
        .service(update_receipt);
}

#[cfg(test)]
mod tests {
    use super::message_type_name;

    #[test]
    fn a_text_message_is_named_text() {
        assert_eq!(message_type_name(1), "text");
    }

    #[test]
    fn the_other_types_carry_their_name() {
        assert_eq!(message_type_name(2), "image");
        assert_eq!(message_type_name(3), "file");
        assert_eq!(message_type_name(4), "audio");
    }

    #[test]
    fn an_unknown_type_falls_back_to_text() {
        assert_eq!(message_type_name(0), "text");
        assert_eq!(message_type_name(99), "text");
    }
}
