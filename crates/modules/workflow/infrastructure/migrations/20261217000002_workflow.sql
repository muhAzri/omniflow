-- No foreign key to identity tables: modules stay independent.
CREATE TABLE workflow_flows (
    id         UUID PRIMARY KEY,
    owner_id   UUID NOT NULL,
    name       TEXT NOT NULL,
    version    BIGINT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX workflow_flows_owner ON workflow_flows (owner_id, created_at DESC);

CREATE TABLE workflow_steps (
    flow_id  UUID NOT NULL REFERENCES workflow_flows (id) ON DELETE CASCADE,
    position INT NOT NULL,
    title    TEXT NOT NULL,
    done     BOOLEAN NOT NULL,
    PRIMARY KEY (flow_id, position)
);
