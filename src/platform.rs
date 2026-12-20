use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowsInfo {
    pub product_label: String,
    pub build_number: u32,
    pub is_windows_11: bool,
    pub is_supported: bool,
}

impl WindowsInfo {
    pub fn from_build(build_number: u32) -> Self {
        let is_windows_11 = build_number >= 22000;
        let is_supported = build_number >= 10240;
        let product_label = if is_windows_11 {
            format!("Windows 11 ({build_number})")
        } else if is_supported {
            format!("Windows 10 ({build_number})")
        } else {
            format!("Windows ({build_number})")
        };
        Self {
            product_label,
            build_number,
            is_windows_11,
            is_supported,
        }
    }
}

#[cfg(windows)]
pub fn to_wide_null(s: &str) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    std::ffi::OsStr::new(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

/// Read a REG_SZ string value from `HKEY_LOCAL_MACHINE\<subkey>\<name>`.
#[cfg(windows)]
pub fn reg_get_string(subkey: &str, name: &str) -> Option<String> {
    use windows::core::PCWSTR;
    use windows::Win32::System::Registry::{
        RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_LOCAL_MACHINE, KEY_READ, REG_SZ,
        REG_VALUE_TYPE,
    };

    let sub_w = to_wide_null(subkey);
    let name_w = to_wide_null(name);
    let mut hkey = HKEY::default();
    unsafe {
        if RegOpenKeyExW(
            HKEY_LOCAL_MACHINE,
            PCWSTR(sub_w.as_ptr()),
            Some(0),
            KEY_READ,
            &mut hkey,
        )
        .is_err()
        {
            return None;
        }
        let mut kind = REG_VALUE_TYPE::default();
        let mut size = 0u32;
        let ok = RegQueryValueExW(
            hkey,
            PCWSTR(name_w.as_ptr()),
            None,
            Some(&mut kind),
            None,
            Some(&mut size),
        )
        .is_ok();
        if !ok || kind != REG_SZ || size < 2 {
            let _ = RegCloseKey(hkey);
            return None;
        }
        let mut buf = vec![0u16; (size as usize).div_ceil(2)];
        let ok2 = RegQueryValueExW(
            hkey,
            PCWSTR(name_w.as_ptr()),
            None,
            Some(&mut kind),
            Some(buf.as_mut_ptr().cast()),
            Some(&mut size),
        )
        .is_ok();
        let _ = RegCloseKey(hkey);
        if !ok2 {
            return None;
        }
        let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        Some(String::from_utf16_lossy(&buf[..end]))
    }
}

/// Set a REG_SZ string value in `HKEY_LOCAL_MACHINE\<subkey>\<name>`.
#[cfg(windows)]
pub fn reg_set_string(subkey: &str, name: &str, value: &str) -> Result<(), String> {
    use windows::core::PCWSTR;
    use windows::Win32::System::Registry::{
        RegCloseKey, RegOpenKeyExW, RegSetValueExW, HKEY, HKEY_LOCAL_MACHINE, KEY_SET_VALUE,
        REG_SZ,
    };

    let sub_w = to_wide_null(subkey);
    let name_w = to_wide_null(name);
    let val_w = to_wide_null(value);
    let bytes = unsafe {
        std::slice::from_raw_parts(val_w.as_ptr().cast::<u8>(), val_w.len() * 2)
    };
    let mut hkey = HKEY::default();
    unsafe {
        RegOpenKeyExW(
            HKEY_LOCAL_MACHINE,
            PCWSTR(sub_w.as_ptr()),
            Some(0),
            KEY_SET_VALUE,
            &mut hkey,
        )
        .ok()
        .map_err(|e| format!("Admin required for registry write: {e}"))?;
        let res = RegSetValueExW(hkey, PCWSTR(name_w.as_ptr()), Some(0), REG_SZ, Some(bytes));
        let _ = RegCloseKey(hkey);
        res.ok().map_err(|e| format!("Registry write failed ({name}): {e}"))
    }
}

/// Delete a value from `HKEY_LOCAL_MACHINE\<subkey>\<name>` (best-effort).
#[cfg(windows)]
pub fn reg_delete_value(subkey: &str, name: &str) {
    use windows::core::PCWSTR;
    use windows::Win32::System::Registry::{
        RegCloseKey, RegDeleteValueW, RegOpenKeyExW, HKEY, HKEY_LOCAL_MACHINE, KEY_SET_VALUE,
    };

    let sub_w = to_wide_null(subkey);
    let name_w = to_wide_null(name);
    let mut hkey = HKEY::default();
    unsafe {
        if RegOpenKeyExW(
            HKEY_LOCAL_MACHINE,
            PCWSTR(sub_w.as_ptr()),
            Some(0),
            KEY_SET_VALUE,
            &mut hkey,
        )
        .is_ok()
        {
            let _ = RegDeleteValueW(hkey, PCWSTR(name_w.as_ptr()));
            let _ = RegCloseKey(hkey);
        }
    }
}

#[cfg(windows)]
pub fn detect_windows_info() -> WindowsInfo {
    let build = reg_get_string(
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
        "CurrentBuildNumber",
    )
    .and_then(|s| s.trim().parse::<u32>().ok())
    .unwrap_or(19045);
    WindowsInfo::from_build(build)
}

#[cfg(not(windows))]
pub fn detect_windows_info() -> WindowsInfo {
    WindowsInfo::from_build(22631)
}

#[cfg(windows)]
pub fn is_elevated() -> bool {
    use std::mem::size_of;
    use windows::Win32::Foundation::{CloseHandle, HANDLE};
    use windows::Win32::Security::{
        GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY,
    };
    use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

    unsafe {
        let mut token = HANDLE::default();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).is_err() {
            return false;
        }
        let mut elevation = TOKEN_ELEVATION::default();
        let mut ret_len = 0u32;
        let ok = GetTokenInformation(
            token,
            TokenElevation,
            Some((&mut elevation as *mut TOKEN_ELEVATION).cast()),
            size_of::<TOKEN_ELEVATION>() as u32,
            &mut ret_len,
        )
        .is_ok();
        let _ = CloseHandle(token);
        ok && elevation.TokenIsElevated != 0
    }
}

