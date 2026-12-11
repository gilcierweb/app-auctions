use std::str::FromStr;

use bigdecimal::BigDecimal;
use diesel::prelude::*;
use diesel::sql_types::{Bool, Text};
use diesel::{PgConnection, dsl::sql};
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

use super::sanitize_seed_text;
use super::schema;

pub type DomainSeedResult<T> = Result<T, Box<dyn std::error::Error + Send + Sync>>;

const SEED_AUCTION_COUNT: usize = 12;
const SEED_CURRENCY: &str = "USD";
const SEED_INVOICE_NUMBER: &str = "SEED-0001";
const SEED_PAYMENT_REFERENCE: &str = "seed-payment-0001";
const SEED_ORDER_KEY: &str = "seed-order-0001";

#[derive(Debug, Clone)]
pub struct SeedAuctionData {
    pub title: String,
    pub slug: String,
    pub description: String,
    pub start_at: OffsetDateTime,
    pub end_at: OffsetDateTime,
    pub starting_price: BigDecimal,
    pub min_increment: BigDecimal,
    pub reserve_price: BigDecimal,
    pub buy_now_price: BigDecimal,
    pub currency: String,
    pub location_text: String,
    pub latitude: Option<BigDecimal>,
    pub longitude: Option<BigDecimal>,
    pub is_featured: bool,
    pub image_url: String,
}

pub fn generate_auction_data(index: usize) -> SeedAuctionData {
    let title = sanitize_seed_text(&faker_rust::commerce::product_name(), "Seed auction", 255);
    let slug = format!("seed-auction-{index:02}");
    let description = sanitize_seed_text(&faker_rust::lorem::paragraph(Some(3)), &title, 1_000);
    let starting_price = BigDecimal::from(faker_rust::number::between(10, 500));
    let min_increment = BigDecimal::from(faker_rust::number::between(1, 10));
    let reserve_price =
        starting_price.clone() + BigDecimal::from(faker_rust::number::between(1, 50));
    let buy_now_price =
        reserve_price.clone() + BigDecimal::from(faker_rust::number::between(1, 100));
    let start_at = OffsetDateTime::now_utc() - Duration::hours(1);
    let end_at = start_at + Duration::days(faker_rust::number::between(1, 14));
    let location_text = sanitize_seed_text(
        &format!(
            "{}, {}",
            faker_rust::address::city(),
            faker_rust::address::country()
        ),
        "Seed location",
        255,
    );
    let latitude = BigDecimal::from_str(&faker_rust::address::latitude()).ok();
    let longitude = BigDecimal::from_str(&faker_rust::address::longitude()).ok();
    let image_url = sanitize_seed_text(
        &faker_rust::avatar::image(Some(&slug), Some("800x600"), Some("png")),
        "https://robohash.org/seed-auction.png?size=800x600",
        500,
    );

    SeedAuctionData {
        title,
        slug,
        description,
        start_at,
        end_at,
        starting_price,
        min_increment,
        reserve_price,
        buy_now_price,
        currency: SEED_CURRENCY.to_string(),
        location_text,
        latitude,
        longitude,
        is_featured: faker_rust::boolean::boolean(),
        image_url,
    }
}

pub fn seed_project_domain(conn: &mut PgConnection, user_ids: &[Uuid]) -> DomainSeedResult<()> {
    if user_ids.is_empty() {
        return Ok(());
    }

    let parent_category_id = ensure_auction_category(
        conn,
        "seed-category-parent",
        &faker_rust::commerce::department(),
        None,
    )?;
    let category_id = ensure_auction_category(
        conn,
        "seed-category-auctions",
        &faker_rust::commerce::department(),
        Some(parent_category_id),
    )?;

    let mut auction_ids = Vec::with_capacity(SEED_AUCTION_COUNT);
    for index in 1..=SEED_AUCTION_COUNT {
        let generated = generate_auction_data(index);
        let owner_id = user_ids[(index - 1) % user_ids.len()];
        let auction_id = ensure_auction(conn, owner_id, Some(category_id), &generated)?;
        ensure_auction_image(conn, auction_id, &generated.image_url)?;

        let bidder_id = user_ids[index % user_ids.len()];
        let bid_amount = generated.starting_price.clone();
        ensure_auction_bid(conn, auction_id, bidder_id, bid_amount)?;

        let related_user_id = user_ids[(index + 1) % user_ids.len()];
        ensure_auction_favorite(conn, related_user_id, auction_id)?;
        ensure_auction_like(conn, related_user_id, auction_id)?;
        ensure_auction_view(conn, auction_id, Some(related_user_id), index)?;

        auction_ids.push(auction_id);
    }

    seed_social(conn, user_ids, &auction_ids)?;
    seed_notifications(conn, user_ids, &auction_ids)?;
    seed_order_and_finance(conn, user_ids, &auction_ids)?;
    seed_encrypted_chat(conn, user_ids)?;
    ensure_user_keys(conn, user_ids)?;

    Ok(())
}

