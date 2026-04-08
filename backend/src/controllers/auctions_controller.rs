use actix_web::{HttpResponse, delete, get, patch, post, web};
use bigdecimal::BigDecimal;
use chrono::{DateTime, Utc};
use diesel::{Connection, ExpressionMethods, OptionalExtension, QueryDsl, RunQueryDsl};
use uuid::Uuid;

use crate::db::schema::{auction_bids, auctions, profiles};
use crate::errors::{AppError, AppResult};
use crate::middleware::auth::AuthUser;
use crate::middleware::rbac;
use crate::models::auction::{Auction, NewAuction};
use crate::models::notification::NewNotification;
use crate::ws::server::WsMessage;
use crate::models::auction_bid::NewAuctionBid;
use crate::models::auction_category::NewAuctionCategory;
use crate::models::auction_favorite::NewAuctionFavorite;
use crate::models::auction_image::NewAuctionImage;
use crate::models::auction_like::NewAuctionLike;
use crate::models::auction_view::NewAuctionView;
use crate::models::order::NewOrder;
use crate::models::order_item::NewOrderItem;
use crate::repositories::container::AppContainer;
use crate::repositories::auctions_repository::AuctionSearchFilters;
use crate::utils::pagination::PaginationParams;
use crate::utils::slug::parameterize;

#[derive(Debug, serde::Deserialize)]
pub struct CreateCategoryRequest {
    pub name: String,
    pub slug: String,
    pub parent_id: Option<Uuid>,
}

#[derive(Debug, serde::Deserialize)]
pub struct CreateAuctionRequest {
    pub category_id: Option<Uuid>,
    pub title: String,
    pub description: Option<String>,
    pub start_at: DateTime<Utc>,
    pub end_at: DateTime<Utc>,
    pub starting_price: BigDecimal,
    pub min_increment: BigDecimal,
    pub reserve_price: Option<BigDecimal>,
    pub buy_now_price: Option<BigDecimal>,
    pub currency: Option<String>,
    pub location_text: Option<String>,
    pub lat: Option<BigDecimal>,
    pub lng: Option<BigDecimal>,
}

#[derive(Debug, serde::Deserialize)]
pub struct CreateAuctionImageRequest {
    pub storage_provider: i32,
    pub url: String,
    pub sort_order: Option<i32>,
    pub is_primary: Option<bool>,
}

#[derive(Debug, serde::Deserialize)]
pub struct PlaceBidRequest {
    pub amount: BigDecimal,
}

#[derive(Debug, serde::Deserialize)]
pub struct TrackViewRequest {
    pub session_id: Option<String>,
    pub ip_hash: Option<String>,
    pub user_agent: Option<String>,
}

#[derive(Debug, serde::Deserialize)]
pub struct SearchAuctionsRequest {
    pub category_id: Option<Uuid>,
    pub status: Option<i32>,
    pub min_price: Option<BigDecimal>,
    pub max_price: Option<BigDecimal>,
    pub q: Option<String>,
    pub sort_by: Option<String>,
    pub sort_order: Option<String>,
    pub page: Option<i64>,
    pub per_page: Option<i64>,
}

#[derive(Debug, serde::Deserialize)]
pub struct SearchNearbyRequest {
    pub lat: BigDecimal,
    pub lng: BigDecimal,
    pub radius_km: f64,
    pub page: Option<i64>,
    pub per_page: Option<i64>,
}

enum PlaceBidOutcome {
    Created(crate::models::auction_bid::AuctionBid, crate::models::auction::Auction, Option<Uuid>, bigdecimal::BigDecimal),
    TooLow,
    NotOpen,
}

async fn load_auction_authorized(
    user: &AuthUser,
    container: &web::Data<AppContainer>,
    auction_id: Uuid,
) -> AppResult<Auction> {
    let auction = container
        .auctions
        .find(&auction_id)
        .await
        .map_err(AppError::Database)?;
    rbac::require_owner_or_admin(user.claims(), auction.owner_id)?;
    Ok(auction)
}

