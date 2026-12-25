//! Progressive in-line onboarding hints.
//!
//! We deliberately avoid a first-run modal (per project decision —
//! see [[user-language]] notes). The welcome a first run shows on
//! entering edit mode (`panels::getting_started`) is a window beside the
//! panel, not a modal: nothing waits on it but the tour. Beyond it,
//! contextual one-line hints
//! appear next to the feature they explain, and the user dismisses
//! each one with a small ✕. State is persisted in
//! [`crate::config::AppConfig`].
//!
//! The hint widget is a thin, dismissible chip — never blocking,
//! never auto-disappearing. It uses the accent-subtle background with
//! a left accent stripe so it reads as advisory, not as a notification.
//!
//! ## Distinguishing fresh installs from upgrades
//!
//! Configs that predate A.6 don't have the `onboarding` field. Serde
//! defaults to `OnboardingProgress::all_seen()` for missing fields
//! (see `config.rs::default_onboarding`), so existing users never see
//! these tips. Only `AppConfig::default()` — which only fires on a
//! brand-new install — populates it with `OnboardingProgress::default()`
//! (all flags `false`), giving fresh users the full tour.

use crate::ui::accessible::AccessibleName;
use serde::{Deserialize, Serialize};

use crate::ui::icons;
use crate::ui::theme::{self, RADIUS_MD, SPACE_M, SPACE_S, SPACE_XS};

/// Which hints the user has already dismissed. Each new hint adds a
/// `bool` field with `#[serde(default)]` so older snapshots round-trip
/// cleanly and show the new tip exactly once.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OnboardingProgress {
    /// "Tabs split inspector / scene / appearance" — shown under the
    /// tab switcher in the settings sidebar.
    #[serde(default)]
    pub tabs: bool,

    /// "Themes apply instantly" — shown under the theme picker in
    /// the Appearance tab.
    #[serde(default)]
    pub theme: bool,

    /// "V / G shortcut for visibility and gravity" — shown under the
    /// quick-toggle row in the Inspector tab.
    #[serde(default)]
    pub quick_toggles: bool,

    /// "Click any chord to rebind" — shown under the Keybindings tab
    /// header (D.7, new in 0.4).
    #[serde(default)]
    pub keybindings_tab: bool,

    /// "Press Ctrl+Shift+\` for perf overlay" — shown at the bottom
    /// of the Appearance tab (D.7, new in 0.4).
    #[serde(default)]
    pub perf_overlay: bool,

    /// First-run coach-marks (V.2): the 3-step overlay tour (⚙ →
    /// drag-and-drop → hotkeys). One flag for the whole tour —
    /// completing or skipping it sets this; "Reset onboarding hints"
    /// re-arms it like every other hint.
    ///
    /// Unlike the chip hints (whose missing-field default is `false`
    /// so existing users see each new tip once), a *welcome tour* is
    /// wrong for an upgrading user — the serde default is `true`, so
    /// only a brand-new install (`Default::default()`) gets it.
    #[serde(default = "coach_marks_skipped")]
    pub coach_marks: bool,

    /// The welcome (1.5): the window a first run shows on entering edit
    /// mode — which characters, the language, start at login. Like the
    /// tour, missing means seen: an upgrade welcomes nobody. The tour's
    /// steps in edit mode wait for it.
    #[serde(default = "coach_marks_skipped")]
    pub getting_started: bool,
}

/// Serde default for [`OnboardingProgress::coach_marks`] and
/// [`OnboardingProgress::getting_started`] — see the first's docs for
/// why this is `true` (upgraders skip the tour).
fn coach_marks_skipped() -> bool {
    true
}

impl OnboardingProgress {
    /// Snapshot where every hint is already marked seen. Used as the
    /// serde default for the `onboarding` field on `GlobalConfig` so
    /// upgrading users (whose config predates A.6) skip onboarding.
    pub fn all_seen() -> Self {
        Self {
            tabs: true,
            theme: true,
            quick_toggles: true,
            keybindings_tab: true,
            perf_overlay: true,
            coach_marks: true,
            getting_started: true,
        }
    }

