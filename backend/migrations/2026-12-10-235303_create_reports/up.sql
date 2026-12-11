-- create_reports: creates the table and its indexes.
CREATE TABLE reports (
    id            UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    reporter_id   UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    target_type   INTEGER NOT NULL,
    target_id     UUID NOT NULL,
    reason        VARCHAR(255) NOT NULL,
    details       TEXT,
    status        INTEGER NOT NULL DEFAULT 1,
    resolved_by   UUID REFERENCES users(id) ON DELETE SET NULL,
    resolved_at   TIMESTAMPTZ,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_reports_status_created_at ON reports(status, created_at DESC);
CREATE INDEX idx_reports_target ON reports(target_type, target_id);
CREATE INDEX idx_reports_reporter ON reports(reporter_id, created_at DESC);
