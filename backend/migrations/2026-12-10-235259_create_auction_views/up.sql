-- create_auction_views: creates the table and its indexes.
CREATE TABLE auction_views (
    id          UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    auction_id  UUID NOT NULL REFERENCES auctions(id) ON DELETE CASCADE,
    user_id     UUID REFERENCES users(id) ON DELETE SET NULL,
    session_id  VARCHAR(128),
    ip_hash     VARCHAR(128),
    user_agent  TEXT,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_auction_views_auction_created_at ON auction_views(auction_id, created_at DESC);
CREATE INDEX idx_auction_views_user_created_at ON auction_views(user_id, created_at DESC);
