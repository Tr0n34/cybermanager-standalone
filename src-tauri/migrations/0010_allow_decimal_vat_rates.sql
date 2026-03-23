SET search_path TO cybermanager;

ALTER TABLE cm_product_types
    ALTER COLUMN vat_rate_percent TYPE DOUBLE PRECISION USING vat_rate_percent::DOUBLE PRECISION;

ALTER TABLE cm_invoice_lines
    ALTER COLUMN vat_rate_percent TYPE DOUBLE PRECISION USING vat_rate_percent::DOUBLE PRECISION;

ALTER TABLE cm_product_types
    DROP CONSTRAINT IF EXISTS cm_product_types_vat_check;

ALTER TABLE cm_product_types
    ADD CONSTRAINT cm_product_types_vat_check CHECK (vat_rate_percent >= 0 AND vat_rate_percent <= 100);

UPDATE cm_invoice_lines
SET vat_rate_percent = 20
WHERE vat_rate_percent < 0 OR vat_rate_percent > 100;
