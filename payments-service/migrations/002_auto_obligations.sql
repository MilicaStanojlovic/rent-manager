-- Payments servis čuva kopiju ugovora za automatsko generisanje obaveza
CREATE TABLE contracts_cache (
    id UUID PRIMARY KEY,
    property_id UUID NOT NULL,
    landlord_id UUID NOT NULL,
    tenant_id UUID NOT NULL,
    start_date DATE NOT NULL,
    end_date DATE NOT NULL,
    monthly_rent DOUBLE PRECISION NOT NULL,
    status VARCHAR(20) NOT NULL DEFAULT 'ACTIVE',
    payment_day INTEGER NOT NULL DEFAULT 1,  -- dan u mesecu kad dospeva obaveza
    auto_generate BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMP NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_cc_status ON contracts_cache(status);
CREATE INDEX idx_cc_auto ON contracts_cache(auto_generate);

-- Evidencija generisanih obaveza (sprečava dupliranje)
CREATE TABLE generated_obligations_log (
    id UUID PRIMARY KEY,
    contract_id UUID NOT NULL REFERENCES contracts_cache(id),
    obligation_id UUID NOT NULL REFERENCES obligations(id),
    period_month INTEGER NOT NULL,
    period_year INTEGER NOT NULL,
    generated_at TIMESTAMP NOT NULL DEFAULT NOW(),
    UNIQUE(contract_id, period_month, period_year)
);

CREATE INDEX idx_gol_contract ON generated_obligations_log(contract_id);

-- Dodaj is_auto polje u obligations za razlikovanje automatskih od ručnih
ALTER TABLE obligations ADD COLUMN is_auto BOOLEAN NOT NULL DEFAULT FALSE;
ALTER TABLE obligations ADD COLUMN period_month INTEGER;
ALTER TABLE obligations ADD COLUMN period_year INTEGER;
