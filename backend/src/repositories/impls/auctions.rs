use bigdecimal::BigDecimal;
use diesel::{BoolExpressionMethods, ExpressionMethods, OptionalExtension, QueryDsl, RunQueryDsl, TextExpressionMethods};
use uuid::Uuid;

use crate::db::schema::{
    auction_bids, auction_categories, auction_favorites, auction_images, auction_likes, auctions,
};
use crate::models::auction::{Auction, NewAuction};
use crate::models::auction_bid::{AuctionBid, NewAuctionBid};
use crate::models::auction_category::{AuctionCategory, NewAuctionCategory};
use crate::models::auction_favorite::{AuctionFavorite, NewAuctionFavorite};
use crate::models::auction_image::{AuctionImage, NewAuctionImage};
use crate::models::auction_like::{AuctionLike, NewAuctionLike};
use crate::models::auction_view::{AuctionView, NewAuctionView};
use crate::repositories::auctions_repository::{
    IAuctionBidRepository, IAuctionCategoryRepository, IAuctionFavoriteRepository,
    IAuctionImageRepository, IAuctionLikeRepository, IAuctionRepository, IAuctionViewRepository,
    AuctionSearchFilters,
};
use crate::repositories::base::BaseRepo;
use crate::utils::pagination::{PaginationParams, PaginatedResponse};

// Helper struct for SQL count queries
#[derive(diesel::QueryableByName)]
struct CountResult {
    #[diesel(sql_type = diesel::sql_types::BigInt)]
    count: i64,
}

#[async_trait::async_trait]
impl IAuctionCategoryRepository for BaseRepo {
    async fn all(&self) -> diesel::QueryResult<Vec<AuctionCategory>> {
        self.run(move |conn| auction_categories::table.load(conn)).await
    }

    async fn find(&self, id: &Uuid) -> diesel::QueryResult<AuctionCategory> {
        let id = *id;
        self.run(move |conn| auction_categories::table.find(id).first(conn))
            .await
    }

