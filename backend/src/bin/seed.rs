#[path = "../auth/mod.rs"]
mod auth;
#[path = "../db/schema.rs"]
mod schema;
#[path = "../utils/mod.rs"]
mod utils;

use std::collections::HashMap;
use std::str::FromStr;

use auth::password::password_hash;
use bigdecimal::BigDecimal;
use chrono::{Duration, Utc};
use diesel::prelude::*;
use diesel::{Connection, OptionalExtension, PgConnection};
use faker_rust;
use rand::seq::SliceRandom;
use rand::Rng;
use serde_json::json;
use uuid::Uuid;
use schema::{
    auction_bids, auction_categories, auction_favorites, auction_images, auction_likes,
    auction_views, auctions, conversation_members, conversations, message_receipts, messages,
    profiles, roles, user_keys, user_roles, users,
};

#[derive(Debug, Clone)]
struct SeededUser {
    id: Uuid,
    email: String,
    role: String,
}

#[derive(Debug, Clone)]
struct SeedMessage {
    id: Uuid,
    conversation_id: Uuid,
    sender_email: &'static str,
    body: &'static str,
    iv: &'static str,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    let database_url = std::env::var("DATABASE_URL")?;
    let mut conn = PgConnection::establish(&database_url)?;

    conn.transaction::<_, diesel::result::Error, _>(|conn| {
        let role_ids = seed_roles(conn)?;
        let seeded_users = seed_users(conn)?;
        seed_profiles(conn, &seeded_users)?;
        seed_user_roles(conn, &seeded_users, &role_ids)?;
        seed_user_keys(conn, &seeded_users)?;

        // Seed auction system
        let category_ids = seed_auction_categories(conn)?;
        let auction_ids = seed_auctions(conn, &seeded_users, &category_ids)?;
        seed_auction_images(conn, &auction_ids)?;
        seed_auction_bids(conn, &auction_ids, &seeded_users)?;
        seed_auction_favorites(conn, &auction_ids, &seeded_users)?;
        seed_auction_likes(conn, &auction_ids, &seeded_users)?;
        seed_auction_views(conn, &auction_ids, &seeded_users)?;

        let conv_ids = seed_conversations(conn, &seeded_users)?;
        seed_conversation_members(conn, &seeded_users, &conv_ids)?;
        seed_messages(conn, &seeded_users, &conv_ids)?;
        seed_message_receipts(conn, &seeded_users)?;

        Ok(())
    })?;

    println!("\n✅ Seed completed successfully!");
    println!("\n📊 Summary:");
    println!("  - 6 test users (password: password )");
    println!("  - 6 auction categories");
    println!("  - 100 auctions with images, bids, favorites, likes, and views");
    println!("\n🔑 Test Accounts:");
    for user in TEST_USERS {
        println!("  - {} ({})", user.email, user.role);
    }

    Ok(())
}

fn seed_roles(conn: &mut PgConnection) -> QueryResult<HashMap<String, Uuid>> {
    let now = Utc::now();
    let mut role_ids = HashMap::new();

    for role_name in ["admin", "moderator", "seller", "bidder"] {
        let existing = roles::table
            .filter(roles::name.eq(role_name))
            .filter(roles::resource_type.is_null())
            .filter(roles::resource_id.is_null())
            .select(roles::id)
            .first::<Uuid>(conn)
            .optional()?;

        let role_id = if let Some(id) = existing {
            id
        } else {
            let id = Uuid::new_v4();
            diesel::insert_into(roles::table)
                .values((
                    roles::id.eq(id),
                    roles::name.eq(role_name),
                    roles::resource_type.eq(None::<String>),
                    roles::resource_id.eq(None::<Uuid>),
                    roles::created_at.eq(now),
                    roles::updated_at.eq(now),
                ))
                .execute(conn)?;
            id
        };

        role_ids.insert(role_name.to_string(), role_id);
    }

    Ok(role_ids)
}

