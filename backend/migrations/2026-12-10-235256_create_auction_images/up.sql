-- create_auction_images: creates the table and its indexes.
CREATE TABLE auction_images (
    id                  UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    auction_id          UUID NOT NULL REFERENCES auctions(id) ON DELETE CASCADE,
    storage_provider    INTEGER NOT NULL DEFAULT 1,
    url                 TEXT NOT NULL,
    sort_order          INTEGER NOT NULL DEFAULT 0,
    is_primary          BOOLEAN NOT NULL DEFAULT FALSE,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_auction_images_auction_sort ON auction_images(auction_id, sort_order);
CREATE UNIQUE INDEX idx_auction_images_primary_unique
ON auction_images(auction_id) WHERE is_primary = TRUE;