fn ensure_auction_category(
    conn: &mut PgConnection,
    category_slug: &str,
    generated_name: &str,
    category_parent_id: Option<Uuid>,
) -> DomainSeedResult<Uuid> {
    use schema::auction_categories::dsl::*;

    if let Some(existing_id) = auction_categories
        .filter(slug.eq(category_slug))
        .select(id)
        .first::<Uuid>(conn)
        .optional()?
    {
        return Ok(existing_id);
    }

    let generated_name = sanitize_seed_text(generated_name, "Seed category", 120);
    let now = OffsetDateTime::now_utc();
    Ok(diesel::insert_into(auction_categories)
        .values((
            id.eq(Uuid::new_v4()),
            name.eq(generated_name),
            slug.eq(category_slug),
            parent_id.eq(category_parent_id),
            is_active.eq(true),
            created_at.eq(now),
            updated_at.eq(now),
        ))
        .returning(id)
        .get_result(conn)?)
}

fn ensure_auction(
    conn: &mut PgConnection,
    auction_owner_id: Uuid,
    auction_category_id: Option<Uuid>,
    generated: &SeedAuctionData,
) -> DomainSeedResult<Uuid> {
    use schema::auctions::dsl::*;

    if let Some(existing_id) = auctions
        .filter(slug.eq(&generated.slug))
        .select(id)
        .first::<Uuid>(conn)
        .optional()?
    {
        return Ok(existing_id);
    }

    let now = OffsetDateTime::now_utc();
    Ok(diesel::insert_into(auctions)
        .values((
            id.eq(Uuid::new_v4()),
            owner_id.eq(auction_owner_id),
            category_id.eq(auction_category_id),
            title.eq(&generated.title),
            slug.eq(&generated.slug),
            description.eq(Some(&generated.description)),
            status.eq(1_i32),
            start_at.eq(generated.start_at),
            end_at.eq(generated.end_at),
            starting_price.eq(generated.starting_price.clone()),
            min_increment.eq(generated.min_increment.clone()),
            reserve_price.eq(Some(generated.reserve_price.clone())),
            buy_now_price.eq(Some(generated.buy_now_price.clone())),
            currency.eq(&generated.currency),
            location_text.eq(Some(&generated.location_text)),
            lat.eq(generated.latitude.clone()),
            lng.eq(generated.longitude.clone()),
            is_featured.eq(generated.is_featured),
            view_count.eq(1_i64),
            created_at.eq(now),
            updated_at.eq(now),
        ))
        .returning(id)
        .get_result(conn)?)
}

fn ensure_auction_image(
    conn: &mut PgConnection,
    image_auction_id: Uuid,
    generated_url: &str,
) -> DomainSeedResult<()> {
    use schema::auction_images::dsl::*;

    if auction_images
        .filter(auction_id.eq(image_auction_id))
        .filter(sort_order.eq(0_i32))
        .select(id)
        .first::<Uuid>(conn)
        .optional()?
        .is_some()
    {
        return Ok(());
    }

    let now = OffsetDateTime::now_utc();
    diesel::insert_into(auction_images)
        .values((
            id.eq(Uuid::new_v4()),
            auction_id.eq(image_auction_id),
            storage_provider.eq(1_i32),
            url.eq(generated_url),
            sort_order.eq(0_i32),
            is_primary.eq(true),
            created_at.eq(now),
            updated_at.eq(now),
        ))
        .execute(conn)?;
    Ok(())
}