fn seed_users(conn: &mut PgConnection) -> QueryResult<Vec<SeededUser>> {
    let now = Utc::now();
    let mut seeded = Vec::with_capacity(TEST_USERS.len());

    for spec in TEST_USERS {
        let wanted_id = Uuid::parse_str(spec.id).expect("Invalid user UUID in TEST_USERS");

        let existing = users::table
            .filter(users::email.eq(spec.email))
            .select(users::id)
            .first::<Uuid>(conn)
            .optional()?;

        let user_id = if let Some(existing_id) = existing {
            existing_id
        } else {
            let hash = password_hash(spec.password.to_string());
            diesel::insert_into(users::table)
                .values((
                    users::id.eq(wanted_id),
                    users::email.eq(spec.email),
                    users::password_hash.eq(hash),
                    users::sign_in_count.eq(0),
                    users::failed_attempts.eq(0),
                    users::totp_enabled.eq(false),
                    users::confirmed_at.eq(Some(now)),
                    users::created_at.eq(now),
                    users::updated_at.eq(now),
                ))
                .execute(conn)?;
            wanted_id
        };

        seeded.push(SeededUser {
            id: user_id,
            email: spec.email.to_string(),
            role: spec.role.to_string(),
        });
    }

    Ok(seeded)
}

fn seed_profiles(conn: &mut PgConnection, users_seeded: &[SeededUser]) -> QueryResult<()> {
    for seeded in users_seeded {
        let spec = user_spec_by_email(&seeded.email);

        diesel::insert_into(profiles::table)
            .values((
                profiles::id.eq(Uuid::new_v4()),
                profiles::user_id.eq(seeded.id),
                profiles::first_name_enc.eq(Some(spec.first_name.as_bytes().to_vec())),
                profiles::last_name_enc.eq(Some(spec.last_name.as_bytes().to_vec())),
                profiles::phone_enc.eq(None::<Vec<u8>>),
                profiles::nickname.eq(Some(spec.nickname.to_string())),
                profiles::bio.eq(Some(spec.bio.to_string())),
                profiles::birthday.eq(None::<chrono::NaiveDate>),
                profiles::avatar_url.eq(None::<String>),
                profiles::status.eq(true),
                profiles::social_network.eq(json!({
                    "github": spec.github,
                    "x": spec.x,
                })),
            ))
            .on_conflict(profiles::user_id)
            .do_nothing()
            .execute(conn)?;
    }

    Ok(())
}

fn seed_user_roles(
    conn: &mut PgConnection,
    users_seeded: &[SeededUser],
    role_ids: &HashMap<String, Uuid>,
) -> QueryResult<()> {
    for seeded in users_seeded {
        if let Some(role_id) = role_ids.get(&seeded.role) {
            diesel::insert_into(user_roles::table)
                .values((
                    user_roles::user_id.eq(seeded.id),
                    user_roles::role_id.eq(*role_id),
                ))
                .on_conflict_do_nothing()
                .execute(conn)?;
        }
    }

    Ok(())
}

fn seed_user_keys(conn: &mut PgConnection, users_seeded: &[SeededUser]) -> QueryResult<()> {
    let now = Utc::now();

    for seeded in users_seeded {
        for key_type in [1, 2, 3] {
            let exists = user_keys::table
                .filter(user_keys::user_id.eq(seeded.id))
                .filter(user_keys::key_type.eq(key_type))
                .select(user_keys::id)
                .first::<Uuid>(conn)
                .optional()?;

            if exists.is_none() {
                let key_payload = format!("seed-{}-key-type-{}", seeded.email, key_type);
                diesel::insert_into(user_keys::table)
                    .values((
                        user_keys::id.eq(Uuid::new_v4()),
                        user_keys::user_id.eq(seeded.id),
                        user_keys::key_type.eq(key_type),
                        user_keys::public_key.eq(key_payload),
                        user_keys::signature.eq(None::<String>),
                        user_keys::created_at.eq(now),
                        user_keys::updated_at.eq(now),
                        user_keys::expires_at.eq(None::<chrono::DateTime<Utc>>),
                        user_keys::used_at.eq(None::<chrono::DateTime<Utc>>),
                    ))
                    .execute(conn)?;
            }
        }
    }

    Ok(())
}

// ============================================================================
// AUCTION SYSTEM SEED
// ============================================================================

