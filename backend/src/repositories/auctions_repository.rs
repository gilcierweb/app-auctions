use async_trait::async_trait;
use bigdecimal::BigDecimal;
use diesel::QueryResult;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::models::auction::{Auction, NewAuction};
use crate::models::auction_bid::{AuctionBid, NewAuctionBid};
use crate::models::auction_category::{AuctionCategory, NewAuctionCategory};
use crate::models::auction_favorite::{AuctionFavorite, NewAuctionFavorite};
use crate::models::auction_image::{AuctionImage, NewAuctionImage};
use crate::models::auction_like::{AuctionLike, NewAuctionLike};
use crate::models::auction_view::{AuctionView, NewAuctionView};
use crate::models::order::{NewOrder, Order};
use crate::models::order_item::{NewOrderItem, OrderItem};
use crate::utils::pagination::{PaginatedResponse, PaginationParams};

/// The status of an auction that accepts bids.
pub const AUCTION_STATUS_OPEN: i32 = 1;

/// The status of an auction that is closed (by the scheduler or a buy-now).
pub const AUCTION_STATUS_CLOSED: i32 = 2;

/// Whether the auction accepts bids at `now`.
///
/// An auction is open when it is in the open status and the moment falls
/// inside its window: before the start nothing may be bid, after the end
/// nothing may be bid either.
pub fn is_auction_open(auction: &Auction, now: OffsetDateTime) -> bool {
    auction.status == AUCTION_STATUS_OPEN && now >= auction.start_at && now <= auction.end_at
}

/// The smallest amount a new bid may carry.
///
/// The first bid opens at the starting price; every later bid must add the
/// minimum increment to the highest bid standing.
pub fn minimum_bid_amount(auction: &Auction, highest: Option<&AuctionBid>) -> BigDecimal {
    match highest {
        Some(highest) => highest.amount.clone() + auction.min_increment.clone(),
        None => auction.starting_price.clone(),
    }
}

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

/// The outcome of a bid attempt, decided inside the bid transaction.
// The payload is read once per request and dropped: the size gap between the
// variants costs nothing worth an indirection.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone)]
pub enum PlaceBidOutcome {
    /// The bid was accepted.
    Created {
        bid: AuctionBid,
        auction: Auction,
        /// The bidder that held the highest bid before this one.
        previous_winner: Option<Uuid>,
    },
    /// The amount is below the minimum the auction accepts.
    TooLow,
    /// The auction does not accept bids at this moment.
    NotOpen,
}

/// The outcome of a buy-now attempt.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone)]
pub enum BuyNowOutcome {
    Created { order: Order, order_item: OrderItem },
    NotAvailable,
}

/// An auction the scheduler closed, with its winner.
#[derive(Debug, Clone)]
pub struct ClosedAuction {
    pub auction_id: Uuid,
    pub owner_id: Uuid,
    pub title: String,
    pub currency: String,
    pub winner_id: Option<Uuid>,
    pub winning_amount: Option<BigDecimal>,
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

    /// Registers a bid on an auction.
    ///
    /// The decision and the write share one transaction: the auction row is
    /// locked, so two bidders can never read the same highest bid and both
    /// believe they won.
    async fn place_bid(
        &self,
        auction_id: Uuid,
        bidder_id: Uuid,
        amount: BigDecimal,
    ) -> QueryResult<PlaceBidOutcome>;

    /// Buys an auction at its buy-now price, closing it and opening the order.
    async fn buy_now(&self, auction_id: Uuid, buyer_id: Uuid) -> QueryResult<BuyNowOutcome>;