fn ensure_auction_bid(
    conn: &mut PgConnection,
    bid_auction_id: Uuid,
    bid_user_id: Uuid,
    bid_amount: BigDecimal,
) -> DomainSeedResult<()> {
    use schema::auction_bids::dsl::*;

    if auction_bids
        .filter(auction_id.eq(bid_auction_id))
        .select(id)
        .first::<Uuid>(conn)
        .optional()?
        .is_some()
    {
        return Ok(());
    }

    let now = OffsetDateTime::now_utc();
    diesel::insert_into(auction_bids)
        .values((
            id.eq(Uuid::new_v4()),
            auction_id.eq(bid_auction_id),
            bidder_id.eq(bid_user_id),
            amount.eq(bid_amount),
            is_winning.eq(false),
            created_at.eq(now),
            updated_at.eq(now),
        ))
        .execute(conn)?;
    Ok(())
}

fn ensure_auction_favorite(
    conn: &mut PgConnection,
    favorite_user_id: Uuid,
    favorite_auction_id: Uuid,
) -> DomainSeedResult<()> {
    use schema::auction_favorites::dsl::*;

    let now = OffsetDateTime::now_utc();
    diesel::insert_into(auction_favorites)
        .values((
            user_id.eq(favorite_user_id),
            auction_id.eq(favorite_auction_id),
            created_at.eq(now),
        ))
        .on_conflict((user_id, auction_id))
        .do_nothing()
        .execute(conn)?;
    Ok(())
}

fn ensure_auction_like(
    conn: &mut PgConnection,
    like_user_id: Uuid,
    like_auction_id: Uuid,
) -> DomainSeedResult<()> {
    use schema::auction_likes::dsl::*;

    let now = OffsetDateTime::now_utc();
    diesel::insert_into(auction_likes)
        .values((
            user_id.eq(like_user_id),
            auction_id.eq(like_auction_id),
            created_at.eq(now),
        ))
        .on_conflict((user_id, auction_id))
        .do_nothing()
        .execute(conn)?;
    Ok(())
}

fn ensure_auction_view(
    conn: &mut PgConnection,
    view_auction_id: Uuid,
    view_user_id: Option<Uuid>,
    index: usize,
) -> DomainSeedResult<()> {
    use schema::auction_views::dsl::*;

    let view_session_id = format!("seed-session-{index:02}");
    if auction_views
        .filter(session_id.eq(&view_session_id))
        .select(id)
        .first::<Uuid>(conn)
        .optional()?
        .is_some()
    {
        return Ok(());
    }

    let now = OffsetDateTime::now_utc();
    diesel::insert_into(auction_views)
        .values((
            id.eq(Uuid::new_v4()),
            auction_id.eq(view_auction_id),
            user_id.eq(view_user_id),
            session_id.eq(Some(view_session_id)),
            ip_hash.eq(Some(format!("seed-ip-hash-{index:02}"))),
            user_agent.eq(Some(faker_rust::internet::user_agent(None))),
            created_at.eq(now),
        ))
        .execute(conn)?;
    Ok(())
}

