//! The auction endpoints: the catalogue, the bids and the buy-now.
//!
//! Browsing is public — a visitor may look at the lots — while every write
//! needs the subject the token names. The owner of an auction may change it;
//! an administrator may change any of them.

use actix_web::{HttpResponse, delete, get, patch, post, web};
use bigdecimal::{BigDecimal, ToPrimitive};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use time::OffsetDateTime;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::errors::{AppError, AppResult};
use crate::middleware::auth::AuthUser;
use crate::models::auction::{Auction, NewAuction};
use crate::models::auction_category::NewAuctionCategory;
use crate::models::auction_favorite::NewAuctionFavorite;
use crate::models::auction_image::NewAuctionImage;
use crate::models::auction_like::NewAuctionLike;
use crate::models::auction_view::NewAuctionView;
use crate::models::notification::{self, NewNotification};
use crate::repositories::auctions_repository::{
    AuctionSearchFilters, BuyNowOutcome, PlaceBidOutcome,
};
use crate::repositories::container::AppContainer;
use crate::utils::pagination::PaginationParams;
use crate::utils::slug::parameterize;
use crate::ws::WsRedisState;
use crate::ws::server::WsMessage;

/// The status of an auction that accepts bids.
const AUCTION_STATUS_OPEN: i32 = 1;

/// Refuses the request when the subject is not an administrator.
fn require_admin(user: &AuthUser) -> AppResult<()> {
    if user.is_admin() {
        Ok(())
    } else {
        Err(AppError::Forbidden(t!("users.not_authorized").into_owned()))
    }
}

/// Refuses the request when the subject is neither the owner nor an
/// administrator.
fn require_owner_or_admin(user: &AuthUser, owner_id: Uuid) -> AppResult<()> {
    if user.claims().sub == owner_id || user.is_admin() {
        Ok(())
    } else {
        Err(AppError::Forbidden(t!("users.not_authorized").into_owned()))
    }
}

