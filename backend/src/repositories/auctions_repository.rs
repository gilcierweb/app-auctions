use async_trait::async_trait;
use diesel::QueryResult;
use uuid::Uuid;
use bigdecimal::BigDecimal;

use crate::models::auction::{Auction, NewAuction};
use crate::models::auction_bid::{AuctionBid, NewAuctionBid};
use crate::models::auction_category::{AuctionCategory, NewAuctionCategory};
use crate::models::auction_favorite::{AuctionFavorite, NewAuctionFavorite};
use crate::models::auction_image::{AuctionImage, NewAuctionImage};
use crate::models::auction_like::{AuctionLike, NewAuctionLike};
use crate::models::auction_view::{AuctionView, NewAuctionView};
use crate::utils::pagination::{PaginationParams, PaginatedResponse};

/// Search filters for auctions
#[derive(Debug, Clone, Default)]
pub struct AuctionSearchFilters {
    pub category_id: Option<Uuid>,
    pub status: Option<i32>,
    pub min_price: Option<BigDecimal>,
    pub max_price: Option<BigDecimal>,
    pub search_term: Option<String>,
    pub sort_by: Option<String>,
    pub sort_order: Option<String>,
}

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait IAuctionCategoryRepository: Send + Sync {
    async fn all(&self) -> QueryResult<Vec<AuctionCategory>>;
    async fn find(&self, id: &Uuid) -> QueryResult<AuctionCategory>;
    async fn create(&self, item: &NewAuctionCategory) -> QueryResult<AuctionCategory>;
    async fn update(&self, id: &Uuid, item: &NewAuctionCategory) -> QueryResult<AuctionCategory>;
    async fn destroy(&self, id: &Uuid) -> QueryResult<usize>;
    async fn find_by_slug(&self, slug: &str) -> QueryResult<Option<AuctionCategory>>;
}

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait IAuctionRepository: Send + Sync {
    async fn all(&self) -> QueryResult<Vec<Auction>>;
    async fn find(&self, id: &Uuid) -> QueryResult<Auction>;
    async fn create(&self, item: &NewAuction) -> QueryResult<Auction>;
    async fn update(&self, id: &Uuid, item: &NewAuction) -> QueryResult<Auction>;
    async fn destroy(&self, id: &Uuid) -> QueryResult<usize>;
    async fn find_by_owner(&self, owner_id: Uuid) -> QueryResult<Vec<Auction>>;
    async fn search(
        &self,
        filters: AuctionSearchFilters,
        pagination: PaginationParams,
    ) -> QueryResult<PaginatedResponse<Auction>>;
    async fn search_by_location(
        &self,
        lat: BigDecimal,
        lng: BigDecimal,
        radius_km: f64,
        pagination: PaginationParams,
    ) -> QueryResult<PaginatedResponse<Auction>>;
}

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait IAuctionImageRepository: Send + Sync {
    async fn create(&self, item: &NewAuctionImage) -> QueryResult<AuctionImage>;
    async fn list_by_auction(&self, auction_id: Uuid) -> QueryResult<Vec<AuctionImage>>;
    async fn destroy(&self, id: &Uuid) -> QueryResult<usize>;
}

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait IAuctionBidRepository: Send + Sync {
    async fn create(&self, item: &NewAuctionBid) -> QueryResult<AuctionBid>;
    async fn list_by_auction(&self, auction_id: Uuid) -> QueryResult<Vec<AuctionBid>>;
    async fn highest_bid(&self, auction_id: Uuid) -> QueryResult<Option<AuctionBid>>;
}

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait IAuctionFavoriteRepository: Send + Sync {
    async fn create(&self, item: &NewAuctionFavorite) -> QueryResult<AuctionFavorite>;
    async fn remove(&self, user_id: Uuid, auction_id: Uuid) -> QueryResult<usize>;
    async fn list_by_user(&self, user_id: Uuid) -> QueryResult<Vec<AuctionFavorite>>;
}

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait IAuctionViewRepository: Send + Sync {
    async fn create(&self, item: &NewAuctionView) -> QueryResult<AuctionView>;
    async fn count_by_auction(&self, auction_id: Uuid) -> QueryResult<i64>;
}

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait IAuctionLikeRepository: Send + Sync {
    async fn create(&self, item: &NewAuctionLike) -> QueryResult<AuctionLike>;
    async fn remove(&self, user_id: Uuid, auction_id: Uuid) -> QueryResult<usize>;
    async fn list_by_auction(&self, auction_id: Uuid) -> QueryResult<Vec<AuctionLike>>;
}

crate::impl_repository_for_trait!(IAuctionCategoryRepository, AuctionCategory, NewAuctionCategory);
crate::impl_repository_for_trait!(IAuctionRepository, Auction, NewAuction);
