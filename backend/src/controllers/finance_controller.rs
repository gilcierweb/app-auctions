use actix_web::{HttpResponse, get, patch, post, web};
use bigdecimal::BigDecimal;
use chrono::Utc;
use uuid::Uuid;

use crate::errors::{AppError, AppResult};
use crate::middleware::auth::AuthUser;
use crate::models::invoice::NewInvoice;
use crate::models::order::NewOrder;
use crate::models::order_item::NewOrderItem;
use crate::models::payment::NewPayment;
use crate::models::wallet::NewWallet;
use crate::models::wallet_transaction::NewWalletTransaction;
use crate::models::withdrawal::NewWithdrawal;
use crate::repositories::container::AppContainer;

#[derive(Debug, serde::Deserialize)]
pub struct CreateOrderRequest {
    pub seller_id: Uuid,
    pub subtotal_amount: BigDecimal,
    pub discount_amount: Option<BigDecimal>,
    pub fee_amount: Option<BigDecimal>,
    pub total_amount: BigDecimal,
    pub currency: Option<String>,
}

#[derive(Debug, serde::Deserialize)]
pub struct AddOrderItemRequest {
    pub auction_id: Uuid,
    pub seller_id: Uuid,
    pub title_snapshot: String,
    pub unit_amount: BigDecimal,
    pub quantity: i32,
    pub line_total: BigDecimal,
    pub metadata: serde_json::Value,
}

#[derive(Debug, serde::Deserialize)]
pub struct CreatePaymentRequest {
    pub provider: i32,
    pub provider_ref: String,
    pub amount: BigDecimal,
    pub currency: Option<String>,
}

#[derive(Debug, serde::Deserialize)]
pub struct UpdatePaymentStatusRequest {
    pub status: i32,
}

#[derive(Debug, serde::Deserialize)]
pub struct CreateWithdrawalRequest {
    pub wallet_id: Uuid,
    pub amount: BigDecimal,
    pub notes: Option<String>,
}

#[post("/orders")]
pub async fn create_order(
    user: AuthUser,
    container: web::Data<AppContainer>,
    body: web::Json<CreateOrderRequest>,
) -> AppResult<HttpResponse> {
    let order = container
        .orders
        .create(&NewOrder {
            buyer_id: user.claims().sub,
            seller_id: body.seller_id,
            subtotal_amount: body.subtotal_amount.clone(),
            discount_amount: body.discount_amount.clone().unwrap_or_else(|| BigDecimal::from(0)),
            fee_amount: body.fee_amount.clone().unwrap_or_else(|| BigDecimal::from(0)),
            total_amount: body.total_amount.clone(),
            currency: body.currency.clone().unwrap_or_else(|| "USD".to_string()),
            status: 1,
        })
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Created().json(order))
}

#[get("/orders/me")]
pub async fn list_my_orders(
    user: AuthUser,
    container: web::Data<AppContainer>,
) -> AppResult<HttpResponse> {
    let data = container
        .orders
        .list_by_buyer(user.claims().sub)
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(data))
}

#[post("/orders/{id}/items")]
pub async fn add_order_item(
    user: AuthUser,
    container: web::Data<AppContainer>,
    path: web::Path<Uuid>,
    body: web::Json<AddOrderItemRequest>,
) -> AppResult<HttpResponse> {
    let order_id = path.into_inner();
    let order = container.orders.find(&order_id).await.map_err(AppError::Database)?;
    if order.buyer_id != user.claims().sub {
        return Err(AppError::Forbidden(t!("users.not_authorized").into_owned()));
    }

    let item = container
        .order_items
        .create(&NewOrderItem {
            order_id,
            auction_id: body.auction_id,
            seller_id: body.seller_id,
            title_snapshot: body.title_snapshot.clone(),
            unit_amount: body.unit_amount.clone(),
            quantity: body.quantity,
            line_total: body.line_total.clone(),
            metadata: body.metadata.clone(),
        })
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Created().json(item))
}

#[post("/orders/{id}/payments")]
pub async fn create_payment(
    user: AuthUser,
    container: web::Data<AppContainer>,
    path: web::Path<Uuid>,
    body: web::Json<CreatePaymentRequest>,
) -> AppResult<HttpResponse> {
    let order_id = path.into_inner();
    let order = container.orders.find(&order_id).await.map_err(AppError::Database)?;
    if order.buyer_id != user.claims().sub {
        return Err(AppError::Forbidden(t!("users.not_authorized").into_owned()));
    }

    let payment = container
        .payments
        .create(&NewPayment {
            order_id,
            provider: body.provider,
            provider_ref: body.provider_ref.clone(),
            amount: body.amount.clone(),
            currency: body.currency.clone().unwrap_or_else(|| "USD".to_string()),
            status: 1,
            paid_at: None,
            raw_payload: None,
        })
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Created().json(payment))
}

