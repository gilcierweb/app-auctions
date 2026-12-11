-- create_auction_likes: creates the table and its indexes.
CREATE TABLE auction_likes (
    user_id     UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    auction_id  UUID NOT NULL REFERENCES auctions(id) ON DELETE CASCADE,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (user_id, auction_id)
);

CREATE INDEX idx_auction_likes_auction ON auction_likes(auction_id);
