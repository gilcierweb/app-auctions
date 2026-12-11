use utoipa::openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme};
use utoipa::{Modify, OpenApi};

#[derive(OpenApi)]
#[openapi(
    paths(
        // -- auth
        crate::controllers::auth_controller::register,
        crate::controllers::auth_controller::login,
        crate::controllers::auth_controller::refresh,
        crate::controllers::auth_controller::session,
        crate::controllers::auth_controller::session_trailing,
        crate::controllers::auth_controller::logout,
        crate::controllers::auth_controller::recover_password,
        crate::controllers::auth_controller::forgot_password,
        crate::controllers::auth_controller::reset_password,
        crate::controllers::auth_controller::setup_2fa,
        crate::controllers::auth_controller::enable_2fa,
        crate::controllers::auth_controller::disable_2fa,
        crate::controllers::auth_controller::change_password,
        crate::controllers::auth_controller::me,
        crate::controllers::auth_controller::confirm,
        // -- webhooks
        crate::controllers::webhooks_controller::stripe_webhook,
        crate::controllers::webhooks_controller::pix_webhook,
        // -- self service / profile
        crate::controllers::profile_controller::find_own_profile,
        crate::controllers::profile_controller::update_own_profile,
        // -- health / metrics
        crate::controllers::health_controller::liveness,
        crate::controllers::health_controller::health_check,
        crate::controllers::metrics_controller::metrics,
        // -- admin / permissions
        crate::controllers::permissions_controller::all_permissions,
        crate::controllers::permissions_controller::permission_catalog,
        crate::controllers::permissions_controller::create_permission,
        crate::controllers::permissions_controller::update_permission,
        crate::controllers::permissions_controller::destroy_permission,
        // -- admin / roles
        crate::controllers::roles_controller::all_roles,
        crate::controllers::roles_controller::find_role,
        crate::controllers::roles_controller::create_role,
        crate::controllers::roles_controller::update_role,
        crate::controllers::roles_controller::destroy_role,
        crate::controllers::roles_controller::find_role_permissions,
        crate::controllers::roles_controller::update_role_permissions,
        crate::controllers::roles_controller::find_role_members,
        // -- admin / users
        crate::controllers::users_controller::all_users,
        crate::controllers::users_controller::find_user,
        crate::controllers::users_controller::find_user_roles,
        crate::controllers::users_controller::update_user_roles,
        // -- admin / audit-logs
        crate::controllers::audit_logs_controller::list_audit_logs,
        crate::controllers::audit_logs_controller::get_audit_log,
        crate::controllers::audit_logs_controller::create_audit_log,
        // -- admin / upload
        crate::controllers::upload_controller::upload_file,
        // -- auctions
        crate::controllers::auctions_controller::list_categories,
        crate::controllers::auctions_controller::create_category,
        crate::controllers::auctions_controller::list_auctions,
        crate::controllers::auctions_controller::search_auctions,
        crate::controllers::auctions_controller::search_auctions_nearby,
        crate::controllers::auctions_controller::get_auction,
        crate::controllers::auctions_controller::create_auction,
        crate::controllers::auctions_controller::update_auction,
        crate::controllers::auctions_controller::delete_auction,
        crate::controllers::auctions_controller::add_auction_image,
        crate::controllers::auctions_controller::list_bids,
        crate::controllers::auctions_controller::place_bid,
        crate::controllers::auctions_controller::add_favorite,
        crate::controllers::auctions_controller::remove_favorite,
        crate::controllers::auctions_controller::add_like,
        crate::controllers::auctions_controller::remove_like,
        crate::controllers::auctions_controller::track_view,
        crate::controllers::auctions_controller::buy_now,
        // -- finance
        crate::controllers::finance_controller::create_order,
        crate::controllers::finance_controller::list_my_orders,
        crate::controllers::finance_controller::get_order,
        crate::controllers::finance_controller::list_order_items,
        crate::controllers::finance_controller::add_order_item,
        crate::controllers::finance_controller::create_payment,
        crate::controllers::finance_controller::update_payment_status,
        crate::controllers::finance_controller::create_invoice,
        crate::controllers::finance_controller::get_wallet,
        crate::controllers::finance_controller::list_wallet_transactions,
        crate::controllers::finance_controller::create_wallet_transaction,
        crate::controllers::finance_controller::create_withdrawal,
        crate::controllers::finance_controller::list_my_withdrawals,
        // -- chat
        crate::controllers::conversations_controller::list_conversations,
        crate::controllers::conversations_controller::create_conversation,
        crate::controllers::conversations_controller::get_conversation_messages,
        crate::controllers::conversations_controller::send_message,
        crate::controllers::conversations_controller::delete_message,
        crate::controllers::messages_controller::list,
        crate::controllers::messages_controller::send,
        crate::controllers::messages_controller::delete,
        crate::controllers::messages_controller::update_receipt,
        // -- notifications
        crate::controllers::notifications_controller::list_notifications,
        crate::controllers::notifications_controller::mark_notification_as_read,
        crate::controllers::notifications_controller::list_notification_preferences,
        crate::controllers::notifications_controller::upsert_notification_preference,
        crate::controllers::notifications_controller::delete_notification_preference,
        // -- reports
        crate::controllers::reports_controller::create_report,
        crate::controllers::reports_controller::list_reports,
        crate::controllers::reports_controller::update_report_status,
        // -- social
        crate::controllers::social_controller::follow_user,
        crate::controllers::social_controller::unfollow_user,
        crate::controllers::social_controller::list_followers,
        crate::controllers::social_controller::list_following,
        crate::controllers::social_controller::list_blocked,
        crate::controllers::social_controller::block_user,
        crate::controllers::social_controller::unblock_user,
        // -- e2e keys
        crate::controllers::keys_controller::upload_keys,
        crate::controllers::keys_controller::get_prekey_bundle,
        // -- websocket token
        crate::controllers::ws_controller::get_ws_token,
    ),
    components(
        schemas(
            // auth DTOs
            crate::controllers::auth_controller::RegisterRequest,
            crate::controllers::auth_controller::LoginRequest,
            crate::controllers::auth_controller::RecoverRequest,
            crate::controllers::auth_controller::ResetPasswordRequest,
            crate::controllers::auth_controller::Enable2FARequest,
            crate::controllers::auth_controller::ChangePasswordRequest,
            crate::controllers::auth_controller::AuthResponse,
            crate::controllers::auth_controller::SessionResponse,
            crate::controllers::auth_controller::UserInfo,
            crate::controllers::auth_controller::MeResponse,
            // health
            crate::controllers::health_controller::HealthResponse,
            crate::controllers::health_controller::HealthDependencyStatus,
            // permissions
            crate::controllers::permissions_controller::PermissionRequest,
            crate::controllers::permissions_controller::PermissionUpdateRequest,
            crate::controllers::permissions_controller::PermissionSearch,
            crate::models::permission::Permission,
            crate::models::permission::NewPermission,
            crate::models::permission::PermissionPatch,
            crate::models::permission::PermissionWithRoles,
            crate::models::permission::PermissionRole,
            crate::models::permission::PermissionCatalog,
            crate::models::permission::CatalogEntry,
            crate::utils::pagination::PaginatedResponse<crate::models::permission::PermissionWithRoles>,
            // roles
            crate::controllers::roles_controller::RoleWriteRequest,
            crate::controllers::roles_controller::RolePermissionsRequest,
            crate::controllers::roles_controller::RolePermissionLinksResponse,
            crate::controllers::roles_controller::UpdatedCountResponse,
            crate::models::role::Role,
            crate::models::permission::RolePermissionItem,
            crate::repositories::traits::roles_trait::RoleMemberItem,
            crate::models::role::NewRole,
            // users
            crate::controllers::users_controller::UserRolesRequest,
            crate::controllers::users_controller::UserRolesResponse,
            crate::controllers::users_controller::RoleSummary,
            crate::repositories::traits::users_trait::AdminUserLookupItem,
            crate::repositories::traits::users_trait::AdminUserItem,
            // audit logs
            crate::models::audit_log::AuditLog,
            crate::models::audit_log::NewAuditLog,
            // upload
            crate::controllers::upload_controller::UploadResponse,
            // self service profile
            crate::controllers::profile_controller::ProfileUpdateRequest,
            // auctions
            crate::controllers::auctions_controller::CreateCategoryRequest,
            crate::controllers::auctions_controller::CreateAuctionRequest,
            crate::controllers::auctions_controller::CreateAuctionImageRequest,
            crate::controllers::auctions_controller::PlaceBidRequest,
            crate::controllers::auctions_controller::TrackViewRequest,
            crate::controllers::auctions_controller::BidResponse,
            // finance
            crate::controllers::finance_controller::CreateOrderRequest,
            crate::controllers::finance_controller::AddOrderItemRequest,
            crate::controllers::finance_controller::CreatePaymentRequest,
            crate::controllers::finance_controller::UpdatePaymentStatusRequest,
            crate::controllers::finance_controller::CreateWithdrawalRequest,
            // chat
            crate::controllers::conversations_controller::ConversationResponse,
            crate::controllers::conversations_controller::ConversationMemberResponse,
            crate::controllers::conversations_controller::CreateConversationBody,
            crate::controllers::conversations_controller::SendMessageBody,
            crate::controllers::messages_controller::SendMessageRequest,
            crate::controllers::messages_controller::MessageResponse,
            // notifications
            crate::controllers::notifications_controller::UpsertNotificationPreferenceRequest,
            // reports
            crate::controllers::reports_controller::CreateReportRequest,
            crate::controllers::reports_controller::UpdateReportRequest,
            // social
            crate::controllers::social_controller::BlockUserRequest,
            // e2e keys
            crate::services::e2e_keys_service::UploadKeysRequest,
            crate::services::e2e_keys_service::KeyBundleResponse,
            // websocket token
            crate::controllers::ws_controller::WsTokenResponse,
            // pagination
            crate::utils::pagination::PaginationParams,
            crate::utils::pagination::PaginationMeta,
            crate::utils::pagination::PaginatedResponse<crate::models::role::Role>,
            crate::utils::pagination::PaginatedResponse<crate::repositories::traits::users_trait::AdminUserLookupItem>,
            crate::utils::pagination::PaginatedResponse<crate::models::audit_log::AuditLog>,
        )
    ),
    modifiers(&SecurityAddon),
    tags(
        (name = "auth", description = "Authentication & session endpoints"),
        (name = "webhooks", description = "External system webhooks (Stripe, Pix)"),
        (name = "health", description = "Service health probes"),
        (name = "metrics", description = "Prometheus-compatible operational metrics"),
        (name = "permissions", description = "Permission catalog management (admin)"),
        (name = "roles", description = "Role management (admin)"),
        (name = "users", description = "User management (admin)"),
        (name = "audit_logs", description = "Tamper-evident audit log (admin)"),
        (name = "upload", description = "Authenticated file uploads (admin)"),
        (name = "auctions", description = "Auction catalogue, bids and buy-now"),
        (name = "orders", description = "Orders and their items"),
        (name = "payments", description = "Payments of the orders"),
        (name = "invoices", description = "Invoices of the orders"),
        (name = "wallet", description = "Wallet, its transactions and withdrawals"),
        (name = "withdrawals", description = "Withdrawals requested by the users"),
        (name = "conversations", description = "Chat conversations and their messages"),
        (name = "messages", description = "Chat messages of a conversation"),
        (name = "notifications", description = "User notifications and preferences"),
        (name = "reports", description = "Content reports and moderation"),
        (name = "social", description = "Follows and blocks between users"),
        (name = "keys", description = "End-to-end encryption key bundles"),
        (name = "ws", description = "WebSocket access token")
    )
)]
pub struct ApiDoc;

