-- Enable UUID generation
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";
-- Enable trigram search (for job deduplication)
CREATE EXTENSION IF NOT EXISTS pg_trgm;

-- ============================================================
-- USERS & AUTH
-- ============================================================

CREATE TABLE users (
    id              UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    email           TEXT NOT NULL UNIQUE,
    hashed_password TEXT,
    discord_id      TEXT UNIQUE,
    discord_username TEXT,
    display_name    TEXT NOT NULL,
    avatar_url      TEXT,
    is_active       BOOLEAN NOT NULL DEFAULT true,
    is_admin        BOOLEAN NOT NULL DEFAULT false,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_users_email ON users(email);
CREATE INDEX idx_users_discord_id ON users(discord_id) WHERE discord_id IS NOT NULL;

-- ============================================================
-- USER PROFILES
-- ============================================================

CREATE TABLE user_profiles (
    id                      UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id                 UUID NOT NULL UNIQUE REFERENCES users(id) ON DELETE CASCADE,
    -- Identité
    first_name              TEXT,
    last_name               TEXT,
    email_contact           TEXT,
    phone                   TEXT,
    address_city            TEXT,
    address_country         TEXT NOT NULL DEFAULT 'FR',
    linkedin_url            TEXT,
    portfolio_url           TEXT,
    github_url              TEXT,
    date_of_birth           DATE,
    nationality             TEXT,
    drivers_license         TEXT[] NOT NULL DEFAULT '{}',
    -- Résumé professionnel
    headline                TEXT,
    professional_summary    TEXT,
    career_objective        TEXT,
    unique_value            TEXT,
    what_i_dont_want        TEXT,
    culture_preferences     TEXT,
    -- Préférences de recherche
    target_job_titles       TEXT[] NOT NULL DEFAULT '{}',
    target_sectors          TEXT[] NOT NULL DEFAULT '{}',
    job_keywords            TEXT[] NOT NULL DEFAULT '{}',
    excluded_keywords       TEXT[] NOT NULL DEFAULT '{}',
    blacklisted_companies   TEXT[] NOT NULL DEFAULT '{}',
    target_companies        TEXT[] NOT NULL DEFAULT '{}',
    preferred_locations     TEXT[] NOT NULL DEFAULT '{}',
    remote_preference       TEXT DEFAULT 'indifferent',
    relocation_ok           BOOLEAN NOT NULL DEFAULT false,
    relocation_countries    TEXT[] NOT NULL DEFAULT '{}',
    preferred_contract_types TEXT[] NOT NULL DEFAULT '{}',
    salary_min              INTEGER,
    salary_max              INTEGER,
    salary_currency         TEXT NOT NULL DEFAULT 'EUR',
    daily_rate_min          INTEGER,
    daily_rate_max          INTEGER,
    available_from          DATE,
    notice_period_days      INTEGER,
    -- Paramètres candidature
    application_language    TEXT NOT NULL DEFAULT 'fr',
    cover_letter_tone       TEXT NOT NULL DEFAULT 'balanced',
    preferred_reply_email   TEXT,
    -- Documents
    cv_file_path            TEXT,
    cv_last_updated         TIMESTAMPTZ,
    base_cover_letter       TEXT,
    -- Meta
    profile_completeness    INTEGER NOT NULL DEFAULT 0,
    created_at              TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at              TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- ============================================================
-- COMPÉTENCES
-- ============================================================

CREATE TABLE skills (
    id                  UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id             UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    name                TEXT NOT NULL,
    category            TEXT NOT NULL DEFAULT 'tool',
    -- language | framework | tool | database | cloud | methodology | domain | soft_skill
    level               TEXT NOT NULL DEFAULT 'intermediate',
    -- beginner | intermediate | advanced | expert
    years_experience    INTEGER,
    last_used_year      INTEGER,
    is_primary          BOOLEAN NOT NULL DEFAULT false
);

CREATE INDEX idx_skills_user_id ON skills(user_id);

-- ============================================================
-- EXPÉRIENCES
-- ============================================================

CREATE TABLE experiences (
    id              UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id         UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    company_name    TEXT NOT NULL,
    company_sector  TEXT,
    company_size    TEXT,
    -- startup | PME | ETI | grand_groupe
    job_title       TEXT NOT NULL,
    employment_type TEXT NOT NULL DEFAULT 'CDI',
    -- CDI | CDD | Freelance | Stage | Alternance | Bénévolat
    location        TEXT,
    is_remote       BOOLEAN NOT NULL DEFAULT false,
    start_date      DATE NOT NULL,
    end_date        DATE,
    description     TEXT,
    achievements    TEXT[] NOT NULL DEFAULT '{}',
    technologies    TEXT[] NOT NULL DEFAULT '{}',
    team_size       INTEGER,
    managed_people  INTEGER NOT NULL DEFAULT 0,
    project_type    TEXT,
    -- B2B | B2C | internal | open_source
    confidential    BOOLEAN NOT NULL DEFAULT false,
    display_order   INTEGER NOT NULL DEFAULT 0
);

CREATE INDEX idx_experiences_user_id ON experiences(user_id);

-- ============================================================
-- FORMATIONS
-- ============================================================

CREATE TABLE educations (
    id                  UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id             UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    institution_name    TEXT NOT NULL,
    institution_location TEXT,
    degree_type         TEXT NOT NULL,
    -- Bac | BTS | Licence | BUT | Master | Ingénieur | MBA | Doctorat | Autre
    degree_title        TEXT NOT NULL,
    specialization      TEXT,
    start_date          DATE,
    end_date            DATE,
    mention             TEXT,
    -- Sans mention | Assez Bien | Bien | Très Bien | Félicitations
    gpa                 TEXT,
    thesis_title        TEXT,
    notable_projects    TEXT,
    honors              TEXT,
    display_order       INTEGER NOT NULL DEFAULT 0
);

CREATE INDEX idx_educations_user_id ON educations(user_id);

-- ============================================================
-- LANGUES
-- ============================================================

CREATE TABLE languages (
    id                  UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id             UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    language_name       TEXT NOT NULL,
    level               TEXT NOT NULL,
    -- native | C2 | C1 | B2 | B1 | A2 | A1
    certification_name  TEXT,
    certification_score TEXT,
    certification_year  INTEGER
);

CREATE INDEX idx_languages_user_id ON languages(user_id);

-- ============================================================
-- CERTIFICATIONS
-- ============================================================

CREATE TABLE certifications (
    id              UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id         UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    name            TEXT NOT NULL,
    issuing_org     TEXT NOT NULL,
    obtained_date   DATE,
    expiry_date     DATE,
    credential_id   TEXT,
    credential_url  TEXT
);

CREATE INDEX idx_certifications_user_id ON certifications(user_id);

-- ============================================================
-- PROJETS PERSONNELS
-- ============================================================

CREATE TABLE projects (
    id              UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id         UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    name            TEXT NOT NULL,
    description     TEXT,
    role            TEXT,
    technologies    TEXT[] NOT NULL DEFAULT '{}',
    url_github      TEXT,
    url_live        TEXT,
    start_date      DATE,
    end_date        DATE,
    impact          TEXT,
    is_featured     BOOLEAN NOT NULL DEFAULT false,
    display_order   INTEGER NOT NULL DEFAULT 0
);

CREATE INDEX idx_projects_user_id ON projects(user_id);

-- ============================================================
-- PUBLICATIONS
-- ============================================================

CREATE TABLE publications (
    id                      UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id                 UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    title                   TEXT NOT NULL,
    publication_type        TEXT NOT NULL DEFAULT 'article',
    -- article | talk | podcast | video
    publication_or_event    TEXT,
    date                    DATE,
    url                     TEXT
);

CREATE INDEX idx_publications_user_id ON publications(user_id);

-- ============================================================
-- BÉNÉVOLAT
-- ============================================================

CREATE TABLE volunteer_work (
    id              UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id         UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    organization    TEXT NOT NULL,
    role            TEXT NOT NULL,
    description     TEXT,
    start_date      DATE,
    end_date        DATE
);

CREATE INDEX idx_volunteer_work_user_id ON volunteer_work(user_id);

-- ============================================================
-- TEMPLATES LETTRES DE MOTIVATION
-- ============================================================

CREATE TABLE cover_letter_templates (
    id          UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id     UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    name        TEXT NOT NULL,
    content     TEXT NOT NULL,
    is_default  BOOLEAN NOT NULL DEFAULT false,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_cover_letter_templates_user_id ON cover_letter_templates(user_id);

-- ============================================================
-- SCRAPING
-- ============================================================

CREATE TABLE scraping_sources (
    id              UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    name            TEXT NOT NULL UNIQUE,
    base_url        TEXT NOT NULL,
    is_enabled      BOOLEAN NOT NULL DEFAULT true,
    rate_limit_rps  DOUBLE PRECISION NOT NULL DEFAULT 0.5,
    config          JSONB NOT NULL DEFAULT '{}',
    last_scraped_at TIMESTAMPTZ
);

-- Sources par défaut
INSERT INTO scraping_sources (name, base_url, config) VALUES
    ('wttj', 'https://www.welcometothejungle.com', '{"api_base": "https://api.welcometothejungle.com/api/v1"}'),
    ('apec', 'https://www.apec.fr', '{"api_base": "https://www.apec.fr/cms/webservices/rechercheOffre"}'),
    ('pole_emploi', 'https://www.pole-emploi.fr', '{"api_base": "https://api.pole-emploi.io/partenaire/offresdemploi/v2"}'),
    ('indeed_fr', 'https://fr.indeed.com', '{}'),
    ('linkedin', 'https://www.linkedin.com', '{}');

CREATE TABLE scraping_runs (
    id              UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    source_id       UUID NOT NULL REFERENCES scraping_sources(id),
    user_id         UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    status          TEXT NOT NULL DEFAULT 'pending',
    -- pending | running | completed | failed
    jobs_found      INTEGER NOT NULL DEFAULT 0,
    jobs_new        INTEGER NOT NULL DEFAULT 0,
    error           TEXT,
    started_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    completed_at    TIMESTAMPTZ
);

CREATE INDEX idx_scraping_runs_user_id ON scraping_runs(user_id);
CREATE INDEX idx_scraping_runs_status ON scraping_runs(status);

-- ============================================================
-- OFFRES D'EMPLOI
-- ============================================================

CREATE TABLE jobs (
    id              UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    source_id       UUID NOT NULL REFERENCES scraping_sources(id),
    external_id     TEXT NOT NULL,
    url             TEXT NOT NULL UNIQUE,
    title           TEXT NOT NULL,
    company         TEXT NOT NULL,
    location        TEXT,
    is_remote       BOOLEAN NOT NULL DEFAULT false,
    contract_type   TEXT,
    salary_text     TEXT,
    salary_min      INTEGER,
    salary_max      INTEGER,
    description_raw TEXT,
    technologies    TEXT[] NOT NULL DEFAULT '{}',
    posted_at       TIMESTAMPTZ,
    scraped_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    content_hash    TEXT NOT NULL UNIQUE,
    UNIQUE(source_id, external_id)
);

CREATE INDEX idx_jobs_source_id ON jobs(source_id);
CREATE INDEX idx_jobs_content_hash ON jobs(content_hash);
CREATE INDEX idx_jobs_posted_at ON jobs(posted_at DESC);
CREATE INDEX idx_jobs_title_trgm ON jobs USING GIN (title gin_trgm_ops);
CREATE INDEX idx_jobs_company_trgm ON jobs USING GIN (company gin_trgm_ops);

-- ============================================================
-- OFFRES PAR UTILISATEUR
-- ============================================================

CREATE TABLE user_jobs (
    id                  UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id             UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    job_id              UUID NOT NULL REFERENCES jobs(id) ON DELETE CASCADE,
    status              TEXT NOT NULL DEFAULT 'pending',
    -- pending | accepted | rejected | generating | ready | submitting | applied | failed
    relevance_score     DOUBLE PRECISION,
    rejection_reason    TEXT,
    user_notes          TEXT,
    reviewed_at         TIMESTAMPTZ,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(user_id, job_id)
);

CREATE INDEX idx_user_jobs_user_id ON user_jobs(user_id);
CREATE INDEX idx_user_jobs_status ON user_jobs(status);
CREATE INDEX idx_user_jobs_relevance ON user_jobs(relevance_score DESC);

-- ============================================================
-- CANDIDATURES
-- ============================================================

CREATE TABLE applications (
    id                      UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_job_id             UUID NOT NULL UNIQUE REFERENCES user_jobs(id) ON DELETE CASCADE,
    generated_cover_letter  TEXT,
    generated_email_subject TEXT,
    generated_email_body    TEXT,
    ai_model_used           TEXT,
    ai_tokens_used          INTEGER,
    generation_prompt       TEXT,
    submission_method       TEXT NOT NULL DEFAULT 'email',
    submission_target       TEXT,
    submission_status       TEXT NOT NULL DEFAULT 'pending',
    -- pending | sent | confirmed | failed
    submission_error        TEXT,
    submitted_at            TIMESTAMPTZ,
    response_received_at    TIMESTAMPTZ,
    response_type           TEXT,
    -- interview | rejection | no_response
    notes                   TEXT,
    created_at              TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at              TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_applications_submission_status ON applications(submission_status);

CREATE TABLE application_events (
    id              UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    application_id  UUID NOT NULL REFERENCES applications(id) ON DELETE CASCADE,
    event_type      TEXT NOT NULL,
    description     TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_application_events_application_id ON application_events(application_id);

-- ============================================================
-- TRIGGER: updated_at auto
-- ============================================================

CREATE OR REPLACE FUNCTION update_updated_at()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = NOW();
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER user_profiles_updated_at
    BEFORE UPDATE ON user_profiles
    FOR EACH ROW EXECUTE FUNCTION update_updated_at();

CREATE TRIGGER applications_updated_at
    BEFORE UPDATE ON applications
    FOR EACH ROW EXECUTE FUNCTION update_updated_at();