/// The display name of a user: the nickname of the profile, or the generic
/// name when the profile carries none.
async fn display_name(container: &AppContainer, user_id: Uuid) -> String {
    container
        .profiles
        .find_by_user_id(&user_id)
        .await
        .ok()
        .flatten()
        .and_then(|profile| profile.nickname.or(profile.full_name))
        .unwrap_or_else(|| t!("users.anonymous").into_owned())
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateCategoryRequest {
    pub name: String,
    pub slug: String,
    pub parent_id: Option<Uuid>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateAuctionRequest {
    pub category_id: Option<Uuid>,
    pub title: String,
    pub description: Option<String>,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub start_at: OffsetDateTime,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub end_at: OffsetDateTime,
    #[schema(value_type = String, example = "100.00")]
    pub starting_price: BigDecimal,
    #[schema(value_type = String, example = "5.00")]
    pub min_increment: BigDecimal,
    #[schema(value_type = Option<String>, example = "150.00")]
    pub reserve_price: Option<BigDecimal>,
    #[schema(value_type = Option<String>, example = "500.00")]
    pub buy_now_price: Option<BigDecimal>,
    pub currency: Option<String>,
    pub location_text: Option<String>,
    #[schema(value_type = Option<String>, example = "-23.5505")]
    pub lat: Option<BigDecimal>,
    #[schema(value_type = Option<String>, example = "-46.6333")]
    pub lng: Option<BigDecimal>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateAuctionImageRequest {
    pub storage_provider: i32,
    pub url: String,
    pub sort_order: Option<i32>,
    pub is_primary: Option<bool>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct PlaceBidRequest {
    #[schema(value_type = String, example = "120.00")]
    pub amount: BigDecimal,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct TrackViewRequest {
    pub session_id: Option<String>,
    pub ip_hash: Option<String>,
    pub user_agent: Option<String>,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct SearchAuctionsRequest {
    pub category_id: Option<Uuid>,
    pub status: Option<i32>,
    #[param(value_type = Option<String>, example = "10.00")]
    pub min_price: Option<BigDecimal>,
    #[param(value_type = Option<String>, example = "500.00")]
    pub max_price: Option<BigDecimal>,
    pub q: Option<String>,
    pub sort_by: Option<String>,
    pub sort_order: Option<String>,
    pub page: Option<i64>,
    pub per_page: Option<i64>,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct SearchNearbyRequest {
    #[param(value_type = String, example = "-23.5505")]
    pub lat: BigDecimal,
    #[param(value_type = String, example = "-46.6333")]
    pub lng: BigDecimal,
    pub radius_km: f64,
    pub page: Option<i64>,
    pub per_page: Option<i64>,
}

/// The auction as the bid list shows it: the bid plus the name of its bidder.
#[derive(Debug, Serialize, ToSchema)]
pub struct BidResponse {
    pub id: Uuid,
    pub auction_id: Uuid,
    pub bidder_id: Uuid,
    pub bidder_name: Option<String>,
    #[schema(value_type = String, example = "120.00")]
    pub amount: BigDecimal,
    pub is_winning: bool,
    pub is_you: bool,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub created_at: OffsetDateTime,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub updated_at: OffsetDateTime,
}

/// Loads an auction and refuses the request when the subject may not touch
/// it.
async fn load_auction_authorized(
    user: &AuthUser,
    container: &AppContainer,
    auction_id: Uuid,
) -> AppResult<Auction> {
    let auction = container
        .auctions
        .find(&auction_id)
        .await
        .map_err(|error| AppError::from_diesel(error, "Auction"))?;
    require_owner_or_admin(user, auction.owner_id)?;
    Ok(auction)
}

/// Tells the owner of the auction that a bid landed on it.
async fn notify_new_bid(
    container: &AppContainer,
    ws_state: &WsRedisState,
    auction: &Auction,
    bidder_name: &str,
    amount: &BigDecimal,
) {
    let owner_id = auction.owner_id;

    let _ = container
        .notifications
        .create(&NewNotification {
            user_id: owner_id,
            notification_type: notification::TYPE_NEW_BID,
            title: t!("notifications.new_bid_title").into_owned(),
            payload: serde_json::json!({
                "auction_id": auction.id,
                "auction_title": auction.title,
                "bidder_name": bidder_name,
                "amount": amount.to_string(),
                "currency": auction.currency,
            }),
            read_at: None,
        })
        .await;

    // The socket addresses the profile, not the user.
    if let Some(profile) = container
        .profiles
        .find_by_user_id(&owner_id)
        .await
        .ok()
        .flatten()
    {
        let message = WsMessage::new(
            "new_bid",
            serde_json::json!({
                "auction_id": auction.id,
                "auction_title": auction.title,
                "bidder_name": bidder_name,
                "amount": amount.to_string(),
                "is_owner": true,
            }),
        );
        let _ = ws_state.send_to_user(profile.id, &message).await;
    }
}

/// Tells the previous winner that its bid was surpassed.
async fn notify_outbid(
    container: &AppContainer,
    ws_state: &WsRedisState,
    previous_winner_id: Uuid,
    auction: &Auction,
    bidder_name: &str,
    amount: &BigDecimal,
    bid_id: Uuid,
) {
    let _ = container
        .notifications
        .create(&NewNotification {
            user_id: previous_winner_id,
            notification_type: notification::TYPE_OUTBID,
            title: t!("notifications.outbid_title").into_owned(),
            payload: serde_json::json!({
                "auction_id": auction.id,
                "auction_title": auction.title,
                "new_bidder_name": bidder_name,
                "new_amount": amount.to_string(),
                "currency": auction.currency,
            }),
            read_at: None,
        })
        .await;

    // The socket addresses the profile, not the user.
    if let Some(profile) = container
        .profiles
        .find_by_user_id(&previous_winner_id)
        .await
        .ok()
        .flatten()
    {
        // The bid that surpassed the reader travels with the event, the same
        // way `new_bid` carries it: the page highlights the very row of the
        // history this warning talks about.
        let message = WsMessage::new(
            "outbid",
            serde_json::json!({
                "auction_id": auction.id,
                "bid_id": bid_id,
                "auction_title": auction.title,
                "new_amount": amount.to_string(),
            }),
        );
        let _ = ws_state.send_to_user(profile.id, &message).await;
    }
}

// GET /api/v1/auction-categories
/// Lists the auction categories.
#[utoipa::path(
    get,
    path = "/api/v1/auction-categories",
    tag = "auctions",
    responses(
        (status = 200, description = "The auction categories"),
        (status = 500, description = "Database error")
    )
)]
#[get("/auction-categories")]
pub async fn list_categories(container: web::Data<AppContainer>) -> AppResult<HttpResponse> {
    super::generic_controller::get_all(&container.auction_categories).await
}

// POST /api/v1/auction-categories
/// Creates an auction category.
///
/// Requires an administrator.
#[utoipa::path(
    post,
    path = "/api/v1/auction-categories",
    tag = "auctions",
    request_body = CreateCategoryRequest,
    responses(
        (status = 201, description = "The created category"),
        (status = 401, description = "Authentication required"),
        (status = 403, description = "Administrator required"),
        (status = 500, description = "Database error")
    ),
    security(("bearer_auth" = []))
)]
#[post("/auction-categories")]
pub async fn create_category(
    user: AuthUser,
    container: web::Data<AppContainer>,
    body: web::Json<CreateCategoryRequest>,
) -> AppResult<HttpResponse> {
    require_admin(&user)?;

    let created = container
        .auction_categories
        .create(&NewAuctionCategory {
            name: body.name.clone(),
            slug: body.slug.clone(),
            parent_id: body.parent_id,
            is_active: true,
        })
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Created().json(created))
}

// GET /api/v1/auctions
/// Lists the auctions.
#[utoipa::path(
    get,
    path = "/api/v1/auctions",
    tag = "auctions",
    responses(
        (status = 200, description = "The auctions"),
        (status = 500, description = "Database error")
    )
)]
#[get("/auctions")]
pub async fn list_auctions(container: web::Data<AppContainer>) -> AppResult<HttpResponse> {
    super::generic_controller::get_all(&container.auctions).await
}

