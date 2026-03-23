SET search_path TO cybermanager;

ALTER TABLE cm_invoices
    ADD COLUMN IF NOT EXISTS issuer_legal_name VARCHAR(255) NOT NULL DEFAULT '',
    ADD COLUMN IF NOT EXISTS issuer_registration_number VARCHAR(255) NOT NULL DEFAULT '',
    ADD COLUMN IF NOT EXISTS issuer_tax_identifier VARCHAR(255) NOT NULL DEFAULT '',
    ADD COLUMN IF NOT EXISTS issuer_address VARCHAR(255) NOT NULL DEFAULT '',
    ADD COLUMN IF NOT EXISTS issuer_phone VARCHAR(64) NOT NULL DEFAULT '',
    ADD COLUMN IF NOT EXISTS issuer_email VARCHAR(255) NOT NULL DEFAULT '',
    ADD COLUMN IF NOT EXISTS recipient_name VARCHAR(255) NOT NULL DEFAULT '',
    ADD COLUMN IF NOT EXISTS recipient_email VARCHAR(255) NOT NULL DEFAULT '',
    ADD COLUMN IF NOT EXISTS recipient_address VARCHAR(255) NOT NULL DEFAULT '',
    ADD COLUMN IF NOT EXISTS total_ht_cents BIGINT NOT NULL DEFAULT 0,
    ADD COLUMN IF NOT EXISTS total_vat_cents BIGINT NOT NULL DEFAULT 0;

UPDATE cm_invoices
SET recipient_name = customer_name
WHERE recipient_name = '';

UPDATE cm_invoices
SET total_ht_cents = total_cents
WHERE total_ht_cents = 0;

ALTER TABLE cm_invoice_lines
    ADD COLUMN IF NOT EXISTS unit_price_ht_cents BIGINT NOT NULL DEFAULT 0,
    ADD COLUMN IF NOT EXISTS vat_rate_percent INTEGER NOT NULL DEFAULT 20,
    ADD COLUMN IF NOT EXISTS vat_cents BIGINT NOT NULL DEFAULT 0;

UPDATE cm_invoice_lines
SET unit_price_ht_cents = unit_price_cents
WHERE unit_price_ht_cents = 0;

UPDATE cm_invoice_lines
SET vat_rate_percent = 20
WHERE vat_rate_percent < 0 OR vat_rate_percent > 100;