#[cfg(not(windows))]
pub fn is_elevated() -> bool {
    false
}

#[cfg(windows)]
pub fn relaunch_elevated(
    hwnd: windows::Win32::Foundation::HWND,
    action_arg: Option<&str>,
) -> Result<(), String> {
    use windows::core::PCWSTR;
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let exe = std::env::current_exe().map_err(|e| format!("Executable path error: {e}"))?;
    let verb = to_wide_null("runas");
    let file = to_wide_null(&exe.to_string_lossy());
    let params_str = action_arg.unwrap_or("");
    let params = to_wide_null(params_str);

    let res = unsafe {
        ShellExecuteW(
            Some(hwnd),
            PCWSTR(verb.as_ptr()),
            PCWSTR(file.as_ptr()),
            if params_str.is_empty() {
                PCWSTR::null()
            } else {
                PCWSTR(params.as_ptr())
            },
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    if (res.0 as isize) <= 32 {
        Err("Admin elevation cancelled".to_string())
    } else {
        Ok(())
    }
}

#[cfg(windows)]
pub fn restart_windows_now() -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let status = std::process::Command::new("shutdown.exe")
        .args(["/r", "/t", "0"])
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map_err(|e| format!("Restart failed: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err("Restart command returned an error".to_string())
    }
}

#[cfg(windows)]
pub fn register_font_gdi(path: &Path) {
    use windows::core::PCWSTR;
    use windows::Win32::Graphics::Gdi::AddFontResourceW;
    let wide = to_wide_null(&path.to_string_lossy());
    unsafe {
        AddFontResourceW(PCWSTR(wide.as_ptr()));
    }
}

#[cfg(windows)]
pub fn unregister_font_gdi(path: &Path) {
    use windows::core::PCWSTR;
    use windows::Win32::Graphics::Gdi::RemoveFontResourceW;
    let wide = to_wide_null(&path.to_string_lossy());
    unsafe {
        let _ = RemoveFontResourceW(PCWSTR(wide.as_ptr()));
    }
}

#[cfg(windows)]
pub fn broadcast_font_change() {
    use windows::Win32::Foundation::{LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{
        SendMessageTimeoutW, HWND_BROADCAST, SMTO_ABORTIFHUNG, WM_FONTCHANGE,
    };
    let mut _res = 0usize;
    unsafe {
        let _ = SendMessageTimeoutW(
            HWND_BROADCAST,
            WM_FONTCHANGE,
            WPARAM(0),
            LPARAM(0),
            SMTO_ABORTIFHUNG,
            1500,
            Some(&mut _res),
        );
    }
}

#[cfg(windows)]
pub fn set_titlebar_dark(hwnd: windows::Win32::Foundation::HWND, dark: bool) {
    use std::mem::size_of;
    use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_USE_IMMERSIVE_DARK_MODE};
    let val: i32 = i32::from(dark);
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            (&val as *const i32).cast(),
            size_of::<i32>() as u32,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_windows_10_and_11_builds() {
        let win10 = WindowsInfo::from_build(19045);
        assert!(!win10.is_windows_11);
        assert!(win10.is_supported);
        assert!(win10.product_label.contains("Windows 10"));

        let win11 = WindowsInfo::from_build(22631);
        assert!(win11.is_windows_11);
        assert!(win11.is_supported);
        assert!(win11.product_label.contains("Windows 11"));
    }
}