// GET /api/v1/auctions/search
/// Searches the auctions with filters and pagination.
#[utoipa::path(
    get,
    path = "/api/v1/auctions/search",
    tag = "auctions",
    params(SearchAuctionsRequest),
    responses(
        (status = 200, description = "Paginated search results"),
        (status = 500, description = "Database error")
    )
)]
#[get("/auctions/search")]
pub async fn search_auctions(
    container: web::Data<AppContainer>,
    query: web::Query<SearchAuctionsRequest>,
) -> AppResult<HttpResponse> {
    let filters = AuctionSearchFilters {
        category_id: query.category_id,
        status: query.status,
        min_price: query.min_price.clone(),
        max_price: query.max_price.clone(),
        search_term: query.q.clone(),
        sort_by: query.sort_by.clone(),
        sort_order: query.sort_order.clone(),
    };
    let pagination = PaginationParams::new(query.page.unwrap_or(1), query.per_page.unwrap_or(20));

    let result = container
        .auctions
        .search(filters, pagination)
        .await
        .map_err(AppError::Database)?;

    Ok(HttpResponse::Ok().json(result))
}

// GET /api/v1/auctions/nearby
/// Searches the auctions around a point, by distance.
#[utoipa::path(
    get,
    path = "/api/v1/auctions/nearby",
    tag = "auctions",
    params(SearchNearbyRequest),
    responses(
        (status = 200, description = "Paginated nearby results"),
        (status = 400, description = "Invalid coordinates or radius"),
        (status = 500, description = "Database error")
    )
)]
#[get("/auctions/nearby")]
pub async fn search_auctions_nearby(
    container: web::Data<AppContainer>,
    query: web::Query<SearchNearbyRequest>,
) -> AppResult<HttpResponse> {
    // acos() is undefined outside these ranges: an unchecked value would
    // surface as a database error instead of a client error.
    let lat = query.lat.to_f64().unwrap_or(f64::NAN);
    let lng = query.lng.to_f64().unwrap_or(f64::NAN);
    if !(-90.0..=90.0).contains(&lat) || !(-180.0..=180.0).contains(&lng) || query.radius_km <= 0.0
    {
        return Err(AppError::BadRequest(
            t!("auctions.invalid_coordinates").into_owned(),
        ));
    }

    let pagination = PaginationParams::new(query.page.unwrap_or(1), query.per_page.unwrap_or(20));

    let result = container
        .auctions
        .search_by_location(
            query.lat.clone(),
            query.lng.clone(),
            query.radius_km,
            pagination,
        )
        .await
        .map_err(AppError::Database)?;

    Ok(HttpResponse::Ok().json(result))
}

