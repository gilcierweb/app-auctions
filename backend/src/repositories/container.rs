use std::sync::Arc;

use crate::config::app_config::AppConfig;
use crate::db::database::DBPool;
use crate::repositories::audit_logs_repository::IAuditLogRepository;
use crate::repositories::auctions_repository::{
    IAuctionBidRepository, IAuctionCategoryRepository, IAuctionFavoriteRepository,
    IAuctionImageRepository, IAuctionLikeRepository, IAuctionRepository, IAuctionViewRepository,
};
use crate::repositories::base::BaseRepo;
use crate::repositories::conversations_repository::{
    IConversationMemberRepository, IConversationRepository, IMessageRepository,
};
use crate::repositories::finance_repository::{
    ICommissionRepository, IInvoiceRepository, IOrderItemRepository, IOrderRepository,
    IPaymentRepository, IPaymentWebhookEventRepository, IWalletRepository,
    IWalletTransactionRepository, IWithdrawalRepository,
};
use crate::repositories::notifications_repository::{
    INotificationPreferenceRepository, INotificationRepository,
};
use crate::repositories::profiles_repository::IProfileRepository;
use crate::repositories::refresh_tokens_repository::IRefreshTokenRepository;
use crate::repositories::reports_repository::IReportRepository;
use crate::repositories::social_repository::{IUserBlockRepository, IUserFollowRepository};
use crate::repositories::user_keys_repository::IUserKeyRepository;
use crate::repositories::users_repository::IUserRepository;
use crate::ws::server::WsState;
use diesel::QueryResult;

pub struct AppContainer {
    pub config: Arc<AppConfig>,
    pub users: Arc<dyn IUserRepository>,
    pub profiles: Arc<dyn IProfileRepository>,
    pub refresh_tokens: Arc<dyn IRefreshTokenRepository>,
    pub audit_logs: Arc<dyn IAuditLogRepository>,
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
    pub ws_state: Arc<WsState>,
    base: BaseRepo,
}

impl AppContainer {
    pub fn new(pool: DBPool, config: Arc<AppConfig>, ws_state: Arc<WsState>) -> Self {
        let base = BaseRepo::new(pool);
        Self {
            config,
            users: Arc::new(base.clone()),
            profiles: Arc::new(base.clone()),
            refresh_tokens: Arc::new(base.clone()),
            audit_logs: Arc::new(base.clone()),
            conversations: Arc::new(base.clone()),
            conversation_members: Arc::new(base.clone()),
            messages: Arc::new(base.clone()),
            user_keys: Arc::new(base.clone()),
            auction_categories: Arc::new(base.clone()),
            auctions: Arc::new(base.clone()),
            auction_images: Arc::new(base.clone()),
            auction_bids: Arc::new(base.clone()),
            auction_favorites: Arc::new(base.clone()),
            auction_views: Arc::new(base.clone()),
            auction_likes: Arc::new(base.clone()),
            user_follows: Arc::new(base.clone()),
            user_blocks: Arc::new(base.clone()),
            reports: Arc::new(base.clone()),
            notifications: Arc::new(base.clone()),
            notification_preferences: Arc::new(base.clone()),
            orders: Arc::new(base.clone()),
            order_items: Arc::new(base.clone()),
            payments: Arc::new(base.clone()),
            invoices: Arc::new(base.clone()),
            wallets: Arc::new(base.clone()),
            wallet_transactions: Arc::new(base.clone()),
            withdrawals: Arc::new(base.clone()),
            commissions: Arc::new(base.clone()),
            payment_webhook_events: Arc::new(base.clone()),
            ws_state,
            base,
        }
    }

    /// Run a database query inline
    pub async fn run<F, T>(&self, f: F) -> QueryResult<T>
    where
        F: FnOnce(&mut diesel::PgConnection) -> QueryResult<T> + Send + 'static,
        T: Send + 'static,
    {
        self.base.run(f).await
    }
}
