-- create_wallet_transactions: creates the table and its indexes.
CREATE TABLE wallet_transactions (
    id              UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    wallet_id       UUID NOT NULL REFERENCES wallets(id) ON DELETE CASCADE,
    transaction_type INTEGER NOT NULL,
    amount          NUMERIC(14, 2) NOT NULL,
    reference_type  INTEGER,
    reference_id    UUID,
    metadata        JSONB NOT NULL DEFAULT '{}',
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CHECK (amount <> 0)
);

CREATE INDEX idx_wallet_transactions_wallet_created_at
ON wallet_transactions(wallet_id, created_at DESC);
CREATE INDEX idx_wallet_transactions_reference
ON wallet_transactions(reference_type, reference_id);
