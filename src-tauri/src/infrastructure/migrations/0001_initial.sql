-- Initial schema (docs/architecture.md §Persistence).
-- Constraints cover only confirmed rules; undecided behaviour stays unconstrained.

CREATE TABLE time_block_configs (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL CHECK (length(trim(name)) > 0),
    focus_seconds INTEGER NOT NULL CHECK (focus_seconds > 0),
    break_seconds INTEGER NOT NULL CHECK (break_seconds > 0),
    source TEXT NOT NULL CHECK (source IN ('suggested', 'user')),
    created_at TEXT NOT NULL,
    CHECK (focus_seconds > break_seconds)
);

-- Configuration values are snapshotted so history stays accurate after a preset changes.
CREATE TABLE study_sessions (
    id INTEGER PRIMARY KEY,
    config_id INTEGER REFERENCES time_block_configs (id) ON DELETE SET NULL,
    name_snapshot TEXT NOT NULL,
    focus_seconds_snapshot INTEGER NOT NULL,
    break_seconds_snapshot INTEGER NOT NULL,
    started_at TEXT NOT NULL,
    ended_at TEXT,
    status TEXT NOT NULL
);

CREATE TABLE session_intervals (
    id INTEGER PRIMARY KEY,
    session_id INTEGER NOT NULL REFERENCES study_sessions (id) ON DELETE CASCADE,
    kind TEXT NOT NULL,
    started_at TEXT NOT NULL,
    ended_at TEXT,
    elapsed_seconds INTEGER NOT NULL DEFAULT 0,
    status TEXT NOT NULL
);

CREATE INDEX session_intervals_by_session ON session_intervals (session_id);

-- One JSON document per session; note length is unbounded.
CREATE TABLE session_notes (
    session_id INTEGER PRIMARY KEY REFERENCES study_sessions (id) ON DELETE CASCADE,
    notes_json TEXT NOT NULL
);

CREATE TABLE preferences (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);