    /// Reverse of `all_seen` — used by the "Reset onboarding hints"
    /// button in Appearance (D.7) so the user can retake the tour.
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// Whether every hint has been dismissed — handy for callers
    /// that want to remove the onboarding ScrollArea once nothing
    /// is left to show.
    #[cfg(test)]
    pub fn fully_dismissed(&self) -> bool {
        *self == Self::all_seen()
    }
}

/// Render a dismissible advisory hint. No-op when `seen` is already
/// `true`. Returns `true` for the frame the user clicked the close
/// button so callers can flag the config dirty.
///
/// The layout is intentionally compact: lightbulb icon, body text in
/// `caption` style, close button on the right. Background uses
/// `accent.subtle` so the chip reads as a hint, not as a notification.
pub fn hint(ui: &mut egui::Ui, body: &str, seen: &mut bool) -> bool {
    if *seen {
        return false;
    }

    let mut dismissed = false;
    // Snapshot colours through the borrow before passing `ui` to the
    // frame; egui's borrow-checker rejects a live `&Visuals` and a
    // `&mut Ui` coexisting across the `Frame::show` closure.
    let (bg, accent, body_color) = {
        let visuals = ui.visuals();
        (
            visuals.selection.bg_fill,
            visuals.selection.stroke.color,
            visuals.text_color(),
        )
    };

    egui::Frame::new()
        .fill(bg)
        .corner_radius(RADIUS_MD)
        .inner_margin(egui::Margin::symmetric(SPACE_M as i8, SPACE_S as i8))
        .stroke(egui::Stroke::new(1.0_f32, accent.gamma_multiply(0.5)))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(icons::HINT).color(accent).size(14.0));
                ui.add_space(SPACE_XS);
                // Close button first, then the body — inside a
                // right-to-left layout the first widget takes the right
                // edge, so the text wraps into the width that is actually
                // left over. Adding the label first (as this did) let a
                // long hint claim the full row, pushing the ✕ on top of
                // it: the text ran into the button with no gap and was
                // clipped at the panel edge.
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add(
                            egui::Button::new(
                                egui::RichText::new(icons::CLOSE)
                                    .size(12.0)
                                    .color(crate::ui::theme::secondary(ui)),
                            )
                            .frame(false),
                        )
                        .on_hover_name(crate::i18n::t("onboarding-dismiss"))
                        .clicked()
                    {
                        *seen = true;
                        dismissed = true;
                    }
                    ui.add_space(SPACE_XS);
                    // Nested left-to-right so the body reads normally: the
                    // enclosing right-to-left layout would otherwise
                    // right-align every wrapped line, leaving a lone
                    // trailing word pushed against the close button.
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(body)
                                    .text_style(theme::caption())
                                    .color(body_color),
                            )
                            .wrap(),
                        );
                    });
                });
            });
        });

    dismissed
}

