CREATE TABLE events (
    id UUID PRIMARY KEY,
    aggregate_type VARCHAR(50) NOT NULL,
    aggregate_id UUID NOT NULL,
    event_type VARCHAR(100) NOT NULL,
    event_data JSONB NOT NULL DEFAULT '{}',
    actor_id UUID,
    actor_email VARCHAR(255),
    version BIGINT NOT NULL,
    created_at TIMESTAMP NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_events_aggregate ON events(aggregate_type, aggregate_id);
CREATE INDEX idx_events_created ON events(created_at DESC);
CREATE UNIQUE INDEX idx_events_version ON events(aggregate_type, aggregate_id, version);
