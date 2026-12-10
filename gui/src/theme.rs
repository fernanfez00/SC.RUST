//! Aspecto visual: paleta, estilos y el icono de la aplicación (dibujado por código).

use eframe::egui::{self, Color32, CornerRadius, FontId, Margin, Stroke, TextStyle, Theme};

use crate::settings::ThemePref;

pub const ACCENT: Color32 = Color32::from_rgb(59, 130, 246);
pub const ACCENT_DARK: Color32 = Color32::from_rgb(37, 99, 235);
pub const OK: Color32 = Color32::from_rgb(34, 197, 94);
pub const WARN: Color32 = Color32::from_rgb(245, 158, 11);
pub const DANGER: Color32 = Color32::from_rgb(239, 68, 68);

pub struct Palette {
    pub bg: Color32,
    pub card: Color32,
    pub card_stroke: Color32,
    pub text: Color32,
    pub weak: Color32,
    pub track: Color32,
}

pub fn palette(dark: bool) -> Palette {
    if dark {
        Palette {
            bg: Color32::from_rgb(17, 20, 27),
            card: Color32::from_rgb(28, 32, 42),
            card_stroke: Color32::from_rgb(45, 51, 66),
            text: Color32::from_rgb(230, 234, 242),
            weak: Color32::from_rgb(140, 149, 168),
            track: Color32::from_rgb(45, 51, 66),
        }
    } else {
        Palette {
            bg: Color32::from_rgb(241, 244, 249),
            card: Color32::from_rgb(255, 255, 255),
            card_stroke: Color32::from_rgb(222, 228, 238),
            text: Color32::from_rgb(28, 33, 45),
            weak: Color32::from_rgb(100, 110, 130),
            track: Color32::from_rgb(226, 231, 240),
        }
    }
}

fn visuals(dark: bool) -> egui::Visuals {
    let p = palette(dark);
    let mut v = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    v.panel_fill = p.bg;
    v.window_fill = p.card;
    v.extreme_bg_color = if dark {
        Color32::from_rgb(12, 14, 20)
    } else {
        Color32::WHITE
    };
    v.faint_bg_color = p.card;
    v.window_stroke = Stroke::new(1.0, p.card_stroke);
    v.window_corner_radius = CornerRadius::same(12);
    v.menu_corner_radius = CornerRadius::same(8);
    v.hyperlink_color = ACCENT;
    v.selection.bg_fill = ACCENT.linear_multiply(if dark { 0.45 } else { 0.35 });
    v.selection.stroke = Stroke::new(1.0, ACCENT);
    v.override_text_color = Some(p.text);

    let r = CornerRadius::same(8);
    for w in [
        &mut v.widgets.noninteractive,
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.corner_radius = r;
    }
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.card_stroke);
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, p.weak.linear_multiply(0.55));
    v.widgets.inactive.bg_fill = if dark {
        Color32::from_rgb(40, 46, 60)
    } else {
        Color32::from_rgb(232, 236, 244)
    };
    v.widgets.inactive.weak_bg_fill = v.widgets.inactive.bg_fill;
    v.widgets.hovered.bg_fill = if dark {
        Color32::from_rgb(52, 60, 78)
    } else {
        Color32::from_rgb(220, 227, 240)
    };
    v.widgets.hovered.weak_bg_fill = v.widgets.hovered.bg_fill;
    v.widgets.active.bg_fill = ACCENT_DARK;
    v.widgets.active.weak_bg_fill = ACCENT_DARK;
    v
}

/// Aplica el tema elegido y el estilo general.
pub fn apply(ctx: &egui::Context, pref: ThemePref) {
    ctx.set_visuals_of(Theme::Dark, visuals(true));
    ctx.set_visuals_of(Theme::Light, visuals(false));
    ctx.set_theme(match pref {
        ThemePref::Dark => egui::ThemePreference::Dark,
        ThemePref::Light => egui::ThemePreference::Light,
        ThemePref::System => egui::ThemePreference::System,
    });
    ctx.all_styles_mut(|s| {
        s.spacing.item_spacing = egui::vec2(8.0, 8.0);
        s.spacing.button_padding = egui::vec2(12.0, 6.0);
        s.spacing.window_margin = Margin::same(14);
        s.spacing.interact_size.y = 28.0;
        s.text_styles
            .insert(TextStyle::Heading, FontId::proportional(22.0));
        s.text_styles
            .insert(TextStyle::Body, FontId::proportional(14.5));
        s.text_styles
            .insert(TextStyle::Button, FontId::proportional(14.5));
        s.text_styles
            .insert(TextStyle::Small, FontId::proportional(12.0));
    });
}

/// Icono de la aplicación (RGBA, `size`×`size`): cuadrado redondeado con degradado y dos
/// hojas superpuestas que sugieren "copiar".
pub fn app_icon_rgba(size: u32) -> Vec<u8> {
    let s = size as f32;
    let mut px = vec![0u8; (size * size * 4) as usize];

    // distancia con signo a un rectángulo redondeado
    fn sdf(x: f32, y: f32, cx: f32, cy: f32, hw: f32, hh: f32, r: f32) -> f32 {
        let dx = (x - cx).abs() - (hw - r);
        let dy = (y - cy).abs() - (hh - r);
        dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - r
    }
    let cover = |d: f32| (0.5 - d).clamp(0.0, 1.0); // antialias de 1 px

    for yi in 0..size {
        for xi in 0..size {
            let (x, y) = (xi as f32 + 0.5, yi as f32 + 0.5);
            let t = ((x + y) / (2.0 * s)).clamp(0.0, 1.0);
            // degradado azul -> turquesa
            let base = [
                (37.0 + (20.0 - 37.0) * t),
                (99.0 + (184.0 - 99.0) * t),
                (235.0 + (166.0 - 235.0) * t),
            ];
            let bg = cover(sdf(x, y, s / 2.0, s / 2.0, s / 2.0, s / 2.0, s * 0.22));

            // hoja de atrás (translúcida) y de delante (blanca)
            let back = cover(sdf(x, y, s * 0.42, s * 0.40, s * 0.19, s * 0.22, s * 0.05)) * 0.55;
            let front = cover(sdf(x, y, s * 0.58, s * 0.60, s * 0.19, s * 0.22, s * 0.05));
            let white =
                (back + front * (1.0 - back)).clamp(0.0, 1.0) * if front > 0.0 { 1.0 } else { 0.9 };

            let i = ((yi * size + xi) * 4) as usize;
            for c in 0..3 {
                px[i + c] = (base[c] * (1.0 - white) + 255.0 * white).clamp(0.0, 255.0) as u8;
            }
            px[i + 3] = (bg * 255.0) as u8;
        }
    }
    px
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icon_has_expected_size_and_transparent_corners() {
        let px = app_icon_rgba(64);
        assert_eq!(px.len(), 64 * 64 * 4);
        assert_eq!(px[3], 0, "la esquina es transparente");
        let mid = ((32 * 64 + 32) * 4 + 3) as usize;
        assert_eq!(px[mid], 255, "el centro es opaco");
    }
}
