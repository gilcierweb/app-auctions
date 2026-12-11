-- create_auctions: creates the table and its indexes.
CREATE TABLE auctions (
    id              UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    owner_id        UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    category_id     UUID REFERENCES auction_categories(id) ON DELETE SET NULL,
    title           VARCHAR(255) NOT NULL,
    slug            VARCHAR(255) NOT NULL,
    description     TEXT,
    status          INTEGER NOT NULL DEFAULT 1,
    start_at        TIMESTAMPTZ NOT NULL,
    end_at          TIMESTAMPTZ NOT NULL,
    starting_price  NUMERIC(14, 2) NOT NULL,
    min_increment   NUMERIC(14, 2) NOT NULL,
    reserve_price   NUMERIC(14, 2),
    buy_now_price   NUMERIC(14, 2),
    currency        CHAR(3) NOT NULL DEFAULT 'USD',
    location_text   VARCHAR(255),
    lat             NUMERIC(10, 7),
    lng             NUMERIC(10, 7),
    is_featured     BOOLEAN NOT NULL DEFAULT FALSE,
    view_count      BIGINT NOT NULL DEFAULT 0,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CHECK (end_at > start_at),
    CHECK (starting_price >= 0),
    CHECK (min_increment > 0),
    CHECK (reserve_price IS NULL OR reserve_price >= starting_price),
    CHECK (buy_now_price IS NULL OR buy_now_price >= starting_price)
);

CREATE INDEX idx_auctions_status_end_at ON auctions(status, end_at);
CREATE INDEX idx_auctions_owner_created_at ON auctions(owner_id, created_at DESC);
CREATE INDEX idx_auctions_category ON auctions(category_id);
CREATE UNIQUE INDEX idx_auctions_slug ON auctions(slug);
CREATE INDEX idx_auctions_search_tsv ON auctions
USING GIN (to_tsvector('simple', coalesce(title, '') || ' ' || coalesce(description, '')));
