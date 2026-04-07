use actix_web::{HttpResponse, delete, get, patch, post, web};
use bigdecimal::BigDecimal;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::errors::{AppError, AppResult};
use crate::middleware::auth::AuthUser;
use crate::models::auction::{NewAuction};
use crate::models::auction_bid::NewAuctionBid;
use crate::models::auction_category::NewAuctionCategory;
use crate::models::auction_favorite::NewAuctionFavorite;
use crate::models::auction_image::NewAuctionImage;
use crate::models::auction_like::NewAuctionLike;
use crate::models::auction_view::NewAuctionView;
use crate::repositories::container::AppContainer;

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

#[get("/auction-categories")]
pub async fn list_categories(container: web::Data<AppContainer>) -> AppResult<HttpResponse> {
    let categories = container
        .auction_categories
        .all()
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(categories))
}

#[post("/auction-categories")]
pub async fn create_category(
    _user: AuthUser,
    container: web::Data<AppContainer>,
    body: web::Json<CreateCategoryRequest>,
) -> AppResult<HttpResponse> {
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
pub async fn list_auctions(container: web::Data<AppContainer>) -> AppResult<HttpResponse> {
    let data = container.auctions.all().await.map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(data))
}

#[get("/auctions/{id}")]
pub async fn get_auction(
    container: web::Data<AppContainer>,
    path: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    let id = path.into_inner();
    let data = container.auctions.find(&id).await.map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(data))
}

#[post("/auctions")]
pub async fn create_auction(
    user: AuthUser,
    container: web::Data<AppContainer>,
    body: web::Json<CreateAuctionRequest>,
) -> AppResult<HttpResponse> {
    let owner_id = user.claims().sub;
    let created = container
        .auctions
        .create(&NewAuction {
            owner_id,
            category_id: body.category_id,
            title: body.title.clone(),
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
    let current = container.auctions.find(&id).await.map_err(AppError::Database)?;
    if current.owner_id != user.claims().sub {
        return Err(AppError::Forbidden(t!("users.not_authorized").into_owned()));
    }

    let updated = container
        .auctions
        .update(
            &id,
            &NewAuction {
                owner_id: current.owner_id,
                category_id: body.category_id,
                title: body.title.clone(),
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
    let current = container.auctions.find(&id).await.map_err(AppError::Database)?;
    if current.owner_id != user.claims().sub {
        return Err(AppError::Forbidden(t!("users.not_authorized").into_owned()));
    }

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
    let current = container
        .auctions
        .find(&auction_id)
        .await
        .map_err(AppError::Database)?;
    if current.owner_id != user.claims().sub {
        return Err(AppError::Forbidden(t!("users.not_authorized").into_owned()));
    }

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

#[get("/auctions/{id}/bids")]
pub async fn list_bids(
    container: web::Data<AppContainer>,
    path: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    let auction_id = path.into_inner();
    let bids = container
        .auction_bids
        .list_by_auction(auction_id)
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(bids))
}

#[post("/auctions/{id}/bids")]
pub async fn place_bid(
    user: AuthUser,
    container: web::Data<AppContainer>,
    path: web::Path<Uuid>,
    body: web::Json<PlaceBidRequest>,
) -> AppResult<HttpResponse> {
    let auction_id = path.into_inner();
    let highest = container
        .auction_bids
        .highest_bid(auction_id)
        .await
        .map_err(AppError::Database)?;
    let auction = container
        .auctions
        .find(&auction_id)
        .await
        .map_err(AppError::Database)?;

    let min_required = if let Some(h) = highest {
        h.amount + auction.min_increment
    } else {
        auction.starting_price
    };

    if body.amount < min_required {
        return Err(AppError::Validation(t!("auctions.bid_too_low").into_owned()));
    }

    let bid = container
        .auction_bids
        .create(&NewAuctionBid {
            auction_id,
            bidder_id: user.claims().sub,
            amount: body.amount.clone(),
            is_winning: false,
        })
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Created().json(bid))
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
