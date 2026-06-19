-- Outbox 事件表：业务变更与事件在同一事务落库，保证一致性；
-- 后台 worker 轮询 pending 投递到 Redis，宕机不丢消息。
CREATE TABLE outbox_events (
    id              BIGSERIAL PRIMARY KEY,
    organization_id UUID NOT NULL REFERENCES organizations(id) ON DELETE CASCADE,
    aggregate_type  VARCHAR(50) NOT NULL,
    aggregate_id    UUID NOT NULL,
    event_type      VARCHAR(50) NOT NULL,
    payload         JSONB NOT NULL,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    dispatched_at   TIMESTAMPTZ,
    status          VARCHAR(20) NOT NULL DEFAULT 'pending'
);

-- worker 轮询用的部分索引（仅 pending）
CREATE INDEX idx_outbox_pending ON outbox_events (id) WHERE status = 'pending';
CREATE INDEX idx_outbox_org ON outbox_events (organization_id, id);
