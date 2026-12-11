-- create_auction_bids: creates the table and its indexes.
CREATE TABLE auction_bids (
    id          UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    auction_id  UUID NOT NULL REFERENCES auctions(id) ON DELETE CASCADE,
    bidder_id   UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    amount      NUMERIC(14, 2) NOT NULL,
    is_winning  BOOLEAN NOT NULL DEFAULT FALSE,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CHECK (amount > 0)
);

CREATE INDEX idx_auction_bids_auction_created_at ON auction_bids(auction_id, created_at DESC);
CREATE INDEX idx_auction_bids_bidder_created_at ON auction_bids(bidder_id, created_at DESC);
CREATE UNIQUE INDEX idx_auction_bids_single_winner
ON auction_bids(auction_id) WHERE is_winning = TRUE;
