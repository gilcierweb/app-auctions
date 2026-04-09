use crate::api_docs::ApiDoc;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

#[derive(Clone)]
pub struct WsState;

pub use crate::controllers::{
    auctions_controller, auth_controller, conversations_controller, finance_controller,
    health_controller, keys_controller, messages_controller, notifications_controller,
    profiles_controller, reports_controller, social_controller, users_controller, ws_controller,
};

use actix_web::web;
use std::sync::Arc;
use crate::config::AppConfig;

pub fn config(cfg: &mut web::ServiceConfig, redis_pool: deadpool_redis::Pool, app_config: Arc<AppConfig>) {
    let openapi = ApiDoc::openapi();

    cfg.service(
        SwaggerUi::new("/swagger-ui/{_:.*}").url("/api-docs/openapi.json", openapi.clone()),
    )
    // WebSocket route - OUTSIDE /api/v1 scope (no API key middleware)
    // Authentication is done via JWT token in the first message
    .service(web::resource("/ws").route(web::get().to(crate::ws::server::ws_handler)))
    .service(
        web::scope("/api/v1")
            .wrap(crate::middleware::api_key_middleware::ApiKeyAuth::new(
                app_config.api_key.clone(),
            ))
            .wrap(crate::middleware::rate_limit_middleware::RateLimiter::new(
                redis_pool.clone(),
                crate::middleware::rate_limit_middleware::RATE_API,
            ))
            // Auth routes
            .service(
                web::scope("/auth")
                    .wrap(crate::middleware::rate_limit_middleware::RateLimiter::new(
                        redis_pool.clone(),
                        crate::middleware::rate_limit_middleware::RATE_AUTH,
                    ))
                    .service(auth_controller::login)
                    .service(auth_controller::register)
                    .service(auth_controller::confirm)
                    .service(auth_controller::me)
                    .service(auth_controller::refresh)
                    .service(auth_controller::logout)
                    .service(auth_controller::recover_password)
                    .service(auth_controller::reset_password)
                    .service(auth_controller::setup_2fa)
                    .service(auth_controller::enable_2fa)
                    .service(auth_controller::disable_2fa)
                    .service(auth_controller::change_password),
            )
            // User routes
            .service(users_controller::get_me)
            .service(users_controller::update_me)
            .service(users_controller::list_sessions)
            .service(users_controller::revoke_session)
            .service(users_controller::delete_me)
            // User lookup
            .service(conversations_controller::lookup_user_by_email)
            // Profile routes
            .service(profiles_controller::get_profile)
            .service(profiles_controller::update_profile)
            // Health check
            .service(health_controller::health_check)
            // Conversations routes
            .service(conversations_controller::list_conversations)
            .service(conversations_controller::create_conversation)
            .service(conversations_controller::get_conversation_messages)
            .service(conversations_controller::send_message)
            .service(conversations_controller::delete_message)
            .service(conversations_controller::lookup_user_by_email)
            // Messages routes
            .service(messages_controller::update_receipt)
            // Auctions and categories
            .service(auctions_controller::list_categories)
            .service(auctions_controller::create_category)
            .service(auctions_controller::list_auctions)
            .service(auctions_controller::search_auctions)
            .service(auctions_controller::search_auctions_nearby)
            .service(auctions_controller::get_auction)
            .service(auctions_controller::create_auction)
            .service(auctions_controller::update_auction)
            .service(auctions_controller::delete_auction)
            .service(auctions_controller::add_auction_image)
            .service(auctions_controller::list_bids)
            .service(auctions_controller::place_bid)
            .service(auctions_controller::buy_now)
            .service(auctions_controller::add_favorite)
            .service(auctions_controller::remove_favorite)
            .service(auctions_controller::add_like)
            .service(auctions_controller::remove_like)
            .service(auctions_controller::track_view)
            // Social routes
            .service(social_controller::follow_user)
            .service(social_controller::unfollow_user)
            .service(social_controller::list_followers)
            .service(social_controller::list_following)
            .service(social_controller::block_user)
            .service(social_controller::unblock_user)
            // Reports / moderation
            .service(reports_controller::create_report)
            .service(reports_controller::list_reports)
            .service(reports_controller::update_report_status)
            // Notifications
            .service(notifications_controller::list_notifications)
            .service(notifications_controller::mark_notification_as_read)
            .service(notifications_controller::list_notification_preferences)
            .service(notifications_controller::upsert_notification_preference)
            // Finance routes
            .service(finance_controller::create_order)
            .service(finance_controller::list_my_orders)
            .service(finance_controller::add_order_item)
            .service(finance_controller::create_payment)
            .service(finance_controller::update_payment_status)
            .service(finance_controller::create_invoice)
            .service(finance_controller::get_wallet)
            .service(finance_controller::list_wallet_transactions)
            .service(finance_controller::create_wallet_transaction)
            .service(finance_controller::create_withdrawal)
            .service(finance_controller::list_my_withdrawals)
            // Keys routes
            .service(keys_controller::upload_keys)
            .service(keys_controller::get_prekey_bundle)
            // WebSocket token endpoint (still needs API key for HTTP)
            .service(ws_controller::get_ws_token),
    );
}
