use crate::backup::{backup_file_path, font_cache_dir, save_backup_atomic, RegistryBackup};
use crate::catalog::{
    validate_font_header, FontAsset, EMOJI_FONT_FILE, EMOJI_REGISTRY_KEY, FONT_ASSETS,
    FONT_SUBSTITUTES, WINDOWS_DEFAULT_EMOJI_FILE, WINDOWS_SUBSTITUTED_FONTS,
};
use crate::platform::{
    broadcast_font_change, detect_windows_info, reg_delete_value, reg_get_string, reg_set_string,
    register_font_gdi, to_wide_null, unregister_font_gdi,
};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub const FONTS_REG_PATH: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Fonts";
pub const SUBSTITUTES_REG_PATH: &str =
    r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\FontSubstitutes";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SystemFontState {
    WindowsDefault,
    IosPackActive,
    PartialOrCustom,
}

#[derive(Debug, Clone)]
pub struct ProgressUpdate {
    pub fraction: f32,
    pub label: String,
    pub detail: String,
}

#[derive(Debug, Clone)]
pub struct OperationReport {
    pub summary: String,
    pub needs_restart: bool,
}

pub fn windows_fonts_dir() -> PathBuf {
    let windir = std::env::var_os("WINDIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
    windir.join("Fonts")
}

#[cfg(windows)]
pub fn detect_system_font_state() -> SystemFontState {
    let subs_val = reg_get_string(SUBSTITUTES_REG_PATH, "Segoe UI");
    let emoji_val = reg_get_string(FONTS_REG_PATH, EMOJI_REGISTRY_KEY);

    let ui_is_sf = subs_val
        .as_deref()
        .map(|s| s.eq_ignore_ascii_case("SF Pro"))
        .unwrap_or(false);
    let emoji_is_apple = emoji_val
        .as_deref()
        .map(|s| s.eq_ignore_ascii_case(EMOJI_FONT_FILE))
        .unwrap_or(false);

    match (ui_is_sf, emoji_is_apple) {
        (true, true) => SystemFontState::IosPackActive,
        (false, false) => {
            let emoji_is_default = emoji_val
                .as_deref()
                .map(|s| s.eq_ignore_ascii_case(WINDOWS_DEFAULT_EMOJI_FILE))
                .unwrap_or(true);
            if subs_val.is_none() && emoji_is_default {
                SystemFontState::WindowsDefault
            } else {
                SystemFontState::PartialOrCustom
            }
        }
        _ => SystemFontState::PartialOrCustom,
    }
}

/// Split an HTTPS URL into `(host, path_and_query)` for WinHTTP.
pub fn parse_https_url(url: &str) -> Result<(&str, &str), String> {
    let rest = url
        .strip_prefix("https://")
        .ok_or_else(|| format!("Unsupported URL scheme: {url}"))?;
    match rest.find('/') {
        Some(idx) if idx > 0 => Ok((&rest[..idx], &rest[idx..])),
        _ => Err(format!("Malformed URL: {url}")),
    }
}

/// Stream an HTTPS file directly to disk using Windows' built-in WinHTTP (0 KB TLS bloat, <64 KB RAM).
#[cfg(windows)]
fn download_to_file_winhttp(url: &str, dest: &Path) -> Result<(), String> {
    use windows::core::PCWSTR;
    use windows::Win32::Networking::WinHttp::{
        WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest, WinHttpQueryHeaders,
        WinHttpReadData, WinHttpReceiveResponse, WinHttpSendRequest, WinHttpSetOption,
        WinHttpSetTimeouts, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_FLAG_SECURE,
        WINHTTP_OPTION_REDIRECT_POLICY, WINHTTP_OPTION_REDIRECT_POLICY_ALWAYS,
        WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_STATUS_CODE,
    };

    let (host, path) = parse_https_url(url)?;
    let ua = to_wide_null("Kashka-iOS-Font/0.2");
    let host_w = to_wide_null(host);
    let method_w = to_wide_null("GET");
    let path_w = to_wide_null(path);

    struct WinHttpHandle(*mut core::ffi::c_void);
    impl Drop for WinHttpHandle {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe {
                    let _ = WinHttpCloseHandle(self.0);
                }
            }
        }
    }

    unsafe {
        let session = WinHttpHandle(WinHttpOpen(
            PCWSTR(ua.as_ptr()),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        ));
        if session.0.is_null() {
            return Err("WinHTTP init failed".to_string());
        }
        let _ = WinHttpSetTimeouts(session.0, 15_000, 15_000, 30_000, 180_000);

        let connect = WinHttpHandle(WinHttpConnect(session.0, PCWSTR(host_w.as_ptr()), 443, 0));
        if connect.0.is_null() {
            return Err(format!("Connection failed: {host}"));
        }

        let request = WinHttpHandle(WinHttpOpenRequest(
            connect.0,
            PCWSTR(method_w.as_ptr()),
            PCWSTR(path_w.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            std::ptr::null(),
            WINHTTP_FLAG_SECURE,
        ));
        if request.0.is_null() {
            return Err("HTTP request open failed".to_string());
        }

        let redirect_policy = WINHTTP_OPTION_REDIRECT_POLICY_ALWAYS;
        let _ = WinHttpSetOption(
            Some(request.0),
            WINHTTP_OPTION_REDIRECT_POLICY,
            Some(&redirect_policy.to_ne_bytes()),
        );

        WinHttpSendRequest(request.0, None, None, 0, 0, 0)
            .map_err(|e| format!("Network error: {e}"))?;
        WinHttpReceiveResponse(request.0, std::ptr::null_mut())
            .map_err(|e| format!("No response from server: {e}"))?;

        let mut status: u32 = 0;
        let mut status_len = std::mem::size_of::<u32>() as u32;
        WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            PCWSTR::null(),
            Some((&mut status as *mut u32).cast()),
            &mut status_len,
            std::ptr::null_mut(),
        )
        .map_err(|e| format!("Header read error: {e}"))?;

        if status != 200 {
            return Err(format!("Download failed (HTTP {status})"));
        }

        let tmp = dest.with_extension("download.tmp");
        let mut file = File::create(&tmp).map_err(|e| format!("File create error: {e}"))?;
        let mut buf = [0u8; 64 * 1024];
        let mut header = [0u8; 12];
        let mut header_len = 0usize;

        loop {
            let mut read_bytes = 0u32;
            WinHttpReadData(
                request.0,
                buf.as_mut_ptr().cast(),
                buf.len() as u32,
                &mut read_bytes,
            )
            .map_err(|e| format!("Stream read error: {e}"))?;
            if read_bytes == 0 {
                break;
            }
            let chunk = &buf[..read_bytes as usize];
            if header_len < 12 {
                let take = (12 - header_len).min(chunk.len());
                header[header_len..header_len + take].copy_from_slice(&chunk[..take]);
                header_len += take;
            }
            file.write_all(chunk)
                .map_err(|e| format!("Disk write error: {e}"))?;
        }
        file.flush().map_err(|e| format!("Disk flush error: {e}"))?;
        drop(file);

        if let Err(err) = validate_font_header(&header[..header_len]) {
            let _ = fs::remove_file(&tmp);
            return Err(err);
        }
        if dest.exists() {
            let _ = fs::remove_file(dest);
        }
        fs::rename(&tmp, dest).map_err(|e| format!("Cache finalize error: {e}"))?;
        Ok(())
    }
}

