//! The money of the domain: orders, payments, invoices, wallets and
//! withdrawals.

use actix_web::{HttpResponse, get, patch, post, web};
use bigdecimal::BigDecimal;
use serde::Deserialize;
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::errors::{AppError, AppResult};
use crate::middleware::auth::AuthUser;
use crate::models::invoice::NewInvoice;
use crate::models::order::{NewOrder, Order};
use crate::models::order_item::NewOrderItem;
use crate::models::payment::NewPayment;
use crate::models::wallet::NewWallet;
use crate::models::wallet_transaction::NewWalletTransaction;
use crate::models::withdrawal::NewWithdrawal;
use crate::repositories::container::AppContainer;

/// The status of an order that waits for its payment.
const ORDER_STATUS_CREATED: i32 = 1;

/// The status of a payment that waits for its confirmation.
const PAYMENT_STATUS_CREATED: i32 = 1;

/// The status of a withdrawal that waits for its processing.
const WITHDRAWAL_STATUS_REQUESTED: i32 = 1;

/// Refuses the request when the subject is not an administrator.
fn require_admin(user: &AuthUser) -> AppResult<()> {
    if user.is_admin() {
        Ok(())
    } else {
        Err(AppError::Forbidden(t!("users.not_authorized").into_owned()))
    }
}

/// Refuses the request when the subject is not the buyer of the order.
fn require_buyer(user: &AuthUser, buyer_id: Uuid) -> AppResult<()> {
    if user.claims().sub == buyer_id {
        Ok(())
    } else {
        Err(AppError::Forbidden(t!("users.not_authorized").into_owned()))
    }
}

/// Loads an order and refuses the request when the subject is neither its
/// buyer nor an administrator.
async fn load_order_authorized(
    user: &AuthUser,
    container: &AppContainer,
    order_id: Uuid,
) -> AppResult<Order> {
    let order = container
        .orders
        .find(&order_id)
        .await
        .map_err(|error| AppError::from_diesel(error, "Order"))?;

    if user.claims().sub != order.buyer_id && !user.is_admin() {
        return Err(AppError::Forbidden(t!("users.not_authorized").into_owned()));
    }

    Ok(order)
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateOrderRequest {
    pub seller_id: Uuid,
    #[schema(value_type = String, example = "100.00")]
    pub subtotal_amount: BigDecimal,
    #[schema(value_type = Option<String>, example = "0.00")]
    pub discount_amount: Option<BigDecimal>,
    #[schema(value_type = Option<String>, example = "5.00")]
    pub fee_amount: Option<BigDecimal>,
    pub currency: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct AddOrderItemRequest {
    pub auction_id: Uuid,
    pub seller_id: Uuid,
    pub title_snapshot: String,
    #[schema(value_type = String, example = "100.00")]
    pub unit_amount: BigDecimal,
    pub quantity: i32,
    #[schema(value_type = String, example = "100.00")]
    pub line_total: BigDecimal,
    #[schema(value_type = Object)]
    pub metadata: serde_json::Value,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreatePaymentRequest {
    pub provider: i32,
    pub provider_ref: String,
    #[schema(value_type = String, example = "105.00")]
    pub amount: BigDecimal,
    pub currency: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdatePaymentStatusRequest {
    pub status: i32,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateWithdrawalRequest {
    pub wallet_id: Uuid,
    #[schema(value_type = String, example = "50.00")]
    pub amount: BigDecimal,
    pub notes: Option<String>,
}

// POST /api/v1/orders
/// Creates an order for the caller as the buyer.
#[utoipa::path(
    post,
    path = "/api/v1/orders",
    tag = "orders",
    request_body = CreateOrderRequest,
    responses(
        (status = 201, description = "The created order"),
        (status = 400, description = "Invalid payload"),
        (status = 401, description = "Authentication required"),
        (status = 500, description = "Database error")
    ),
    security(("bearer_auth" = []))
)]
#[post("/orders")]
pub async fn create_order(
    user: AuthUser,
    container: web::Data<AppContainer>,
    body: web::Json<CreateOrderRequest>,
) -> AppResult<HttpResponse> {
    let body = body.into_inner();
    let buyer_id = user.claims().sub;
    if body.seller_id == buyer_id {
        return Err(AppError::BadRequest(
            t!("orders.self_purchase").into_owned(),
        ));
    }

    // The total is derived from the parts: a client-chosen total could
    // disagree with the subtotal it sends.
    let discount = body
        .discount_amount
        .clone()
        .unwrap_or_else(|| BigDecimal::from(0));
    let fee = body
        .fee_amount
        .clone()
        .unwrap_or_else(|| BigDecimal::from(0));
    let total = &body.subtotal_amount - &discount + &fee;

    let order = container
        .orders
        .create(&NewOrder {
            buyer_id,
            seller_id: body.seller_id,
            subtotal_amount: body.subtotal_amount.clone(),
            discount_amount: discount,
            fee_amount: fee,
            total_amount: total,
            currency: body.currency.clone().unwrap_or_else(|| "USD".to_string()),
            status: ORDER_STATUS_CREATED,
        })
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Created().json(order))
}

// GET /api/v1/orders/me
/// Lists the orders the caller bought.
#[utoipa::path(
    get,
    path = "/api/v1/orders/me",
    tag = "orders",
    responses(
        (status = 200, description = "The orders of the caller"),
        (status = 401, description = "Authentication required"),
        (status = 500, description = "Database error")
    ),
    security(("bearer_auth" = []))
)]
#[get("/orders/me")]
pub async fn list_my_orders(
    user: AuthUser,
    container: web::Data<AppContainer>,
) -> AppResult<HttpResponse> {
    let orders = container
        .orders
        .list_by_buyer(user.claims().sub)
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(orders))
}

