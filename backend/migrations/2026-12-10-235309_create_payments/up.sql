-- create_payments: creates the table and its indexes.
CREATE TABLE payments (
    id            UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    order_id      UUID NOT NULL REFERENCES orders(id) ON DELETE CASCADE,
    provider      INTEGER NOT NULL,
    provider_ref  VARCHAR(191) NOT NULL,
    amount        NUMERIC(14, 2) NOT NULL,
    currency      CHAR(3) NOT NULL DEFAULT 'USD',
    status        INTEGER NOT NULL DEFAULT 1,
    paid_at       TIMESTAMPTZ,
    raw_payload   JSONB,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CHECK (amount >= 0)
);

CREATE UNIQUE INDEX idx_payments_provider_ref ON payments(provider_ref);
CREATE INDEX idx_payments_order_id ON payments(order_id);
CREATE INDEX idx_payments_status_created_at ON payments(status, created_at DESC);