#[get("/auction-categories")]
pub async fn list_categories(container: web::Data<AppContainer>) -> HttpResponse {
    super::generic_controller::get_all(&container.auction_categories).await
}

#[post("/auction-categories")]
pub async fn create_category(
    user: AuthUser,
    container: web::Data<AppContainer>,
    body: web::Json<CreateCategoryRequest>,
) -> AppResult<HttpResponse> {
    rbac::require_admin(user.claims())?;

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

#[get("/auctions")]
pub async fn list_auctions(container: web::Data<AppContainer>) -> HttpResponse {
    super::generic_controller::get_all(&container.auctions).await
}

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
    let pagination = PaginationParams::new(
        query.page.unwrap_or(1),
        query.per_page.unwrap_or(20),
    );

    let result = container
        .auctions
        .search(filters, pagination)
        .await
        .map_err(AppError::Database)?;

    Ok(HttpResponse::Ok().json(result))
}

#[get("/auctions/nearby")]
pub async fn search_auctions_nearby(
    container: web::Data<AppContainer>,
    query: web::Query<SearchNearbyRequest>,
) -> AppResult<HttpResponse> {
    let pagination = PaginationParams::new(
        query.page.unwrap_or(1),
        query.per_page.unwrap_or(20),
    );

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

#[get("/auctions/{id}")]
pub async fn get_auction(
    container: web::Data<AppContainer>,
    path: web::Path<Uuid>,
) -> HttpResponse {
    super::generic_controller::get_by_id(&container.auctions, path).await
}

#[post("/auctions")]
pub async fn create_auction(
    user: AuthUser,
    container: web::Data<AppContainer>,
    body: web::Json<CreateAuctionRequest>,
) -> AppResult<HttpResponse> {
    let owner_id = user.claims().sub;
    let slug = parameterize(&body.title);
    let created = container
        .auctions
        .create(&NewAuction {
            owner_id,
            category_id: body.category_id,
            title: body.title.clone(),
            slug,
            description: body.description.clone(),
            status: 1,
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

#[patch("/auctions/{id}")]
pub async fn update_auction(
    user: AuthUser,
    container: web::Data<AppContainer>,
    path: web::Path<Uuid>,
    body: web::Json<CreateAuctionRequest>,
) -> AppResult<HttpResponse> {
    let id = path.into_inner();
    let current = load_auction_authorized(&user, &container, id).await?;

    let title = body.title.clone();
    let slug = parameterize(&title);
    let updated = container
        .auctions
        .update(
            &id,
            &NewAuction {
                owner_id: current.owner_id,
                category_id: body.category_id,
                title: title,
                slug: slug,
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

#[delete("/auctions/{id}")]
pub async fn delete_auction(
    user: AuthUser,
    container: web::Data<AppContainer>,
    path: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    let id = path.into_inner();
    let _current = load_auction_authorized(&user, &container, id).await?;

    container
        .auctions
        .destroy(&id)
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::NoContent().finish())
}

#[post("/auctions/{id}/images")]
pub async fn add_auction_image(
    user: AuthUser,
    container: web::Data<AppContainer>,
    path: web::Path<Uuid>,
    body: web::Json<CreateAuctionImageRequest>,
) -> AppResult<HttpResponse> {
    let auction_id = path.into_inner();
    let _current = load_auction_authorized(&user, &container, auction_id).await?;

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

#[derive(Debug, serde::Serialize)]
pub struct BidResponse {
    pub id: Uuid,
    pub auction_id: Uuid,
    pub bidder_id: Uuid,
    pub bidder_name: Option<String>,
    pub amount: BigDecimal,
    pub is_winning: bool,
    pub is_you: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(diesel::QueryableByName)]
struct RawBidRow {
    #[diesel(sql_type = diesel::sql_types::Uuid)]
    id: Uuid,
    #[diesel(sql_type = diesel::sql_types::Uuid)]
    auction_id: Uuid,
    #[diesel(sql_type = diesel::sql_types::Uuid)]
    bidder_id: Uuid,
    #[diesel(sql_type = diesel::sql_types::Nullable<diesel::sql_types::Text>)]
    bidder_name: Option<String>,
    #[diesel(sql_type = diesel::sql_types::Numeric)]
    amount: BigDecimal,
    #[diesel(sql_type = diesel::sql_types::Bool)]
    is_winning: bool,
    #[diesel(sql_type = diesel::sql_types::Timestamptz)]
    created_at: DateTime<Utc>,
    #[diesel(sql_type = diesel::sql_types::Timestamptz)]
    updated_at: DateTime<Utc>,
}

#[get("/auctions/{id}/bids")]
pub async fn list_bids(
    user: Option<AuthUser>,
    container: web::Data<AppContainer>,
    path: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    let auction_id = path.into_inner();
    let current_user_id = user.as_ref().map(|u| u.claims().sub);
    
    let raw_bids: Vec<RawBidRow> = container
        .run(move |conn| {
            diesel::sql_query(
                r#"
                SELECT 
                    ab.id,
                    ab.auction_id,
                    ab.bidder_id,
                    COALESCE(p.nickname, u.email, 'Usuário') as bidder_name,
                    ab.amount,
                    ab.is_winning,
                    ab.created_at,
                    ab.updated_at
                FROM auction_bids ab
                LEFT JOIN users u ON u.id = ab.bidder_id
                LEFT JOIN profiles p ON p.user_id = u.id
                WHERE ab.auction_id = $1
                ORDER BY ab.amount DESC, ab.created_at DESC
                "#
            )
            .bind::<diesel::sql_types::Uuid, _>(auction_id)
            .load(conn)
        })
        .await
        .map_err(AppError::Database)?;
    
    let bids: Vec<BidResponse> = raw_bids
        .into_iter()
        .map(|row| {
            BidResponse {
                id: row.id,
                auction_id: row.auction_id,
                bidder_id: row.bidder_id,
                bidder_name: row.bidder_name,
                amount: row.amount,
                is_winning: row.is_winning,
                is_you: current_user_id.map(|uid| uid == row.bidder_id).unwrap_or(false),
                created_at: row.created_at,
                updated_at: row.updated_at,
            }
        })
        .collect();
    
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "bids": bids,
        "total": bids.len()
    })))
}

#[post("/auctions/{id}/bids")]
pub async fn place_bid(
    user: AuthUser,
    container: web::Data<AppContainer>,
    path: web::Path<Uuid>,
    body: web::Json<PlaceBidRequest>,
) -> AppResult<HttpResponse> {
    let auction_id = path.into_inner();
    let bidder_id = user.claims().sub;
    let amount = body.amount.clone();

    // Get bidder info for notifications
    let bidder_profile = container
        .profiles
        .find_by_user_id(&bidder_id)
        .await
        .ok()
        .flatten();
    let bidder_name = bidder_profile
        .as_ref()
        .and_then(|p| p.nickname.clone())
        .or_else(|| Some(user.claims().email.clone()))
        .unwrap_or_else(|| "Usuário".to_string());

    let outcome = container
        .run(move |conn| {
            conn.transaction(|conn| {
                let auction = auctions::table
                    .find(auction_id)
                    .for_update()
                    .first::<crate::models::auction::Auction>(conn)?;

                let now = Utc::now();
                let is_open = auction.status == 1 && now >= auction.start_at && now <= auction.end_at;
                if !is_open {
                    return Ok(PlaceBidOutcome::NotOpen);
                }

                let highest = auction_bids::table
                    .filter(auction_bids::auction_id.eq(auction_id))
                    .order((auction_bids::amount.desc(), auction_bids::created_at.desc()))
                    .first::<crate::models::auction_bid::AuctionBid>(conn)
                    .optional()?;

                let min_required = if let Some(ref h) = highest {
                    h.amount.clone() + auction.min_increment.clone()
                } else {
                    auction.starting_price.clone()
                };

                if amount < min_required {
                    return Ok(PlaceBidOutcome::TooLow);
                }

                // Get previous winner for outbid notification
                let previous_winner = highest.as_ref().map(|h| h.bidder_id);

                diesel::update(
                    auction_bids::table
                        .filter(auction_bids::auction_id.eq(auction_id))
                        .filter(auction_bids::is_winning.eq(true)),
                )
                .set(auction_bids::is_winning.eq(false))
                .execute(conn)?;

                let bid = diesel::insert_into(auction_bids::table)
                    .values(&NewAuctionBid {
                        auction_id,
                        bidder_id,
                        amount: amount.clone(),
                        is_winning: true,
                    })
                    .get_result::<crate::models::auction_bid::AuctionBid>(conn)?;

                Ok(PlaceBidOutcome::Created(bid, auction, previous_winner, amount))
            })
        })
        .await
        .map_err(AppError::Database)?;

    match outcome {
        PlaceBidOutcome::Created(bid, auction, previous_winner, amount) => {
            // WebSocket broadcast: new bid
            let ws_msg = WsMessage::new(
                "new_bid",
                serde_json::json!({
                    "auction_id": auction_id,
                    "bid_id": bid.id,
                    "bidder_id": bidder_id,
                    "bidder_name": bidder_name,
                    "amount": amount,
                    "auction_title": auction.title,
                }),
            );
            container.ws_state.broadcast_to_all(ws_msg);

            // Notify auction owner (if not the bidder)
            if auction.owner_id != bidder_id {
                println!("[NOTIFY] Creating notification for auction owner: {}", auction.owner_id);
                
                // Get owner's profile_id for WebSocket (WebSocket uses profile_id, not user_id)
                let owner_profile = container
                    .profiles
                    .find_by_user_id(&auction.owner_id)
                    .await
                    .ok()
                    .flatten();
                
                if let Some(ref profile) = owner_profile {
                    println!("[NOTIFY] Found owner profile_id: {} for user_id: {}", profile.id, auction.owner_id);
                    
                    // Send WebSocket notification to owner in real-time
                    let owner_ws_msg = WsMessage::new(
                        "new_bid",
                        serde_json::json!({
                            "auction_id": auction_id,
                            "bid_id": bid.id,
                            "bidder_id": bidder_id,
                            "bidder_name": bidder_name,
                            "amount": amount.to_string(),
                            "auction_title": auction.title,
                            "is_owner": true,
                            "owner_id": auction.owner_id.to_string(),
                        }),
                    );
                    container.ws_state.send_to_user(profile.id, owner_ws_msg);
                } else {
                    println!("[NOTIFY] Warning: Could not find profile for owner user_id: {}", auction.owner_id);
                }
                
                match container
                    .notifications
                    .create(&NewNotification {
                        user_id: auction.owner_id,
                        notification_type: 1, // 1 = new bid on your auction
                        title: "Novo lance no seu leilão".to_string(),
                        payload: serde_json::json!({
                            "auction_id": auction_id,
                            "auction_title": auction.title,
                            "bidder_name": bidder_name,
                            "amount": amount.to_string(),
                            "bid_id": bid.id,
                        }),
                        read_at: None,
                    })
                    .await
                {
                    Ok(n) => println!("[NOTIFY] Notification created: {:?}", n),
                    Err(e) => println!("[NOTIFY] Failed to create notification: {}", e),
                }
            } else {
                println!("[NOTIFY] Skipping owner notification - bidder is owner");
            }

            // Notify previous winner they were outbid
            if let Some(prev_winner_id) = previous_winner {
                if prev_winner_id != bidder_id {
                    // Get previous winner's profile_id for WebSocket
                    let prev_winner_profile = container
                        .profiles
                        .find_by_user_id(&prev_winner_id)
                        .await
                        .ok()
                        .flatten();
                    
                    if let Some(ref profile) = prev_winner_profile {
                        let outbid_msg = WsMessage::new(
                            "outbid",
                            serde_json::json!({
                                "auction_id": auction_id,
                                "auction_title": auction.title,
                                "new_amount": amount.to_string(),
                            }),
                        );
                        println!("[NOTIFY] Sending outbid notification to prev winner profile_id: {}", profile.id);
                        container.ws_state.send_to_user(profile.id, outbid_msg);
                    }

                    let _ = container
                        .notifications
                        .create(&NewNotification {
                            user_id: prev_winner_id,
                            notification_type: 2, // 2 = outbid
                            title: "Você foi superado!".to_string(),
                            payload: serde_json::json!({
                                "auction_id": auction_id,
                                "auction_title": auction.title,
                                "new_bidder_name": bidder_name,
                                "new_amount": amount.to_string(),
                            }),
                            read_at: None,
                        })
                        .await;
                }
            }

            Ok(HttpResponse::Created().json(bid))
        }
        PlaceBidOutcome::TooLow => Err(AppError::Validation(t!("auctions.bid_too_low").into_owned())),
        PlaceBidOutcome::NotOpen => Err(AppError::BadRequest(t!("auctions.not_open").into_owned())),
    }
}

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
            created_at: Utc::now(),
        })
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Created().json(created))
}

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
            created_at: Utc::now(),
        })
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Created().json(created))
}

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

