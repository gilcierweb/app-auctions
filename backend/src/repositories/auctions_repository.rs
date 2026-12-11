use async_trait::async_trait;
use bigdecimal::BigDecimal;
use diesel::QueryResult;
use uuid::Uuid;

use crate::models::auction::{Auction, NewAuction};
use crate::models::auction_bid::{AuctionBid, NewAuctionBid};
use crate::models::auction_category::{AuctionCategory, NewAuctionCategory};
use crate::models::auction_favorite::{AuctionFavorite, NewAuctionFavorite};
use crate::models::auction_image::{AuctionImage, NewAuctionImage};
use crate::models::auction_like::{AuctionLike, NewAuctionLike};
use crate::models::auction_view::{AuctionView, NewAuctionView};
use crate::utils::pagination::{PaginatedResponse, PaginationParams};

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

// ── Async implementations ───────────────────────────────────────────────────

use diesel::{
    BoolExpressionMethods, ExpressionMethods, OptionalExtension, QueryDsl, TextExpressionMethods,
};
use diesel_async::RunQueryDsl;

use crate::DbPoolExt;
use crate::db::schema::{
    auction_bids, auction_categories, auction_favorites, auction_images, auction_likes,
    auction_views, auctions,
};
use crate::repositories::domain_repository::DomainRepository;

/// Helper struct for SQL count queries
#[derive(diesel::QueryableByName)]
struct CountResult {
    #[diesel(sql_type = diesel::sql_types::BigInt)]
    count: i64,
}

#[async_trait::async_trait]
impl IAuctionCategoryRepository for DomainRepository {
    async fn all(&self) -> diesel::QueryResult<Vec<AuctionCategory>> {
        self.db
            .run(|conn| {
                Box::pin(async move { auction_categories::table.load(conn).await })
            })
            .await
    }

    async fn find(&self, id: &Uuid) -> diesel::QueryResult<AuctionCategory> {
        let id = *id;
        self.db
            .run(move |conn| {
                Box::pin(async move { auction_categories::table.find(id).first(conn).await })
            })
            .await
    }

    async fn create(&self, item: &NewAuctionCategory) -> diesel::QueryResult<AuctionCategory> {
        let item = item.clone();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::insert_into(auction_categories::table)
                        .values(&item)
                        .get_result(conn)
                        .await
                })
            })
            .await
    }

    async fn update(
        &self,
        id: &Uuid,
        item: &NewAuctionCategory,
    ) -> diesel::QueryResult<AuctionCategory> {
        let id = *id;
        let item = item.clone();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::update(auction_categories::table.find(id))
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
                Box::pin(async move {
                    diesel::delete(auction_categories::table.find(id))
                        .execute(conn)
                        .await
                })
            })
            .await
    }

    async fn find_by_slug(&self, slug: &str) -> diesel::QueryResult<Option<AuctionCategory>> {
        let slug = slug.to_string();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    auction_categories::table
                        .filter(auction_categories::slug.eq(slug))
                        .first(conn)
                        .await
                        .optional()
                })
            })
            .await
    }
}

#[async_trait::async_trait]
impl IAuctionRepository for DomainRepository {
    async fn all(&self) -> diesel::QueryResult<Vec<Auction>> {
        self.db
            .run(|conn| Box::pin(async move { auctions::table.load(conn).await }))
            .await
    }

    async fn find(&self, id: &Uuid) -> diesel::QueryResult<Auction> {
        let id = *id;
        self.db
            .run(move |conn| {
                Box::pin(async move { auctions::table.find(id).first(conn).await })
            })
            .await
    }