// GET /api/v1/orders/{id}
/// Reads one order of the caller.
///
/// The buyer of the order or an administrator may read it.
#[utoipa::path(
    get,
    path = "/api/v1/orders/{id}",
    tag = "orders",
    params(("id" = Uuid, Path, description = "The order id")),
    responses(
        (status = 200, description = "The order"),
        (status = 401, description = "Authentication required"),
        (status = 403, description = "The caller is not the buyer"),
        (status = 404, description = "Order not found"),
        (status = 500, description = "Database error")
    ),
    security(("bearer_auth" = []))
)]
#[get("/orders/{id}")]
pub async fn get_order(
    user: AuthUser,
    container: web::Data<AppContainer>,
    path: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    let order = load_order_authorized(&user, container.get_ref(), path.into_inner()).await?;
    Ok(HttpResponse::Ok().json(order))
}

// GET /api/v1/orders/{id}/items
/// Lists the items of one order of the caller.
#[utoipa::path(
    get,
    path = "/api/v1/orders/{id}/items",
    tag = "orders",
    params(("id" = Uuid, Path, description = "The order id")),
    responses(
        (status = 200, description = "The items of the order"),
        (status = 401, description = "Authentication required"),
        (status = 403, description = "The caller is not the buyer"),
        (status = 404, description = "Order not found"),
        (status = 500, description = "Database error")
    ),
    security(("bearer_auth" = []))
)]
#[get("/orders/{id}/items")]
pub async fn list_order_items(
    user: AuthUser,
    container: web::Data<AppContainer>,
    path: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    let order_id = path.into_inner();
    load_order_authorized(&user, container.get_ref(), order_id).await?;

    let items = container
        .order_items
        .list_by_order(order_id)
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(items))
}

