use async_trait::async_trait;
use bigdecimal::BigDecimal;
use diesel::QueryResult;
use diesel::{ExpressionMethods, OptionalExtension, QueryDsl};
use diesel_async::RunQueryDsl;
use uuid::Uuid;

use crate::DbPoolExt;
use crate::db::schema::{
    commissions, invoices, order_items, orders, payment_webhook_events, payments,
    wallet_transactions, wallets, withdrawals,
};
use crate::models::commission::{Commission, NewCommission};
use crate::models::invoice::{Invoice, NewInvoice};
use crate::models::order::{NewOrder, Order};
use crate::models::order_item::{NewOrderItem, OrderItem};
use crate::models::payment::{NewPayment, Payment};
use crate::models::payment_webhook_event::{NewPaymentWebhookEvent, PaymentWebhookEvent};
use crate::models::wallet::{NewWallet, Wallet};
use crate::models::wallet_transaction::{NewWalletTransaction, WalletTransaction};
use crate::models::withdrawal::{NewWithdrawal, Withdrawal};
use crate::repositories::domain_repository::DomainRepository;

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
        available_balance: BigDecimal,
        pending_balance: BigDecimal,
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

#[async_trait::async_trait]
impl IOrderRepository for DomainRepository {
    async fn all(&self) -> diesel::QueryResult<Vec<Order>> {
        self.db
            .run(move |conn| Box::pin(async move { orders::table.load(conn).await }))
            .await
    }

    async fn find(&self, id: &Uuid) -> diesel::QueryResult<Order> {
        let id = *id;
        self.db
            .run(move |conn| Box::pin(async move { orders::table.find(id).first(conn).await }))
            .await
    }

    async fn create(&self, item: &NewOrder) -> diesel::QueryResult<Order> {
        let item = item.clone();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::insert_into(orders::table)
                        .values(&item)
                        .get_result(conn)
                        .await
                })
            })
            .await
    }

    async fn update(&self, id: &Uuid, item: &NewOrder) -> diesel::QueryResult<Order> {
        let id = *id;
        let item = item.clone();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::update(orders::table.find(id))
                        .set(&item)
                        .get_result(conn)
                        .await
                })
            })
            .await
    }

    async fn destroy(&self, id: &Uuid) -> diesel::QueryResult<usize> {
        let id = *id;
        self.db
            .run(move |conn| {
                Box::pin(async move { diesel::delete(orders::table.find(id)).execute(conn).await })
            })
            .await
    }

    async fn list_by_buyer(&self, buyer_id: Uuid) -> diesel::QueryResult<Vec<Order>> {
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    orders::table
                        .filter(orders::buyer_id.eq(buyer_id))
                        .order(orders::created_at.desc())
                        .load(conn)
                        .await
                })
            })
            .await
    }
}

#[async_trait::async_trait]
impl IOrderItemRepository for DomainRepository {
    async fn create(&self, item: &NewOrderItem) -> diesel::QueryResult<OrderItem> {
        let item = item.clone();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::insert_into(order_items::table)
                        .values(&item)
                        .get_result(conn)
                        .await
                })
            })
            .await
    }

    async fn list_by_order(&self, order_id: Uuid) -> diesel::QueryResult<Vec<OrderItem>> {
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    order_items::table
                        .filter(order_items::order_id.eq(order_id))
                        .load(conn)
                        .await
                })
            })
            .await
    }
}

#[async_trait::async_trait]
impl IPaymentRepository for DomainRepository {
    async fn create(&self, item: &NewPayment) -> diesel::QueryResult<Payment> {
        let item = item.clone();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::insert_into(payments::table)
                        .values(&item)
                        .get_result(conn)
                        .await
                })
            })
            .await
    }

    async fn find_by_provider_ref(
        &self,
        provider_ref: &str,
    ) -> diesel::QueryResult<Option<Payment>> {
        let provider_ref = provider_ref.to_string();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    payments::table
                        .filter(payments::provider_ref.eq(provider_ref))
                        .first(conn)
                        .await
                        .optional()
                })
            })
            .await
    }

    async fn update_status(&self, id: Uuid, status: i32) -> diesel::QueryResult<usize> {
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::update(payments::table.find(id))
                        .set(payments::status.eq(status))
                        .execute(conn)
                        .await
                })
            })
            .await
    }
}

