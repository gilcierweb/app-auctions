-- create_commissions: creates the table and its indexes.
CREATE TABLE commissions (
    id          UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    order_id    UUID NOT NULL UNIQUE REFERENCES orders(id) ON DELETE CASCADE,
    rate        NUMERIC(5, 2) NOT NULL,
    amount      NUMERIC(14, 2) NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CHECK (rate >= 0 AND rate <= 100),
    CHECK (amount >= 0)
);
