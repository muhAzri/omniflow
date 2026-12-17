CREATE TABLE identity_users (
    id            UUID PRIMARY KEY,
    email         TEXT NOT NULL UNIQUE,
    name          TEXT NOT NULL,
    password_hash TEXT NOT NULL
);

CREATE TABLE identity_sessions (
    token_digest TEXT PRIMARY KEY,
    user_id      UUID NOT NULL REFERENCES identity_users (id) ON DELETE CASCADE,
    expires_at   BIGINT NOT NULL
);
