// @generated automatically by Diesel CLI.

diesel::table! {
    auction_bids (id) {
        id -> Uuid,
        auction_id -> Uuid,
        bidder_id -> Uuid,
        amount -> Numeric,
        is_winning -> Bool,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    auction_categories (id) {
        id -> Uuid,
        #[max_length = 120]
        name -> Varchar,
        #[max_length = 140]
        slug -> Varchar,
        parent_id -> Nullable<Uuid>,
        is_active -> Bool,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    auction_favorites (user_id, auction_id) {
        user_id -> Uuid,
        auction_id -> Uuid,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    auction_images (id) {
        id -> Uuid,
        auction_id -> Uuid,
        storage_provider -> Int4,
        url -> Text,
        sort_order -> Int4,
        is_primary -> Bool,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    auction_likes (user_id, auction_id) {
        user_id -> Uuid,
        auction_id -> Uuid,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    auction_views (id) {
        id -> Uuid,
        auction_id -> Uuid,
        user_id -> Nullable<Uuid>,
        #[max_length = 128]
        session_id -> Nullable<Varchar>,
        #[max_length = 128]
        ip_hash -> Nullable<Varchar>,
        user_agent -> Nullable<Text>,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    auctions (id) {
        id -> Uuid,
        owner_id -> Uuid,
        category_id -> Nullable<Uuid>,
        #[max_length = 255]
        title -> Varchar,
        #[max_length = 255]
        slug -> Varchar,
        description -> Nullable<Text>,
        status -> Int4,
        start_at -> Timestamptz,
        end_at -> Timestamptz,
        starting_price -> Numeric,
        min_increment -> Numeric,
        reserve_price -> Nullable<Numeric>,
        buy_now_price -> Nullable<Numeric>,
        #[max_length = 3]
        currency -> Bpchar,
        #[max_length = 255]
        location_text -> Nullable<Varchar>,
        lat -> Nullable<Numeric>,
        lng -> Nullable<Numeric>,
        is_featured -> Bool,
        view_count -> Int8,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    audit_logs (id) {
        id -> Uuid,
        actor_user_id -> Nullable<Uuid>,
        #[max_length = 255]
        actor_role_snapshot -> Nullable<Varchar>,
        #[max_length = 255]
        action -> Varchar,
        #[max_length = 255]
        resource_type -> Varchar,
        resource_id -> Nullable<Uuid>,
        ip_address -> Nullable<Inet>,
        #[max_length = 500]
        user_agent -> Nullable<Varchar>,
        request_id -> Nullable<Uuid>,
        changes -> Jsonb,
        metadata -> Jsonb,
        created_at -> Timestamptz,
        #[max_length = 64]
        prev_hash -> Nullable<Varchar>,
        #[max_length = 64]
        hash -> Varchar,
        #[max_length = 64]
        anchor_hmac -> Nullable<Varchar>,
    }
}

diesel::table! {
    commissions (id) {
        id -> Uuid,
        order_id -> Uuid,
        rate -> Numeric,
        amount -> Numeric,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    conversation_members (conversation_id, user_id) {
        conversation_id -> Uuid,
        user_id -> Uuid,
        role -> Int4,
        joined_at -> Timestamptz,
        last_read_at -> Nullable<Timestamptz>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    conversations (id) {
        id -> Uuid,
        conversation_type -> Int4,
        name_enc -> Nullable<Bytea>,
        avatar_url -> Nullable<Varchar>,
        created_by -> Uuid,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    invoices (id) {
        id -> Uuid,
        order_id -> Uuid,
        #[max_length = 50]
        invoice_number -> Varchar,
        pdf_url -> Nullable<Text>,
        issued_at -> Timestamptz,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    magic_link_tokens (id) {
        id -> Uuid,
        user_id -> Uuid,
        #[max_length = 255]
        token_digest -> Varchar,
        request_ip -> Nullable<Inet>,
        user_agent -> Nullable<Text>,
        expires_at -> Timestamptz,
        consumed_at -> Nullable<Timestamptz>,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    message_receipts (message_id, user_id) {
        message_id -> Uuid,
        user_id -> Uuid,
        status -> Int4,
        delivered_at -> Nullable<Timestamptz>,
        read_at -> Nullable<Timestamptz>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    messages (id) {
        id -> Uuid,
        conversation_id -> Uuid,
        sender_id -> Uuid,
        ciphertext -> Bytea,
        iv -> Varchar,
        message_type -> Int4,
        reply_to_id -> Nullable<Uuid>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
        deleted_at -> Nullable<Timestamptz>,
    }
}

diesel::table! {
    notification_preferences (user_id, channel, event_type) {
        user_id -> Uuid,
        channel -> Int4,
        event_type -> Int4,
        is_enabled -> Bool,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    notifications (id) {
        id -> Uuid,
        user_id -> Uuid,
        notification_type -> Int4,
        #[max_length = 255]
        title -> Varchar,
        payload -> Jsonb,
        read_at -> Nullable<Timestamptz>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    order_items (id) {
        id -> Uuid,
        order_id -> Uuid,
        auction_id -> Uuid,
        seller_id -> Uuid,
        #[max_length = 255]
        title_snapshot -> Varchar,
        unit_amount -> Numeric,
        quantity -> Int4,
        line_total -> Numeric,
        metadata -> Jsonb,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    orders (id) {
        id -> Uuid,
        buyer_id -> Uuid,
        seller_id -> Uuid,
        subtotal_amount -> Numeric,
        discount_amount -> Numeric,
        fee_amount -> Numeric,
        total_amount -> Numeric,
        #[max_length = 3]
        currency -> Bpchar,
        status -> Int4,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    payment_webhook_events (id) {
        id -> Uuid,
        provider -> Int4,
        #[max_length = 191]
        event_id -> Varchar,
        #[max_length = 120]
        event_type -> Varchar,
        payload -> Jsonb,
        processed_at -> Nullable<Timestamptz>,
        status -> Int4,
        error_message -> Nullable<Text>,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    payments (id) {
        id -> Uuid,
        order_id -> Uuid,
        provider -> Int4,
        #[max_length = 191]
        provider_ref -> Varchar,
        amount -> Numeric,
        #[max_length = 3]
        currency -> Bpchar,
        status -> Int4,
        paid_at -> Nullable<Timestamptz>,
        raw_payload -> Nullable<Jsonb>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    permissions (id) {
        id -> Uuid,
        #[max_length = 255]
        code -> Varchar,
        #[max_length = 255]
        name -> Varchar,
        description -> Nullable<Text>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    profiles (id) {
        id -> Uuid,
        user_id -> Uuid,
        #[max_length = 255]
        first_name -> Nullable<Varchar>,
        #[max_length = 255]
        last_name -> Nullable<Varchar>,
        #[max_length = 255]
        full_name -> Nullable<Varchar>,
        #[max_length = 255]
        nickname -> Nullable<Varchar>,
        #[max_length = 255]
        slug -> Nullable<Varchar>,
        bio -> Nullable<Text>,
        #[max_length = 500]
        avatar -> Nullable<Varchar>,
        birthday -> Nullable<Date>,
        cpf_encrypted -> Nullable<Bytea>,
        cpf_blind_index -> Nullable<Bytea>,
        phone_encrypted -> Nullable<Bytea>,
        phone_blind_index -> Nullable<Bytea>,
        whatsapp_encrypted -> Nullable<Bytea>,
        whatsapp_blind_index -> Nullable<Bytea>,
        status -> Bool,
        social_network -> Jsonb,
        encryption_key_version -> Int4,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    refresh_tokens (id) {
        id -> Uuid,
        user_id -> Uuid,
        #[max_length = 255]
        token_hash -> Varchar,
        device_info -> Nullable<Text>,
        #[max_length = 45]
        ip_address -> Nullable<Varchar>,
        expires_at -> Timestamptz,
        revoked_at -> Nullable<Timestamptz>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    reports (id) {
        id -> Uuid,
        reporter_id -> Uuid,
        target_type -> Int4,
        target_id -> Uuid,
        #[max_length = 255]
        reason -> Varchar,
        details -> Nullable<Text>,
        status -> Int4,
        resolved_by -> Nullable<Uuid>,
        resolved_at -> Nullable<Timestamptz>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    roles (id) {
        id -> Uuid,
        #[max_length = 50]
        name -> Varchar,
        #[max_length = 255]
        resource_type -> Nullable<Varchar>,
        resource_id -> Nullable<Uuid>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    roles_permissions (role_id, permission_id) {
        role_id -> Uuid,
        permission_id -> Uuid,
        effect -> Int2,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    user_blocks (blocker_id, blocked_id) {
        blocker_id -> Uuid,
        blocked_id -> Uuid,
        reason -> Nullable<Text>,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    user_follows (follower_id, followed_id) {
        follower_id -> Uuid,
        followed_id -> Uuid,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    user_keys (id) {
        id -> Uuid,
        user_id -> Uuid,
        key_type -> Int4,
        public_key -> Text,
        signature -> Nullable<Text>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
        expires_at -> Nullable<Timestamptz>,
        used_at -> Nullable<Timestamptz>,
    }
}

diesel::table! {
    users (id) {
        id -> Uuid,
        email_blind_index -> Bytea,
        email_encrypted -> Bytea,
        #[max_length = 255]
        encrypted_password -> Varchar,
        #[max_length = 255]
        reset_password_token_digest -> Nullable<Varchar>,
        reset_password_sent_at -> Nullable<Timestamptz>,
        remember_created_at -> Nullable<Timestamptz>,
        sign_in_count -> Int4,
        current_sign_in_at -> Nullable<Timestamptz>,
        last_sign_in_at -> Nullable<Timestamptz>,
        current_sign_in_ip -> Nullable<Inet>,
        last_sign_in_ip -> Nullable<Inet>,
        #[max_length = 255]
        confirmation_token_digest -> Nullable<Varchar>,
        confirmed_at -> Nullable<Timestamptz>,
        confirmation_sent_at -> Nullable<Timestamptz>,
        unconfirmed_email_blind_index -> Nullable<Bytea>,
        unconfirmed_email_encrypted -> Nullable<Bytea>,
        failed_attempts -> Int4,
        #[max_length = 255]
        unlock_token_digest -> Nullable<Varchar>,
        locked_at -> Nullable<Timestamptz>,
        #[max_length = 255]
        otp_secret -> Nullable<Varchar>,
        otp_enabled_at -> Nullable<Timestamptz>,
        otp_backup_codes -> Nullable<Array<Nullable<Text>>>,
        otp_key_version -> Int4,
        encryption_key_version -> Int4,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    users_roles (user_id, role_id) {
        user_id -> Uuid,
        role_id -> Uuid,
    }
}

diesel::table! {
    wallet_transactions (id) {
        id -> Uuid,
        wallet_id -> Uuid,
        transaction_type -> Int4,
        amount -> Numeric,
        reference_type -> Nullable<Int4>,
        reference_id -> Nullable<Uuid>,
        metadata -> Jsonb,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    wallets (id) {
        id -> Uuid,
        user_id -> Uuid,
        available_balance -> Numeric,
        pending_balance -> Numeric,
        #[max_length = 3]
        currency -> Bpchar,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    withdrawals (id) {
        id -> Uuid,
        user_id -> Uuid,
        wallet_id -> Uuid,
        amount -> Numeric,
        status -> Int4,
        requested_at -> Timestamptz,
        processed_at -> Nullable<Timestamptz>,
        processed_by -> Nullable<Uuid>,
        notes -> Nullable<Text>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::joinable!(auction_bids -> auctions (auction_id));
diesel::joinable!(auction_bids -> users (bidder_id));
diesel::joinable!(auction_favorites -> auctions (auction_id));
diesel::joinable!(auction_favorites -> users (user_id));
diesel::joinable!(auction_images -> auctions (auction_id));
diesel::joinable!(auction_likes -> auctions (auction_id));
diesel::joinable!(auction_likes -> users (user_id));
diesel::joinable!(auction_views -> auctions (auction_id));
diesel::joinable!(auction_views -> users (user_id));
diesel::joinable!(auctions -> auction_categories (category_id));
diesel::joinable!(auctions -> users (owner_id));
diesel::joinable!(audit_logs -> users (actor_user_id));
diesel::joinable!(commissions -> orders (order_id));
diesel::joinable!(conversation_members -> conversations (conversation_id));
diesel::joinable!(conversation_members -> users (user_id));
diesel::joinable!(conversations -> users (created_by));
diesel::joinable!(invoices -> orders (order_id));
diesel::joinable!(magic_link_tokens -> users (user_id));
diesel::joinable!(message_receipts -> messages (message_id));
diesel::joinable!(message_receipts -> users (user_id));
diesel::joinable!(messages -> conversations (conversation_id));
diesel::joinable!(messages -> users (sender_id));
diesel::joinable!(notification_preferences -> users (user_id));
diesel::joinable!(notifications -> users (user_id));
diesel::joinable!(order_items -> auctions (auction_id));
diesel::joinable!(order_items -> orders (order_id));
diesel::joinable!(order_items -> users (seller_id));
diesel::joinable!(payments -> orders (order_id));
diesel::joinable!(profiles -> users (user_id));
diesel::joinable!(refresh_tokens -> users (user_id));
diesel::joinable!(roles_permissions -> permissions (permission_id));
diesel::joinable!(roles_permissions -> roles (role_id));
diesel::joinable!(user_keys -> users (user_id));
diesel::joinable!(users_roles -> roles (role_id));
diesel::joinable!(users_roles -> users (user_id));
diesel::joinable!(wallet_transactions -> wallets (wallet_id));
diesel::joinable!(wallets -> users (user_id));
diesel::joinable!(withdrawals -> wallets (wallet_id));

diesel::allow_tables_to_appear_in_same_query!(
    auction_bids,
    auction_categories,
    auction_favorites,
    auction_images,
    auction_likes,
    auction_views,
    auctions,
    audit_logs,
    commissions,
    conversation_members,
    conversations,
    invoices,
    magic_link_tokens,
    message_receipts,
    messages,
    notification_preferences,
    notifications,
    order_items,
    orders,
    payment_webhook_events,
    payments,
    permissions,
    profiles,
    refresh_tokens,
    reports,
    roles,
    roles_permissions,
    user_blocks,
    user_follows,
    user_keys,
    users,
    users_roles,
    wallet_transactions,
    wallets,
    withdrawals,
);