// GET /api/v1/auctions/{id}
/// Reads one auction by its id.
#[utoipa::path(
    get,
    path = "/api/v1/auctions/{id}",
    tag = "auctions",
    params(("id" = Uuid, Path, description = "The auction id")),
    responses(
        (status = 200, description = "The auction"),
        (status = 404, description = "Auction not found"),
        (status = 500, description = "Database error")
    )
)]
#[get("/auctions/{id}")]
pub async fn get_auction(
    container: web::Data<AppContainer>,
    path: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    super::generic_controller::get_by_id(&container.auctions, path).await
}

// POST /api/v1/auctions
/// Creates an auction owned by the caller.
#[utoipa::path(
    post,
    path = "/api/v1/auctions",
    tag = "auctions",
    request_body = CreateAuctionRequest,
    responses(
        (status = 201, description = "The created auction"),
        (status = 400, description = "Invalid payload"),
        (status = 401, description = "Authentication required"),
        (status = 500, description = "Database error")
    ),
    security(("bearer_auth" = []))
)]
#[post("/auctions")]
pub async fn create_auction(
    user: AuthUser,
    container: web::Data<AppContainer>,
    body: web::Json<CreateAuctionRequest>,
) -> AppResult<HttpResponse> {
    let body = body.into_inner();
    let created = container
        .auctions
        .create(&NewAuction {
            owner_id: user.claims().sub,
            category_id: body.category_id,
            title: body.title.clone(),
            slug: parameterize(&body.title),
            description: body.description.clone(),
            status: AUCTION_STATUS_OPEN,
            start_at: body.start_at,
            end_at: body.end_at,
            starting_price: body.starting_price.clone(),
            min_increment: body.min_increment.clone(),
            reserve_price: body.reserve_price.clone(),
            buy_now_price: body.buy_now_price.clone(),
            currency: body.currency.clone().unwrap_or_else(|| "USD".to_string()),
            location_text: body.location_text.clone(),
            lat: body.lat.clone(),
            lng: body.lng.clone(),
            is_featured: false,
        })
        .await
        .map_err(AppError::Database)?;

    Ok(HttpResponse::Created().json(created))
}

