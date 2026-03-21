CREATE SCHEMA IF NOT EXISTS cybermanager;

DROP TABLE IF EXISTS cybermanager.cm_invoice_lines CASCADE;
DROP TABLE IF EXISTS cybermanager.cm_invoices CASCADE;
DROP TABLE IF EXISTS cybermanager.cm_generated_archive_files CASCADE;
DROP TABLE IF EXISTS cybermanager.cm_customer_debts CASCADE;
DROP TABLE IF EXISTS cybermanager.cm_sale_lines CASCADE;
DROP TABLE IF EXISTS cybermanager.cm_sales CASCADE;
DROP TABLE IF EXISTS cybermanager.cm_sessions CASCADE;
DROP TABLE IF EXISTS cybermanager.cm_connection_pricing_tier CASCADE;
DROP TABLE IF EXISTS cybermanager.cm_connection_pricing CASCADE;
DROP TABLE IF EXISTS cybermanager.cm_company_profile CASCADE;
DROP TABLE IF EXISTS cybermanager.cm_subscription_offers CASCADE;
DROP TABLE IF EXISTS cybermanager.cm_products CASCADE;
DROP TABLE IF EXISTS cybermanager.cm_customers CASCADE;
DROP TABLE IF EXISTS cybermanager.cm_user_roles CASCADE;
DROP TABLE IF EXISTS cybermanager.cm_users CASCADE;
