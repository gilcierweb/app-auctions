//! The end-to-end encryption keys of the users.
//!
//! The server never sees a private key: it stores the public bundle of a
//! user and hands it to the peers that want to write to it.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::errors::{AppError, AppResult};
use crate::models::user_key::{KeyType, NewUserKey};
use crate::repositories::container::AppContainer;

/// The bundle a client uploads for itself.
#[derive(Debug, Deserialize, ToSchema)]
pub struct UploadKeysRequest {
    pub identity_key: String,
    pub signed_prekey: String,
    pub signed_signature: String,
    pub one_time_prekeys: Vec<String>,
}

/// The bundle a client reads for a peer.
#[derive(Debug, Serialize, ToSchema)]
pub struct KeyBundleResponse {
    pub identity_key: String,
    pub signed_prekey: String,
    pub signed_signature: String,
    pub one_time_prekey: Option<String>,
}

/// The rows an upload writes: the identity key, the signed prekey and every
/// one-time prekey.
fn keys_from_upload(user_id: Uuid, request: &UploadKeysRequest) -> Vec<NewUserKey> {
    let mut keys = vec![
        NewUserKey::new(
            user_id,
            KeyType::Identity.as_i32(),
            request.identity_key.clone(),
            None,
        ),
        NewUserKey::new(
            user_id,
            KeyType::SignedPrekey.as_i32(),
            request.signed_prekey.clone(),
            Some(request.signed_signature.clone()),
        ),
    ];

    // A one-time prekey is not signed on its own: the session validates it.
    keys.extend(request.one_time_prekeys.iter().map(|prekey| {
        NewUserKey::new(
            user_id,
            KeyType::OneTimePrekey.as_i32(),
            prekey.clone(),
            None,
        )
    }));

    keys
}

/// The service that stores and hands out the key bundles.
pub struct E2eKeysService;

impl E2eKeysService {
    /// Stores the bundle a client uploaded for itself.
    pub async fn upload_keys(
        container: &AppContainer,
        user_id: Uuid,
        request: UploadKeysRequest,
    ) -> AppResult<()> {
        let keys = keys_from_upload(user_id, &request);

        container
            .user_keys
            .insert_keys(keys)
            .await
            .map_err(|error| {
                tracing::error!(event = "e2e_keys.insert_failed", error = %error, "Failed to insert user keys");
                AppError::Database(error)
            })?;

        Ok(())
    }

    /// Reads the bundle of a peer.
    ///
    /// The one-time prekey leaves the server once: it is marked as used
    /// before it is handed out.
    pub async fn fetch_bundle(
        container: &AppContainer,
        target_user_id: Uuid,
    ) -> AppResult<KeyBundleResponse> {
        let bundle = container
            .user_keys
            .fetch_key_bundle(target_user_id)
            .await
            .map_err(|error| {
                tracing::error!(event = "e2e_keys.fetch_failed", error = %error, "Failed to fetch key bundle");
                AppError::Database(error)
            })?
            .ok_or_else(|| {
                AppError::NotFound(t!("keys.not_found").into_owned())
            })?;

        let (identity, signed, one_time) = bundle;

        Ok(KeyBundleResponse {
            identity_key: identity.public_key,
            signed_prekey: signed.public_key,
            signed_signature: signed.signature.unwrap_or_default(),
            one_time_prekey: one_time.map(|key| key.public_key),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{UploadKeysRequest, keys_from_upload};
    use crate::models::user_key::KeyType;

    fn request() -> UploadKeysRequest {
        UploadKeysRequest {
            identity_key: "identity".to_string(),
            signed_prekey: "signed".to_string(),
            signed_signature: "signature".to_string(),
            one_time_prekeys: vec!["otk-1".to_string(), "otk-2".to_string()],
        }
    }

    #[test]
    fn an_upload_becomes_an_identity_a_signed_prekey_and_its_one_time_prekeys() {
        let user_id = uuid::Uuid::new_v4();
        let keys = keys_from_upload(user_id, &request());

        assert_eq!(keys.len(), 4);
        assert_eq!(keys[0].key_type, KeyType::Identity.as_i32());
        assert_eq!(keys[1].key_type, KeyType::SignedPrekey.as_i32());
        assert_eq!(keys[2].key_type, KeyType::OneTimePrekey.as_i32());
        assert_eq!(keys[3].key_type, KeyType::OneTimePrekey.as_i32());
    }

    #[test]
    fn every_key_belongs_to_the_uploader() {
        let user_id = uuid::Uuid::new_v4();
        let keys = keys_from_upload(user_id, &request());

        assert!(keys.iter().all(|key| key.user_id == user_id));
    }

    #[test]
    fn the_signed_prekey_carries_its_signature_and_the_others_do_not() {
        let keys = keys_from_upload(uuid::Uuid::new_v4(), &request());

        assert_eq!(keys[1].signature.as_deref(), Some("signature"));
        assert!(keys[0].signature.is_none());
        assert!(keys[2].signature.is_none());
    }
}
