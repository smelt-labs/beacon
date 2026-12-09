CREATE TABLE IF NOT EXISTS monitor_tls_info (
    monitor_id INTEGER PRIMARY KEY REFERENCES monitors(id) ON DELETE CASCADE,
    valid INTEGER NOT NULL DEFAULT 0,
    subject TEXT,
    issuer TEXT,
    valid_from TEXT,
    valid_to TEXT,
    days_remaining INTEGER,
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);