fn seed_auction_categories(conn: &mut PgConnection) -> QueryResult<Vec<Uuid>> {
    let now = Utc::now();
    let categories = vec![
        ("Carros", "carros"),
        ("Motos", "motos"),
        ("Caminhões", "caminhoes"),
        ("Máquinas Agrícolas", "maquinas-agricolas"),
        ("Veículos de Luxo", "veiculos-luxo"),
        ("Clássicos e Antigos", "classicos-antigos"),
    ];

    let mut category_ids = Vec::new();

    for (name, slug) in categories {
        let existing = auction_categories::table
            .filter(auction_categories::slug.eq(slug))
            .select(auction_categories::id)
            .first::<Uuid>(conn)
            .optional()?;

        let id = if let Some(id) = existing {
            id
        } else {
            let id = Uuid::new_v4();
            diesel::insert_into(auction_categories::table)
                .values((
                    auction_categories::id.eq(id),
                    auction_categories::name.eq(name),
                    auction_categories::slug.eq(slug),
                    auction_categories::parent_id.eq(None::<Uuid>),
                    auction_categories::is_active.eq(true),
                    auction_categories::created_at.eq(now),
                    auction_categories::updated_at.eq(now),
                ))
                .execute(conn)?;
            id
        };
        category_ids.push(id);
    }

    Ok(category_ids)
}

