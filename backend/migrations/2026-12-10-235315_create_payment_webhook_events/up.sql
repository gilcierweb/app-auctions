-- create_payment_webhook_events: creates the table and its indexes.
CREATE TABLE payment_webhook_events (
    id             UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    provider       INTEGER NOT NULL,
    event_id       VARCHAR(191) NOT NULL,
    event_type     VARCHAR(120) NOT NULL,
    payload        JSONB NOT NULL,
    processed_at   TIMESTAMPTZ,
    status         INTEGER NOT NULL DEFAULT 1,
    error_message  TEXT,
    created_at     TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE UNIQUE INDEX idx_payment_webhook_events_provider_event
ON payment_webhook_events(provider, event_id);
CREATE INDEX idx_payment_webhook_events_status_created_at
ON payment_webhook_events(status, created_at DESC);