// POST /api/v1/orders/{id}/items
/// Adds an item to an order of the caller.
#[utoipa::path(
    post,
    path = "/api/v1/orders/{id}/items",
    tag = "orders",
    params(("id" = Uuid, Path, description = "The order id")),
    request_body = AddOrderItemRequest,
    responses(
        (status = 201, description = "The created order item"),
        (status = 400, description = "Invalid payload"),
        (status = 401, description = "Authentication required"),
        (status = 403, description = "The caller is not the buyer"),
        (status = 404, description = "Order not found"),
        (status = 500, description = "Database error")
    ),
    security(("bearer_auth" = []))
)]
#[post("/orders/{id}/items")]
pub async fn add_order_item(
    user: AuthUser,
    container: web::Data<AppContainer>,
    path: web::Path<Uuid>,
    body: web::Json<AddOrderItemRequest>,
) -> AppResult<HttpResponse> {
    let order_id = path.into_inner();
    let order = container
        .orders
        .find(&order_id)
        .await
        .map_err(|error| AppError::from_diesel(error, "Order"))?;
    require_buyer(&user, order.buyer_id)?;

    let body = body.into_inner();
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

// POST /api/v1/orders/{id}/payments
/// Opens a payment for an order of the caller.
#[utoipa::path(
    post,
    path = "/api/v1/orders/{id}/payments",
    tag = "payments",
    params(("id" = Uuid, Path, description = "The order id")),
    request_body = CreatePaymentRequest,
    responses(
        (status = 201, description = "The created payment"),
        (status = 400, description = "Invalid payload"),
        (status = 401, description = "Authentication required"),
        (status = 403, description = "The caller is not the buyer"),
        (status = 404, description = "Order not found"),
        (status = 500, description = "Database error")
    ),
    security(("bearer_auth" = []))
)]
#[post("/orders/{id}/payments")]
pub async fn create_payment(
    user: AuthUser,
    container: web::Data<AppContainer>,
    path: web::Path<Uuid>,
    body: web::Json<CreatePaymentRequest>,
) -> AppResult<HttpResponse> {
    let order_id = path.into_inner();
    let order = container
        .orders
        .find(&order_id)
        .await
        .map_err(|error| AppError::from_diesel(error, "Order"))?;
    require_buyer(&user, order.buyer_id)?;

    let body = body.into_inner();
    let payment = container
        .payments
        .create(&NewPayment {
            order_id,
            provider: body.provider,
            provider_ref: body.provider_ref.clone(),
            amount: body.amount.clone(),
            currency: body.currency.clone().unwrap_or_else(|| "USD".to_string()),
            status: PAYMENT_STATUS_CREATED,
            paid_at: None,
            raw_payload: None,
        })
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Created().json(payment))
}

// PATCH /api/v1/payments/{id}/status
/// Updates the status of a payment.
///
/// Requires an administrator.
#[utoipa::path(
    patch,
    path = "/api/v1/payments/{id}/status",
    tag = "payments",
    params(("id" = Uuid, Path, description = "The payment id")),
    request_body = UpdatePaymentStatusRequest,
    responses(
        (status = 200, description = "The status was updated"),
        (status = 400, description = "Invalid payload"),
        (status = 401, description = "Authentication required"),
        (status = 403, description = "Administrator required"),
        (status = 500, description = "Database error")
    ),
    security(("bearer_auth" = []))
)]
#[patch("/payments/{id}/status")]
pub async fn update_payment_status(
    user: AuthUser,
    container: web::Data<AppContainer>,
    path: web::Path<Uuid>,
    body: web::Json<UpdatePaymentStatusRequest>,
) -> AppResult<HttpResponse> {
    require_admin(&user)?;

    container
        .payments
        .update_status(path.into_inner(), body.status)
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(serde_json::json!({ "updated": true })))
}