fn seed_auctions(
    conn: &mut PgConnection,
    users: &[SeededUser],
    categories: &[Uuid],
) -> QueryResult<Vec<Uuid>> {
    let now = Utc::now();
    let mut rng = rand::thread_rng();

    // Vehicle makes and models for realistic titles
    let vehicle_makes = vec![
        "Toyota", "Honda", "Ford", "Chevrolet", "Volkswagen", "Fiat", "BMW", "Mercedes-Benz",
        "Audi", "Renault", "Hyundai", "Kia", "Nissan", "Mitsubishi", "Peugeot", "Citroën",
        "Jeep", "Land Rover", "Porsche", "Ferrari", "Lamborghini", "McLaren", "Maserati",
        "Harley-Davidson", "Yamaha", "Honda", "Kawasaki", "Suzuki", "Ducati", "BMW Motorrad",
        "Scania", "Volvo", "Mercedes-Benz", "MAN", "Iveco",
    ];

    let vehicle_models = vec![
        "Corolla", "Civic", "Mustang", "Camaro", "Golf", "Uno", "Série 3", "Classe C",
        "A4", "Clio", "HB20", "Cerato", "Sentra", "Lancer", "208", "C4",
        "Wrangler", "Defender", "911", "488 GTB", "Huracán", "720S", "Levante",
        "Fat Boy", "MT-07", "CB 500", "Ninja 300", "GSX-R", "Panigale", "R 1250 GS",
        "R 450", "FH 460", "Actros", "TGX", "Stralis",
    ];

    let cities = vec![
        ("São Paulo", "SP", -23.5505, -46.6333),
        ("Rio de Janeiro", "RJ", -22.9068, -43.1729),
        ("Belo Horizonte", "MG", -19.9167, -43.9345),
        ("Curitiba", "PR", -25.4284, -49.2733),
        ("Porto Alegre", "RS", -30.0346, -51.2177),
        ("Salvador", "BA", -12.9714, -38.5014),
        ("Recife", "PE", -8.0476, -34.8770),
        ("Fortaleza", "CE", -3.7319, -38.5267),
        ("Brasília", "DF", -15.7975, -47.8919),
        ("Goiânia", "GO", -16.6869, -49.2648),
        ("Manaus", "AM", -3.1190, -60.0217),
        ("Belém", "PA", -1.4558, -48.4902),
        ("Florianópolis", "SC", -27.5954, -48.5480),
        ("Vitória", "ES", -20.3155, -40.3128),
        ("Campinas", "SP", -22.9064, -47.0616),
    ];

    let mut auction_ids = Vec::new();

    for i in 0..100 {
        let make = vehicle_makes.choose(&mut rng).unwrap();
        let model = vehicle_models.choose(&mut rng).unwrap();
        let year = rng.gen_range(2015..2025);
        let title = format!("{} {} {} - {} km", make, model, year, rng.gen_range(1000..150000));

        // Use faker_rust::lorem for description
        let description = format!(
            "{} {} {}",
            faker_rust::lorem::sentence(None),
            faker_rust::lorem::sentence(None),
            faker_rust::lorem::sentence(None)
        );

        let category_id = categories.choose(&mut rng).copied();
        let owner_id = users.choose(&mut rng).unwrap().id;

        let starting_price = BigDecimal::from(rng.gen_range(10000..500000));
        let min_increment = BigDecimal::from(rng.gen_range(100..5000));
        let reserve_price = if rng.gen_bool(0.6) {
            Some(&starting_price * BigDecimal::from(2))
        } else {
            None
        };
        let buy_now_price = if rng.gen_bool(0.4) {
            Some(&starting_price * BigDecimal::from(3))
        } else {
            None
        };

        // Random dates: some open, some closed, some future
        let days_offset = rng.gen_range(-30..30);
        let start_at = now + Duration::days(days_offset);
        let end_at = start_at + Duration::days(rng.gen_range(3..14));

        // Determine status based on dates
        let status = if now < start_at {
            0 // Pending
        } else if now > end_at {
            2 // Closed
        } else {
            1 // Open
        };

        let city = cities.choose(&mut rng).unwrap();
        let location_text = format!("{}, {}", city.0, city.1);
        // Convert coordinates to BigDecimal via string (no direct float conversion)
        let lat_str = format!("{:.6}", city.2 + rng.gen_range(-0.05..0.05));
        let lng_str = format!("{:.6}", city.3 + rng.gen_range(-0.05..0.05));
        let lat = BigDecimal::from_str(&lat_str).unwrap();
        let lng = BigDecimal::from_str(&lng_str).unwrap();

        let id = Uuid::new_v4();
        
        // Generate slug from title
        let slug = utils::parameterize(&title);
        diesel::insert_into(auctions::table)
            .values((
                auctions::id.eq(id),
                auctions::owner_id.eq(owner_id),
                auctions::category_id.eq(category_id),
                auctions::title.eq(&title),
                auctions::slug.eq(&slug),
                auctions::description.eq(Some(&description)),
                auctions::status.eq(status),
                auctions::start_at.eq(start_at),
                auctions::end_at.eq(end_at),
                auctions::starting_price.eq(&starting_price),
                auctions::min_increment.eq(&min_increment),
                auctions::reserve_price.eq(reserve_price.as_ref()),
                auctions::buy_now_price.eq(buy_now_price.as_ref()),
                auctions::currency.eq("BRL"),
                auctions::location_text.eq(Some(&location_text)),
                auctions::lat.eq(Some(&lat)),
                auctions::lng.eq(Some(&lng)),
                auctions::is_featured.eq(rng.gen_bool(0.1)),
                auctions::view_count.eq(rng.gen_range(0..500i64)),
                auctions::created_at.eq(now),
                auctions::updated_at.eq(now),
            ))
            .execute(conn)?;

        auction_ids.push(id);

        if (i + 1) % 20 == 0 {
            println!("  ✅ Created {} auctions...", i + 1);
        }
    }

    Ok(auction_ids)
}

