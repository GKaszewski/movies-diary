-- The Moderation Log (ADR-0017). Append-only, and deliberately free of foreign
-- keys: entries name accounts by username and outlive their purge.
CREATE TABLE moderation_log (
    id                 TEXT PRIMARY KEY,
    taken_at           TEXT NOT NULL,
    admin_user_id      TEXT NOT NULL,
    admin_username     TEXT NOT NULL,
    action             TEXT NOT NULL,
    target_username    TEXT,
    target_movie_title TEXT,
    target_domain      TEXT,
    reason             TEXT
);

CREATE INDEX idx_moderation_log_taken_at ON moderation_log (taken_at DESC);