    /// Closes every auction whose end time has passed, marking the highest
    /// bid of each as the winning one.
    async fn close_due_auctions(&self, now: OffsetDateTime) -> QueryResult<Vec<ClosedAuction>>;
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

crate::impl_repository_for_trait!(
    IAuctionCategoryRepository,
    AuctionCategory,
    NewAuctionCategory
);
crate::impl_repository_for_trait!(IAuctionRepository, Auction, NewAuction);

// ── Async implementations ───────────────────────────────────────────────────

use diesel::{
    BoolExpressionMethods, ExpressionMethods, OptionalExtension, QueryDsl, TextExpressionMethods,
};
use diesel_async::RunQueryDsl;

use crate::DbPoolExt;
use crate::db::schema::{
    auction_bids, auction_categories, auction_favorites, auction_images, auction_likes,
    auction_views, auctions, order_items, orders,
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
            .run(|conn| Box::pin(async move { auction_categories::table.load(conn).await }))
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
            .run(move |conn| Box::pin(async move { auctions::table.find(id).first(conn).await }))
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
                Box::pin(
                    async move { diesel::delete(auctions::table.find(id)).execute(conn).await },
                )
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
            let min_price = min_price.clone();
            let max_price = max_price.clone();
            let search_term = search_term.clone();
            move || {
                let mut query = auctions::table.into_boxed();

                // The boxed query owns the bound values: a filter that
                // borrowed them would tie the query to this closure.
                if let Some(category_id) = category_id {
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
                            AND end_at > NOW()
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
                            AND end_at > NOW()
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

                    Ok(PaginatedResponse::new(data, total_count, page, per_page))
                })
            })
            .await
    }

    async fn place_bid(
        &self,
        auction_id: Uuid,
        bidder_id: Uuid,
        amount: BigDecimal,
    ) -> diesel::QueryResult<PlaceBidOutcome> {
        self.db
            .run_transaction(move |conn| {
                Box::pin(async move {
                    // The row lock keeps two bidders from reading the same
                    // highest bid and both winning the auction.
                    let auction = auctions::table
                        .find(auction_id)
                        .for_update()
                        .first::<Auction>(conn)
                        .await?;

                    let now = OffsetDateTime::now_utc();
                    if !is_auction_open(&auction, now) {
                        return Ok(PlaceBidOutcome::NotOpen);
                    }

                    let highest = auction_bids::table
                        .filter(auction_bids::auction_id.eq(auction_id))
                        .order((auction_bids::amount.desc(), auction_bids::created_at.desc()))
                        .first::<AuctionBid>(conn)
                        .await
                        .optional()?;

                    if amount < minimum_bid_amount(&auction, highest.as_ref()) {
                        return Ok(PlaceBidOutcome::TooLow);
                    }

                    let previous_winner = highest.as_ref().map(|highest| highest.bidder_id);

                    diesel::update(
                        auction_bids::table
                            .filter(auction_bids::auction_id.eq(auction_id))
                            .filter(auction_bids::is_winning.eq(true)),
                    )
                    .set(auction_bids::is_winning.eq(false))
                    .execute(conn)
                    .await?;

                    let bid = diesel::insert_into(auction_bids::table)
                        .values(&NewAuctionBid {
                            auction_id,
                            bidder_id,
                            amount: amount.clone(),
                            is_winning: true,
                        })
                        .get_result::<AuctionBid>(conn)
                        .await?;

                    Ok(PlaceBidOutcome::Created {
                        bid,
                        auction,
                        previous_winner,
                    })
                })
            })
            .await
    }

    async fn buy_now(
        &self,
        auction_id: Uuid,
        buyer_id: Uuid,
    ) -> diesel::QueryResult<BuyNowOutcome> {
        self.db
            .run_transaction(move |conn| {
                Box::pin(async move {
                    let auction = auctions::table
                        .find(auction_id)
                        .for_update()
                        .first::<Auction>(conn)
                        .await?;

                    let now = OffsetDateTime::now_utc();
                    if !is_auction_open(&auction, now) {
                        return Ok(BuyNowOutcome::NotAvailable);
                    }

                    let Some(price) = auction.buy_now_price.clone() else {
                        return Ok(BuyNowOutcome::NotAvailable);
                    };

                    diesel::update(auctions::table.find(auction_id))
                        .set((
                            auctions::status.eq(AUCTION_STATUS_CLOSED),
                            auctions::end_at.eq(now),
                        ))
                        .execute(conn)
                        .await?;

                    let order = diesel::insert_into(orders::table)
                        .values(&NewOrder {
                            buyer_id,
                            seller_id: auction.owner_id,
                            subtotal_amount: price.clone(),
                            discount_amount: BigDecimal::from(0),
                            fee_amount: BigDecimal::from(0),
                            total_amount: price.clone(),
                            currency: auction.currency.clone(),
                            status: 1,
                        })
                        .get_result::<Order>(conn)
                        .await?;

                    let order_item = diesel::insert_into(order_items::table)
                        .values(&NewOrderItem {
                            order_id: order.id,
                            auction_id: auction.id,
                            seller_id: auction.owner_id,
                            title_snapshot: auction.title.clone(),
                            unit_amount: price.clone(),
                            quantity: 1,
                            line_total: price.clone(),
                            metadata: serde_json::json!({
                                "auction_id": auction.id,
                                "buy_now": true,
                                "closed_at": now
                                    .format(&time::format_description::well_known::Rfc3339)
                                    .unwrap_or_default(),
                            }),
                        })
                        .get_result::<OrderItem>(conn)
                        .await?;

                    diesel::update(
                        auction_bids::table.filter(auction_bids::auction_id.eq(auction_id)),
                    )
                    .set(auction_bids::is_winning.eq(false))
                    .execute(conn)
                    .await?;

                    diesel::insert_into(auction_bids::table)
                        .values(&NewAuctionBid {
                            auction_id,
                            bidder_id: buyer_id,
                            amount: price.clone(),
                            is_winning: true,
                        })
                        .execute(conn)
                        .await?;

                    Ok(BuyNowOutcome::Created { order, order_item })
                })
            })
            .await
    }

    async fn close_due_auctions(
        &self,
        now: OffsetDateTime,
    ) -> diesel::QueryResult<Vec<ClosedAuction>> {
        self.db
            .run_transaction(move |conn| {
                Box::pin(async move {
                    let due: Vec<(Uuid, Uuid, String)> = auctions::table
                        .filter(auctions::status.eq(AUCTION_STATUS_OPEN))
                        .filter(auctions::end_at.le(now))
                        .select((auctions::id, auctions::owner_id, auctions::title))
                        .load(conn)
                        .await?;

                    let mut closed = Vec::with_capacity(due.len());
                    for (auction_id, owner_id, title) in due {
                        // The row lock serializes this close with a bid that
                        // is committing: the winner is computed on the state
                        // that the close actually persists.
                        let locked = auctions::table
                            .find(auction_id)
                            .for_update()
                            .select((
                                auctions::status,
                                auctions::end_at,
                                auctions::reserve_price,
                                auctions::currency,
                            ))
                            .first::<(i32, OffsetDateTime, Option<BigDecimal>, String)>(conn)
                            .await
                            .optional()?;
                        let Some((status, end_at, reserve_price, currency)) = locked else {
                            continue;
                        };
                        if status != AUCTION_STATUS_OPEN || end_at > now {
                            continue;
                        }

                        let highest = auction_bids::table
                            .filter(auction_bids::auction_id.eq(auction_id))
                            .order((auction_bids::amount.desc(), auction_bids::created_at.desc()))
                            .first::<AuctionBid>(conn)
                            .await
                            .optional()?;

                        // A bid below the reserve does not win the auction.
                        let winner = match (&highest, &reserve_price) {
                            (Some(bid), Some(reserve)) if bid.amount < *reserve => None,
                            (Some(bid), _) => Some(bid),
                            (None, _) => None,
                        };

                        diesel::update(
                            auction_bids::table.filter(auction_bids::auction_id.eq(auction_id)),
                        )
                        .set(auction_bids::is_winning.eq(false))
                        .execute(conn)
                        .await?;

                        if let Some(winner) = winner {
                            diesel::update(auction_bids::table.find(winner.id))
                                .set(auction_bids::is_winning.eq(true))
                                .execute(conn)
                                .await?;
                        }

                        diesel::update(auctions::table.find(auction_id))
                            .set((
                                auctions::status.eq(AUCTION_STATUS_CLOSED),
                                auctions::updated_at.eq(now),
                            ))
                            .execute(conn)
                            .await?;

                        closed.push(ClosedAuction {
                            auction_id,
                            owner_id,
                            title,
                            currency,
                            winner_id: winner.map(|winner| winner.bidder_id),
                            winning_amount: winner.map(|winner| winner.amount.clone()),
                        });
                    }

                    Ok(closed)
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
            .run_transaction(move |conn| {
                Box::pin(async move {
                    let view = diesel::insert_into(auction_views::table)
                        .values(&item)
                        .get_result(conn)
                        .await?;
                    // The denormalized counter the listing reads moves with
                    // the row that justifies it.
                    diesel::update(auctions::table.find(item.auction_id))
                        .set(auctions::view_count.eq(auctions::view_count + 1))
                        .execute(conn)
                        .await?;
                    Ok(view)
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

#[cfg(test)]
mod tests {
    use super::*;
    use time::Duration;

    fn auction(status: i32, start_at: OffsetDateTime, end_at: OffsetDateTime) -> Auction {
        Auction {
            id: Uuid::new_v4(),
            owner_id: Uuid::new_v4(),
            category_id: None,
            title: "Lote".to_string(),
            slug: "lote".to_string(),
            description: None,
            status,
            start_at,
            end_at,
            starting_price: "100.00".parse().unwrap(),
            min_increment: "10.00".parse().unwrap(),
            reserve_price: None,
            buy_now_price: None,
            currency: "BRL".to_string(),
            location_text: None,
            lat: None,
            lng: None,
            is_featured: false,
            view_count: 0,
            created_at: start_at,
            updated_at: start_at,
        }
    }

    fn bid(amount: &str) -> AuctionBid {
        let now = OffsetDateTime::now_utc();
        AuctionBid {
            id: Uuid::new_v4(),
            auction_id: Uuid::new_v4(),
            bidder_id: Uuid::new_v4(),
            amount: amount.parse().unwrap(),
            is_winning: true,
            created_at: now,
            updated_at: now,
        }
    }

    #[test]
    fn an_auction_inside_its_window_is_open() {
        let now = OffsetDateTime::now_utc();
        let auction = auction(
            AUCTION_STATUS_OPEN,
            now - Duration::hours(1),
            now + Duration::hours(1),
        );

        assert!(is_auction_open(&auction, now));
    }

    #[test]
    fn an_auction_outside_its_window_is_closed() {
        let now = OffsetDateTime::now_utc();
        let not_started = auction(
            AUCTION_STATUS_OPEN,
            now + Duration::hours(1),
            now + Duration::hours(2),
        );
        let ended = auction(
            AUCTION_STATUS_OPEN,
            now - Duration::hours(2),
            now - Duration::hours(1),
        );

        assert!(!is_auction_open(&not_started, now));
        assert!(!is_auction_open(&ended, now));
    }

    #[test]
    fn a_closed_auction_is_never_open() {
        let now = OffsetDateTime::now_utc();
        let auction = auction(
            AUCTION_STATUS_CLOSED,
            now - Duration::hours(1),
            now + Duration::hours(1),
        );

        assert!(!is_auction_open(&auction, now));
    }

    #[test]
    fn the_first_bid_opens_at_the_starting_price() {
        let now = OffsetDateTime::now_utc();
        let auction = auction(
            AUCTION_STATUS_OPEN,
            now - Duration::hours(1),
            now + Duration::hours(1),
        );

        assert_eq!(minimum_bid_amount(&auction, None), auction.starting_price);
    }

    #[test]
    fn a_later_bid_must_add_the_minimum_increment() {
        let now = OffsetDateTime::now_utc();
        let auction = auction(
            AUCTION_STATUS_OPEN,
            now - Duration::hours(1),
            now + Duration::hours(1),
        );
        let highest = bid("150.00");

        assert_eq!(
            minimum_bid_amount(&auction, Some(&highest)),
            "160.00".parse::<BigDecimal>().unwrap()
        );
    }
}
