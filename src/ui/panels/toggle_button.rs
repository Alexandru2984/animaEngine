//! Top-right ⚙ toggle button overlay. Extracted in I.2.
//!
//! Drawn in BOTH pass-through and edit mode — it's the only egui
//! widget visible in pass-through and the way the user re-enters
//! edit mode. Returns `true` when clicked so the caller can flip
//! `App::edit_mode`.

use crate::constants::TOGGLE_BUTTON_SIZE;
use crate::ui::accessible::AccessibleName;
use crate::ui::icons;

/// The button's fill and its glyph's colour. Through the theme palette
/// (V.5/F6): the old inline green/dim pair was invisible to the
/// high-contrast variants. In edit mode the fill is the success colour and
/// the glyph whichever of the palette's dark and light text reads better
/// on it: a fixed dark glyph fell to 2.9:1 once Light's green darkened for
/// its text (and white-on-green, before that, sat at ~2.1:1).
fn colours(palette: &crate::ui::theme::Palette, edit_mode: bool) -> (egui::Color32, egui::Color32) {
    if edit_mode {
        let fill = palette.semantic_success;
        (fill, crate::ui::theme::readable_on(fill, palette))
    } else {
        (palette.bg_elevated.gamma_multiply(0.85), palette.fg_primary)
    }
}

pub fn toggle_button(ctx: &egui::Context, edit_mode: bool) -> bool {
    let size = TOGGLE_BUTTON_SIZE as f32;
    let screen = ctx.screen_rect();
    let pos = egui::pos2(screen.right() - size, 0.0);

    let (bg, glyph) = colours(&crate::ui::theme::palette_of(ctx), edit_mode);
    let tooltip = if edit_mode {
        crate::i18n::t("toggle-exit-edit")
    } else {
        crate::i18n::t("toggle-enter-edit")
    };

    let mut clicked = false;
    egui::Area::new(egui::Id::new("anima_toggle_button"))
        .fixed_pos(pos)
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            let response = ui
                .add_sized(
                    egui::vec2(size, size),
                    egui::Button::new(egui::RichText::new(icons::SETTINGS).size(28.0).color(glyph))
                        .fill(bg)
                        .corner_radius(0.0),
                )
                .on_hover_name(tooltip);
            // Visible focus for keyboard users (F8): the custom fill
            // swallows egui's subtle default, so paint an explicit
            // ring with the theme's selection stroke (HC-aware).
            if response.has_focus() {
                let stroke = ui.visuals().selection.stroke;
                ui.painter().rect_stroke(
                    response.rect.shrink(1.5),
                    0.0,
                    egui::Stroke::new(2.0_f32, stroke.color),
                    egui::StrokeKind::Inside,
                );
            }
            if response.clicked() {
                clicked = true;
            }
        });
    clicked
}

#[cfg(test)]
mod tests {
    use super::colours;
    use crate::ui::theme::{contrast_ratio, Palette};

    /// The ⚙ is the way back into edit mode and out of it: its glyph keeps
    /// at least AA text contrast on its fill in both modes, every theme.
    #[test]
    fn the_gear_reads_on_its_fill_in_every_theme() {
        for (name, p) in [
            ("dark", Palette::dark()),
            ("light", Palette::light()),
            ("dark HC", Palette::dark_high_contrast()),
            ("light HC", Palette::light_high_contrast()),
        ] {
            for edit_mode in [false, true] {
                let (fill, glyph) = colours(&p, edit_mode);
                // The idle fill is translucent: over the panel's own colour,
                // and over black and white desktops.
                for under in [p.bg_surface, egui::Color32::BLACK, egui::Color32::WHITE] {
                    let a = f32::from(fill.a()) / 255.0;
                    let mix =
                        |c: u8, d: u8| (a * f32::from(c) + (1.0 - a) * f32::from(d)).round() as u8;
                    let shown = egui::Color32::from_rgb(
                        mix(fill.to_srgba_unmultiplied()[0], under.r()),
                        mix(fill.to_srgba_unmultiplied()[1], under.g()),
                        mix(fill.to_srgba_unmultiplied()[2], under.b()),
                    );
                    let ratio = contrast_ratio(glyph, shown);
                    assert!(ratio >= 4.5, "{name}, edit mode {edit_mode}: {ratio:.2}");
                }
            }
        }
    }
}
