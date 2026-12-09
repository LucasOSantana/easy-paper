//! "Accent color from wallpaper": turns on Windows' own automatic accent
//! color (Settings > Personalization > Colors > Accent color > Automatic).
//!
//! Windows picks the color itself every time the wallpaper changes, so the
//! rest of the app does not need to know about this setting. Turning it off
//! keeps the last color Windows picked as the manual accent color.

use tauri::Manager;

use crate::state::ConfigState;

/// Turns the automatic accent color on or off. When it is turned on, the
/// current wallpaper is applied again so Windows picks a color right away
/// instead of waiting for the next wallpaper change.
pub fn set_accent_from_wallpaper(enabled: bool) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        windows_impl::set_auto_colorization(enabled)
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = enabled;
        Err(crate::tr!(
            en: "Only available on Windows.",
            pt: "Disponível apenas no Windows.",
        ))
    }
}

/// Re-applies the saved setting at startup, in case it was turned off in the
/// Windows settings while the app was closed. Does nothing when it is off,
/// so a manual accent color chosen by the user is never touched.
pub fn apply_saved_accent_from_wallpaper<R: tauri::Runtime>(
    app: &tauri::AppHandle<R>,
) -> Result<(), String> {
    let enabled = app.state::<ConfigState>().0.lock().unwrap().accent_from_wallpaper;
    if enabled {
        set_accent_from_wallpaper(true)?;
    }
    Ok(())
}

#[cfg(target_os = "windows")]
mod windows_impl {
    use std::ffi::c_void;

    use windows::core::w;
    use windows::Win32::Foundation::{LPARAM, WPARAM};
    use windows::Win32::System::Registry::{
        RegGetValueW, RegSetKeyValueW, HKEY_CURRENT_USER, REG_DWORD, RRF_RT_REG_DWORD,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        SendMessageTimeoutW, HWND_BROADCAST, SMTO_ABORTIFHUNG, WM_SETTINGCHANGE,
    };

    use crate::services::wallpaper_service::apply_to_each_monitor;

    const DESKTOP_KEY: windows::core::PCWSTR = w!("Control Panel\\Desktop");
    const AUTO_COLORIZATION: windows::core::PCWSTR = w!("AutoColorization");
    const BROADCAST_TIMEOUT_MS: u32 = 2000;

    pub fn set_auto_colorization(enabled: bool) -> Result<(), String> {
        let already_set = read_auto_colorization() == Some(enabled);
        if !already_set {
            write_auto_colorization(enabled)?;
            broadcast_color_change();
        }

        if enabled && !already_set {
            refresh_wallpaper();
        }

        Ok(())
    }

    fn read_auto_colorization() -> Option<bool> {
        let mut value: u32 = 0;
        let mut size = std::mem::size_of::<u32>() as u32;
        let status = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                DESKTOP_KEY,
                AUTO_COLORIZATION,
                RRF_RT_REG_DWORD,
                None,
                Some(&mut value as *mut u32 as *mut c_void),
                Some(&mut size),
            )
        };
        status.is_ok().then_some(value != 0)
    }

    fn write_auto_colorization(enabled: bool) -> Result<(), String> {
        let value: u32 = enabled.into();
        let status = unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                DESKTOP_KEY,
                AUTO_COLORIZATION,
                REG_DWORD.0,
                Some(&value as *const u32 as *const c_void),
                std::mem::size_of::<u32>() as u32,
            )
        };
        status.ok().map_err(|e| crate::tr!(
            en: format!("Could not change the Windows accent color setting: {}", e.message()),
            pt: format!("Não foi possível alterar a cor de destaque do Windows: {}", e.message()),
        ))
    }

    /// Tells Explorer, the Start menu and open apps that the colors changed.
    fn broadcast_color_change() {
        let area = w!("ImmersiveColorSet");
        unsafe {
            let _ = SendMessageTimeoutW(
                HWND_BROADCAST,
                WM_SETTINGCHANGE,
                WPARAM(0),
                LPARAM(area.as_ptr() as isize),
                SMTO_ABORTIFHUNG,
                BROADCAST_TIMEOUT_MS,
                None,
            );
        }
    }

    /// Sets the same wallpaper again on every monitor, which makes Windows
    /// pick an accent color from it now.
    fn refresh_wallpaper() {
        let _ = apply_to_each_monitor(&mut |current| current.map(|path| path.to_path_buf()));
    }
}