// POST /api/v1/orders/{id}/invoice
/// Issues the invoice of an order of the caller.
#[utoipa::path(
    post,
    path = "/api/v1/orders/{id}/invoice",
    tag = "invoices",
    params(("id" = Uuid, Path, description = "The order id")),
    responses(
        (status = 200, description = "The invoice was already issued"),
        (status = 201, description = "The issued invoice"),
        (status = 401, description = "Authentication required"),
        (status = 403, description = "The caller is not the buyer"),
        (status = 404, description = "Order not found"),
        (status = 500, description = "Database error")
    ),
    security(("bearer_auth" = []))
)]
#[post("/orders/{id}/invoice")]
pub async fn create_invoice(
    user: AuthUser,
    container: web::Data<AppContainer>,
    path: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    let order_id = path.into_inner();
    let order = container
        .orders
        .find(&order_id)
        .await
        .map_err(|error| AppError::from_diesel(error, "Order"))?;
    require_buyer(&user, order.buyer_id)?;

    // One invoice per order: issuing it twice answers the existing one.
    if let Some(existing) = container
        .invoices
        .find_by_order(order_id)
        .await
        .map_err(AppError::Database)?
    {
        return Ok(HttpResponse::Ok().json(existing));
    }

    let invoice = container
        .invoices
        .create(&NewInvoice {
            order_id,
            invoice_number: format!(
                "INV-{}-{}",
                OffsetDateTime::now_utc().unix_timestamp(),
                &order_id.to_string()[..8]
            ),
            pdf_url: None,
            issued_at: OffsetDateTime::now_utc(),
        })
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Created().json(invoice))
}

// GET /api/v1/wallet
/// Reads the wallet of the caller, creating the empty one on first read.
#[utoipa::path(
    get,
    path = "/api/v1/wallet",
    tag = "wallet",
    responses(
        (status = 200, description = "The wallet of the caller"),
        (status = 201, description = "The wallet was just created"),
        (status = 401, description = "Authentication required"),
        (status = 500, description = "Database error")
    ),
    security(("bearer_auth" = []))
)]
#[get("/wallet")]
pub async fn get_wallet(
    user: AuthUser,
    container: web::Data<AppContainer>,
) -> AppResult<HttpResponse> {
    let user_id = user.claims().sub;

    if let Some(wallet) = container
        .wallets
        .find_by_user(user_id)
        .await
        .map_err(AppError::Database)?
    {
        return Ok(HttpResponse::Ok().json(wallet));
    }

    // The wallet of a user is created with it: a reader that asks for the
    // wallet of a user that never had one gets the empty one.
    let created = container
        .wallets
        .create(&NewWallet {
            user_id,
            available_balance: BigDecimal::from(0),
            pending_balance: BigDecimal::from(0),
            currency: "USD".to_string(),
        })
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Created().json(created))
}

// GET /api/v1/wallet/transactions
/// Lists the transactions of the wallet of the caller.
#[utoipa::path(
    get,
    path = "/api/v1/wallet/transactions",
    tag = "wallet",
    responses(
        (status = 200, description = "The wallet transactions"),
        (status = 401, description = "Authentication required"),
        (status = 404, description = "The caller has no wallet"),
        (status = 500, description = "Database error")
    ),
    security(("bearer_auth" = []))
)]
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

    let transactions = container
        .wallet_transactions
        .list_by_wallet(wallet.id)
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(transactions))
}

// POST /api/v1/wallet/transactions
/// Records a transaction on the wallet of the caller.
#[utoipa::path(
    post,
    path = "/api/v1/wallet/transactions",
    tag = "wallet",
    responses(
        (status = 201, description = "The recorded transaction"),
        (status = 400, description = "Missing or invalid amount"),
        (status = 401, description = "Authentication required"),
        (status = 404, description = "The caller has no wallet"),
        (status = 500, description = "Database error")
    ),
    security(("bearer_auth" = []))
)]
#[post("/wallet/transactions")]
pub async fn create_wallet_transaction(
    user: AuthUser,
    container: web::Data<AppContainer>,
    body: web::Json<serde_json::Value>,
) -> AppResult<HttpResponse> {
    require_admin(&user)?;

    // shortcut: the ledger row does not move the wallet balance; revisit when
    // a deposit or payout flow consumes the ledger.
    let wallet = container
        .wallets
        .find_by_user(user.claims().sub)
        .await
        .map_err(AppError::Database)?
        .ok_or_else(|| AppError::NotFound(t!("users.profile_not_found").into_owned()))?;

    let amount = body
        .get("amount")
        .and_then(|value| value.as_str())
        .ok_or_else(|| AppError::BadRequest("amount is required".into()))?
        .parse::<BigDecimal>()
        .map_err(|_| AppError::BadRequest("invalid amount".into()))?;

    let transaction = container
        .wallet_transactions
        .create(&NewWalletTransaction {
            wallet_id: wallet.id,
            transaction_type: body
                .get("transaction_type")
                .and_then(|value| value.as_i64())
                .unwrap_or(1) as i32,
            amount,
            reference_type: body
                .get("reference_type")
                .and_then(|value| value.as_i64())
                .map(|value| value as i32),
            reference_id: body
                .get("reference_id")
                .and_then(|value| value.as_str())
                .and_then(|value| Uuid::parse_str(value).ok()),
            metadata: body
                .get("metadata")
                .cloned()
                .unwrap_or_else(|| serde_json::json!({})),
        })
        .await
        .map_err(AppError::Database)?;

    Ok(HttpResponse::Created().json(transaction))
}

