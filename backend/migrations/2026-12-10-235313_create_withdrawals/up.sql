-- create_withdrawals: creates the table and its indexes.
CREATE TABLE withdrawals (
    id            UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id       UUID NOT NULL REFERENCES users(id) ON DELETE RESTRICT,
    wallet_id     UUID NOT NULL REFERENCES wallets(id) ON DELETE RESTRICT,
    amount        NUMERIC(14, 2) NOT NULL,
    status        INTEGER NOT NULL DEFAULT 1,
    requested_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    processed_at  TIMESTAMPTZ,
    processed_by  UUID REFERENCES users(id) ON DELETE SET NULL,
    notes         TEXT,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CHECK (amount > 0)
);

CREATE INDEX idx_withdrawals_user_requested_at ON withdrawals(user_id, requested_at DESC);
CREATE INDEX idx_withdrawals_status_requested_at ON withdrawals(status, requested_at DESC);