#[patch("/payments/{id}/status")]
pub async fn update_payment_status(
    user: AuthUser,
    container: web::Data<AppContainer>,
    path: web::Path<Uuid>,
    body: web::Json<UpdatePaymentStatusRequest>,
) -> AppResult<HttpResponse> {
    if !user.claims().is_admin() {
        return Err(AppError::Forbidden(t!("users.not_authorized").into_owned()));
    }

    container
        .payments
        .update_status(path.into_inner(), body.status)
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(serde_json::json!({ "updated": true })))
}

#[post("/orders/{id}/invoice")]
pub async fn create_invoice(
    _user: AuthUser,
    container: web::Data<AppContainer>,
    path: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    let order_id = path.into_inner();
    let invoice = container
        .invoices
        .create(&NewInvoice {
            order_id,
            invoice_number: format!("INV-{}-{}", Utc::now().timestamp(), &order_id.to_string()[..8]),
            pdf_url: None,
            issued_at: Utc::now(),
        })
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Created().json(invoice))
}

#[get("/wallet")]
pub async fn get_wallet(
    user: AuthUser,
    container: web::Data<AppContainer>,
) -> AppResult<HttpResponse> {
    if let Some(wallet) = container
        .wallets
        .find_by_user(user.claims().sub)
        .await
        .map_err(AppError::Database)?
    {
        Ok(HttpResponse::Ok().json(wallet))
    } else {
        let created = container
            .wallets
            .create(&NewWallet {
                user_id: user.claims().sub,
                available_balance: BigDecimal::from(0),
                pending_balance: BigDecimal::from(0),
                currency: "USD".to_string(),
            })
            .await
            .map_err(AppError::Database)?;
        Ok(HttpResponse::Created().json(created))
    }
}

#[get("/wallet/transactions")]
pub async fn list_wallet_transactions(
    user: AuthUser,
    container: web::Data<AppContainer>,
) -> AppResult<HttpResponse> {
    let wallet = container
        .wallets
        .find_by_user(user.claims().sub)
        .await
        .map_err(AppError::Database)?
        .ok_or_else(|| AppError::NotFound(t!("users.profile_not_found").into_owned()))?;

    let txs = container
        .wallet_transactions
        .list_by_wallet(wallet.id)
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(txs))
}

#[post("/wallet/transactions")]
pub async fn create_wallet_transaction(
    user: AuthUser,
    container: web::Data<AppContainer>,
    body: web::Json<serde_json::Value>,
) -> AppResult<HttpResponse> {
    let wallet = container
        .wallets
        .find_by_user(user.claims().sub)
        .await
        .map_err(AppError::Database)?
        .ok_or_else(|| AppError::NotFound(t!("users.profile_not_found").into_owned()))?;

    let amount = body
        .get("amount")
        .and_then(|v| v.as_str())
        .ok_or_else(|| AppError::BadRequest("amount is required".into()))?
        .parse::<BigDecimal>()
        .map_err(|_| AppError::BadRequest("invalid amount".into()))?;

    let tx = container
        .wallet_transactions
        .create(&NewWalletTransaction {
            wallet_id: wallet.id,
            transaction_type: body.get("transaction_type").and_then(|v| v.as_i64()).unwrap_or(1) as i32,
            amount,
            reference_type: body.get("reference_type").and_then(|v| v.as_i64()).map(|v| v as i32),
            reference_id: body.get("reference_id").and_then(|v| v.as_str()).and_then(|s| Uuid::parse_str(s).ok()),
            metadata: body.get("metadata").cloned().unwrap_or_else(|| serde_json::json!({})),
        })
        .await
        .map_err(AppError::Database)?;

    Ok(HttpResponse::Created().json(tx))
}

#[post("/withdrawals")]
pub async fn create_withdrawal(
    user: AuthUser,
    container: web::Data<AppContainer>,
    body: web::Json<CreateWithdrawalRequest>,
) -> AppResult<HttpResponse> {
    let withdrawal = container
        .withdrawals
        .create(&NewWithdrawal {
            user_id: user.claims().sub,
            wallet_id: body.wallet_id,
            amount: body.amount.clone(),
            status: 1,
            requested_at: Utc::now(),
            processed_at: None,
            processed_by: None,
            notes: body.notes.clone(),
        })
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Created().json(withdrawal))
}

#[get("/withdrawals/me")]
pub async fn list_my_withdrawals(
    user: AuthUser,
    container: web::Data<AppContainer>,
) -> AppResult<HttpResponse> {
    let data = container
        .withdrawals
        .list_by_user(user.claims().sub)
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(data))
}
