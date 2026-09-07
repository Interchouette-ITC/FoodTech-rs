-- Opaque bearer sessions for FoodTech-rs auth.

CREATE TABLE auth_session (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES app_user (id) ON DELETE CASCADE,
    token_hash BYTEA NOT NULL UNIQUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    expires_at TIMESTAMPTZ NOT NULL,
    revoked_at TIMESTAMPTZ
);

CREATE INDEX auth_session_user_id_idx ON auth_session (user_id);
CREATE INDEX auth_session_active_idx ON auth_session (token_hash)
    WHERE revoked_at IS NULL;