pub struct SecurityAddon;

impl Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        if let Some(components) = openapi.components.as_mut() {
            components.add_security_scheme(
                "bearer_auth",
                SecurityScheme::Http(
                    HttpBuilder::new()
                        .scheme(HttpAuthScheme::Bearer)
                        .bearer_format("JWT")
                        .build(),
                ),
            );
            components.add_security_scheme(
                "api_key",
                SecurityScheme::ApiKey(utoipa::openapi::security::ApiKey::Header(
                    utoipa::openapi::security::ApiKeyValue::new("X-API-Key"),
                )),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ApiDoc;
    use utoipa::OpenApi;

    #[test]
    fn the_domain_paths_are_in_the_openapi_document() {
        let json = ApiDoc::openapi()
            .to_json()
            .expect("the OpenAPI document serializes");

        for path in [
            "/api/v1/auction-categories",
            "/api/v1/auctions/{id}/bids",
            "/api/v1/auctions/{id}/buy-now",
            "/api/v1/auctions/{id}/images",
            "/api/v1/orders",
            "/api/v1/wallet",
            "/api/v1/withdrawals",
            "/api/v1/conversations",
            "/api/v1/messages/{conversation_id}",
            "/api/v1/notifications",
            "/api/v1/admin/reports",
            "/api/v1/users/{id}/follow",
            "/api/v1/keys/{user_id}",
            "/api/v1/ws/token",
        ] {
            assert!(
                json.contains(path),
                "{path} is missing from the OpenAPI document"
            );
        }
    }
}
