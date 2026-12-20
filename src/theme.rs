/// RGBA color in 0.0..=1.0 range (directly compatible with Direct2D `D2D1_COLOR_F`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rgba {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Rgba {
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self {
            r: r as f32 / 255.0,
            g: g as f32 / 255.0,
            b: b as f32 / 255.0,
            a: 1.0,
        }
    }

    #[allow(clippy::self_named_constructors)]
    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self {
            r: r as f32 / 255.0,
            g: g as f32 / 255.0,
            b: b as f32 / 255.0,
            a: a as f32 / 255.0,
        }
    }

    pub const fn with_alpha(self, a: f32) -> Self {
        Self { a, ..self }
    }
}

/// Kashka-CV easing curve: `cubic-bezier(0.22, 1.0, 0.36, 1.0)` (fast, smooth ease-out, no bounce).
pub fn ease_kashka(t: f32) -> f32 {
    let x = t.clamp(0.0, 1.0);
    let mut u = x;
    for _ in 0..5 {
        let bx = cubic_coord(u, 0.22, 0.36) - x;
        let dx = cubic_deriv(u, 0.22, 0.36);
        if dx.abs() < 1e-5 {
            break;
        }
        u = (u - bx / dx).clamp(0.0, 1.0);
    }
    cubic_coord(u, 1.0, 1.0).clamp(0.0, 1.0)
}

fn cubic_coord(u: f32, p1: f32, p2: f32) -> f32 {
    let inv = 1.0 - u;
    3.0 * inv * inv * u * p1 + 3.0 * inv * u * u * p2 + u * u * u
}

fn cubic_deriv(u: f32, p1: f32, p2: f32) -> f32 {
    let inv = 1.0 - u;
    3.0 * inv * inv * p1 + 6.0 * inv * u * (p2 - p1) + 3.0 * u * u * (1.0 - p2)
}

pub fn lerp_color(a: Rgba, b: Rgba, t: f32) -> Rgba {
    if t <= 0.0 {
        return a;
    }
    if t >= 1.0 {
        return b;
    }
    Rgba {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: a.a + (b.a - a.a) * t,
    }
}

/// Exact Kashka-CV Cool-Neutral Graphite Ramp tokens.
#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub canvas: Rgba,
    pub card_top: Rgba,
    pub card_bottom: Rgba,
    pub card_border: Rgba,
    pub card_rim: Rgba,
    pub divider: Rgba,
    pub well_bg: Rgba,
    pub well_border: Rgba,
    pub well_inner_shadow: Rgba,
    pub headings: Rgba,
    pub foreground: Rgba,
    pub muted: Rgba,
    pub badge_top: Rgba,
    pub badge_bottom: Rgba,
    pub badge_border: Rgba,
    pub primary_top: Rgba,
    pub primary_bottom: Rgba,
    pub primary_hover_top: Rgba,
    pub primary_hover_bottom: Rgba,
    pub primary_text: Rgba,
    pub primary_rim: Rgba,
    pub btn_top: Rgba,
    pub btn_bottom: Rgba,
    pub btn_hover_top: Rgba,
    pub btn_hover_bottom: Rgba,
    pub btn_border: Rgba,
    pub btn_rim: Rgba,
    pub danger_text: Rgba,
    pub danger_border: Rgba,
    pub danger_top: Rgba,
    pub danger_bottom: Rgba,
    pub progress_top: Rgba,
    pub progress_bottom: Rgba,
    pub jewel_blue: Rgba,
    pub jewel_violet: Rgba,
    pub jewel_emerald: Rgba,
    pub jewel_amber: Rgba,
    pub jewel_rose: Rgba,
    pub jewel_indigo: Rgba,
    pub shadow: Rgba,
    pub scrim: Rgba,
}