fn seed_auction_images(conn: &mut PgConnection, auctions: &[Uuid]) -> QueryResult<()> {
    let now = Utc::now();
    let mut rng = rand::thread_rng();

    // Unsplash car/motorcycle images
    let image_urls = vec![
        "https://images.unsplash.com/photo-1549317661-bd32c8ce0db2?w=800",
        "https://images.unsplash.com/photo-1552519507-da3b1421c357?w=800",
        "https://images.unsplash.com/photo-1494976388531-d1058494cdd8?w=800",
        "https://images.unsplash.com/photo-1503376780353-7e6692767b70?w=800",
        "https://images.unsplash.com/photo-1542282088-fe8426682b8f?w=800",
        "https://images.unsplash.com/photo-1555215695-3004980ad54e?w=800",
        "https://images.unsplash.com/photo-1492144534655-ae79c964c9d7?w=800",
        "https://images.unsplash.com/photo-1502877338535-766e1452684a?w=800",
        "https://images.unsplash.com/photo-1526721940322-10fb6e3ae94a?w=800",
        "https://images.unsplash.com/photo-1583121274602-3e2820c69888?w=800",
        "https://images.unsplash.com/photo-1568772585407-9361f9bf3a87?w=800",
        "https://images.unsplash.com/photo-1517649763962-0c623066013b?w=800",
    ];

    for auction_id in auctions {
        let num_images = rng.gen_range(1..=5);
        for i in 0..num_images {
            let url = image_urls.choose(&mut rng).unwrap();
            diesel::insert_into(auction_images::table)
                .values((
                    auction_images::id.eq(Uuid::new_v4()),
                    auction_images::auction_id.eq(*auction_id),
                    auction_images::storage_provider.eq(1), // 1 = external URL
                    auction_images::url.eq(*url),
                    auction_images::sort_order.eq(i as i32),
                    auction_images::is_primary.eq(i == 0),
                    auction_images::created_at.eq(now),
                    auction_images::updated_at.eq(now),
                ))
                .execute(conn)?;
        }
    }

    println!("  ✅ Created {} image sets", auctions.len());
    Ok(())
}

fn seed_auction_bids(
    conn: &mut PgConnection,
    auctions: &[Uuid],
    users: &[SeededUser],
) -> QueryResult<()> {
    let now = Utc::now();
    let mut rng = rand::thread_rng();

    for auction_id in auctions {
        // 30% chance of having bids
        if !rng.gen_bool(0.3) {
            continue;
        }

        let num_bids = rng.gen_range(1..=10);
        let base_amount = rng.gen_range(10000..200000);

        for i in 0..num_bids {
            let bidder_id = users.choose(&mut rng).unwrap().id;
            let amount = BigDecimal::from(base_amount + (i * rng.gen_range(500..2000)));
            let is_winning = i == num_bids - 1;
            let created_at = now - Duration::hours(rng.gen_range(1..48));

            diesel::insert_into(auction_bids::table)
                .values((
                    auction_bids::id.eq(Uuid::new_v4()),
                    auction_bids::auction_id.eq(*auction_id),
                    auction_bids::bidder_id.eq(bidder_id),
                    auction_bids::amount.eq(&amount),
                    auction_bids::is_winning.eq(is_winning),
                    auction_bids::created_at.eq(created_at),
                    auction_bids::updated_at.eq(created_at),
                ))
                .execute(conn)?;
        }
    }

    println!("  ✅ Created bids for auctions");
    Ok(())
}

fn seed_auction_favorites(
    conn: &mut PgConnection,
    auctions: &[Uuid],
    users: &[SeededUser],
) -> QueryResult<()> {
    let now = Utc::now();
    let mut rng = rand::thread_rng();

    for user in users {
        // Each user favorites 5-15 random auctions
        let num_favorites = rng.gen_range(5..=15);
        let favorites: Vec<_> = auctions
            .choose_multiple(&mut rng, num_favorites)
            .copied()
            .collect();

        for auction_id in favorites {
            diesel::insert_into(auction_favorites::table)
                .values((
                    auction_favorites::user_id.eq(user.id),
                    auction_favorites::auction_id.eq(auction_id),
                    auction_favorites::created_at.eq(now),
                ))
                .on_conflict_do_nothing()
                .execute(conn)?;
        }
    }

    println!("  ✅ Created favorites");
    Ok(())
}

fn seed_auction_likes(
    conn: &mut PgConnection,
    auctions: &[Uuid],
    users: &[SeededUser],
) -> QueryResult<()> {
    let now = Utc::now();
    let mut rng = rand::thread_rng();

    for user in users {
        // Each user likes 3-20 random auctions
        let num_likes = rng.gen_range(3..=20);
        let likes: Vec<_> = auctions
            .choose_multiple(&mut rng, num_likes)
            .copied()
            .collect();

        for auction_id in likes {
            diesel::insert_into(auction_likes::table)
                .values((
                    auction_likes::user_id.eq(user.id),
                    auction_likes::auction_id.eq(auction_id),
                    auction_likes::created_at.eq(now),
                ))
                .on_conflict_do_nothing()
                .execute(conn)?;
        }
    }

    println!("  ✅ Created likes");
    Ok(())
}

