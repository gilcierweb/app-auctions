-- create_order_items: creates the table and its indexes.
CREATE TABLE order_items (
    id              UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    order_id        UUID NOT NULL REFERENCES orders(id) ON DELETE CASCADE,
    auction_id      UUID NOT NULL REFERENCES auctions(id) ON DELETE RESTRICT,
    seller_id       UUID NOT NULL REFERENCES users(id) ON DELETE RESTRICT,
    title_snapshot  VARCHAR(255) NOT NULL,
    unit_amount     NUMERIC(14, 2) NOT NULL,
    quantity        INTEGER NOT NULL DEFAULT 1,
    line_total      NUMERIC(14, 2) NOT NULL,
    metadata        JSONB NOT NULL DEFAULT '{}',
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CHECK (quantity > 0),
    CHECK (unit_amount >= 0),
    CHECK (line_total >= 0),
    CHECK (line_total = unit_amount * quantity)
);

CREATE INDEX idx_order_items_order_id ON order_items(order_id);
CREATE INDEX idx_order_items_auction_id ON order_items(auction_id);
CREATE UNIQUE INDEX idx_order_items_order_auction ON order_items(order_id, auction_id);