// PATCH /api/v1/auctions/{id}
/// Updates an auction.
///
/// Requires the owner of the auction or an administrator.
#[utoipa::path(
    patch,
    path = "/api/v1/auctions/{id}",
    tag = "auctions",
    params(("id" = Uuid, Path, description = "The auction id")),
    request_body = CreateAuctionRequest,
    responses(
        (status = 200, description = "The updated auction"),
        (status = 400, description = "Invalid payload"),
        (status = 401, description = "Authentication required"),
        (status = 403, description = "Owner or administrator required"),
        (status = 404, description = "Auction not found"),
        (status = 500, description = "Database error")
    ),
    security(("bearer_auth" = []))
)]
#[patch("/auctions/{id}")]
pub async fn update_auction(
    user: AuthUser,
    container: web::Data<AppContainer>,
    path: web::Path<Uuid>,
    body: web::Json<CreateAuctionRequest>,
) -> AppResult<HttpResponse> {
    let id = path.into_inner();
    let current = load_auction_authorized(&user, container.get_ref(), id).await?;
    let body = body.into_inner();

    let updated = container
        .auctions
        .update(
            &id,
            &NewAuction {
                owner_id: current.owner_id,
                category_id: body.category_id,
                title: body.title.clone(),
                slug: parameterize(&body.title),
                description: body.description.clone(),
                status: current.status,
                start_at: body.start_at,
                end_at: body.end_at,
                starting_price: body.starting_price.clone(),
                min_increment: body.min_increment.clone(),
                reserve_price: body.reserve_price.clone(),
                buy_now_price: body.buy_now_price.clone(),
                currency: body.currency.clone().unwrap_or(current.currency),
                location_text: body.location_text.clone(),
                lat: body.lat.clone(),
                lng: body.lng.clone(),
                is_featured: current.is_featured,
            },
        )
        .await
        .map_err(AppError::Database)?;

    Ok(HttpResponse::Ok().json(updated))
}

// DELETE /api/v1/auctions/{id}
/// Deletes an auction.
///
/// Requires the owner of the auction or an administrator.
#[utoipa::path(
    delete,
    path = "/api/v1/auctions/{id}",
    tag = "auctions",
    params(("id" = Uuid, Path, description = "The auction id")),
    responses(
        (status = 204, description = "Auction deleted"),
        (status = 401, description = "Authentication required"),
        (status = 403, description = "Owner or administrator required"),
        (status = 404, description = "Auction not found"),
        (status = 500, description = "Database error")
    ),
    security(("bearer_auth" = []))
)]
#[delete("/auctions/{id}")]
pub async fn delete_auction(
    user: AuthUser,
    container: web::Data<AppContainer>,
    path: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    let id = path.into_inner();
    load_auction_authorized(&user, container.get_ref(), id).await?;

    container
        .auctions
        .destroy(&id)
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::NoContent().finish())
}

/// Lists the images of an auction.
#[utoipa::path(
    get,
    path = "/api/v1/auctions/{id}/images",
    tag = "auctions",
    params(("id" = Uuid, Path, description = "The auction id")),
    responses(
        (status = 200, description = "The auction images"),
        (status = 500, description = "Database error")
    )
)]
#[get("/auctions/{id}/images")]
pub async fn list_auction_images(
    container: web::Data<AppContainer>,
    path: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    let images = container
        .auction_images
        .list_by_auction(path.into_inner())
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(images))
}

// POST /api/v1/auctions/{id}/images
/// Adds an image to an auction.
///
/// Requires the owner of the auction or an administrator.
#[utoipa::path(
    post,
    path = "/api/v1/auctions/{id}/images",
    tag = "auctions",
    params(("id" = Uuid, Path, description = "The auction id")),
    request_body = CreateAuctionImageRequest,
    responses(
        (status = 201, description = "The created image"),
        (status = 400, description = "Invalid payload"),
        (status = 401, description = "Authentication required"),
        (status = 403, description = "Owner or administrator required"),
        (status = 404, description = "Auction not found"),
        (status = 500, description = "Database error")
    ),
    security(("bearer_auth" = []))
)]
#[post("/auctions/{id}/images")]
pub async fn add_auction_image(
    user: AuthUser,
    container: web::Data<AppContainer>,
    path: web::Path<Uuid>,
    body: web::Json<CreateAuctionImageRequest>,
) -> AppResult<HttpResponse> {
    let auction_id = path.into_inner();
    load_auction_authorized(&user, container.get_ref(), auction_id).await?;

    let created = container
        .auction_images
        .create(&NewAuctionImage {
            auction_id,
            storage_provider: body.storage_provider,
            url: body.url.clone(),
            sort_order: body.sort_order.unwrap_or(0),
            is_primary: body.is_primary.unwrap_or(false),
        })
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Created().json(created))
}