    async fn create(&self, item: &NewAuctionCategory) -> diesel::QueryResult<AuctionCategory> {
        let item = item.clone();
        self.run(move |conn| {
            diesel::insert_into(auction_categories::table)
                .values(&item)
                .get_result(conn)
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
        self.run(move |conn| {
            diesel::update(auction_categories::table.find(id))
                .set(&item)
                .get_result(conn)
        })
        .await
    }

    async fn destroy(&self, id: &Uuid) -> diesel::QueryResult<usize> {
        let id = *id;
        self.run(move |conn| diesel::delete(auction_categories::table.find(id)).execute(conn))
            .await
    }

    async fn find_by_slug(&self, slug: &str) -> diesel::QueryResult<Option<AuctionCategory>> {
        let slug = slug.to_string();
        self.run(move |conn| {
            auction_categories::table
                .filter(auction_categories::slug.eq(slug))
                .first(conn)
                .optional()
        })
        .await
    }
}

#[async_trait::async_trait]
impl IAuctionRepository for BaseRepo {
    async fn all(&self) -> diesel::QueryResult<Vec<Auction>> {
        self.run(move |conn| auctions::table.load(conn)).await
    }

    async fn find(&self, id: &Uuid) -> diesel::QueryResult<Auction> {
        let id = *id;
        self.run(move |conn| auctions::table.find(id).first(conn))
            .await
    }

    async fn create(&self, item: &NewAuction) -> diesel::QueryResult<Auction> {
        let item = item.clone();
        self.run(move |conn| diesel::insert_into(auctions::table).values(&item).get_result(conn))
            .await
    }

    async fn update(&self, id: &Uuid, item: &NewAuction) -> diesel::QueryResult<Auction> {
        let id = *id;
        let item = item.clone();
        self.run(move |conn| {
            diesel::update(auctions::table.find(id))
                .set(&item)
                .get_result(conn)
        })
        .await
    }

    async fn destroy(&self, id: &Uuid) -> diesel::QueryResult<usize> {
        let id = *id;
        self.run(move |conn| diesel::delete(auctions::table.find(id)).execute(conn))
            .await
    }

    async fn find_by_owner(&self, owner_id: Uuid) -> diesel::QueryResult<Vec<Auction>> {
        self.run(move |conn| {
            auctions::table
                .filter(auctions::owner_id.eq(owner_id))
                .order(auctions::created_at.desc())
                .load(conn)
        })
        .await
    }

    async fn search(
        &self,
        filters: AuctionSearchFilters,
        pagination: PaginationParams,
    ) -> diesel::QueryResult<PaginatedResponse<Auction>> {
        // Destructure filters before closure to avoid partial move issues
        let AuctionSearchFilters {
            category_id,
            status,
            min_price,
            max_price,
            search_term,
            sort_by,
            sort_order,
        } = filters;
        
        // Clone pagination fields before the closure
        let page = pagination.page;
        let per_page = pagination.per_page;
        let offset = pagination.offset();
        
        // Pre-compute search pattern for count query
        let search_term_clone = search_term.clone();
        let search_pattern = search_term.as_ref()
            .map(|t| format!("%{}%", t.to_lowercase()))
            .unwrap_or_default();
        
        self.run(move |conn| {
            use diesel::dsl::count_star;

            let mut query = auctions::table.into_boxed();

            // Apply filters
            if let Some(category_id) = category_id {
                query = query.filter(auctions::category_id.eq(category_id));
            }
            if let Some(status) = status {
                query = query.filter(auctions::status.eq(status));
            }
            if let Some(min_price) = min_price {
                query = query.filter(auctions::starting_price.ge(min_price));
            }
            if let Some(max_price) = max_price {
                query = query.filter(auctions::starting_price.le(max_price));
            }
            
            if let Some(ref term) = search_term_clone {
                let pattern = format!("%{}%", term.to_lowercase());
                query = query.filter(
                    auctions::title.like(pattern.clone())
                        .or(auctions::description.like(pattern)),
                );
            }

            // Get total count
            let total_count: i64 = auctions::table
                .select(diesel::dsl::count_star())
                .filter(
                    auctions::title.like(search_pattern.clone())
                        .or(auctions::description.like(search_pattern)),
                )
                .first(conn)?;

            // Apply sorting
            let sort_by = sort_by.unwrap_or_else(|| "created_at".to_string());
            let sort_order = sort_order.unwrap_or_else(|| "desc".to_string());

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

            // Apply pagination using cloned values
            let data = query
                .offset(offset)
                .limit(per_page)
                .load::<Auction>(conn)?;

            Ok(PaginatedResponse::new(
                data,
                total_count,
                page,
                per_page,
            ))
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
        
        self.run(move |conn| {
            use diesel::sql_types::{Numeric, Double, BigInt};

            // Haversine formula for distance calculation
            let query = diesel::sql_query(format!(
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
            ))
            .bind::<Numeric, _>(lat)
            .bind::<Numeric, _>(lng)
            .bind::<Double, _>(radius)
            .bind::<BigInt, _>(pagination.per_page)
            .bind::<BigInt, _>(pagination.offset());

            let data: Vec<Auction> = query.load(conn)?;

            // Get total count using CountResult
            let count_query = diesel::sql_query(format!(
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
            ))
            .bind::<Numeric, _>(lat_for_count)
            .bind::<Numeric, _>(lng_for_count)
            .bind::<Double, _>(radius);

            let count_result: CountResult = count_query.get_result(conn)?;
            let total_count = count_result.count;

            Ok(PaginatedResponse::new(
                data,
                total_count,
                pagination.page,
                pagination.per_page,
            ))
        })
        .await
    }
}

#[async_trait::async_trait]
impl IAuctionImageRepository for BaseRepo {
    async fn create(&self, item: &NewAuctionImage) -> diesel::QueryResult<AuctionImage> {
        let item = item.clone();
        self.run(move |conn| {
            diesel::insert_into(auction_images::table)
                .values(&item)
                .get_result(conn)
        })
        .await
    }

    async fn list_by_auction(&self, auction_id: Uuid) -> diesel::QueryResult<Vec<AuctionImage>> {
        self.run(move |conn| {
            auction_images::table
                .filter(auction_images::auction_id.eq(auction_id))
                .order(auction_images::sort_order.asc())
                .load(conn)
        })
        .await
    }

    async fn destroy(&self, id: &Uuid) -> diesel::QueryResult<usize> {
        let id = *id;
        self.run(move |conn| diesel::delete(auction_images::table.find(id)).execute(conn))
            .await
    }
}

#[async_trait::async_trait]
impl IAuctionBidRepository for BaseRepo {
    async fn create(&self, item: &NewAuctionBid) -> diesel::QueryResult<AuctionBid> {
        let item = item.clone();
        self.run(move |conn| diesel::insert_into(auction_bids::table).values(&item).get_result(conn))
            .await
    }

    async fn list_by_auction(&self, auction_id: Uuid) -> diesel::QueryResult<Vec<AuctionBid>> {
        self.run(move |conn| {
            auction_bids::table
                .filter(auction_bids::auction_id.eq(auction_id))
                .order(auction_bids::created_at.desc())
                .load(conn)
        })
        .await
    }

    async fn highest_bid(&self, auction_id: Uuid) -> diesel::QueryResult<Option<AuctionBid>> {
        self.run(move |conn| {
            auction_bids::table
                .filter(auction_bids::auction_id.eq(auction_id))
                .order(auction_bids::amount.desc())
                .first(conn)
                .optional()
        })
        .await
    }
}

#[async_trait::async_trait]
impl IAuctionFavoriteRepository for BaseRepo {
    async fn create(&self, item: &NewAuctionFavorite) -> diesel::QueryResult<AuctionFavorite> {
        let item = item.clone();
        self.run(move |conn| {
            diesel::insert_into(auction_favorites::table)
                .values(&item)
                .get_result(conn)
        })
        .await
    }

    async fn remove(&self, user_id: Uuid, auction_id: Uuid) -> diesel::QueryResult<usize> {
        self.run(move |conn| {
            diesel::delete(
                auction_favorites::table
                    .filter(auction_favorites::user_id.eq(user_id))
                    .filter(auction_favorites::auction_id.eq(auction_id)),
            )
            .execute(conn)
        })
        .await
    }

    async fn list_by_user(&self, user_id: Uuid) -> diesel::QueryResult<Vec<AuctionFavorite>> {
        self.run(move |conn| {
            auction_favorites::table
                .filter(auction_favorites::user_id.eq(user_id))
                .order(auction_favorites::created_at.desc())
                .load(conn)
        })
        .await
    }
}

#[async_trait::async_trait]
impl IAuctionViewRepository for BaseRepo {
    async fn create(&self, item: &NewAuctionView) -> diesel::QueryResult<AuctionView> {
        let item = item.clone();
        self.run(move |conn| diesel::insert_into(crate::db::schema::auction_views::table).values(&item).get_result(conn))
            .await
    }

    async fn count_by_auction(&self, auction_id: Uuid) -> diesel::QueryResult<i64> {
        use diesel::dsl::count_star;
        self.run(move |conn| {
            crate::db::schema::auction_views::table
                .filter(crate::db::schema::auction_views::auction_id.eq(auction_id))
                .select(count_star())
                .first(conn)
        })
        .await
    }
}

#[async_trait::async_trait]
impl IAuctionLikeRepository for BaseRepo {
    async fn create(&self, item: &NewAuctionLike) -> diesel::QueryResult<AuctionLike> {
        let item = item.clone();
        self.run(move |conn| diesel::insert_into(auction_likes::table).values(&item).get_result(conn))
            .await
    }

    async fn remove(&self, user_id: Uuid, auction_id: Uuid) -> diesel::QueryResult<usize> {
        self.run(move |conn| {
            diesel::delete(
                auction_likes::table
                    .filter(auction_likes::user_id.eq(user_id))
                    .filter(auction_likes::auction_id.eq(auction_id)),
            )
            .execute(conn)
        })
        .await
    }

    async fn list_by_auction(&self, auction_id: Uuid) -> diesel::QueryResult<Vec<AuctionLike>> {
        self.run(move |conn| {
            auction_likes::table
                .filter(auction_likes::auction_id.eq(auction_id))
                .order(auction_likes::created_at.desc())
                .load(conn)
        })
        .await
    }
}