#[async_trait::async_trait]
impl IInvoiceRepository for DomainRepository {
    async fn create(&self, item: &NewInvoice) -> diesel::QueryResult<Invoice> {
        let item = item.clone();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::insert_into(invoices::table)
                        .values(&item)
                        .get_result(conn)
                        .await
                })
            })
            .await
    }

    async fn find_by_order(&self, order_id: Uuid) -> diesel::QueryResult<Option<Invoice>> {
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    invoices::table
                        .filter(invoices::order_id.eq(order_id))
                        .first(conn)
                        .await
                        .optional()
                })
            })
            .await
    }
}

#[async_trait::async_trait]
impl IWalletRepository for DomainRepository {
    async fn create(&self, item: &NewWallet) -> diesel::QueryResult<Wallet> {
        let item = item.clone();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::insert_into(wallets::table)
                        .values(&item)
                        .get_result(conn)
                        .await
                })
            })
            .await
    }

    async fn find_by_user(&self, user_id: Uuid) -> diesel::QueryResult<Option<Wallet>> {
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    wallets::table
                        .filter(wallets::user_id.eq(user_id))
                        .first(conn)
                        .await
                        .optional()
                })
            })
            .await
    }

    async fn update_balances(
        &self,
        wallet_id: Uuid,
        available_balance: BigDecimal,
        pending_balance: BigDecimal,
    ) -> diesel::QueryResult<usize> {
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::update(wallets::table.find(wallet_id))
                        .set((
                            wallets::available_balance.eq(available_balance),
                            wallets::pending_balance.eq(pending_balance),
                        ))
                        .execute(conn)
                        .await
                })
            })
            .await
    }
}

#[async_trait::async_trait]
impl IWalletTransactionRepository for DomainRepository {
    async fn create(&self, item: &NewWalletTransaction) -> diesel::QueryResult<WalletTransaction> {
        let item = item.clone();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::insert_into(wallet_transactions::table)
                        .values(&item)
                        .get_result(conn)
                        .await
                })
            })
            .await
    }

    async fn list_by_wallet(&self, wallet_id: Uuid) -> diesel::QueryResult<Vec<WalletTransaction>> {
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    wallet_transactions::table
                        .filter(wallet_transactions::wallet_id.eq(wallet_id))
                        .order(wallet_transactions::created_at.desc())
                        .load(conn)
                        .await
                })
            })
            .await
    }
}

#[async_trait::async_trait]
impl IWithdrawalRepository for DomainRepository {
    async fn create(&self, item: &NewWithdrawal) -> diesel::QueryResult<Withdrawal> {
        let item = item.clone();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::insert_into(withdrawals::table)
                        .values(&item)
                        .get_result(conn)
                        .await
                })
            })
            .await
    }

    async fn list_by_user(&self, user_id: Uuid) -> diesel::QueryResult<Vec<Withdrawal>> {
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    withdrawals::table
                        .filter(withdrawals::user_id.eq(user_id))
                        .order(withdrawals::requested_at.desc())
                        .load(conn)
                        .await
                })
            })
            .await
    }

    async fn update_status(&self, id: Uuid, status: i32) -> diesel::QueryResult<usize> {
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::update(withdrawals::table.find(id))
                        .set(withdrawals::status.eq(status))
                        .execute(conn)
                        .await
                })
            })
            .await
    }
}

#[async_trait::async_trait]
impl ICommissionRepository for DomainRepository {
    async fn create(&self, item: &NewCommission) -> diesel::QueryResult<Commission> {
        let item = item.clone();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::insert_into(commissions::table)
                        .values(&item)
                        .get_result(conn)
                        .await
                })
            })
            .await
    }

    async fn find_by_order(&self, order_id: Uuid) -> diesel::QueryResult<Option<Commission>> {
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    commissions::table
                        .filter(commissions::order_id.eq(order_id))
                        .first(conn)
                        .await
                        .optional()
                })
            })
            .await
    }
}

#[async_trait::async_trait]
impl IPaymentWebhookEventRepository for DomainRepository {
    async fn create(
        &self,
        item: &NewPaymentWebhookEvent,
    ) -> diesel::QueryResult<PaymentWebhookEvent> {
        let item = item.clone();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::insert_into(payment_webhook_events::table)
                        .values(&item)
                        .get_result(conn)
                        .await
                })
            })
            .await
    }

    async fn find_by_provider_event(
        &self,
        provider: i32,
        event_id: &str,
    ) -> diesel::QueryResult<Option<PaymentWebhookEvent>> {
        let event_id = event_id.to_string();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    payment_webhook_events::table
                        .filter(payment_webhook_events::provider.eq(provider))
                        .filter(payment_webhook_events::event_id.eq(event_id))
                        .first(conn)
                        .await
                        .optional()
                })
            })
            .await
    }
}