fn seed_social(
    conn: &mut PgConnection,
    user_ids: &[Uuid],
    auction_ids: &[Uuid],
) -> DomainSeedResult<()> {
    let now = OffsetDateTime::now_utc();
    for (index, follower_id) in user_ids.iter().copied().enumerate() {
        let followed_id = user_ids[(index + 1) % user_ids.len()];
        diesel::insert_into(schema::user_follows::table)
            .values((
                schema::user_follows::follower_id.eq(follower_id),
                schema::user_follows::followed_id.eq(followed_id),
                schema::user_follows::created_at.eq(now),
            ))
            .on_conflict((
                schema::user_follows::follower_id,
                schema::user_follows::followed_id,
            ))
            .do_nothing()
            .execute(conn)?;
    }

    if user_ids.len() > 1 {
        let blocker_id = user_ids[0];
        let blocked_id = user_ids[1];
        diesel::insert_into(schema::user_blocks::table)
            .values((
                schema::user_blocks::blocker_id.eq(blocker_id),
                schema::user_blocks::blocked_id.eq(blocked_id),
                schema::user_blocks::reason.eq(Some(faker_rust::lorem::sentence(Some(4)))),
                schema::user_blocks::created_at.eq(now),
            ))
            .on_conflict((
                schema::user_blocks::blocker_id,
                schema::user_blocks::blocked_id,
            ))
            .do_nothing()
            .execute(conn)?;
    }

    if let Some(auction_id) = auction_ids.first().copied() {
        let reporter_id = user_ids[user_ids.len() - 1];
        let already_reported = schema::reports::table
            .filter(schema::reports::reporter_id.eq(reporter_id))
            .filter(schema::reports::target_type.eq(1_i32))
            .filter(schema::reports::target_id.eq(auction_id))
            .select(schema::reports::id)
            .first::<Uuid>(conn)
            .optional()?
            .is_some();
        if !already_reported {
            diesel::insert_into(schema::reports::table)
                .values((
                    schema::reports::id.eq(Uuid::new_v4()),
                    schema::reports::reporter_id.eq(reporter_id),
                    schema::reports::target_type.eq(1_i32),
                    schema::reports::target_id.eq(auction_id),
                    schema::reports::reason.eq(sanitize_seed_text(
                        &faker_rust::lorem::sentence(Some(4)),
                        "Seed report",
                        255,
                    )),
                    schema::reports::details.eq(Some(faker_rust::lorem::paragraph(Some(2)))),
                    schema::reports::status.eq(1_i32),
                    schema::reports::resolved_by.eq::<Option<Uuid>>(None),
                    schema::reports::resolved_at.eq::<Option<OffsetDateTime>>(None),
                    schema::reports::created_at.eq(now),
                    schema::reports::updated_at.eq(now),
                ))
                .execute(conn)?;
        }
    }

    Ok(())
}

fn seed_notifications(
    conn: &mut PgConnection,
    user_ids: &[Uuid],
    auction_ids: &[Uuid],
) -> DomainSeedResult<()> {
    let now = OffsetDateTime::now_utc();

    for user_id in user_ids {
        for channel in [1_i32, 2_i32] {
            for event_type in 1_i32..=4_i32 {
                diesel::insert_into(schema::notification_preferences::table)
                    .values((
                        schema::notification_preferences::user_id.eq(*user_id),
                        schema::notification_preferences::channel.eq(channel),
                        schema::notification_preferences::event_type.eq(event_type),
                        schema::notification_preferences::is_enabled
                            .eq(faker_rust::boolean::boolean()),
                        schema::notification_preferences::updated_at.eq(now),
                    ))
                    .on_conflict((
                        schema::notification_preferences::user_id,
                        schema::notification_preferences::channel,
                        schema::notification_preferences::event_type,
                    ))
                    .do_nothing()
                    .execute(conn)?;
            }
        }
    }

    for (index, auction_id) in auction_ids.iter().take(4).enumerate() {
        let user_id = user_ids[index % user_ids.len()];
        let seed_key = format!("seed-notification-{index:02}");
        let payload = serde_json::json!({
            "seed": true,
            "seed_key": seed_key,
            "auction_id": auction_id,
        });
        let payload_seed_key = seed_key.clone();
        let already_seeded = schema::notifications::table
            .filter(schema::notifications::user_id.eq(user_id))
            .filter(sql::<Bool>("payload->>'seed_key' = ").bind::<Text, _>(payload_seed_key))
            .select(schema::notifications::id)
            .first::<Uuid>(conn)
            .optional()?
            .is_some();
        if already_seeded {
            continue;
        }

        let title = sanitize_seed_text(
            &faker_rust::lorem::sentence(Some(5)),
            "Seed notification",
            255,
        );
        let read_at = if index % 2 == 0 { Some(now) } else { None };
        diesel::insert_into(schema::notifications::table)
            .values((
                schema::notifications::id.eq(Uuid::new_v4()),
                schema::notifications::user_id.eq(user_id),
                schema::notifications::notification_type.eq(index as i32 % 4 + 1),
                schema::notifications::title.eq(title),
                schema::notifications::payload.eq(payload),
                schema::notifications::read_at.eq(read_at),
                schema::notifications::created_at.eq(now),
                schema::notifications::updated_at.eq(now),
            ))
            .execute(conn)?;
    }

    Ok(())
}

