use crate::application::usecases::bootstrap::GetBootstrapStateUseCase;
use crate::infrastructure::configuration::AppConfig;
use crate::tauri::dto::bootstrap::BootstrapStateDto;
use crate::tauri::mappers::bootstrap::to_bootstrap_state_dto;

#[::tauri::command]
pub fn get_bootstrap_state() -> BootstrapStateDto {
    let app_config = AppConfig::from_environment();
    let view = GetBootstrapStateUseCase::execute(app_config.is_database_configured());

    to_bootstrap_state_dto(view)
}