impl Palette {
    pub const LIGHT: Self = Self {
        canvas: Rgba::rgb(0xf1, 0xf1, 0xf4),
        card_top: Rgba::rgb(0xff, 0xff, 0xff),
        card_bottom: Rgba::rgb(0xf6, 0xf6, 0xf9),
        card_border: Rgba::rgba(15, 15, 22, 28),
        card_rim: Rgba::rgba(255, 255, 255, 230),
        divider: Rgba::rgba(15, 15, 22, 16),
        well_bg: Rgba::rgb(0xe4, 0xe4, 0xea),
        well_border: Rgba::rgba(15, 15, 22, 23),
        well_inner_shadow: Rgba::rgba(15, 15, 22, 24),
        headings: Rgba::rgb(0x17, 0x17, 0x1a),
        foreground: Rgba::rgb(0x3d, 0x3d, 0x45),
        muted: Rgba::rgb(0x6c, 0x6c, 0x75),
        badge_top: Rgba::rgb(0xff, 0xff, 0xff),
        badge_bottom: Rgba::rgb(0xed, 0xed, 0xf2),
        badge_border: Rgba::rgba(15, 15, 22, 30),
        primary_top: Rgba::rgb(0x2d, 0x2d, 0x34),
        primary_bottom: Rgba::rgb(0x14, 0x14, 0x18),
        primary_hover_top: Rgba::rgb(0x38, 0x38, 0x42),
        primary_hover_bottom: Rgba::rgb(0x1c, 0x1c, 0x22),
        primary_text: Rgba::rgb(0xfa, 0xfa, 0xfa),
        primary_rim: Rgba::rgba(255, 255, 255, 42),
        btn_top: Rgba::rgb(0xff, 0xff, 0xff),
        btn_bottom: Rgba::rgb(0xf0, 0xf0, 0xf5),
        btn_hover_top: Rgba::rgb(0xff, 0xff, 0xff),
        btn_hover_bottom: Rgba::rgb(0xe8, 0xe8, 0xef),
        btn_border: Rgba::rgba(15, 15, 22, 34),
        btn_rim: Rgba::rgba(255, 255, 255, 240),
        danger_text: Rgba::rgb(0xdc, 0x26, 0x26),
        danger_border: Rgba::rgba(220, 38, 38, 90),
        danger_top: Rgba::rgb(0xff, 0xf5, 0xf5),
        danger_bottom: Rgba::rgb(0xfe, 0xe2, 0xe2),
        progress_top: Rgba::rgb(0x32, 0x32, 0x3a),
        progress_bottom: Rgba::rgb(0x17, 0x17, 0x1a),
        jewel_blue: Rgba::rgb(0x25, 0x63, 0xeb),
        jewel_violet: Rgba::rgb(0x7c, 0x3a, 0xed),
        jewel_emerald: Rgba::rgb(0x05, 0x96, 0x69),
        jewel_amber: Rgba::rgb(0xd9, 0x77, 0x06),
        jewel_rose: Rgba::rgb(0xe1, 0x1d, 0x48),
        jewel_indigo: Rgba::rgb(0x4f, 0x46, 0xe5),
        shadow: Rgba::rgba(15, 15, 22, 16),
        scrim: Rgba::rgba(15, 15, 22, 95),
    };

    pub const DARK: Self = Self {
        canvas: Rgba::rgb(0x12, 0x12, 0x14),
        card_top: Rgba::rgb(0x1d, 0x1d, 0x20),
        card_bottom: Rgba::rgb(0x16, 0x16, 0x19),
        card_border: Rgba::rgba(255, 255, 255, 20),
        card_rim: Rgba::rgba(255, 255, 255, 24),
        divider: Rgba::rgba(255, 255, 255, 16),
        well_bg: Rgba::rgb(0x0e, 0x0e, 0x10),
        well_border: Rgba::rgba(255, 255, 255, 16),
        well_inner_shadow: Rgba::rgba(0, 0, 0, 140),
        headings: Rgba::rgb(0xed, 0xed, 0xef),
        foreground: Rgba::rgb(0xa1, 0xa1, 0xaa),
        muted: Rgba::rgb(0x85, 0x85, 0x8d),
        badge_top: Rgba::rgb(0x26, 0x26, 0x2a),
        badge_bottom: Rgba::rgb(0x1c, 0x1c, 0x1f),
        badge_border: Rgba::rgba(255, 255, 255, 23),
        primary_top: Rgba::rgb(0xf5, 0xf5, 0xf7),
        primary_bottom: Rgba::rgb(0xdc, 0xdc, 0xe1),
        primary_hover_top: Rgba::rgb(0xff, 0xff, 0xff),
        primary_hover_bottom: Rgba::rgb(0xe8, 0xe8, 0xed),
        primary_text: Rgba::rgb(0x12, 0x12, 0x14),
        primary_rim: Rgba::rgba(255, 255, 255, 180),
        btn_top: Rgba::rgb(0x26, 0x26, 0x2a),
        btn_bottom: Rgba::rgb(0x1c, 0x1c, 0x20),
        btn_hover_top: Rgba::rgb(0x2e, 0x2e, 0x33),
        btn_hover_bottom: Rgba::rgb(0x22, 0x22, 0x27),
        btn_border: Rgba::rgba(255, 255, 255, 24),
        btn_rim: Rgba::rgba(255, 255, 255, 26),
        danger_text: Rgba::rgb(0xf8, 0x71, 0x71),
        danger_border: Rgba::rgba(239, 68, 68, 108),
        danger_top: Rgba::rgb(0x2f, 0x1f, 0x21),
        danger_bottom: Rgba::rgb(0x23, 0x17, 0x19),
        progress_top: Rgba::rgb(0xf3, 0xf3, 0xf6),
        progress_bottom: Rgba::rgb(0xcf, 0xcf, 0xd6),
        jewel_blue: Rgba::rgb(0x60, 0xa5, 0xfa),
        jewel_violet: Rgba::rgb(0xa7, 0x8b, 0xfa),
        jewel_emerald: Rgba::rgb(0x34, 0xd3, 0x99),
        jewel_amber: Rgba::rgb(0xfb, 0xbf, 0x24),
        jewel_rose: Rgba::rgb(0xfb, 0x71, 0x85),
        jewel_indigo: Rgba::rgb(0x81, 0x8c, 0xf8),
        shadow: Rgba::rgba(0, 0, 0, 72),
        scrim: Rgba::rgba(0, 0, 0, 145),
    };

