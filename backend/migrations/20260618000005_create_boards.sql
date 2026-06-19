-- 看板（属于组织）
CREATE TABLE boards (
    id              UUID PRIMARY KEY,
    organization_id UUID NOT NULL REFERENCES organizations(id) ON DELETE CASCADE,
    name            VARCHAR(200) NOT NULL,
    description     TEXT,
    position        DOUBLE PRECISION NOT NULL DEFAULT 0,
    visibility      VARCHAR(20) NOT NULL DEFAULT 'org',
    version         INTEGER NOT NULL DEFAULT 0,
    created_by      UUID NOT NULL REFERENCES users(id),
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    deleted_at      TIMESTAMPTZ
);

CREATE INDEX idx_boards_org_position ON boards (organization_id, position) WHERE deleted_at IS NULL;
