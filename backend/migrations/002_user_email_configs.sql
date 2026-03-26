-- ============================================================
-- CONFIGURATION EMAIL PAR UTILISATEUR
-- ============================================================
-- Chaque utilisateur configure son propre fournisseur d'email
-- pour l'envoi des candidatures (SMTP ou Google/Gmail)

CREATE TABLE user_email_configs (
    id          UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id     UUID NOT NULL UNIQUE REFERENCES users(id) ON DELETE CASCADE,
    provider    TEXT NOT NULL,
    -- 'smtp' | 'google'

    -- Champs SMTP (chiffrés pour le mot de passe)
    smtp_host           TEXT,
    smtp_port           INTEGER,
    smtp_username       TEXT,
    smtp_password_enc   TEXT,   -- AES-256-GCM chiffré, encodé base64
    smtp_from_name      TEXT,
    smtp_from_email     TEXT,

    -- Champs Google OAuth
    google_email            TEXT,
    google_access_token     TEXT,
    google_refresh_token    TEXT,
    google_token_expires_at TIMESTAMPTZ,

    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_user_email_configs_user_id ON user_email_configs(user_id);

CREATE TRIGGER user_email_configs_updated_at
    BEFORE UPDATE ON user_email_configs
    FOR EACH ROW EXECUTE FUNCTION update_updated_at();
