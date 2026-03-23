SET search_path TO cybermanager;

ALTER TABLE cm_sales
    ADD COLUMN IF NOT EXISTS quantity INTEGER;

UPDATE cm_sales
SET quantity = 1
WHERE quantity IS NULL;

ALTER TABLE cm_sales
    ALTER COLUMN quantity SET NOT NULL;

ALTER TABLE cm_sales
    ALTER COLUMN quantity SET DEFAULT 1;

DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1
        FROM pg_constraint
        WHERE conname = 'cm_sales_quantity_check'
    ) THEN
        ALTER TABLE cm_sales
            ADD CONSTRAINT cm_sales_quantity_check CHECK (quantity > 0);
    END IF;
END $$;
