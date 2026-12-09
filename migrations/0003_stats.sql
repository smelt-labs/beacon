CREATE TABLE IF NOT EXISTS stat_hourly (
    monitor_id INTEGER NOT NULL REFERENCES monitors(id) ON DELETE CASCADE,
    timestamp TEXT NOT NULL, -- YYYY-MM-DD HH:00:00
    up INTEGER NOT NULL DEFAULT 0,
    down INTEGER NOT NULL DEFAULT 0,
    ping_sum INTEGER NOT NULL DEFAULT 0,
    ping_count INTEGER NOT NULL DEFAULT 0,
    ping_min INTEGER,
    ping_max INTEGER,
    PRIMARY KEY (monitor_id, timestamp)
);

CREATE TABLE IF NOT EXISTS stat_daily (
    monitor_id INTEGER NOT NULL REFERENCES monitors(id) ON DELETE CASCADE,
    timestamp TEXT NOT NULL, -- YYYY-MM-DD 00:00:00
    up INTEGER NOT NULL DEFAULT 0,
    down INTEGER NOT NULL DEFAULT 0,
    ping_sum INTEGER NOT NULL DEFAULT 0,
    ping_count INTEGER NOT NULL DEFAULT 0,
    ping_min INTEGER,
    ping_max INTEGER,
    PRIMARY KEY (monitor_id, timestamp)
);
