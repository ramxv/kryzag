-- The session in progress, persisted so it can be resumed after Kryzag closes
-- (docs/domain.md §1 edge cases). At most one row.

CREATE TABLE active_session (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    snapshot_json TEXT NOT NULL,
    saved_at TEXT NOT NULL
);