fn seed_auction_views(
    conn: &mut PgConnection,
    auctions: &[Uuid],
    users: &[SeededUser],
) -> QueryResult<()> {
    let now = Utc::now();
    let mut rng = rand::thread_rng();

    for auction_id in auctions {
        // Each auction gets 1-50 view records
        let num_views = rng.gen_range(1..=50);

        for _ in 0..num_views {
            let user_id = if rng.gen_bool(0.7) {
                Some(users.choose(&mut rng).unwrap().id)
            } else {
                None
            };

            let created_at = now - Duration::hours(rng.gen_range(1..72));

            diesel::insert_into(auction_views::table)
                .values((
                    auction_views::id.eq(Uuid::new_v4()),
                    auction_views::auction_id.eq(*auction_id),
                    auction_views::user_id.eq(user_id),
                    auction_views::session_id.eq(None::<String>),
                    auction_views::ip_hash.eq(None::<String>),
                    auction_views::user_agent.eq(None::<String>),
                    auction_views::created_at.eq(created_at),
                ))
                .execute(conn)?;
        }
    }

    println!("  ✅ Created view records");
    Ok(())
}

// ============================================================================
// CHAT SYSTEM SEED
// ============================================================================

fn seed_conversations(
    conn: &mut PgConnection,
    users_seeded: &[SeededUser],
) -> QueryResult<HashMap<&'static str, Uuid>> {
    let now = Utc::now();
    let id_by_email = user_map(users_seeded);

    let convs = [
        (
            "admin_bob",
            "56b1b77f-2aa6-4172-bf2d-c42ba5d0eb3e",
            1,
            "admin@admin.com",
            None::<Vec<u8>>,
        ),
        (
            "admin_alice",
            "7b60e804-6ca3-444c-a471-0c57b55decb5",
            1,
            "seller@seller.com",
            None::<Vec<u8>>,
        ),
        (
            "team_room",
            "179794b8-0679-4e51-b976-ccba427a16c7",
            2,
            "moderator@moderator.com",
            Some(b"core-team".to_vec()),
        ),
    ];

    let mut map = HashMap::new();

    for (label, conv_id_str, conv_type, owner_email, name_enc) in convs {
        let conv_id = Uuid::parse_str(conv_id_str).expect("Invalid conversation UUID");
        let owner_id = *id_by_email.get(owner_email).expect("Owner user not seeded");

        diesel::insert_into(conversations::table)
            .values((
                conversations::id.eq(conv_id),
                conversations::conversation_type.eq(conv_type),
                conversations::name_enc.eq(name_enc.clone()),
                conversations::avatar_url.eq(None::<String>),
                conversations::created_by.eq(owner_id),
                conversations::created_at.eq(now),
                conversations::updated_at.eq(now),
            ))
            .on_conflict(conversations::id)
            .do_nothing()
            .execute(conn)?;

        map.insert(label, conv_id);
    }

    Ok(map)
}

fn seed_conversation_members(
    conn: &mut PgConnection,
    users_seeded: &[SeededUser],
    conv_ids: &HashMap<&'static str, Uuid>,
) -> QueryResult<()> {
    let now = Utc::now();
    let id_by_email = user_map(users_seeded);

    let members = [
        ("admin_bob", "admin@admin.com", 1),
        ("admin_bob", "seller@seller.com", 3),
        ("admin_alice", "admin@admin.com", 1),
        ("admin_alice", "bidder@bidder.com", 3),
        ("team_room", "admin@admin.com", 1),
        ("team_room", "seller@seller.com", 2),
        ("team_room", "bidder@bidder.com", 3),
        ("team_room", "carol@bidder.com", 3),
        ("team_room", "moderator@moderator.com", 3),
        ("team_room", "eve@bidder.com", 3),
    ];

    for (room_label, email, member_role) in members {
        let conversation_id = *conv_ids
            .get(room_label)
            .expect("Conversation missing in map");
        let user_id = *id_by_email.get(email).expect("User missing in map");

        diesel::insert_into(conversation_members::table)
            .values((
                conversation_members::conversation_id.eq(conversation_id),
                conversation_members::user_id.eq(user_id),
                conversation_members::role.eq(member_role),
                conversation_members::joined_at.eq(now),
                conversation_members::last_read_at.eq(None::<chrono::DateTime<Utc>>),
                conversation_members::created_at.eq(now),
                conversation_members::updated_at.eq(now),
            ))
            .on_conflict_do_nothing()
            .execute(conn)?;
    }

    Ok(())
}