fn is_valid_cached_font(path: &Path) -> bool {
    let Ok(meta) = fs::metadata(path) else {
        return false;
    };
    // Guard against legacy 150 MB truncated emoji cache from v0.1.0.
    if meta.len() == 150 * 1024 * 1024 || meta.len() < 12 {
        return false;
    }
    let Ok(mut f) = File::open(path) else {
        return false;
    };
    let mut header = [0u8; 12];
    f.read_exact(&mut header).is_ok() && validate_font_header(&header).is_ok()
}

#[cfg(windows)]
fn ensure_cached_font(asset: &FontAsset, cache_dir: &Path) -> Result<PathBuf, String> {
    fs::create_dir_all(cache_dir).map_err(|e| format!("Cache dir error: {e}"))?;
    let cached_path = cache_dir.join(asset.file_name);
    if !is_valid_cached_font(&cached_path) {
        download_to_file_winhttp(asset.url, &cached_path)?;
    }
    Ok(cached_path)
}

#[cfg(windows)]
fn capture_current_backup() -> RegistryBackup {
    let mut fonts_values = Vec::with_capacity(WINDOWS_SUBSTITUTED_FONTS.len() + 1);
    for entry in WINDOWS_SUBSTITUTED_FONTS {
        fonts_values.push((
            entry.registry_name.to_string(),
            reg_get_string(FONTS_REG_PATH, entry.registry_name),
        ));
    }
    fonts_values.push((
        EMOJI_REGISTRY_KEY.to_string(),
        reg_get_string(FONTS_REG_PATH, EMOJI_REGISTRY_KEY),
    ));

    let mut substitutes_values = Vec::with_capacity(FONT_SUBSTITUTES.len());
    for (from, _) in FONT_SUBSTITUTES {
        substitutes_values.push(((*from).to_string(), reg_get_string(SUBSTITUTES_REG_PATH, from)));
    }

    let win = detect_windows_info();
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    RegistryBackup {
        windows_build: win.build_number,
        created_unix_secs: now,
        fonts_values,
        substitutes_values,
        installed_files: FONT_ASSETS.iter().map(|a| a.file_name.to_string()).collect(),
    }
}