fn seed_order_and_finance(
    conn: &mut PgConnection,
    user_ids: &[Uuid],
    auction_ids: &[Uuid],
) -> DomainSeedResult<()> {
    for user_id in user_ids {
        insert_wallet(conn, *user_id)?;
    }

    let Some(order_auction_id) = auction_ids.first().copied() else {
        return Ok(());
    };

    if schema::invoices::table
        .filter(schema::invoices::invoice_number.eq(SEED_INVOICE_NUMBER))
        .select(schema::invoices::order_id)
        .first::<Uuid>(conn)
        .optional()?
        .is_some()
    {
        return Ok(());
    }

    let (seller_id, auction_title, starting_price, buy_now_price, order_currency): (
        Uuid,
        String,
        BigDecimal,
        Option<BigDecimal>,
        String,
    ) = schema::auctions::table
        .filter(schema::auctions::id.eq(order_auction_id))
        .select((
            schema::auctions::owner_id,
            schema::auctions::title,
            schema::auctions::starting_price,
            schema::auctions::buy_now_price,
            schema::auctions::currency,
        ))
        .first(conn)?;

    let buyer_id = user_ids
        .iter()
        .copied()
        .find(|candidate| *candidate != seller_id)
        .ok_or_else(|| "a second seed user is required for an order".to_string())?;

    let unit_amount = buy_now_price.unwrap_or(starting_price);
    let subtotal_amount = unit_amount.clone();
    let discount_amount = BigDecimal::from(0);
    let fee_amount = &subtotal_amount * BigDecimal::from(5) / BigDecimal::from(100);
    let total_amount = &subtotal_amount - &discount_amount + &fee_amount;
    let order_id = Uuid::new_v4();
    let now = OffsetDateTime::now_utc();

    diesel::insert_into(schema::orders::table)
        .values((
            schema::orders::id.eq(order_id),
            schema::orders::buyer_id.eq(buyer_id),
            schema::orders::seller_id.eq(seller_id),
            schema::orders::subtotal_amount.eq(subtotal_amount.clone()),
            schema::orders::discount_amount.eq(discount_amount.clone()),
            schema::orders::fee_amount.eq(fee_amount.clone()),
            schema::orders::total_amount.eq(total_amount.clone()),
            schema::orders::currency.eq(order_currency.clone()),
            schema::orders::status.eq(1_i32),
            schema::orders::created_at.eq(now),
            schema::orders::updated_at.eq(now),
        ))
        .execute(conn)?;

    let title_snapshot = sanitize_seed_text(&auction_title, "Seed auction", 255);
    let item = (order_id, title_snapshot, unit_amount, seller_id);
    insert_order_item(conn, order_auction_id, item)?;

    diesel::insert_into(schema::payments::table)
        .values((
            schema::payments::id.eq(Uuid::new_v4()),
            schema::payments::order_id.eq(order_id),
            schema::payments::provider.eq(1_i32),
            schema::payments::provider_ref.eq(SEED_PAYMENT_REFERENCE),
            schema::payments::amount.eq(total_amount),
            schema::payments::currency.eq(order_currency),
            schema::payments::status.eq(1_i32),
            schema::payments::paid_at.eq::<Option<OffsetDateTime>>(None),
            schema::payments::raw_payload.eq(Some(serde_json::json!({
                "seed": true,
                "seed_key": SEED_ORDER_KEY,
                "faker": true,
            }))),
            schema::payments::created_at.eq(now),
            schema::payments::updated_at.eq(now),
        ))
        .execute(conn)?;

    diesel::insert_into(schema::invoices::table)
        .values((
            schema::invoices::id.eq(Uuid::new_v4()),
            schema::invoices::order_id.eq(order_id),
            schema::invoices::invoice_number.eq(SEED_INVOICE_NUMBER),
            schema::invoices::pdf_url.eq::<Option<String>>(None),
            schema::invoices::issued_at.eq(now),
            schema::invoices::created_at.eq(now),
            schema::invoices::updated_at.eq(now),
        ))
        .execute(conn)?;

    diesel::insert_into(schema::commissions::table)
        .values((
            schema::commissions::id.eq(Uuid::new_v4()),
            schema::commissions::order_id.eq(order_id),
            schema::commissions::rate.eq(BigDecimal::from(5)),
            schema::commissions::amount.eq(fee_amount.clone()),
            schema::commissions::created_at.eq(now),
        ))
        .execute(conn)?;

    let wallet_id = schema::wallets::table
        .filter(schema::wallets::user_id.eq(seller_id))
        .select(schema::wallets::id)
        .first::<Uuid>(conn)?;
    diesel::insert_into(schema::wallet_transactions::table)
        .values((
            schema::wallet_transactions::id.eq(Uuid::new_v4()),
            schema::wallet_transactions::wallet_id.eq(wallet_id),
            schema::wallet_transactions::transaction_type.eq(1_i32),
            schema::wallet_transactions::amount.eq(subtotal_amount),
            schema::wallet_transactions::reference_type.eq(Some(1_i32)),
            schema::wallet_transactions::reference_id.eq(Some(order_id)),
            schema::wallet_transactions::metadata.eq(serde_json::json!({
                "seed": true,
                "seed_key": SEED_ORDER_KEY,
            })),
            schema::wallet_transactions::created_at.eq(now),
        ))
        .execute(conn)?;

    let note = sanitize_seed_text(
        &format!(
            "seed-withdrawal-0001 {}",
            faker_rust::lorem::sentence(Some(4))
        ),
        "seed-withdrawal-0001",
        1_000,
    );
    let withdrawal_already_seeded = schema::withdrawals::table
        .filter(schema::withdrawals::user_id.eq(seller_id))
        .filter(schema::withdrawals::wallet_id.eq(wallet_id))
        .filter(schema::withdrawals::notes.like("seed-withdrawal-0001%"))
        .select(schema::withdrawals::id)
        .first::<Uuid>(conn)
        .optional()?
        .is_some();
    if !withdrawal_already_seeded {
        diesel::insert_into(schema::withdrawals::table)
            .values((
                schema::withdrawals::id.eq(Uuid::new_v4()),
                schema::withdrawals::user_id.eq(seller_id),
                schema::withdrawals::wallet_id.eq(wallet_id),
                schema::withdrawals::amount.eq(BigDecimal::from(1)),
                schema::withdrawals::status.eq(1_i32),
                schema::withdrawals::requested_at.eq(now),
                schema::withdrawals::processed_at.eq::<Option<OffsetDateTime>>(None),
                schema::withdrawals::processed_by.eq::<Option<Uuid>>(None),
                schema::withdrawals::notes.eq(Some(note)),
                schema::withdrawals::created_at.eq(now),
                schema::withdrawals::updated_at.eq(now),
            ))
            .execute(conn)?;
    }

    Ok(())
}

