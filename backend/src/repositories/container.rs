#![allow(dead_code)]

use std::sync::Arc;

use crate::config::app_config::AppConfig;
use crate::db::database::DBPool;
use crate::repositories::access_token_blacklist::AccessTokenBlacklist;
use crate::repositories::auctions_repository::{
    IAuctionBidRepository, IAuctionCategoryRepository, IAuctionFavoriteRepository,
    IAuctionImageRepository, IAuctionLikeRepository, IAuctionRepository, IAuctionViewRepository,
};
use crate::repositories::audit_logs_repository::{AuditLogsRepository, IAuditLogRepository};
use crate::repositories::conversations_repository::{
    IConversationMemberRepository, IConversationRepository, IMessageRepository,
};
use crate::repositories::domain_repository::DomainRepository;
use crate::repositories::finance_repository::{
    ICommissionRepository, IInvoiceRepository, IOrderItemRepository, IOrderRepository,
    IPaymentRepository, IPaymentWebhookEventRepository, IWalletRepository,
    IWalletTransactionRepository, IWithdrawalRepository,
};
use crate::repositories::magic_link_token_repository::{
    IMagicLinkTokenRepository, MagicLinkTokenRepository,
};
use crate::repositories::notifications_repository::{
    INotificationPreferenceRepository, INotificationRepository,
};
use crate::repositories::permissions_repository::{IPermissionRepository, PermissionsRepository};
use crate::repositories::profiles_repository::{IProfileRepository, ProfilesRepository};
use crate::repositories::refresh_tokens_repository::{
    IRefreshTokenRepository, RefreshTokensRepository,
};
use crate::repositories::reports_repository::IReportRepository;
use crate::repositories::roles_repository::{IRoleRepository, RolesRepository};
use crate::repositories::social_repository::{IUserBlockRepository, IUserFollowRepository};
use crate::repositories::user_keys_repository::IUserKeyRepository;
use crate::repositories::user_roles_repository::{IUserRoleRepository, UserRolesRepository};
use crate::repositories::users_repository::{IUserRepository, UsersRepository};
use crate::services::email_service::EmailService;

pub struct AppContainer {
    pub config: Arc<AppConfig>,
    pub cache: Arc<crate::services::cache_service::CacheManager>,
    pub users: Arc<dyn IUserRepository>,
    pub profiles: Arc<dyn IProfileRepository>,
    pub refresh_tokens: Arc<dyn IRefreshTokenRepository>,
    pub user_roles: Arc<dyn IUserRoleRepository>,
    pub roles: Arc<dyn IRoleRepository>,
    pub permissions: Arc<dyn IPermissionRepository>,
    pub domain_audit_logs: Arc<dyn IAuditLogRepository>,
    pub magic_link_tokens: Arc<dyn IMagicLinkTokenRepository>,
    pub access_token_blacklist: Arc<AccessTokenBlacklist>,
    // ── Auction domain ───────────────────────────────────────────────────
    // Every domain trait is implemented on the same `DomainRepository`, so
    // these handles share one pool-backed object.
    pub conversations: Arc<dyn IConversationRepository>,
    pub conversation_members: Arc<dyn IConversationMemberRepository>,
    pub messages: Arc<dyn IMessageRepository>,
    pub user_keys: Arc<dyn IUserKeyRepository>,
    pub auction_categories: Arc<dyn IAuctionCategoryRepository>,
    pub auctions: Arc<dyn IAuctionRepository>,
    pub auction_images: Arc<dyn IAuctionImageRepository>,
    pub auction_bids: Arc<dyn IAuctionBidRepository>,
    pub auction_favorites: Arc<dyn IAuctionFavoriteRepository>,
    pub auction_views: Arc<dyn IAuctionViewRepository>,
    pub auction_likes: Arc<dyn IAuctionLikeRepository>,
    pub user_follows: Arc<dyn IUserFollowRepository>,
    pub user_blocks: Arc<dyn IUserBlockRepository>,
    pub reports: Arc<dyn IReportRepository>,
    pub notifications: Arc<dyn INotificationRepository>,
    pub notification_preferences: Arc<dyn INotificationPreferenceRepository>,
    pub orders: Arc<dyn IOrderRepository>,
    pub order_items: Arc<dyn IOrderItemRepository>,
    pub payments: Arc<dyn IPaymentRepository>,
    pub invoices: Arc<dyn IInvoiceRepository>,
    pub wallets: Arc<dyn IWalletRepository>,
    pub wallet_transactions: Arc<dyn IWalletTransactionRepository>,
    pub withdrawals: Arc<dyn IWithdrawalRepository>,
    pub commissions: Arc<dyn ICommissionRepository>,
    pub payment_webhook_events: Arc<dyn IPaymentWebhookEventRepository>,
    /// Shared email service (Rails-style mailer sender). Cheap to clone via
    /// `Arc`; reuses the underlying reqwest client and template engine across
    /// requests instead of rebuilding them per handler invocation.
    pub email_service: Arc<EmailService>,
}

impl AppContainer {
    pub fn new(pool: DBPool, redis_pool: deadpool_redis::Pool, config: AppConfig) -> Self {
        let cache = Arc::new(crate::services::cache_service::CacheManager::from_pool(
            redis_pool.clone(),
            std::time::Duration::from_secs(3600),
        ));
        let email_service = Arc::new(EmailService::new(&config));

        let users_repo = Arc::new(UsersRepository::new(pool.clone()));
        let domain = Arc::new(DomainRepository::new(pool.clone()));

        Self {
            config: Arc::new(config),
            cache,
            users: users_repo.clone(),
            profiles: Arc::new(ProfilesRepository::new(pool.clone())),
            refresh_tokens: Arc::new(RefreshTokensRepository::new(pool.clone())),
            user_roles: Arc::new(UserRolesRepository::new(pool.clone())),
            roles: Arc::new(RolesRepository::new(pool.clone())),
            permissions: Arc::new(PermissionsRepository::new(pool.clone())),
            domain_audit_logs: Arc::new(AuditLogsRepository::new(pool.clone())),
            magic_link_tokens: Arc::new(MagicLinkTokenRepository::new(pool.clone())),
            access_token_blacklist: Arc::new(AccessTokenBlacklist::new(redis_pool)),
            conversations: domain.clone(),
            conversation_members: domain.clone(),
            messages: domain.clone(),
            user_keys: domain.clone(),
            auction_categories: domain.clone(),
            auctions: domain.clone(),
            auction_images: domain.clone(),
            auction_bids: domain.clone(),
            auction_favorites: domain.clone(),
            auction_views: domain.clone(),
            auction_likes: domain.clone(),
            user_follows: domain.clone(),
            user_blocks: domain.clone(),
            reports: domain.clone(),
            notifications: domain.clone(),
            notification_preferences: domain.clone(),
            orders: domain.clone(),
            order_items: domain.clone(),
            payments: domain.clone(),
            invoices: domain.clone(),
            wallets: domain.clone(),
            wallet_transactions: domain.clone(),
            withdrawals: domain.clone(),
            commissions: domain.clone(),
            payment_webhook_events: domain.clone(),
            email_service,
        }
    }
}
