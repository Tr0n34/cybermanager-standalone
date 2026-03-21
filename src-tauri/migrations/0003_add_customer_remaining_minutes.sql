ALTER TABLE cybermanager.cm_customers
ADD COLUMN IF NOT EXISTS remaining_minutes INTEGER NOT NULL DEFAULT 0;
