use std::sync::Arc;

use crate::config::app_config::AppConfig;
use crate::config::test_config::test_config;
use crate::repositories::auctions_repository::{
    MockIAuctionBidRepository, MockIAuctionCategoryRepository, MockIAuctionFavoriteRepository,
    MockIAuctionImageRepository, MockIAuctionLikeRepository, MockIAuctionRepository,
    MockIAuctionViewRepository,
};
use crate::repositories::audit_logs_repository::MockIAuditLogRepository;
use crate::repositories::container::AppContainer;
use crate::repositories::conversations_repository::{
    MockIConversationMemberRepository, MockIConversationRepository, MockIMessageRepository,
};
use crate::repositories::finance_repository::{
    MockICommissionRepository, MockIInvoiceRepository, MockIOrderItemRepository,
    MockIOrderRepository, MockIPaymentRepository, MockIPaymentWebhookEventRepository,
    MockIWalletRepository, MockIWalletTransactionRepository, MockIWithdrawalRepository,
};
use crate::repositories::magic_link_token_repository::MockIMagicLinkTokenRepository;
use crate::repositories::notifications_repository::{
    MockINotificationPreferenceRepository, MockINotificationRepository,
};
use crate::repositories::permissions_repository::MockIPermissionRepository;
use crate::repositories::profiles_repository::MockIProfileRepository;
use crate::repositories::refresh_tokens_repository::MockIRefreshTokenRepository;
use crate::repositories::reports_repository::MockIReportRepository;
use crate::repositories::roles_repository::MockIRoleRepository;
use crate::repositories::social_repository::{MockIUserBlockRepository, MockIUserFollowRepository};
use crate::repositories::user_keys_repository::MockIUserKeyRepository;
use crate::repositories::user_roles_repository::MockIUserRoleRepository;
use crate::repositories::users_repository::MockIUserRepository;
use crate::services::cache_service::CacheManager;

/// Build a deterministic test `AppConfig` (shared with other modules).
pub fn mock_app_config() -> AppConfig {
    test_config()
}

pub fn mock_container() -> AppContainer {
    let redis_cfg = deadpool_redis::Config::from_url("redis://127.0.0.1:6379");
    let pool = redis_cfg
        .create_pool(Some(deadpool_redis::Runtime::Tokio1))
        .unwrap();

    let cache = Arc::new(CacheManager::from_pool(
        pool.clone(),
        std::time::Duration::from_secs(60),
    ));

    let config = test_config();
    let email_service = Arc::new(crate::services::email_service::EmailService::new(&config));

    let users_repo = Arc::new(MockIUserRepository::new());

    AppContainer {
        config: Arc::new(config),
        cache,
        users: users_repo.clone(),
        profiles: Arc::new(MockIProfileRepository::new()),
        refresh_tokens: Arc::new(MockIRefreshTokenRepository::new()),
        user_roles: Arc::new(MockIUserRoleRepository::new()),
        roles: Arc::new(MockIRoleRepository::new()),
        permissions: Arc::new(MockIPermissionRepository::new()),
        domain_audit_logs: Arc::new(MockIAuditLogRepository::new()),
        magic_link_tokens: Arc::new(MockIMagicLinkTokenRepository::new()),
        access_token_blacklist: Arc::new(
            crate::repositories::access_token_blacklist::AccessTokenBlacklist::new(pool),
        ),
        conversations: Arc::new(MockIConversationRepository::new()),
        conversation_members: Arc::new(MockIConversationMemberRepository::new()),
        messages: Arc::new(MockIMessageRepository::new()),
        user_keys: Arc::new(MockIUserKeyRepository::new()),
        auction_categories: Arc::new(MockIAuctionCategoryRepository::new()),
        auctions: Arc::new(MockIAuctionRepository::new()),
        auction_images: Arc::new(MockIAuctionImageRepository::new()),
        auction_bids: Arc::new(MockIAuctionBidRepository::new()),
        auction_favorites: Arc::new(MockIAuctionFavoriteRepository::new()),
        auction_views: Arc::new(MockIAuctionViewRepository::new()),
        auction_likes: Arc::new(MockIAuctionLikeRepository::new()),
        user_follows: Arc::new(MockIUserFollowRepository::new()),
        user_blocks: Arc::new(MockIUserBlockRepository::new()),
        reports: Arc::new(MockIReportRepository::new()),
        notifications: Arc::new(MockINotificationRepository::new()),
        notification_preferences: Arc::new(MockINotificationPreferenceRepository::new()),
        orders: Arc::new(MockIOrderRepository::new()),
        order_items: Arc::new(MockIOrderItemRepository::new()),
        payments: Arc::new(MockIPaymentRepository::new()),
        invoices: Arc::new(MockIInvoiceRepository::new()),
        wallets: Arc::new(MockIWalletRepository::new()),
        wallet_transactions: Arc::new(MockIWalletTransactionRepository::new()),
        withdrawals: Arc::new(MockIWithdrawalRepository::new()),
        commissions: Arc::new(MockICommissionRepository::new()),
        payment_webhook_events: Arc::new(MockIPaymentWebhookEventRepository::new()),
        email_service,
    }
}