    async fn create(&self, item: &NewAuction) -> diesel::QueryResult<Auction> {
        let item = item.clone();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::insert_into(auctions::table)
                        .values(&item)
                        .get_result(conn)
                        .await
                })
            })
            .await
    }

    async fn update(&self, id: &Uuid, item: &NewAuction) -> diesel::QueryResult<Auction> {
        let id = *id;
        let item = item.clone();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::update(auctions::table.find(id))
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
                Box::pin(async move { diesel::delete(auctions::table.find(id)).execute(conn).await })
            })
            .await
    }

    async fn find_by_owner(&self, owner_id: Uuid) -> diesel::QueryResult<Vec<Auction>> {
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    auctions::table
                        .filter(auctions::owner_id.eq(owner_id))
                        .order(auctions::created_at.desc())
                        .load(conn)
                        .await
                })
            })
            .await
    }

    async fn search(
        &self,
        filters: AuctionSearchFilters,
        pagination: PaginationParams,
    ) -> diesel::QueryResult<PaginatedResponse<Auction>> {
        let AuctionSearchFilters {
            category_id,
            status,
            min_price,
            max_price,
            search_term,
            sort_by,
            sort_order,
        } = filters;

        let pagination = pagination.validated();
        let page = pagination.page;
        let per_page = pagination.per_page;
        let offset = pagination.offset();
        let limit = pagination.limit();

        // The count and the page describe the same result set, so the filters
        // are written once and both carry them. The closure owns its copies,
        // so it stays callable twice.
        let filtered = {
            let category_id = category_id.clone();
            let status = status;
            let min_price = min_price.clone();
            let max_price = max_price.clone();
            let search_term = search_term.clone();
            move || {
                let mut query = auctions::table.into_boxed();

                // The boxed query owns the bound values: a filter that
                // borrowed them would tie the query to this closure.
                if let Some(category_id) = category_id.clone() {
                    query = query.filter(auctions::category_id.eq(category_id));
                }
                if let Some(status) = status {
                    query = query.filter(auctions::status.eq(status));
                }
                if let Some(min_price) = min_price.clone() {
                    query = query.filter(auctions::starting_price.ge(min_price));
                }
                if let Some(max_price) = max_price.clone() {
                    query = query.filter(auctions::starting_price.le(max_price));
                }
                if let Some(term) = search_term.clone() {
                    let pattern = format!("%{}%", term.to_lowercase());
                    query = query.filter(
                        auctions::title
                            .like(pattern.clone())
                            .or(auctions::description.like(pattern)),
                    );
                }

                query
            }
        };

        let sort_by = sort_by.unwrap_or_else(|| "created_at".to_string());
        let sort_order = sort_order.unwrap_or_else(|| "desc".to_string());

        self.db
            .run(move |conn| {
                Box::pin(async move {
                    let total_count: i64 = filtered().count().get_result(conn).await?;

                    let mut query = filtered();
                    query = match sort_by.as_str() {
                        "title" => match sort_order.as_str() {
                            "asc" => query.order(auctions::title.asc()),
                            _ => query.order(auctions::title.desc()),
                        },
                        "price" => match sort_order.as_str() {
                            "asc" => query.order(auctions::starting_price.asc()),
                            _ => query.order(auctions::starting_price.desc()),
                        },
                        "end_at" => match sort_order.as_str() {
                            "asc" => query.order(auctions::end_at.asc()),
                            _ => query.order(auctions::end_at.desc()),
                        },
                        _ => match sort_order.as_str() {
                            "asc" => query.order(auctions::created_at.asc()),
                            _ => query.order(auctions::created_at.desc()),
                        },
                    };

                    let data = query
                        .offset(offset)
                        .limit(limit)
                        .load::<Auction>(conn)
                        .await?;

                    Ok(PaginatedResponse::new(data, total_count, page, per_page))
                })
            })
            .await
    }

    async fn search_by_location(
        &self,
        lat: BigDecimal,
        lng: BigDecimal,
        radius_km: f64,
        pagination: PaginationParams,
    ) -> diesel::QueryResult<PaginatedResponse<Auction>> {
        let lat_for_count = lat.clone();
        let lng_for_count = lng.clone();
        let radius = radius_km;
        let pagination = pagination.validated();
        let page = pagination.page;
        let per_page = pagination.per_page;
        let offset = pagination.offset();
        let limit = pagination.limit();

        self.db
            .run(move |conn| {
                Box::pin(async move {
                    use diesel::sql_types::{BigInt, Double, Numeric};

                    // Haversine formula for distance calculation
                    let query = diesel::sql_query(
                        "SELECT
                            a.*,
                            (6371 * acos(
                                cos(radians($1)) * cos(radians(lat)) *
                                cos(radians(lng) - radians($2)) +
                                sin(radians($1)) * sin(radians(lat))
                            )) AS distance
                        FROM auctions a
                        WHERE lat IS NOT NULL
                            AND lng IS NOT NULL
                            AND status = 1
                            AND (6371 * acos(
                                cos(radians($1)) * cos(radians(lat)) *
                                cos(radians(lng) - radians($2)) +
                                sin(radians($1)) * sin(radians(lat))
                            )) <= $3
                        ORDER BY distance
                        LIMIT $4 OFFSET $5",
                    )
                    .bind::<Numeric, _>(lat)
                    .bind::<Numeric, _>(lng)
                    .bind::<Double, _>(radius)
                    .bind::<BigInt, _>(limit)
                    .bind::<BigInt, _>(offset);

                    let data: Vec<Auction> = query.load(conn).await?;

                    // Get total count using CountResult
                    let count_query = diesel::sql_query(
                        "SELECT COUNT(*) as count
                        FROM auctions
                        WHERE lat IS NOT NULL
                            AND lng IS NOT NULL
                            AND status = 1
                            AND (6371 * acos(
                                cos(radians($1)) * cos(radians(lat)) *
                                cos(radians(lng) - radians($2)) +
                                sin(radians($1)) * sin(radians(lat))
                            )) <= $3",
                    )
                    .bind::<Numeric, _>(lat_for_count)
                    .bind::<Numeric, _>(lng_for_count)
                    .bind::<Double, _>(radius);

                    let count_result: CountResult = count_query.get_result(conn).await?;
                    let total_count = count_result.count;

                    Ok(PaginatedResponse::new(
                        data,
                        total_count,
                        page,
                        per_page,
                    ))
                })
            })
            .await
    }
}