fn insert_wallet(conn: &mut PgConnection, user_id: Uuid) -> DomainSeedResult<()> {
    let now = OffsetDateTime::now_utc();
    diesel::insert_into(schema::wallets::table)
        .values((
            schema::wallets::id.eq(Uuid::new_v4()),
            schema::wallets::user_id.eq(user_id),
            schema::wallets::available_balance.eq(BigDecimal::from(0)),
            schema::wallets::pending_balance.eq(BigDecimal::from(0)),
            schema::wallets::currency.eq(SEED_CURRENCY),
            schema::wallets::created_at.eq(now),
            schema::wallets::updated_at.eq(now),
        ))
        .on_conflict(schema::wallets::user_id)
        .do_nothing()
        .execute(conn)?;
    Ok(())
}

fn insert_order_item(
    conn: &mut PgConnection,
    order_auction_id: Uuid,
    item: (Uuid, String, BigDecimal, Uuid),
) -> DomainSeedResult<()> {
    let (order_id, title_snapshot, unit_amount, seller_id) = item;
    let created_at = OffsetDateTime::now_utc();
    let title_snapshot = sanitize_seed_text(&title_snapshot, "Seed auction", 255);
    diesel::insert_into(schema::order_items::table)
        .values((
            schema::order_items::id.eq(Uuid::new_v4()),
            schema::order_items::order_id.eq(order_id),
            schema::order_items::auction_id.eq(order_auction_id),
            schema::order_items::seller_id.eq(seller_id),
            schema::order_items::title_snapshot.eq(title_snapshot),
            schema::order_items::unit_amount.eq(unit_amount.clone()),
            schema::order_items::quantity.eq(1_i32),
            schema::order_items::line_total.eq(unit_amount),
            schema::order_items::metadata.eq(serde_json::json!({
                "seed": true,
                "seed_key": SEED_ORDER_KEY,
                "faker": true,
            })),
            schema::order_items::created_at.eq(created_at),
        ))
        .execute(conn)?;
    Ok(())
}

