/// Font family groups included in the 1-Click iOS Pack.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontRole {
    UiSans,
    CodingMono,
    EditorialSerif,
    SystemEmoji,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontFormat {
    TrueType,
    OpenTypeCff,
    TrueTypeCollection,
}

#[derive(Debug, Clone, Copy)]
pub struct FontAsset {
    #[cfg_attr(not(test), allow(dead_code))]
    pub role: FontRole,
    pub family_label: &'static str,
    pub registry_name: &'static str,
    pub file_name: &'static str,
    pub url: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct FamilySummary {
    pub role: FontRole,
    pub name: &'static str,
    pub replaces: &'static str,
}

pub const FAMILY_SUMMARIES: &[FamilySummary] = &[
    FamilySummary {
        role: FontRole::UiSans,
        name: "SF Pro",
        replaces: "Segoe UI",
    },
    FamilySummary {
        role: FontRole::CodingMono,
        name: "SF Mono",
        replaces: "Consolas",
    },
    FamilySummary {
        role: FontRole::EditorialSerif,
        name: "New York",
        replaces: "Georgia",
    },
    FamilySummary {
        role: FontRole::SystemEmoji,
        name: "Apple Emoji",
        replaces: "Segoe UI Emoji",
    },
];

/// Embedded genuine Apple iOS Emoji PNGs (44x44 quantized, ~11 KB total).
pub const EMOJI_PHONE: &[u8] = include_bytes!("../assets/emoji/phone.png");
pub const EMOJI_LAPTOP: &[u8] = include_bytes!("../assets/emoji/laptop.png");
pub const EMOJI_BOOK: &[u8] = include_bytes!("../assets/emoji/book.png");
pub const EMOJI_SMILE: &[u8] = include_bytes!("../assets/emoji/smile.png");
pub const EMOJI_SUN: &[u8] = include_bytes!("../assets/emoji/sun.png");
pub const EMOJI_MOON: &[u8] = include_bytes!("../assets/emoji/moon.png");
pub const EMOJI_RESTART: &[u8] = include_bytes!("../assets/emoji/restart.png");
pub const EMOJI_CHECK: &[u8] = include_bytes!("../assets/emoji/check.png");
pub const EMOJI_WARN: &[u8] = include_bytes!("../assets/emoji/warn.png");

/// Verified direct font asset URLs.
/// SF Pro, SF Mono, and New York: `anuragxone/apple-fonts`.
/// Apple Color Emoji: `samuelngs/apple-emoji-ttf` latest Windows release.
pub const FONT_ASSETS: &[FontAsset] = &[
    FontAsset {
        role: FontRole::UiSans,
        family_label: "SF Pro",
        registry_name: "SF Pro (TrueType)",
        file_name: "SF-Pro.ttf",
        url: "https://raw.githubusercontent.com/anuragxone/apple-fonts/main/SF-Pro.ttf",
    },
    FontAsset {
        role: FontRole::UiSans,
        family_label: "SF Pro",
        registry_name: "SF Pro Italic (TrueType)",
        file_name: "SF-Pro-Italic.ttf",
        url: "https://raw.githubusercontent.com/anuragxone/apple-fonts/main/SF-Pro-Italic.ttf",
    },
    FontAsset {
        role: FontRole::CodingMono,
        family_label: "SF Mono",
        registry_name: "SF Mono Regular (OpenType)",
        file_name: "SF-Mono-Regular.otf",
        url: "https://raw.githubusercontent.com/anuragxone/apple-fonts/main/SF-Mono-Regular.otf",
    },
    FontAsset {
        role: FontRole::CodingMono,
        family_label: "SF Mono",
        registry_name: "SF Mono Regular Italic (OpenType)",
        file_name: "SF-Mono-RegularItalic.otf",
        url: "https://raw.githubusercontent.com/anuragxone/apple-fonts/main/SF-Mono-RegularItalic.otf",
    },
    FontAsset {
        role: FontRole::CodingMono,
        family_label: "SF Mono",
        registry_name: "SF Mono Medium (OpenType)",
        file_name: "SF-Mono-Medium.otf",
        url: "https://raw.githubusercontent.com/anuragxone/apple-fonts/main/SF-Mono-Medium.otf",
    },
    FontAsset {
        role: FontRole::CodingMono,
        family_label: "SF Mono",
        registry_name: "SF Mono Medium Italic (OpenType)",
        file_name: "SF-Mono-MediumItalic.otf",
        url: "https://raw.githubusercontent.com/anuragxone/apple-fonts/main/SF-Mono-MediumItalic.otf",
    },
    FontAsset {
        role: FontRole::CodingMono,
        family_label: "SF Mono",
        registry_name: "SF Mono Semibold (OpenType)",
        file_name: "SF-Mono-Semibold.otf",
        url: "https://raw.githubusercontent.com/anuragxone/apple-fonts/main/SF-Mono-Semibold.otf",
    },
    FontAsset {
        role: FontRole::CodingMono,
        family_label: "SF Mono",
        registry_name: "SF Mono Semibold Italic (OpenType)",
        file_name: "SF-Mono-SemiboldItalic.otf",
        url: "https://raw.githubusercontent.com/anuragxone/apple-fonts/main/SF-Mono-SemiboldItalic.otf",
    },
    FontAsset {
        role: FontRole::CodingMono,
        family_label: "SF Mono",
        registry_name: "SF Mono Bold (OpenType)",
        file_name: "SF-Mono-Bold.otf",
        url: "https://raw.githubusercontent.com/anuragxone/apple-fonts/main/SF-Mono-Bold.otf",
    },
    FontAsset {
        role: FontRole::CodingMono,
        family_label: "SF Mono",
        registry_name: "SF Mono Bold Italic (OpenType)",
        file_name: "SF-Mono-BoldItalic.otf",
        url: "https://raw.githubusercontent.com/anuragxone/apple-fonts/main/SF-Mono-BoldItalic.otf",
    },
    FontAsset {
        role: FontRole::EditorialSerif,
        family_label: "New York",
        registry_name: "New York (TrueType)",
        file_name: "NewYork.ttf",
        url: "https://raw.githubusercontent.com/anuragxone/apple-fonts/main/NewYork.ttf",
    },
    FontAsset {
        role: FontRole::EditorialSerif,
        family_label: "New York",
        registry_name: "New York Italic (TrueType)",
        file_name: "NewYorkItalic.ttf",
        url: "https://raw.githubusercontent.com/anuragxone/apple-fonts/main/NewYorkItalic.ttf",
    },
    FontAsset {
        role: FontRole::SystemEmoji,
        family_label: "Apple Emoji",
        registry_name: "Apple Color Emoji (TrueType)",
        file_name: "AppleColorEmoji-Windows.ttf",
        url: "https://github.com/samuelngs/apple-emoji-ttf/releases/latest/download/AppleColorEmoji-Windows.ttf",
    },
];

pub const EMOJI_FONT_FILE: &str = "AppleColorEmoji-Windows.ttf";
pub const WINDOWS_DEFAULT_EMOJI_FILE: &str = "seguiemj.ttf";

#[derive(Debug, Clone, Copy)]
pub struct WindowsFontEntry {
    pub registry_name: &'static str,
    pub default_file: &'static str,
    pub win11_only: bool,
}

pub const WINDOWS_SUBSTITUTED_FONTS: &[WindowsFontEntry] = &[
    WindowsFontEntry { registry_name: "Segoe UI (TrueType)", default_file: "segoeui.ttf", win11_only: false },
    WindowsFontEntry { registry_name: "Segoe UI Black (TrueType)", default_file: "seguibl.ttf", win11_only: false },
    WindowsFontEntry { registry_name: "Segoe UI Black Italic (TrueType)", default_file: "seguibli.ttf", win11_only: false },
    WindowsFontEntry { registry_name: "Segoe UI Bold (TrueType)", default_file: "segoeuib.ttf", win11_only: false },
    WindowsFontEntry { registry_name: "Segoe UI Bold Italic (TrueType)", default_file: "segoeuiz.ttf", win11_only: false },
    WindowsFontEntry { registry_name: "Segoe UI Italic (TrueType)", default_file: "segoeuii.ttf", win11_only: false },
    WindowsFontEntry { registry_name: "Segoe UI Light (TrueType)", default_file: "segoeuil.ttf", win11_only: false },
    WindowsFontEntry { registry_name: "Segoe UI Light Italic (TrueType)", default_file: "seguili.ttf", win11_only: false },
    WindowsFontEntry { registry_name: "Segoe UI Semibold (TrueType)", default_file: "seguisb.ttf", win11_only: false },
    WindowsFontEntry { registry_name: "Segoe UI Semibold Italic (TrueType)", default_file: "seguisbi.ttf", win11_only: false },
    WindowsFontEntry { registry_name: "Segoe UI Semilight (TrueType)", default_file: "segoeuisl.ttf", win11_only: false },
    WindowsFontEntry { registry_name: "Segoe UI Semilight Italic (TrueType)", default_file: "seguisli.ttf", win11_only: false },
    WindowsFontEntry { registry_name: "Segoe UI Variable (TrueType)", default_file: "SegUIVar.ttf", win11_only: true },
    WindowsFontEntry { registry_name: "Consolas (TrueType)", default_file: "consola.ttf", win11_only: false },
    WindowsFontEntry { registry_name: "Consolas Bold (TrueType)", default_file: "consolab.ttf", win11_only: false },
    WindowsFontEntry { registry_name: "Consolas Bold Italic (TrueType)", default_file: "consolaz.ttf", win11_only: false },
    WindowsFontEntry { registry_name: "Consolas Italic (TrueType)", default_file: "consolai.ttf", win11_only: false },
    WindowsFontEntry { registry_name: "Georgia (TrueType)", default_file: "georgia.ttf", win11_only: false },
    WindowsFontEntry { registry_name: "Georgia Bold (TrueType)", default_file: "georgiab.ttf", win11_only: false },
    WindowsFontEntry { registry_name: "Georgia Bold Italic (TrueType)", default_file: "georgiaz.ttf", win11_only: false },
    WindowsFontEntry { registry_name: "Georgia Italic (TrueType)", default_file: "georgiai.ttf", win11_only: false },
];

pub const FONT_SUBSTITUTES: &[(&str, &str)] = &[
    ("Segoe UI", "SF Pro"),
    ("Segoe UI Variable", "SF Pro"),
    ("Segoe UI Variable Display", "SF Pro"),
    ("Segoe UI Variable Text", "SF Pro"),
    ("Segoe UI Variable Small", "SF Pro"),
    ("Consolas", "SF Mono"),
    ("Georgia", "New York"),
    ("Segoe UI Emoji", "Apple Color Emoji"),
];

pub const EMOJI_REGISTRY_KEY: &str = "Segoe UI Emoji (TrueType)";

/// Validate that font bytes start with a real TrueType/OpenType/TTC magic header.
pub fn validate_font_header(bytes: &[u8]) -> Result<FontFormat, String> {
    if bytes.len() < 12 {
        return Err("Corrupt or empty font file".to_string());
    }
    match &bytes[0..4] {
        [0x00, 0x01, 0x00, 0x00] | b"true" => Ok(FontFormat::TrueType),
        b"OTTO" => Ok(FontFormat::OpenTypeCff),
        b"ttcf" => Ok(FontFormat::TrueTypeCollection),
        _ => Err("Invalid font header (download blocked or corrupt)".to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_font_headers_and_rejects_html() {
        assert_eq!(
            validate_font_header(&[0x00, 0x01, 0x00, 0x00, 0, 0, 0, 0, 0, 0, 0, 0]).unwrap(),
            FontFormat::TrueType
        );
        assert_eq!(validate_font_header(b"OTTO00000000").unwrap(), FontFormat::OpenTypeCff);
        assert_eq!(validate_font_header(b"ttcf00000000").unwrap(), FontFormat::TrueTypeCollection);
        assert!(validate_font_header(b"<!DOCTYPE html>").is_err());
        assert!(validate_font_header(b"short").is_err());
    }

    #[test]
    fn catalog_covers_all_four_families_and_emojis() {
        for role in [
            FontRole::UiSans,
            FontRole::CodingMono,
            FontRole::EditorialSerif,
            FontRole::SystemEmoji,
        ] {
            assert!(FONT_ASSETS.iter().any(|a| a.role == role));
        }
        assert!(FONT_ASSETS
            .iter()
            .any(|a| a.url.contains("samuelngs/apple-emoji-ttf")));
        for png in [
            EMOJI_PHONE,
            EMOJI_LAPTOP,
            EMOJI_BOOK,
            EMOJI_SMILE,
            EMOJI_SUN,
            EMOJI_MOON,
            EMOJI_RESTART,
            EMOJI_CHECK,
            EMOJI_WARN,
        ] {
            assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
        }
    }

    #[test]
    fn substitutes_map_all_targets() {
        let map: std::collections::HashMap<_, _> = FONT_SUBSTITUTES.iter().copied().collect();
        assert_eq!(map.get("Segoe UI"), Some(&"SF Pro"));
        assert_eq!(map.get("Segoe UI Variable"), Some(&"SF Pro"));
        assert_eq!(map.get("Consolas"), Some(&"SF Mono"));
        assert_eq!(map.get("Georgia"), Some(&"New York"));
        assert_eq!(map.get("Segoe UI Emoji"), Some(&"Apple Color Emoji"));
    }
}
