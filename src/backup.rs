use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegistryBackup {
    pub windows_build: u32,
    pub created_unix_secs: u64,
    pub fonts_values: Vec<(String, Option<String>)>,
    pub substitutes_values: Vec<(String, Option<String>)>,
    pub installed_files: Vec<String>,
}

pub fn app_data_dir() -> PathBuf {
    let base = std::env::var_os("ProgramData")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\ProgramData"));
    base.join("KashkaIOSFonts")
}

pub fn backup_file_path() -> PathBuf {
    app_data_dir().join("backup.txt")
}

pub fn font_cache_dir() -> PathBuf {
    app_data_dir().join("cache")
}

/// Zero-dependency line serializer (avoids ~200 KB of serde_json in the release binary).
pub fn serialize_backup(b: &RegistryBackup) -> String {
    let mut out = format!("build={}\ncreated={}\n", b.windows_build, b.created_unix_secs);
    for (k, v) in &b.fonts_values {
        match v {
            Some(val) => out.push_str(&format!("font:{k}={val}\n")),
            None => out.push_str(&format!("font:{k}=\n")),
        }
    }
    for (k, v) in &b.substitutes_values {
        match v {
            Some(val) => out.push_str(&format!("sub:{k}={val}\n")),
            None => out.push_str(&format!("sub:{k}=\n")),
        }
    }
    for f in &b.installed_files {
        out.push_str(&format!("file:{f}\n"));
    }
    out
}

#[cfg(test)]
pub fn parse_backup(raw: &str) -> Result<RegistryBackup, String> {
    let mut windows_build = 0;
    let mut created_unix_secs = 0;
    let mut fonts_values = Vec::new();
    let mut substitutes_values = Vec::new();
    let mut installed_files = Vec::new();

    for line in raw.lines() {
        if let Some(v) = line.strip_prefix("build=") {
            windows_build = v.parse().map_err(|_| "Invalid build number")?;
        } else if let Some(v) = line.strip_prefix("created=") {
            created_unix_secs = v.parse().map_err(|_| "Invalid timestamp")?;
        } else if let Some(rest) = line.strip_prefix("font:") {
            let (k, v) = rest.split_once('=').ok_or("Malformed font entry")?;
            fonts_values.push((k.to_string(), (!v.is_empty()).then(|| v.to_string())));
        } else if let Some(rest) = line.strip_prefix("sub:") {
            let (k, v) = rest.split_once('=').ok_or("Malformed sub entry")?;
            substitutes_values.push((k.to_string(), (!v.is_empty()).then(|| v.to_string())));
        } else if let Some(f) = line.strip_prefix("file:") {
            installed_files.push(f.to_string());
        }
    }

    Ok(RegistryBackup {
        windows_build,
        created_unix_secs,
        fonts_values,
        substitutes_values,
        installed_files,
    })
}

/// Write backup atomically (write temp file then rename) to prevent corruption.
pub fn save_backup_atomic(path: &Path, backup: &RegistryBackup) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Backup dir error: {e}"))?;
    }
    let tmp_path = path.with_extension("txt.tmp");
    fs::write(&tmp_path, serialize_backup(backup)).map_err(|e| format!("Backup write error: {e}"))?;
    fs::rename(&tmp_path, path).map_err(|e| format!("Backup save error: {e}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_backup_atomically() {
        let dir = std::env::temp_dir().join(format!("kashka_ios_font_test_{}", std::process::id()));
        let path = dir.join("backup.txt");

        let fonts = vec![
            ("Segoe UI (TrueType)".into(), Some("segoeui.ttf".into())),
            ("Segoe UI Emoji (TrueType)".into(), Some("seguiemj.ttf".into())),
        ];
        let subs = vec![("Segoe UI".into(), None)];

        let sample = RegistryBackup {
            windows_build: 22631,
            created_unix_secs: 1_760_000_000,
            fonts_values: fonts,
            substitutes_values: subs,
            installed_files: vec!["SF-Pro.ttf".into()],
        };

        save_backup_atomic(&path, &sample).expect("save backup");
        let raw = fs::read_to_string(&path).expect("read backup");
        let loaded = parse_backup(&raw).expect("parse backup");
        assert_eq!(loaded, sample);

        let _ = fs::remove_dir_all(&dir);
    }
}