    pub fn blended(dark_t: f32) -> Self {
        let l = Self::LIGHT;
        let d = Self::DARK;
        let t = dark_t.clamp(0.0, 1.0);
        Self {
            canvas: lerp_color(l.canvas, d.canvas, t),
            card_top: lerp_color(l.card_top, d.card_top, t),
            card_bottom: lerp_color(l.card_bottom, d.card_bottom, t),
            card_border: lerp_color(l.card_border, d.card_border, t),
            card_rim: lerp_color(l.card_rim, d.card_rim, t),
            divider: lerp_color(l.divider, d.divider, t),
            well_bg: lerp_color(l.well_bg, d.well_bg, t),
            well_border: lerp_color(l.well_border, d.well_border, t),
            well_inner_shadow: lerp_color(l.well_inner_shadow, d.well_inner_shadow, t),
            headings: lerp_color(l.headings, d.headings, t),
            foreground: lerp_color(l.foreground, d.foreground, t),
            muted: lerp_color(l.muted, d.muted, t),
            badge_top: lerp_color(l.badge_top, d.badge_top, t),
            badge_bottom: lerp_color(l.badge_bottom, d.badge_bottom, t),
            badge_border: lerp_color(l.badge_border, d.badge_border, t),
            primary_top: lerp_color(l.primary_top, d.primary_top, t),
            primary_bottom: lerp_color(l.primary_bottom, d.primary_bottom, t),
            primary_hover_top: lerp_color(l.primary_hover_top, d.primary_hover_top, t),
            primary_hover_bottom: lerp_color(l.primary_hover_bottom, d.primary_hover_bottom, t),
            primary_text: lerp_color(l.primary_text, d.primary_text, t),
            primary_rim: lerp_color(l.primary_rim, d.primary_rim, t),
            btn_top: lerp_color(l.btn_top, d.btn_top, t),
            btn_bottom: lerp_color(l.btn_bottom, d.btn_bottom, t),
            btn_hover_top: lerp_color(l.btn_hover_top, d.btn_hover_top, t),
            btn_hover_bottom: lerp_color(l.btn_hover_bottom, d.btn_hover_bottom, t),
            btn_border: lerp_color(l.btn_border, d.btn_border, t),
            btn_rim: lerp_color(l.btn_rim, d.btn_rim, t),
            danger_text: lerp_color(l.danger_text, d.danger_text, t),
            danger_border: lerp_color(l.danger_border, d.danger_border, t),
            danger_top: lerp_color(l.danger_top, d.danger_top, t),
            danger_bottom: lerp_color(l.danger_bottom, d.danger_bottom, t),
            progress_top: lerp_color(l.progress_top, d.progress_top, t),
            progress_bottom: lerp_color(l.progress_bottom, d.progress_bottom, t),
            jewel_blue: lerp_color(l.jewel_blue, d.jewel_blue, t),
            jewel_violet: lerp_color(l.jewel_violet, d.jewel_violet, t),
            jewel_emerald: lerp_color(l.jewel_emerald, d.jewel_emerald, t),
            jewel_amber: lerp_color(l.jewel_amber, d.jewel_amber, t),
            jewel_rose: lerp_color(l.jewel_rose, d.jewel_rose, t),
            jewel_indigo: lerp_color(l.jewel_indigo, d.jewel_indigo, t),
            shadow: lerp_color(l.shadow, d.shadow, t),
            scrim: lerp_color(l.scrim, d.scrim, t),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kashka_easing_is_monotonic_and_bounded() {
        assert!((ease_kashka(0.0) - 0.0).abs() < 1e-3);
        assert!((ease_kashka(1.0) - 1.0).abs() < 1e-3);
        let mid = ease_kashka(0.5);
        assert!(mid > 0.7 && mid < 0.98);
        let mut prev = 0.0;
        for step in 1..=20 {
            let cur = ease_kashka(step as f32 / 20.0);
            assert!(cur >= prev);
            prev = cur;
        }
    }

    #[test]
    fn palette_blends_between_light_and_dark() {
        assert_eq!(Palette::blended(0.0).canvas, Palette::LIGHT.canvas);
        assert_eq!(Palette::blended(1.0).canvas, Palette::DARK.canvas);
    }
}
