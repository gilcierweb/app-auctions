use bigdecimal::BigDecimal;
use diesel::{ExpressionMethods, OptionalExtension, QueryDsl, RunQueryDsl};
use uuid::Uuid;

use crate::db::schema::{
    commissions, invoices, order_items, orders, payment_webhook_events, payments, wallet_transactions,
    wallets, withdrawals,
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
use crate::repositories::base::BaseRepo;
use crate::repositories::finance_repository::{
    ICommissionRepository, IInvoiceRepository, IOrderItemRepository, IOrderRepository,
    IPaymentRepository, IPaymentWebhookEventRepository, IWalletRepository,
    IWalletTransactionRepository, IWithdrawalRepository,
};

#[async_trait::async_trait]
impl IOrderRepository for BaseRepo {
    async fn all(&self) -> diesel::QueryResult<Vec<Order>> {
        self.run(move |conn| orders::table.load(conn)).await
    }

    async fn find(&self, id: &Uuid) -> diesel::QueryResult<Order> {
        let id = *id;
        self.run(move |conn| orders::table.find(id).first(conn)).await
    }

    async fn create(&self, item: &NewOrder) -> diesel::QueryResult<Order> {
        let item = item.clone();
        self.run(move |conn| diesel::insert_into(orders::table).values(&item).get_result(conn))
            .await
    }

    async fn update(&self, id: &Uuid, item: &NewOrder) -> diesel::QueryResult<Order> {
        let id = *id;
        let item = item.clone();
        self.run(move |conn| diesel::update(orders::table.find(id)).set(&item).get_result(conn))
            .await
    }

    async fn destroy(&self, id: &Uuid) -> diesel::QueryResult<usize> {
        let id = *id;
        self.run(move |conn| diesel::delete(orders::table.find(id)).execute(conn))
            .await
    }

    async fn list_by_buyer(&self, buyer_id: Uuid) -> diesel::QueryResult<Vec<Order>> {
        self.run(move |conn| {
            orders::table
                .filter(orders::buyer_id.eq(buyer_id))
                .order(orders::created_at.desc())
                .load(conn)
        })
        .await
    }
}

#[async_trait::async_trait]
impl IOrderItemRepository for BaseRepo {
    async fn create(&self, item: &NewOrderItem) -> diesel::QueryResult<OrderItem> {
        let item = item.clone();
        self.run(move |conn| {
            diesel::insert_into(order_items::table)
                .values(&item)
                .get_result(conn)
        })
        .await
    }

    async fn list_by_order(&self, order_id: Uuid) -> diesel::QueryResult<Vec<OrderItem>> {
        self.run(move |conn| {
            order_items::table
                .filter(order_items::order_id.eq(order_id))
                .load(conn)
        })
        .await
    }
}

#[async_trait::async_trait]
impl IPaymentRepository for BaseRepo {
    async fn create(&self, item: &NewPayment) -> diesel::QueryResult<Payment> {
        let item = item.clone();
        self.run(move |conn| diesel::insert_into(payments::table).values(&item).get_result(conn))
            .await
    }

    async fn find_by_provider_ref(&self, provider_ref: &str) -> diesel::QueryResult<Option<Payment>> {
        let provider_ref = provider_ref.to_string();
        self.run(move |conn| {
            payments::table
                .filter(payments::provider_ref.eq(provider_ref))
                .first(conn)
                .optional()
        })
        .await
    }

    async fn update_status(&self, id: Uuid, status: i32) -> diesel::QueryResult<usize> {
        self.run(move |conn| {
            diesel::update(payments::table.find(id))
                .set(payments::status.eq(status))
                .execute(conn)
        })
        .await
    }
}

#[async_trait::async_trait]
impl IInvoiceRepository for BaseRepo {
    async fn create(&self, item: &NewInvoice) -> diesel::QueryResult<Invoice> {
        let item = item.clone();
        self.run(move |conn| diesel::insert_into(invoices::table).values(&item).get_result(conn))
            .await
    }

    async fn find_by_order(&self, order_id: Uuid) -> diesel::QueryResult<Option<Invoice>> {
        self.run(move |conn| {
            invoices::table
                .filter(invoices::order_id.eq(order_id))
                .first(conn)
                .optional()
        })
        .await
    }
}

#[async_trait::async_trait]
impl IWalletRepository for BaseRepo {
    async fn create(&self, item: &NewWallet) -> diesel::QueryResult<Wallet> {
        let item = item.clone();
        self.run(move |conn| diesel::insert_into(wallets::table).values(&item).get_result(conn))
            .await
    }

    async fn find_by_user(&self, user_id: Uuid) -> diesel::QueryResult<Option<Wallet>> {
        self.run(move |conn| {
            wallets::table
                .filter(wallets::user_id.eq(user_id))
                .first(conn)
                .optional()
        })
        .await
    }

    async fn update_balances(
        &self,
        wallet_id: Uuid,
        available_balance: BigDecimal,
        pending_balance: BigDecimal,
    ) -> diesel::QueryResult<usize> {
        self.run(move |conn| {
            diesel::update(wallets::table.find(wallet_id))
                .set((
                    wallets::available_balance.eq(available_balance),
                    wallets::pending_balance.eq(pending_balance),
                ))
                .execute(conn)
        })
        .await
    }
}

#[async_trait::async_trait]
impl IWalletTransactionRepository for BaseRepo {
    async fn create(&self, item: &NewWalletTransaction) -> diesel::QueryResult<WalletTransaction> {
        let item = item.clone();
        self.run(move |conn| {
            diesel::insert_into(wallet_transactions::table)
                .values(&item)
                .get_result(conn)
        })
        .await
    }

    async fn list_by_wallet(&self, wallet_id: Uuid) -> diesel::QueryResult<Vec<WalletTransaction>> {
        self.run(move |conn| {
            wallet_transactions::table
                .filter(wallet_transactions::wallet_id.eq(wallet_id))
                .order(wallet_transactions::created_at.desc())
                .load(conn)
        })
        .await
    }
}

#[async_trait::async_trait]
impl IWithdrawalRepository for BaseRepo {
    async fn create(&self, item: &NewWithdrawal) -> diesel::QueryResult<Withdrawal> {
        let item = item.clone();
        self.run(move |conn| {
            diesel::insert_into(withdrawals::table)
                .values(&item)
                .get_result(conn)
        })
        .await
    }

    async fn list_by_user(&self, user_id: Uuid) -> diesel::QueryResult<Vec<Withdrawal>> {
        self.run(move |conn| {
            withdrawals::table
                .filter(withdrawals::user_id.eq(user_id))
                .order(withdrawals::requested_at.desc())
                .load(conn)
        })
        .await
    }

    async fn update_status(&self, id: Uuid, status: i32) -> diesel::QueryResult<usize> {
        self.run(move |conn| {
            diesel::update(withdrawals::table.find(id))
                .set(withdrawals::status.eq(status))
                .execute(conn)
        })
        .await
    }
}

#[async_trait::async_trait]
impl ICommissionRepository for BaseRepo {
    async fn create(&self, item: &NewCommission) -> diesel::QueryResult<Commission> {
        let item = item.clone();
        self.run(move |conn| {
            diesel::insert_into(commissions::table)
                .values(&item)
                .get_result(conn)
        })
        .await
    }

    async fn find_by_order(&self, order_id: Uuid) -> diesel::QueryResult<Option<Commission>> {
        self.run(move |conn| {
            commissions::table
                .filter(commissions::order_id.eq(order_id))
                .first(conn)
                .optional()
        })
        .await
    }
}

#[async_trait::async_trait]
impl IPaymentWebhookEventRepository for BaseRepo {
    async fn create(&self, item: &NewPaymentWebhookEvent) -> diesel::QueryResult<PaymentWebhookEvent> {
        let item = item.clone();
        self.run(move |conn| {
            diesel::insert_into(payment_webhook_events::table)
                .values(&item)
                .get_result(conn)
        })
        .await
    }

    async fn find_by_provider_event(
        &self,
        provider: i32,
        event_id: &str,
    ) -> diesel::QueryResult<Option<PaymentWebhookEvent>> {
        let event_id = event_id.to_string();
        self.run(move |conn| {
            payment_webhook_events::table
                .filter(payment_webhook_events::provider.eq(provider))
                .filter(payment_webhook_events::event_id.eq(event_id))
                .first(conn)
                .optional()
        })
        .await
    }
}
