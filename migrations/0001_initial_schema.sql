CREATE TABLE jobs
(
    id               UUID PRIMARY KEY,
    job_type         VARCHAR(128) NOT NULL,
    payload          JSONB        NOT NULL,
    status           VARCHAR(32)  NOT NULL,
    priority         SMALLINT     NOT NULL,
    attempts         INTEGER      NOT NULL DEFAULT 0,
    max_retries      INTEGER      NOT NULL,
    scheduled_at     TIMESTAMPTZ  NOT NULL,
    created_at       TIMESTAMPTZ  NOT NULL DEFAULT now(),
    started_at       TIMESTAMPTZ,
    completed_at     TIMESTAMPTZ,
    worker_id        UUID,
    lease_expires_at TIMESTAMPTZ,
    idempotency_key  VARCHAR(255),
    last_error       TEXT,
    result           JSONB,

    CONSTRAINT ck_jobs_status CHECK (status IN ('pending', 'running', 'retrying', 'completed', 'failed', 'cancelled')),
    CONSTRAINT ck_jobs_priority CHECK (priority BETWEEN 0 AND 3),
    CONSTRAINT ck_jobs_attempts CHECK (attempts >= 0),
    CONSTRAINT ck_jobs_max_retries CHECK (max_retries >= 0)
);

-- outcome is NULL while the attempt is still in flight
CREATE TABLE job_attempts
(
    id             UUID PRIMARY KEY,
    job_id         UUID        NOT NULL REFERENCES jobs (id) ON DELETE CASCADE,
    attempt_number INTEGER     NOT NULL,
    worker_id      UUID        NOT NULL,
    started_at     TIMESTAMPTZ NOT NULL,
    finished_at    TIMESTAMPTZ,
    outcome        VARCHAR(32),
    error_message  TEXT,
    duration_ms    BIGINT,

    CONSTRAINT ck_job_attempts_outcome CHECK (outcome IN ('completed', 'failed', 'timed_out', 'cancelled'))
);

CREATE INDEX ix_jobs_pending
    ON jobs (priority DESC, scheduled_at, created_at)
    WHERE status IN ('pending', 'retrying');

CREATE INDEX ix_jobs_status_created
    ON jobs (status, created_at DESC);

CREATE INDEX ix_jobs_lease
    ON jobs (lease_expires_at)
    WHERE status = 'running';

CREATE INDEX ix_job_attempts_job_id
    ON job_attempts (job_id, attempt_number);

CREATE UNIQUE INDEX ux_jobs_idempotency
    ON jobs (idempotency_key)
    WHERE idempotency_key IS NOT NULL;