fn seed_messages(
    conn: &mut PgConnection,
    users_seeded: &[SeededUser],
    conv_ids: &HashMap<&'static str, Uuid>,
) -> QueryResult<()> {
    let now = Utc::now();
    let id_by_email = user_map(users_seeded);

    let items = [
        SeedMessage {
            id: Uuid::parse_str("1f9d9bae-40c2-425c-9190-a6b23fba4a54").expect("invalid uuid"),
            conversation_id: *conv_ids.get("admin_bob").expect("missing conv"),
            sender_email: "admin@admin.com",
            body: "seed: hello seller",
            iv: "Wq1gNyk0yFiiaUQM",
        },
        SeedMessage {
            id: Uuid::parse_str("e940035d-d5b5-4904-9884-c730f4a1c3b1").expect("invalid uuid"),
            conversation_id: *conv_ids.get("admin_bob").expect("missing conv"),
            sender_email: "seller@seller.com",
            body: "seed: hi admin",
            iv: "HETN0K7nVdroZMkY",
        },
        SeedMessage {
            id: Uuid::parse_str("69cf4fe4-b9b7-4590-b506-118cc28fb51d").expect("invalid uuid"),
            conversation_id: *conv_ids.get("team_room").expect("missing conv"),
            sender_email: "carol@bidder.com",
            body: "seed: team sync at 10",
            iv: "lA2d4D6xN8qQ7mYu",
        },
    ];

    for (index, item) in items.iter().enumerate() {
        let sender_id = *id_by_email
            .get(item.sender_email)
            .expect("message sender missing");

        diesel::insert_into(messages::table)
            .values((
                messages::id.eq(item.id),
                messages::conversation_id.eq(item.conversation_id),
                messages::sender_id.eq(sender_id),
                messages::ciphertext.eq(item.body.as_bytes().to_vec()),
                messages::iv.eq(item.iv),
                messages::message_type.eq(1),
                messages::reply_to_id.eq(None::<Uuid>),
                messages::created_at.eq(now + Duration::seconds(index as i64)),
                messages::updated_at.eq(now + Duration::seconds(index as i64)),
                messages::deleted_at.eq(None::<chrono::DateTime<Utc>>),
            ))
            .on_conflict(messages::id)
            .do_nothing()
            .execute(conn)?;
    }

    Ok(())
}

fn seed_message_receipts(conn: &mut PgConnection, users_seeded: &[SeededUser]) -> QueryResult<()> {
    let now = Utc::now();
    let id_by_email = user_map(users_seeded);

    let items = [
        (
            Uuid::parse_str("1f9d9bae-40c2-425c-9190-a6b23fba4a54").expect("invalid uuid"),
            "seller@seller.com",
            1,
        ),
        (
            Uuid::parse_str("e940035d-d5b5-4904-9884-c730f4a1c3b1").expect("invalid uuid"),
            "admin@admin.com",
            2,
        ),
        (
            Uuid::parse_str("69cf4fe4-b9b7-4590-b506-118cc28fb51d").expect("invalid uuid"),
            "bidder@bidder.com",
            1,
        ),
    ];

    for (message_id, email, status) in items {
        let user_id = *id_by_email.get(email).expect("receipt user missing");

        diesel::insert_into(message_receipts::table)
            .values((
                message_receipts::message_id.eq(message_id),
                message_receipts::user_id.eq(user_id),
                message_receipts::status.eq(status),
                message_receipts::delivered_at.eq(Some(now)),
                message_receipts::read_at.eq(if status == 2 { Some(now) } else { None }),
                message_receipts::created_at.eq(now),
                message_receipts::updated_at.eq(now),
            ))
            .on_conflict_do_nothing()
            .execute(conn)?;
    }

    Ok(())
}

