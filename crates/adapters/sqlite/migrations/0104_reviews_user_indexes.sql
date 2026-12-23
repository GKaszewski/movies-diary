-- Per-user review lookups (diary, feed, stats, wrap-up, history, admin user
-- list) filter on user_id and order by watched_at; without this they scan the
-- whole reviews table.
CREATE INDEX IF NOT EXISTS idx_reviews_user_watched ON reviews (user_id, watched_at);

-- The activity feed matches remote reviews by actor URL
-- (`r.user_id IN (...) OR r.remote_actor_url IN (...)`); indexing both sides
-- lets SQLite answer the OR with two index lookups instead of a scan.
CREATE INDEX IF NOT EXISTS idx_reviews_remote_actor
    ON reviews (remote_actor_url) WHERE remote_actor_url IS NOT NULL;