#[async_trait::async_trait]
impl IAuctionImageRepository for DomainRepository {
    async fn create(&self, item: &NewAuctionImage) -> diesel::QueryResult<AuctionImage> {
        let item = item.clone();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::insert_into(auction_images::table)
                        .values(&item)
                        .get_result(conn)
                        .await
                })
            })
            .await
    }

    async fn list_by_auction(&self, auction_id: Uuid) -> diesel::QueryResult<Vec<AuctionImage>> {
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    auction_images::table
                        .filter(auction_images::auction_id.eq(auction_id))
                        .order(auction_images::sort_order.asc())
                        .load(conn)
                        .await
                })
            })
            .await
    }

    async fn destroy(&self, id: &Uuid) -> diesel::QueryResult<usize> {
        let id = *id;
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::delete(auction_images::table.find(id))
                        .execute(conn)
                        .await
                })
            })
            .await
    }
}

#[async_trait::async_trait]
impl IAuctionBidRepository for DomainRepository {
    async fn create(&self, item: &NewAuctionBid) -> diesel::QueryResult<AuctionBid> {
        let item = item.clone();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::insert_into(auction_bids::table)
                        .values(&item)
                        .get_result(conn)
                        .await
                })
            })
            .await
    }

    async fn list_by_auction(&self, auction_id: Uuid) -> diesel::QueryResult<Vec<AuctionBid>> {
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    auction_bids::table
                        .filter(auction_bids::auction_id.eq(auction_id))
                        .order(auction_bids::created_at.desc())
                        .load(conn)
                        .await
                })
            })
            .await
    }

    async fn highest_bid(&self, auction_id: Uuid) -> diesel::QueryResult<Option<AuctionBid>> {
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    auction_bids::table
                        .filter(auction_bids::auction_id.eq(auction_id))
                        .order(auction_bids::amount.desc())
                        .first(conn)
                        .await
                        .optional()
                })
            })
            .await
    }
}

#[async_trait::async_trait]
impl IAuctionFavoriteRepository for DomainRepository {
    async fn create(&self, item: &NewAuctionFavorite) -> diesel::QueryResult<AuctionFavorite> {
        let item = item.clone();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::insert_into(auction_favorites::table)
                        .values(&item)
                        .get_result(conn)
                        .await
                })
            })
            .await
    }

    async fn remove(&self, user_id: Uuid, auction_id: Uuid) -> diesel::QueryResult<usize> {
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::delete(
                        auction_favorites::table
                            .filter(auction_favorites::user_id.eq(user_id))
                            .filter(auction_favorites::auction_id.eq(auction_id)),
                    )
                    .execute(conn)
                    .await
                })
            })
            .await
    }

    async fn list_by_user(&self, user_id: Uuid) -> diesel::QueryResult<Vec<AuctionFavorite>> {
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    auction_favorites::table
                        .filter(auction_favorites::user_id.eq(user_id))
                        .order(auction_favorites::created_at.desc())
                        .load(conn)
                        .await
                })
            })
            .await
    }
}

#[async_trait::async_trait]
impl IAuctionViewRepository for DomainRepository {
    async fn create(&self, item: &NewAuctionView) -> diesel::QueryResult<AuctionView> {
        let item = item.clone();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::insert_into(auction_views::table)
                        .values(&item)
                        .get_result(conn)
                        .await
                })
            })
            .await
    }

    async fn count_by_auction(&self, auction_id: Uuid) -> diesel::QueryResult<i64> {
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    auction_views::table
                        .filter(auction_views::auction_id.eq(auction_id))
                        .count()
                        .get_result(conn)
                        .await
                })
            })
            .await
    }
}

#[async_trait::async_trait]
impl IAuctionLikeRepository for DomainRepository {
    async fn create(&self, item: &NewAuctionLike) -> diesel::QueryResult<AuctionLike> {
        let item = item.clone();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::insert_into(auction_likes::table)
                        .values(&item)
                        .get_result(conn)
                        .await
                })
            })
            .await
    }

    async fn remove(&self, user_id: Uuid, auction_id: Uuid) -> diesel::QueryResult<usize> {
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::delete(
                        auction_likes::table
                            .filter(auction_likes::user_id.eq(user_id))
                            .filter(auction_likes::auction_id.eq(auction_id)),
                    )
                    .execute(conn)
                    .await
                })
            })
            .await
    }

    async fn list_by_auction(&self, auction_id: Uuid) -> diesel::QueryResult<Vec<AuctionLike>> {
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    auction_likes::table
                        .filter(auction_likes::auction_id.eq(auction_id))
                        .order(auction_likes::created_at.desc())
                        .load(conn)
                        .await
                })
            })
            .await
    }
}
