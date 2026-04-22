CREATE TABLE obligations (
    id UUID PRIMARY KEY,
    contract_id UUID NOT NULL,
    tenant_id UUID NOT NULL,
    landlord_id UUID NOT NULL,
    obligation_type VARCHAR(20) NOT NULL DEFAULT 'RENT',
    amount DOUBLE PRECISION NOT NULL,
    due_date DATE NOT NULL,
    status VARCHAR(20) NOT NULL DEFAULT 'PENDING',
    description TEXT,
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_obligations_contract ON obligations(contract_id);
CREATE INDEX idx_obligations_tenant ON obligations(tenant_id);
CREATE INDEX idx_obligations_landlord ON obligations(landlord_id);
CREATE INDEX idx_obligations_status ON obligations(status);
CREATE INDEX idx_obligations_due_date ON obligations(due_date);

CREATE TABLE payments (
    id UUID PRIMARY KEY,
    obligation_id UUID NOT NULL REFERENCES obligations(id),
    tenant_id UUID NOT NULL,
    amount DOUBLE PRECISION NOT NULL,
    payment_date DATE NOT NULL,
    payment_method VARCHAR(20),
    proof_url TEXT,
    note TEXT,
    created_at TIMESTAMP NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_payments_obligation ON payments(obligation_id);
CREATE INDEX idx_payments_tenant ON payments(tenant_id);
CREATE INDEX idx_payments_date ON payments(payment_date);