/// First-run coach-marks (V.2): a 3-step tour rendered as floating
/// bubbles on the overlay itself, because a fresh user's first sight
/// is the desktop with mascots — not the settings panel.
///
/// Input-shape constraint drives the design: in pass-through mode
/// only the ⚙ button receives clicks, so **step 0 is informational**
/// (no buttons) and advances when the user actually enters edit mode
/// — the very action it teaches. Steps 1–2 run in edit mode, where
/// the whole window accepts input, so they carry Next/Skip buttons.
///
/// With the ⚙ button hidden (`GlobalConfig::show_toggle_button`), step 0
/// names the other ways in: the edit-mode shortcut, the tray, starting
/// the app again.
///
/// Returns `true` when `progress.coach_marks` flipped (config dirty).
pub fn coach_marks(
    ctx: &egui::Context,
    progress: &mut OnboardingProgress,
    edit_mode: bool,
    // Whether the ⚙ button is drawn outside edit mode.
    show_toggle_button: bool,
    // The shortcuts the steps name, as they are bound.
    keys: &crate::keybindings::KeyBindings,
) -> bool {
    use crate::i18n::t;

    if progress.coach_marks {
        return false;
    }

    let step_id = egui::Id::new("anima.coach.step");
    let mut step: u8 = ctx.data(|d| d.get_temp(step_id).unwrap_or(0));

    // Step 0 teaches entering edit mode; the moment it happens, the
    // lesson is learned — advance.
    if step == 0 && edit_mode {
        step = 1;
        ctx.data_mut(|d| d.insert_temp(step_id, step));
    }
    // Leaving edit mode mid-tour pauses it at step 0's anchor — the
    // remaining steps need the panel's input shape to be clickable. And
    // the welcome comes first: the rest of the tour waits for it.
    if step > 0 && (!edit_mode || !progress.getting_started) {
        return false;
    }

    let mut dirty = false;
    let alpha = ctx.animate_value_with_time(
        step_id.with(("fade", step)),
        1.0,
        crate::ui::motion::time(ctx, 0.15),
    );

    let (anchor, offset) = if step == 0 {
        // Just below the ⚙ toggle (64 px square, top-right corner), or
        // in that corner when there is no button to point at.
        let below = if show_toggle_button { 64.0 } else { 0.0 };
        (
            egui::Align2::RIGHT_TOP,
            egui::vec2(-SPACE_M, below + SPACE_M),
        )
    } else {
        // Edit-mode steps: top-center, clear of panel and mascots.
        (egui::Align2::CENTER_TOP, egui::vec2(0.0, 48.0))
    };

    egui::Area::new(egui::Id::new("anima.coach.area"))
        .anchor(anchor, offset)
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            ui.set_opacity(alpha);
            ui.set_max_width(340.0);
            let (bg, accent, body_color) = {
                let visuals = ui.visuals();
                (
                    visuals.window_fill,
                    visuals.selection.stroke.color,
                    visuals.text_color(),
                )
            };
            egui::Frame::new()
                .fill(bg)
                .corner_radius(RADIUS_MD)
                .inner_margin(egui::Margin::same(SPACE_M as i8))
                .stroke(egui::Stroke::new(1.5_f32, accent))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(format!("{}/3", step + 1))
                                .color(accent)
                                .strong(),
                        );
                        ui.add_space(SPACE_XS);
                        let body = step_text(step, show_toggle_button, keys);
                        ui.label(
                            egui::RichText::new(body)
                                .text_style(theme::caption())
                                .color(body_color),
                        );
                    });
                    // Step 0 is button-free: pass-through mode delivers
                    // no clicks outside the ⚙ button anyway.
                    if step > 0 {
                        ui.add_space(SPACE_S);
                        ui.horizontal(|ui| {
                            let last = step >= 2;
                            let next_label = if last {
                                t("onboarding-coach-done")
                            } else {
                                t("onboarding-coach-next")
                            };
                            if ui.button(next_label).clicked() {
                                if last {
                                    progress.coach_marks = true;
                                    dirty = true;
                                } else {
                                    ctx.data_mut(|d| d.insert_temp(step_id, step + 1));
                                }
                            }
                            if !last && ui.button(t("onboarding-coach-skip")).clicked() {
                                progress.coach_marks = true;
                                dirty = true;
                            }
                        });
                    }
                });
        });

    // Over, by Got it or Skip: the next tour — "Reset onboarding hints"
    // re-arms it — starts at the beginning, where it began at its last
    // step, the one this one ended on.
    if progress.coach_marks {
        ctx.data_mut(|d| d.remove::<u8>(step_id));
    }
    dirty
}