// GET /api/v1/auctions/{id}/bids
/// Lists the bids of an auction, newest first.
///
/// `is_you` marks the bids of the caller when a token is sent.
#[utoipa::path(
    get,
    path = "/api/v1/auctions/{id}/bids",
    tag = "auctions",
    params(("id" = Uuid, Path, description = "The auction id")),
    responses(
        (status = 200, description = "The bids of the auction", body = [BidResponse]),
        (status = 500, description = "Database error")
    )
)]
#[get("/auctions/{id}/bids")]
pub async fn list_bids(
    user: Option<AuthUser>,
    container: web::Data<AppContainer>,
    path: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    let auction_id = path.into_inner();
    let current_user_id = user.as_ref().map(|user| user.claims().sub);

    let auction_bids = container
        .auction_bids
        .list_by_auction(auction_id)
        .await
        .map_err(AppError::Database)?;

    // The name of a bidder is the nickname of its profile; one lookup per
    // bidder, not per bid.
    let mut names: HashMap<Uuid, Option<String>> = HashMap::new();
    let mut bids = Vec::with_capacity(auction_bids.len());
    for bid in auction_bids {
        let name = match names.get(&bid.bidder_id) {
            Some(name) => name.clone(),
            None => {
                let name = container
                    .profiles
                    .find_by_user_id(&bid.bidder_id)
                    .await
                    .ok()
                    .flatten()
                    .and_then(|profile| profile.nickname.or(profile.full_name));
                names.insert(bid.bidder_id, name.clone());
                name
            },
        };

        bids.push(BidResponse {
            id: bid.id,
            auction_id: bid.auction_id,
            bidder_id: bid.bidder_id,
            bidder_name: name,
            amount: bid.amount,
            is_winning: bid.is_winning,
            is_you: current_user_id == Some(bid.bidder_id),
            created_at: bid.created_at,
            updated_at: bid.updated_at,
        });
    }

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "bids": bids,
        "total": bids.len()
    })))
}

// POST /api/v1/auctions/{id}/bids
/// Places a bid on an auction.
///
/// The amount must reach the minimum the auction accepts; the decision and
/// the write share one transaction.
#[utoipa::path(
    post,
    path = "/api/v1/auctions/{id}/bids",
    tag = "auctions",
    params(("id" = Uuid, Path, description = "The auction id")),
    request_body = PlaceBidRequest,
    responses(
        (status = 201, description = "The accepted bid"),
        (status = 400, description = "The auction is not open"),
        (status = 401, description = "Authentication required"),
        (status = 404, description = "Auction not found"),
        (status = 422, description = "The amount is below the minimum bid"),
        (status = 500, description = "Database error")
    ),
    security(("bearer_auth" = []))
)]
#[post("/auctions/{id}/bids")]
pub async fn place_bid(
    user: AuthUser,
    container: web::Data<AppContainer>,
    ws_state: web::Data<WsRedisState>,
    path: web::Path<Uuid>,
    body: web::Json<PlaceBidRequest>,
) -> AppResult<HttpResponse> {
    let auction_id = path.into_inner();
    let bidder_id = user.claims().sub;
    let amount = body.amount.clone();

    let outcome = container
        .auctions
        .place_bid(auction_id, bidder_id, amount.clone())
        .await
        .map_err(AppError::Database)?;

    match outcome {
        PlaceBidOutcome::Created {
            bid,
            auction,
            previous_winner,
        } => {
            let bidder_name = display_name(container.get_ref(), bidder_id).await;

            let message = WsMessage::new(
                "new_bid",
                serde_json::json!({
                    "auction_id": auction_id,
                    "bid_id": bid.id,
                    "bidder_id": bidder_id,
                    "bidder_name": bidder_name,
                    "amount": amount.to_string(),
                    "auction_title": auction.title,
                }),
            );
            let _ = ws_state.broadcast_to_all(&message).await;

            if auction.owner_id != bidder_id {
                notify_new_bid(
                    container.get_ref(),
                    ws_state.get_ref(),
                    &auction,
                    &bidder_name,
                    &amount,
                )
                .await;
            }

            if let Some(previous_winner_id) = previous_winner
                && previous_winner_id != bidder_id
            {
                notify_outbid(
                    container.get_ref(),
                    ws_state.get_ref(),
                    previous_winner_id,
                    &auction,
                    &bidder_name,
                    &amount,
                    bid.id,
                )
                .await;
            }

            Ok(HttpResponse::Created().json(bid))
        },
        PlaceBidOutcome::TooLow => Err(AppError::Validation(
            t!("auctions.bid_too_low").into_owned(),
        )),
        PlaceBidOutcome::NotOpen => Err(AppError::BadRequest(t!("auctions.not_open").into_owned())),
    }
}

