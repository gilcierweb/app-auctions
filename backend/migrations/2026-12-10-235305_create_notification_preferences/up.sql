-- create_notification_preferences: creates the table and its indexes.
CREATE TABLE notification_preferences (
    user_id       UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    channel       INTEGER NOT NULL,
    event_type    INTEGER NOT NULL,
    is_enabled    BOOLEAN NOT NULL DEFAULT TRUE,
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (user_id, channel, event_type)
);

CREATE INDEX idx_notification_preferences_user ON notification_preferences(user_id);
