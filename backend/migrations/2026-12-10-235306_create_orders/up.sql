-- create_orders: creates the table and its indexes.
CREATE TABLE orders (
    id               UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    buyer_id         UUID NOT NULL REFERENCES users(id) ON DELETE RESTRICT,
    seller_id        UUID NOT NULL REFERENCES users(id) ON DELETE RESTRICT,
    subtotal_amount  NUMERIC(14, 2) NOT NULL,
    discount_amount  NUMERIC(14, 2) NOT NULL DEFAULT 0,
    fee_amount       NUMERIC(14, 2) NOT NULL DEFAULT 0,
    total_amount     NUMERIC(14, 2) NOT NULL,
    currency         CHAR(3) NOT NULL DEFAULT 'USD',
    status           INTEGER NOT NULL DEFAULT 1,
    created_at       TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at       TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CHECK (buyer_id <> seller_id),
    CHECK (subtotal_amount >= 0),
    CHECK (discount_amount >= 0),
    CHECK (fee_amount >= 0),
    CHECK (total_amount >= 0)
);

CREATE INDEX idx_orders_buyer_created_at ON orders(buyer_id, created_at DESC);
CREATE INDEX idx_orders_seller_created_at ON orders(seller_id, created_at DESC);
CREATE INDEX idx_orders_status_created_at ON orders(status, created_at DESC);