// POST /api/v1/auctions/{id}/favorite
/// Marks an auction as a favorite of the caller.
#[utoipa::path(
    post,
    path = "/api/v1/auctions/{id}/favorite",
    tag = "auctions",
    params(("id" = Uuid, Path, description = "The auction id")),
    responses(
        (status = 201, description = "The created favorite"),
        (status = 401, description = "Authentication required"),
        (status = 409, description = "The auction is already a favorite"),
        (status = 500, description = "Database error")
    ),
    security(("bearer_auth" = []))
)]
#[post("/auctions/{id}/favorite")]
pub async fn add_favorite(
    user: AuthUser,
    container: web::Data<AppContainer>,
    path: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    let created = container
        .auction_favorites
        .create(&NewAuctionFavorite {
            user_id: user.claims().sub,
            auction_id: path.into_inner(),
            created_at: OffsetDateTime::now_utc(),
        })
        .await
        .map_err(|error| match error {
            diesel::result::Error::DatabaseError(
                diesel::result::DatabaseErrorKind::UniqueViolation,
                _,
            ) => AppError::Conflict(t!("auctions.already_favorite").into_owned()),
            other => AppError::from_diesel(other, "Favorite"),
        })?;
    Ok(HttpResponse::Created().json(created))
}

// DELETE /api/v1/auctions/{id}/favorite
/// Removes an auction from the favorites of the caller.
#[utoipa::path(
    delete,
    path = "/api/v1/auctions/{id}/favorite",
    tag = "auctions",
    params(("id" = Uuid, Path, description = "The auction id")),
    responses(
        (status = 204, description = "Favorite removed"),
        (status = 401, description = "Authentication required"),
        (status = 500, description = "Database error")
    ),
    security(("bearer_auth" = []))
)]
#[delete("/auctions/{id}/favorite")]
pub async fn remove_favorite(
    user: AuthUser,
    container: web::Data<AppContainer>,
    path: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    container
        .auction_favorites
        .remove(user.claims().sub, path.into_inner())
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::NoContent().finish())
}

// POST /api/v1/auctions/{id}/like
/// Likes an auction on behalf of the caller.
#[utoipa::path(
    post,
    path = "/api/v1/auctions/{id}/like",
    tag = "auctions",
    params(("id" = Uuid, Path, description = "The auction id")),
    responses(
        (status = 201, description = "The created like"),
        (status = 401, description = "Authentication required"),
        (status = 409, description = "The auction is already liked"),
        (status = 500, description = "Database error")
    ),
    security(("bearer_auth" = []))
)]
#[post("/auctions/{id}/like")]
pub async fn add_like(
    user: AuthUser,
    container: web::Data<AppContainer>,
    path: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    let created = container
        .auction_likes
        .create(&NewAuctionLike {
            user_id: user.claims().sub,
            auction_id: path.into_inner(),
            created_at: OffsetDateTime::now_utc(),
        })
        .await
        .map_err(|error| match error {
            diesel::result::Error::DatabaseError(
                diesel::result::DatabaseErrorKind::UniqueViolation,
                _,
            ) => AppError::Conflict(t!("auctions.already_liked").into_owned()),
            other => AppError::from_diesel(other, "Like"),
        })?;
    Ok(HttpResponse::Created().json(created))
}

