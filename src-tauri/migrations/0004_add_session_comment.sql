ALTER TABLE cybermanager.cm_sessions
ADD COLUMN IF NOT EXISTS comment TEXT NOT NULL DEFAULT '';
