mod application;
mod domain;
mod infrastructure;
mod tauri;

fn main() {
    let error_catalog = crate::infrastructure::configuration::load_error_catalog()
        .expect("failed to load externalized error catalog");
    crate::application::error_catalog::install_error_catalog(error_catalog)
        .expect("failed to initialize externalized error catalog");

    let config = crate::infrastructure::configuration::AppConfig::from_environment();
    let database_url = config
        .database_url
        .as_deref()
        .filter(|value| !value.trim().is_empty())
        .expect("database configuration missing before startup migrations");
    crate::infrastructure::postgres::migrations::run_startup_migrations(database_url)
        .expect("failed to run startup database migrations");
    let app_state =
        crate::tauri::state::AppState::new(&config).expect("failed to initialize application state");

    ::tauri::Builder::default()
        .manage(app_state)
        .invoke_handler(::tauri::generate_handler![
            crate::tauri::commands::auth::get_auth_state,
            crate::tauri::commands::auth::login,
            crate::tauri::commands::auth::logout,
            crate::tauri::commands::bootstrap::get_bootstrap_state::get_bootstrap_state,
            crate::tauri::commands::company::get_company_profile,
            crate::tauri::commands::company::upsert_company_profile,
            crate::tauri::commands::invoices::search_invoices,
            crate::tauri::commands::invoices::get_invoice_detail,
            crate::tauri::commands::invoices::create_manual_invoice,
            crate::tauri::commands::invoices::cancel_invoice,
            crate::tauri::commands::invoices::delete_invoice,
            crate::tauri::commands::invoices::reissue_invoice_pdf,
            crate::tauri::commands::monitoring::search_monitoring_customers,
            crate::tauri::commands::monitoring::get_monitoring_customer_detail,
            crate::tauri::commands::products::search_products,
            crate::tauri::commands::products::get_product_details,
            crate::tauri::commands::products::create_product,
            crate::tauri::commands::products::update_product,
            crate::tauri::commands::products::enable_product,
            crate::tauri::commands::products::disable_product,
            crate::tauri::commands::products::delete_product,
            crate::tauri::commands::products::search_product_types,
            crate::tauri::commands::products::get_product_type_details,
            crate::tauri::commands::products::create_product_type,
            crate::tauri::commands::products::update_product_type,
            crate::tauri::commands::products::delete_product_type,
            crate::tauri::commands::reporting::search_reporting_customers,
            crate::tauri::commands::reporting::get_reporting_customer_detail,
            crate::tauri::commands::reporting::search_workstation_occupancy,
            crate::tauri::commands::sales::search_sales_of_day,
            crate::tauri::commands::sales::create_sale,
            crate::tauri::commands::sales::get_connection_pricing,
            crate::tauri::commands::sales::replace_connection_pricing,
            crate::tauri::commands::sales::search_open_debts,
            crate::tauri::commands::sales::settle_debt,
            crate::tauri::commands::sales::toggle_sale_debt,
            crate::tauri::commands::sales::delete_sale,
            crate::tauri::commands::sales::merge_sale_lines,
            crate::tauri::commands::sessions::search_current_sessions,
            crate::tauri::commands::sessions::search_day_sessions,
            crate::tauri::commands::sessions::start_session,
            crate::tauri::commands::sessions::pause_session,
            crate::tauri::commands::sessions::resume_session,
            crate::tauri::commands::sessions::stop_session,
            crate::tauri::commands::sessions::pay_session,
            crate::tauri::commands::sessions::delete_session,
            crate::tauri::commands::sessions::update_session_comment,
            crate::tauri::commands::sessions::update_session_workstation,
            crate::tauri::commands::subscriptions::search_subscription_offers,
            crate::tauri::commands::subscriptions::get_subscription_offer_details,
            crate::tauri::commands::subscriptions::create_subscription_offer,
            crate::tauri::commands::subscriptions::update_subscription_offer,
            crate::tauri::commands::subscriptions::enable_subscription_offer,
            crate::tauri::commands::subscriptions::disable_subscription_offer,
            crate::tauri::commands::subscriptions::delete_subscription_offer,
            crate::tauri::commands::customers::search_customers,
            crate::tauri::commands::customers::get_customer_details,
            crate::tauri::commands::customers::create_customer,
            crate::tauri::commands::customers::update_customer,
            crate::tauri::commands::users::create_user::create_user,
            crate::tauri::commands::users::update_user::update_user,
            crate::tauri::commands::users::search_users::search_users,
            crate::tauri::commands::users::get_user_details::get_user_details,
            crate::tauri::commands::users::enable_user::enable_user,
            crate::tauri::commands::users::disable_user::disable_user,
            crate::tauri::commands::users::delete_user::delete_user,
            crate::tauri::commands::workstations::search_workstations,
            crate::tauri::commands::workstations::get_workstation_details,
            crate::tauri::commands::workstations::create_workstation,
            crate::tauri::commands::workstations::update_workstation
        ])
        .run(::tauri::generate_context!())
        .expect("failed to run CyberManager desktop shell");
}