#[cfg(windows)]
pub fn install_ios_pack<F>(mut on_progress: F) -> Result<OperationReport, String>
where
    F: FnMut(ProgressUpdate),
{
    let win_info = detect_windows_info();
    let total = FONT_ASSETS.len();
    let cache_dir = font_cache_dir();
    let fonts_dir = windows_fonts_dir();

    on_progress(ProgressUpdate {
        fraction: 0.04,
        label: "Backing up registry".to_string(),
        detail: "Saving defaults".to_string(),
    });

    let backup_path = backup_file_path();
    if !backup_path.exists() {
        let snapshot = capture_current_backup();
        save_backup_atomic(&backup_path, &snapshot)?;
    }

    let mut cached_files = Vec::with_capacity(total);
    for (idx, asset) in FONT_ASSETS.iter().enumerate() {
        on_progress(ProgressUpdate {
            fraction: 0.06 + ((idx + 1) as f32 / total as f32) * 0.72,
            label: format!("Downloading {} ({}/{})", asset.family_label, idx + 1, total),
            detail: asset.file_name.to_string(),
        });
        let path = ensure_cached_font(asset, &cache_dir)?;
        cached_files.push((asset, path));
    }

    on_progress(ProgressUpdate {
        fraction: 0.84,
        label: "Installing fonts".to_string(),
        detail: "Registering system files".to_string(),
    });

    for (asset, cached) in &cached_files {
        let dest = fonts_dir.join(asset.file_name);
        if let Err(e) = fs::copy(cached, &dest) {
            let same_size = fs::metadata(&dest).ok().map(|m| m.len())
                == fs::metadata(cached).ok().map(|m| m.len());
            if !same_size {
                return Err(format!("Failed copying {}: {e}", asset.file_name));
            }
        }
        reg_set_string(FONTS_REG_PATH, asset.registry_name, asset.file_name)?;
        register_font_gdi(&dest);
    }

    on_progress(ProgressUpdate {
        fraction: 0.94,
        label: "Applying mappings".to_string(),
        detail: "SF Pro · SF Mono · New York · Emoji".to_string(),
    });

    for entry in WINDOWS_SUBSTITUTED_FONTS {
        if entry.win11_only && !win_info.is_windows_11 {
            continue;
        }
        reg_set_string(FONTS_REG_PATH, entry.registry_name, "")?;
    }

    reg_set_string(FONTS_REG_PATH, EMOJI_REGISTRY_KEY, EMOJI_FONT_FILE)?;

    for (from, to) in FONT_SUBSTITUTES {
        reg_set_string(SUBSTITUTES_REG_PATH, from, to)?;
    }

    broadcast_font_change();

    on_progress(ProgressUpdate {
        fraction: 1.0,
        label: "Installed".to_string(),
        detail: "Restart required".to_string(),
    });

    Ok(OperationReport {
        summary: "iOS Font Pack installed".to_string(),
        needs_restart: true,
    })
}

#[cfg(windows)]
pub fn restore_windows_defaults<F>(mut on_progress: F) -> Result<OperationReport, String>
where
    F: FnMut(ProgressUpdate),
{
    let win_info = detect_windows_info();
    let fonts_dir = windows_fonts_dir();

    on_progress(ProgressUpdate {
        fraction: 0.25,
        label: "Restoring registry".to_string(),
        detail: "Segoe UI · Consolas · Georgia · Emoji".to_string(),
    });

    for entry in WINDOWS_SUBSTITUTED_FONTS {
        if entry.win11_only && !win_info.is_windows_11 {
            continue;
        }
        reg_set_string(FONTS_REG_PATH, entry.registry_name, entry.default_file)?;
    }

    reg_set_string(FONTS_REG_PATH, EMOJI_REGISTRY_KEY, WINDOWS_DEFAULT_EMOJI_FILE)?;

    on_progress(ProgressUpdate {
        fraction: 0.60,
        label: "Clearing overrides".to_string(),
        detail: "Removing FontSubstitutes".to_string(),
    });

    for (from, _) in FONT_SUBSTITUTES {
        reg_delete_value(SUBSTITUTES_REG_PATH, from);
    }

    on_progress(ProgressUpdate {
        fraction: 0.85,
        label: "Removing Apple fonts".to_string(),
        detail: "Cleaning Fonts folder".to_string(),
    });

    for asset in FONT_ASSETS {
        reg_delete_value(FONTS_REG_PATH, asset.registry_name);
        let target = fonts_dir.join(asset.file_name);
        if target.exists() {
            unregister_font_gdi(&target);
            let _ = fs::remove_file(&target);
        }
    }

    broadcast_font_change();

    on_progress(ProgressUpdate {
        fraction: 1.0,
        label: "Restored".to_string(),
        detail: "Restart required".to_string(),
    });

    Ok(OperationReport {
        summary: "Windows defaults restored".to_string(),
        needs_restart: true,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_https_urls_for_winhttp() {
        let (h, p) = parse_https_url(
            "https://github.com/samuelngs/apple-emoji-ttf/releases/latest/download/AppleColorEmoji-Windows.ttf",
        )
        .unwrap();
        assert_eq!(h, "github.com");
        assert_eq!(
            p,
            "/samuelngs/apple-emoji-ttf/releases/latest/download/AppleColorEmoji-Windows.ttf"
        );
        assert!(parse_https_url("http://example.com/a").is_err());
        assert!(parse_https_url("https://no-path").is_err());
    }
}