fn seed_encrypted_chat(conn: &mut PgConnection, user_ids: &[Uuid]) -> DomainSeedResult<()> {
    if user_ids.is_empty() {
        return Ok(());
    }

    let created_by = user_ids[0];
    let other_user = user_ids
        .iter()
        .copied()
        .find(|candidate| *candidate != created_by);
    let conversation_seed_key = "seed-conversation-0001";
    let generated_avatar =
        faker_rust::avatar::image(Some(conversation_seed_key), Some("300x300"), Some("png"));

    let conversation_id = if let Some(existing_id) = schema::conversations::table
        .filter(schema::conversations::avatar_url.eq(Some(generated_avatar.clone())))
        .select(schema::conversations::id)
        .first::<Uuid>(conn)
        .optional()?
    {
        existing_id
    } else {
        let now = OffsetDateTime::now_utc();
        let inserted_id = Uuid::new_v4();
        diesel::insert_into(schema::conversations::table)
            .values((
                schema::conversations::id.eq(inserted_id),
                schema::conversations::conversation_type.eq(1_i32),
                schema::conversations::name_enc.eq::<Option<Vec<u8>>>(None),
                schema::conversations::avatar_url.eq(Some(generated_avatar)),
                schema::conversations::created_by.eq(created_by),
                schema::conversations::created_at.eq(now),
                schema::conversations::updated_at.eq(now),
            ))
            .execute(conn)?;
        inserted_id
    };

    let now = OffsetDateTime::now_utc();
    diesel::insert_into(schema::conversation_members::table)
        .values((
            schema::conversation_members::conversation_id.eq(conversation_id),
            schema::conversation_members::user_id.eq(created_by),
            schema::conversation_members::role.eq(1_i32),
            schema::conversation_members::joined_at.eq(now),
            schema::conversation_members::last_read_at.eq(Some(now)),
            schema::conversation_members::created_at.eq(now),
            schema::conversation_members::updated_at.eq(now),
        ))
        .on_conflict((
            schema::conversation_members::conversation_id,
            schema::conversation_members::user_id,
        ))
        .do_nothing()
        .execute(conn)?;

    if let Some(other_user_id) = other_user {
        diesel::insert_into(schema::conversation_members::table)
            .values((
                schema::conversation_members::conversation_id.eq(conversation_id),
                schema::conversation_members::user_id.eq(other_user_id),
                schema::conversation_members::role.eq(3_i32),
                schema::conversation_members::joined_at.eq(now),
                schema::conversation_members::last_read_at.eq::<Option<OffsetDateTime>>(None),
                schema::conversation_members::created_at.eq(now),
                schema::conversation_members::updated_at.eq(now),
            ))
            .on_conflict((
                schema::conversation_members::conversation_id,
                schema::conversation_members::user_id,
            ))
            .do_nothing()
            .execute(conn)?;

        let message_id = Uuid::from_u128(20_001);
        let message_already_seeded = schema::messages::table
            .find(message_id)
            .select(schema::messages::id)
            .first::<Uuid>(conn)
            .optional()?
            .is_some();
        if !message_already_seeded {
            let mut ciphertext = vec![0_u8; 48];
            let mut iv_bytes = [0_u8; 12];
            let mut random = rand::thread_rng();
            rand::RngCore::fill_bytes(&mut random, &mut ciphertext);
            rand::RngCore::fill_bytes(&mut random, &mut iv_bytes);
            let iv = base64::Engine::encode(&base64::engine::general_purpose::STANDARD, iv_bytes);

            diesel::insert_into(schema::messages::table)
                .values((
                    schema::messages::id.eq(message_id),
                    schema::messages::conversation_id.eq(conversation_id),
                    schema::messages::sender_id.eq(created_by),
                    schema::messages::ciphertext.eq(ciphertext),
                    schema::messages::iv.eq(iv),
                    schema::messages::message_type.eq(1_i32),
                    schema::messages::reply_to_id.eq::<Option<Uuid>>(None),
                    schema::messages::created_at.eq(now),
                    schema::messages::updated_at.eq(now),
                    schema::messages::deleted_at.eq::<Option<OffsetDateTime>>(None),
                ))
                .execute(conn)?;

            diesel::insert_into(schema::message_receipts::table)
                .values((
                    schema::message_receipts::message_id.eq(message_id),
                    schema::message_receipts::user_id.eq(other_user_id),
                    schema::message_receipts::status.eq(2_i32),
                    schema::message_receipts::delivered_at.eq(Some(now)),
                    schema::message_receipts::read_at.eq(Some(now)),
                    schema::message_receipts::created_at.eq(now),
                    schema::message_receipts::updated_at.eq(now),
                ))
                .on_conflict((
                    schema::message_receipts::message_id,
                    schema::message_receipts::user_id,
                ))
                .do_nothing()
                .execute(conn)?;
        }
    }

    Ok(())
}

