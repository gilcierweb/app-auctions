use diesel::{ExpressionMethods, OptionalExtension, QueryDsl, RunQueryDsl};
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
};
use crate::repositories::base::BaseRepo;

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
