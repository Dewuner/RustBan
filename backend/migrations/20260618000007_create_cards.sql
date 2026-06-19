-- 卡片（属于列）
CREATE TABLE cards (
    id              UUID PRIMARY KEY,
    organization_id UUID NOT NULL REFERENCES organizations(id) ON DELETE CASCADE,
    board_id        UUID NOT NULL REFERENCES boards(id) ON DELETE CASCADE,
    list_id         UUID NOT NULL REFERENCES lists(id) ON DELETE CASCADE,
    title           VARCHAR(500) NOT NULL,
    description     TEXT,
    position        DOUBLE PRECISION NOT NULL DEFAULT 0,
    status          VARCHAR(20) NOT NULL DEFAULT 'open',
    priority        SMALLINT NOT NULL DEFAULT 0,
    due_date        TIMESTAMPTZ,
    created_by      UUID NOT NULL REFERENCES users(id),
    completed_at    TIMESTAMPTZ,
    version         INTEGER NOT NULL DEFAULT 0,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    deleted_at      TIMESTAMPTZ
);

CREATE INDEX idx_cards_list_position ON cards (list_id, position) WHERE deleted_at IS NULL;
CREATE INDEX idx_cards_board ON cards (board_id) WHERE deleted_at IS NULL;