fn user_map(users_seeded: &[SeededUser]) -> HashMap<&str, Uuid> {
    users_seeded
        .iter()
        .map(|u| (u.email.as_str(), u.id))
        .collect::<HashMap<&str, Uuid>>()
}

fn user_spec_by_email(email: &str) -> &'static TestUserSpec {
    TEST_USERS
        .iter()
        .find(|u| u.email == email)
        .expect("Unknown user email in seed")
}

#[derive(Debug, Clone, Copy)]
struct TestUserSpec {
    id: &'static str,
    email: &'static str,
    password: &'static str,
    first_name: &'static str,
    last_name: &'static str,
    nickname: &'static str,
    bio: &'static str,
    github: &'static str,
    x: &'static str,
    role: &'static str,
}

const TEST_USERS: [TestUserSpec; 6] = [
    // Admin - Controle total do sistema
    TestUserSpec {
        id: "92666b8d-ff27-4fa0-9ed1-2b43e456b39b",
        email: "admin@admin.com",
        password: "password",
        first_name: "Admin",
        last_name: "Root",
        nickname: "admin",
        bio: "Administrador do sistema de leilões. Gerencia usuários, aprova leilões e resolve disputas.",
        github: "admin-autoleilao",
        x: "admin_autoleilao",
        role: "admin",
    },
    // Seller - Vendedor que cria leilões
    TestUserSpec {
        id: "7607b7e1-e0cd-47f5-afde-9dbb5578c37f",
        email: "seller@seller.com",
        password: "password",
        first_name: "Bob",
        last_name: "Vendedor",
        nickname: "bob",
        bio: "Vendedor profissional de veículos. Cria e gerencia leilões, acompanha lances recebidos.",
        github: "bob-seller",
        x: "bob_seller",
        role: "seller",
    },
    // Bidder - Lanceador que participa de leilões
    TestUserSpec {
        id: "91e9c417-7ff7-4e75-acb2-29d0c4cb3cdd",
        email: "bidder@bidder.com",
        password: "password",
        first_name: "Alice",
        last_name: "Lanceadora",
        nickname: "alice",
        bio: "Entusiasta de leilões. Participa de leilões, salva favoritos e acompanha histórico.",
        github: "alice-bidder",
        x: "alice_bidder",
        role: "bidder",
    },
    // Bidder - Outro lanceador
    TestUserSpec {
        id: "249d3e8c-ca4d-46c4-9035-b0f385c6d1cc",
        email: "carol@bidder.com",
        password: "password",
        first_name: "Carol",
        last_name: "Compradora",
        nickname: "carol",
        bio: "Compradora experiente. Busca os melhores negócios em leilões de veículos.",
        github: "carol-buyer",
        x: "carol_buyer",
        role: "bidder",
    },
    // Moderator - Moderador de conteúdo
    TestUserSpec {
        id: "5fd5b3a5-9bc9-4ea4-95d3-2e8a83f89b7a",
        email: "moderator@moderator.com",
        password: "password",
        first_name: "Dave",
        last_name: "Moderador",
        nickname: "dave",
        bio: "Moderador do sistema. Revisa conteúdo, aprova anúncios e gerencia denúncias.",
        github: "dave-moderator",
        x: "dave_moderator",
        role: "moderator",
    },
    // Bidder - Mais um lanceador
    TestUserSpec {
        id: "39fd81de-df4a-4f6d-a6e1-b8570ca3e4a2",
        email: "eve@bidder.com",
        password: "password",
        first_name: "Eve",
        last_name: "Entusiasta",
        nickname: "eve",
        bio: "Nova no mundo dos leilões. Aprendendo e fazendo seus primeiros lances.",
        github: "eve-bidder",
        x: "eve_bidder",
        role: "bidder",
    },
];
