use async_trait::async_trait;
use diesel::QueryResult;
use uuid::Uuid;

use crate::models::commission::{Commission, NewCommission};
use crate::models::invoice::{Invoice, NewInvoice};
use crate::models::order::{NewOrder, Order};
use crate::models::order_item::{NewOrderItem, OrderItem};
use crate::models::payment::{NewPayment, Payment};
use crate::models::payment_webhook_event::{NewPaymentWebhookEvent, PaymentWebhookEvent};
use crate::models::wallet::{NewWallet, Wallet};
use crate::models::wallet_transaction::{NewWalletTransaction, WalletTransaction};
use crate::models::withdrawal::{NewWithdrawal, Withdrawal};

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait IOrderRepository: Send + Sync {
    async fn all(&self) -> QueryResult<Vec<Order>>;
    async fn find(&self, id: &Uuid) -> QueryResult<Order>;
    async fn create(&self, item: &NewOrder) -> QueryResult<Order>;
    async fn update(&self, id: &Uuid, item: &NewOrder) -> QueryResult<Order>;
    async fn destroy(&self, id: &Uuid) -> QueryResult<usize>;
    async fn list_by_buyer(&self, buyer_id: Uuid) -> QueryResult<Vec<Order>>;
}

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait IOrderItemRepository: Send + Sync {
    async fn create(&self, item: &NewOrderItem) -> QueryResult<OrderItem>;
    async fn list_by_order(&self, order_id: Uuid) -> QueryResult<Vec<OrderItem>>;
}

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait IPaymentRepository: Send + Sync {
    async fn create(&self, item: &NewPayment) -> QueryResult<Payment>;
    async fn find_by_provider_ref(&self, provider_ref: &str) -> QueryResult<Option<Payment>>;
    async fn update_status(&self, id: Uuid, status: i32) -> QueryResult<usize>;
}

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait IInvoiceRepository: Send + Sync {
    async fn create(&self, item: &NewInvoice) -> QueryResult<Invoice>;
    async fn find_by_order(&self, order_id: Uuid) -> QueryResult<Option<Invoice>>;
}

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait IWalletRepository: Send + Sync {
    async fn create(&self, item: &NewWallet) -> QueryResult<Wallet>;
    async fn find_by_user(&self, user_id: Uuid) -> QueryResult<Option<Wallet>>;
    async fn update_balances(
        &self,
        wallet_id: Uuid,
        available_balance: bigdecimal::BigDecimal,
        pending_balance: bigdecimal::BigDecimal,
    ) -> QueryResult<usize>;
}

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait IWalletTransactionRepository: Send + Sync {
    async fn create(&self, item: &NewWalletTransaction) -> QueryResult<WalletTransaction>;
    async fn list_by_wallet(&self, wallet_id: Uuid) -> QueryResult<Vec<WalletTransaction>>;
}

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait IWithdrawalRepository: Send + Sync {
    async fn create(&self, item: &NewWithdrawal) -> QueryResult<Withdrawal>;
    async fn list_by_user(&self, user_id: Uuid) -> QueryResult<Vec<Withdrawal>>;
    async fn update_status(&self, id: Uuid, status: i32) -> QueryResult<usize>;
}

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait ICommissionRepository: Send + Sync {
    async fn create(&self, item: &NewCommission) -> QueryResult<Commission>;
    async fn find_by_order(&self, order_id: Uuid) -> QueryResult<Option<Commission>>;
}

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait IPaymentWebhookEventRepository: Send + Sync {
    async fn create(&self, item: &NewPaymentWebhookEvent) -> QueryResult<PaymentWebhookEvent>;
    async fn find_by_provider_event(
        &self,
        provider: i32,
        event_id: &str,
    ) -> QueryResult<Option<PaymentWebhookEvent>>;
}

crate::impl_repository_for_trait!(IOrderRepository, Order, NewOrder);