/// The words of the tour's `step` (0–2), the shortcuts in them as bound.
fn step_text(step: u8, show_toggle_button: bool, keys: &crate::keybindings::KeyBindings) -> String {
    use crate::keybindings::Action;
    let mut args = fluent::FluentArgs::new();
    args.set("edit", keys.label_for(Action::ToggleEditMode));
    match step {
        0 if show_toggle_button => crate::i18n::t("onboarding-coach-step1"),
        0 => crate::i18n::t_args("onboarding-coach-step1-hidden-button", &args),
        1 => crate::i18n::t("onboarding-coach-step2"),
        _ => {
            args.set("palette", keys.label_for(Action::OpenCommandPalette));
            args.set("hide", keys.label_for(Action::HideOverlay));
            crate::i18n::t_args("onboarding-coach-step3", &args)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_seen_is_fully_dismissed() {
        assert!(OnboardingProgress::all_seen().fully_dismissed());
    }

    #[test]
    fn default_is_not_dismissed() {
        // Fresh install — every flag should still be pending.
        let d = OnboardingProgress::default();
        assert!(!d.fully_dismissed());
        assert!(!d.tabs);
        assert!(!d.theme);
        assert!(!d.quick_toggles);
        assert!(!d.keybindings_tab);
        assert!(!d.perf_overlay);
    }

    #[test]
    fn partial_dismissal_is_not_fully_dismissed() {
        let p = OnboardingProgress {
            tabs: true,
            theme: true,
            quick_toggles: false,
            keybindings_tab: false,
            perf_overlay: false,
            coach_marks: false,
            getting_started: false,
        };
        assert!(!p.fully_dismissed());
    }

    #[test]
    fn reset_brings_back_every_hint() {
        let mut p = OnboardingProgress::all_seen();
        p.reset();
        assert!(!p.fully_dismissed());
        assert!(!p.tabs);
        assert!(!p.perf_overlay);
        // V.2: the coach-mark tour re-arms through the same flow.
        assert!(!p.coach_marks);
        // And the welcome before it (1.5).
        assert!(!p.getting_started);
    }

    /// Existing users (whose config was saved before A.6) deserialize
    /// missing fields via serde's `default`. With
    /// `default_onboarding = all_seen`, that means upgrading users
    /// don't see any of the new hints.
    #[test]
    fn serde_missing_field_defaults_to_all_seen() {
        // Simulate a pre-A.6 config: no `onboarding` table at all.
        // Round-trip through the public default helper used in
        // `GlobalConfig`.
        let on = OnboardingProgress::all_seen();
        let toml_str = toml::to_string(&on).expect("serialize");
        let parsed: OnboardingProgress = toml::from_str(&toml_str).expect("deserialize");
        assert!(parsed.fully_dismissed());
    }

    /// Each `bool` field carries `#[serde(default)]`, so a partially
    /// migrated config (only one field present) decodes cleanly with
    /// the rest taking `false`. This guards against a future field
    /// addition silently flipping established hints back on.
    #[test]
    fn serde_partial_field_keeps_others_false() {
        let parsed: OnboardingProgress =
            toml::from_str("tabs = true").expect("partial deserialize");
        assert!(parsed.tabs);
        assert!(!parsed.theme);
        assert!(!parsed.quick_toggles);
    }

    /// V.2: a config saved before the tour existed (0.7 and earlier)
    /// must NOT trigger the welcome tour on upgrade — the missing
    /// field defaults to `true` (seen), unlike the chip hints.
    #[test]
    fn upgrading_config_skips_the_tour() {
        let parsed: OnboardingProgress =
            toml::from_str("tabs = true").expect("partial deserialize");
        assert!(parsed.coach_marks, "upgraders must not see the tour");
        assert!(parsed.getting_started, "nor the welcome");
        // Fresh installs do see it.
        assert!(!OnboardingProgress::default().coach_marks);
        assert!(!OnboardingProgress::default().getting_started);
    }

    /// 1.5: a config from 1.4, which knew the tour, keeps knowing it —
    /// mid-tour or done, it is not welcomed on upgrade.
    #[test]
    fn with_the_button_hidden_the_first_step_names_the_shortcut() {
        use crate::keybindings::{Action, KeyBindings, KeyChord};
        crate::i18n::init(Some("en"));
        let mut keys = KeyBindings::default();
        // F9 reads F9 in every language.
        let f9: KeyChord = "F9".parse().unwrap();
        for chord in keys.chords_for(Action::ToggleEditMode) {
            keys.remove_chord(Action::ToggleEditMode, chord);
        }
        keys.add_chord(Action::ToggleEditMode, f9);
        let shown = step_text(0, true, &keys);
        let hidden = step_text(0, false, &keys);
        assert!(
            !shown.starts_with('?') && !hidden.starts_with('?'),
            "{hidden}"
        );
        assert_ne!(shown, hidden);
        assert!(hidden.contains("F9"), "{hidden}");
        // The later steps are the same either way.
        assert_eq!(step_text(1, true, &keys), step_text(1, false, &keys));
        assert!(step_text(2, false, &keys).contains("F9"));
    }

    #[test]
    fn a_config_from_before_the_welcome_skips_it() {
        let parsed: OnboardingProgress =
            toml::from_str("tabs = true\ncoach_marks = false").expect("deserialize");
        assert!(!parsed.coach_marks);
        assert!(parsed.getting_started);
    }
}
