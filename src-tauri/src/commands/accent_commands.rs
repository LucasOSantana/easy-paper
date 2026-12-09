use crate::models::AppConfig;
use crate::services::accent_service::set_accent_from_wallpaper;
use crate::services::config_service::modify_config;

#[tauri::command]
pub async fn set_accent_from_wallpaper_enabled(
    app: tauri::AppHandle,
    enabled: bool,
) -> Result<AppConfig, String> {
    tauri::async_runtime::spawn_blocking(move || {
        set_accent_from_wallpaper(enabled)?;
        modify_config(&app, |config| {
            config.accent_from_wallpaper = enabled;
            Ok(())
        })
    })
    .await
    .map_err(|e| crate::tr!(
        en: format!("Accent color update was interrupted: {}", e),
        pt: format!("A atualização da cor de destaque foi interrompida: {}", e),
    ))?
}
