CREATE TABLE IF NOT EXISTS reports (
    id TEXT PRIMARY KEY,
    received_at INTEGER NOT NULL,
    payload TEXT NOT NULL CHECK (length(CAST(payload AS BLOB)) <= 196608),
    telegram_status TEXT NOT NULL CHECK (telegram_status IN ('disabled', 'pending', 'sent', 'failed'))
);
CREATE INDEX IF NOT EXISTS reports_received_at ON reports (received_at);