#[post("/auctions/{id}/buy-now")]
pub async fn buy_now(
    user: AuthUser,
    container: web::Data<AppContainer>,
    path: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    let auction_id = path.into_inner();
    let buyer_id = user.claims().sub;

    let result = container
        .run(move |conn| {
            use crate::db::schema::{auctions, auction_bids};

            conn.transaction(|conn| {
                let auction = auctions::table
                    .find(auction_id)
                    .for_update()
                    .first::<crate::models::auction::Auction>(conn)?;

                let now = Utc::now();
                let is_open = auction.status == 1 && now >= auction.start_at && now <= auction.end_at;
                if !is_open {
                    return Err(diesel::result::Error::NotFound);
                }

                let buy_now_price = auction.buy_now_price.clone()
                    .ok_or_else(|| diesel::result::Error::NotFound)?;

                diesel::update(auctions::table.find(auction_id))
                    .set((
                        auctions::status.eq(2),
                        auctions::end_at.eq(now),
                    ))
                    .execute(conn)?;

                let order = diesel::insert_into(crate::db::schema::orders::table)
                    .values(&NewOrder {
                        buyer_id,
                        seller_id: auction.owner_id,
                        subtotal_amount: buy_now_price.clone(),
                        discount_amount: BigDecimal::from(0),
                        fee_amount: BigDecimal::from(0),
                        total_amount: buy_now_price.clone(),
                        currency: auction.currency.clone(),
                        status: 1,
                    })
                    .get_result::<crate::models::order::Order>(conn)?;

                let order_item = diesel::insert_into(crate::db::schema::order_items::table)
                    .values(&NewOrderItem {
                        order_id: order.id,
                        auction_id: auction.id,
                        seller_id: auction.owner_id,
                        title_snapshot: auction.title.clone(),
                        unit_amount: buy_now_price.clone(),
                        quantity: 1,
                        line_total: buy_now_price.clone(),
                        metadata: serde_json::json!({
                            "auction_id": auction.id,
                            "buy_now": true,
                            "closed_at": now.to_rfc3339(),
                        }),
                    })
                    .get_result::<crate::models::order_item::OrderItem>(conn)?;

                diesel::insert_into(auction_bids::table)
                    .values(&NewAuctionBid {
                        auction_id,
                        bidder_id: buyer_id,
                        amount: buy_now_price.clone(),
                        is_winning: true,
                    })
                    .execute(conn)?;

                Ok((order, order_item))
            })
        })
        .await
        .map_err(|e| match e {
            diesel::result::Error::NotFound => AppError::BadRequest(
                t!("auctions.buy_now_not_available").into_owned()
            ),
            _ => AppError::Database(e),
        })?;

    Ok(HttpResponse::Created().json(serde_json::json!({
        "order": result.0,
        "order_item": result.1,
        "message": t!("auctions.buy_now_success").into_owned(),
    })))
}