// POST /api/v1/withdrawals
/// Requests a withdrawal from a wallet of the caller.
#[utoipa::path(
    post,
    path = "/api/v1/withdrawals",
    tag = "withdrawals",
    request_body = CreateWithdrawalRequest,
    responses(
        (status = 201, description = "The requested withdrawal"),
        (status = 400, description = "Invalid payload"),
        (status = 401, description = "Authentication required"),
        (status = 500, description = "Database error")
    ),
    security(("bearer_auth" = []))
)]
#[post("/withdrawals")]
pub async fn create_withdrawal(
    user: AuthUser,
    container: web::Data<AppContainer>,
    body: web::Json<CreateWithdrawalRequest>,
) -> AppResult<HttpResponse> {
    let body = body.into_inner();
    let user_id = user.claims().sub;

    let wallet = container
        .wallets
        .find_by_user(user_id)
        .await
        .map_err(AppError::Database)?
        .ok_or_else(|| AppError::NotFound(t!("users.profile_not_found").into_owned()))?;

    if wallet.id != body.wallet_id {
        return Err(AppError::Forbidden(
            t!("withdrawals.wallet_not_owned").into_owned(),
        ));
    }

    let zero = BigDecimal::from(0);
    if body.amount <= zero {
        return Err(AppError::BadRequest(
            t!("withdrawals.invalid_amount").into_owned(),
        ));
    }

    if body.amount > wallet.available_balance {
        return Err(AppError::BadRequest(
            t!("withdrawals.insufficient_balance").into_owned(),
        ));
    }

    let withdrawal = container
        .withdrawals
        .create(&NewWithdrawal {
            user_id,
            wallet_id: body.wallet_id,
            amount: body.amount.clone(),
            status: WITHDRAWAL_STATUS_REQUESTED,
            requested_at: OffsetDateTime::now_utc(),
            processed_at: None,
            processed_by: None,
            notes: body.notes.clone(),
        })
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Created().json(withdrawal))
}

// GET /api/v1/withdrawals/me
/// Lists the withdrawals requested by the caller.
#[utoipa::path(
    get,
    path = "/api/v1/withdrawals/me",
    tag = "withdrawals",
    responses(
        (status = 200, description = "The withdrawals of the caller"),
        (status = 401, description = "Authentication required"),
        (status = 500, description = "Database error")
    ),
    security(("bearer_auth" = []))
)]
#[get("/withdrawals/me")]
pub async fn list_my_withdrawals(
    user: AuthUser,
    container: web::Data<AppContainer>,
) -> AppResult<HttpResponse> {
    let withdrawals = container
        .withdrawals
        .list_by_user(user.claims().sub)
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(withdrawals))
}

/// The orders, the payments, the wallets and the withdrawals.
pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(create_order)
        .service(list_my_orders)
        .service(get_order)
        .service(list_order_items)
        .service(add_order_item)
        .service(create_payment)
        .service(update_payment_status)
        .service(create_invoice)
        .service(get_wallet)
        .service(list_wallet_transactions)
        .service(create_wallet_transaction)
        .service(create_withdrawal)
        .service(list_my_withdrawals);
}