// DELETE /api/v1/auctions/{id}/like
/// Removes a like from an auction.
#[utoipa::path(
    delete,
    path = "/api/v1/auctions/{id}/like",
    tag = "auctions",
    params(("id" = Uuid, Path, description = "The auction id")),
    responses(
        (status = 204, description = "Like removed"),
        (status = 401, description = "Authentication required"),
        (status = 500, description = "Database error")
    ),
    security(("bearer_auth" = []))
)]
#[delete("/auctions/{id}/like")]
pub async fn remove_like(
    user: AuthUser,
    container: web::Data<AppContainer>,
    path: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    container
        .auction_likes
        .remove(user.claims().sub, path.into_inner())
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::NoContent().finish())
}

// POST /api/v1/auctions/{id}/views
/// Records a view of an auction by the caller.
#[utoipa::path(
    post,
    path = "/api/v1/auctions/{id}/views",
    tag = "auctions",
    params(("id" = Uuid, Path, description = "The auction id")),
    request_body = TrackViewRequest,
    responses(
        (status = 201, description = "The recorded view"),
        (status = 400, description = "Invalid payload"),
        (status = 401, description = "Authentication required"),
        (status = 500, description = "Database error")
    ),
    security(("bearer_auth" = []))
)]
#[post("/auctions/{id}/views")]
pub async fn track_view(
    user: AuthUser,
    container: web::Data<AppContainer>,
    path: web::Path<Uuid>,
    body: web::Json<TrackViewRequest>,
) -> AppResult<HttpResponse> {
    let created = container
        .auction_views
        .create(&NewAuctionView {
            auction_id: path.into_inner(),
            user_id: Some(user.claims().sub),
            session_id: body.session_id.clone(),
            ip_hash: body.ip_hash.clone(),
            user_agent: body.user_agent.clone(),
        })
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Created().json(created))
}

// POST /api/v1/auctions/{id}/buy-now
/// Buys an auction at its buy-now price.
///
/// Closes the auction and opens the order of the buyer.
#[utoipa::path(
    post,
    path = "/api/v1/auctions/{id}/buy-now",
    tag = "auctions",
    params(("id" = Uuid, Path, description = "The auction id")),
    responses(
        (status = 201, description = "The order and its item"),
        (status = 400, description = "The auction is not open or has no buy-now price"),
        (status = 401, description = "Authentication required"),
        (status = 404, description = "Auction not found"),
        (status = 500, description = "Database error")
    ),
    security(("bearer_auth" = []))
)]
#[post("/auctions/{id}/buy-now")]
pub async fn buy_now(
    user: AuthUser,
    container: web::Data<AppContainer>,
    path: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    let auction_id = path.into_inner();
    let buyer_id = user.claims().sub;

    let outcome = container
        .auctions
        .buy_now(auction_id, buyer_id)
        .await
        .map_err(AppError::Database)?;

    let BuyNowOutcome::Created { order, order_item } = outcome else {
        return Err(AppError::BadRequest(
            t!("auctions.buy_now_not_available").into_owned(),
        ));
    };

    Ok(HttpResponse::Created().json(serde_json::json!({
        "order": order,
        "order_item": order_item,
        "message": t!("auctions.buy_now_success").into_owned(),
    })))
}

/// The catalogue, the auctions and their bids.
///
/// The order matters: `/auctions/search` and `/auctions/nearby` are read
/// before `/auctions/{id}`, so the two words are never read as an id.
pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(list_categories)
        .service(create_category)
        .service(list_auctions)
        .service(search_auctions)
        .service(search_auctions_nearby)
        .service(get_auction)
        .service(create_auction)
        .service(update_auction)
        .service(delete_auction)
        .service(add_auction_image)
        .service(list_auction_images)
        .service(list_bids)
        .service(place_bid)
        .service(add_favorite)
        .service(remove_favorite)
        .service(add_like)
        .service(remove_like)
        .service(track_view)
        .service(buy_now);
}