fn ensure_user_keys(conn: &mut PgConnection, user_ids: &[Uuid]) -> DomainSeedResult<()> {
    let now = OffsetDateTime::now_utc();
    for user_id in user_ids {
        for key_type in [1_i32, 2_i32, 3_i32] {
            let already_seeded = schema::user_keys::table
                .filter(schema::user_keys::user_id.eq(*user_id))
                .filter(schema::user_keys::key_type.eq(key_type))
                .select(schema::user_keys::id)
                .first::<Uuid>(conn)
                .optional()?
                .is_some();
            if already_seeded {
                continue;
            }

            let mut public_key_bytes = vec![0_u8; 32];
            let mut random = rand::thread_rng();
            rand::RngCore::fill_bytes(&mut random, &mut public_key_bytes);
            let public_key = base64::Engine::encode(
                &base64::engine::general_purpose::STANDARD,
                public_key_bytes,
            );
            let signature = if key_type == 2 {
                let mut signature_bytes = vec![0_u8; 64];
                rand::RngCore::fill_bytes(&mut random, &mut signature_bytes);
                Some(base64::Engine::encode(
                    &base64::engine::general_purpose::STANDARD,
                    signature_bytes,
                ))
            } else {
                None
            };

            diesel::insert_into(schema::user_keys::table)
                .values((
                    schema::user_keys::id.eq(Uuid::new_v4()),
                    schema::user_keys::user_id.eq(*user_id),
                    schema::user_keys::key_type.eq(key_type),
                    schema::user_keys::public_key.eq(public_key),
                    schema::user_keys::signature.eq(signature),
                    schema::user_keys::created_at.eq(now),
                    schema::user_keys::updated_at.eq(now),
                    schema::user_keys::expires_at.eq::<Option<OffsetDateTime>>(None),
                    schema::user_keys::used_at.eq::<Option<OffsetDateTime>>(None),
                ))
                .execute(conn)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_auctions_satisfy_schema_and_domain_constraints() {
        for index in 1..=20 {
            let auction = generate_auction_data(index);

            assert!(!auction.title.trim().is_empty());
            assert!(auction.title.chars().count() <= 255);
            assert!(!auction.slug.trim().is_empty());
            assert!(auction.slug.chars().count() <= 255);
            assert!(!auction.description.trim().is_empty());
            assert!(auction.end_at > auction.start_at);
            assert!(auction.starting_price >= 0);
            assert!(auction.min_increment > 0);
            assert!(auction.reserve_price >= auction.starting_price);
            assert!(auction.buy_now_price >= auction.starting_price);
            assert!(auction.buy_now_price >= auction.reserve_price);
            assert!(auction.currency.chars().count() == 3);

            if let Some(latitude) = auction.latitude {
                assert!(latitude >= -90);
                assert!(latitude <= 90);
            }
            if let Some(longitude) = auction.longitude {
                assert!(longitude >= -180);
                assert!(longitude <= 180);
            }
        }
    }
}
