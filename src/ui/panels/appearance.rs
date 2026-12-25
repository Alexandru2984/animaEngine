//! Appearance tab — theme picker, language picker, accessibility,
//! onboarding reset, perf-overlay hint. Extracted in I.6.
//!
//! Also houses the persistent warning banner (rendered by the
//! settings panel between the tab switcher and the tab body) and
//! the theme-label helpers shared with the command palette.

use crate::i18n::t;
use crate::ui::accessible::{AccessibleName, ComboOption};
use crate::ui::banner::{Severity, Warning};
use crate::ui::icons;
use crate::ui::onboarding::{self, OnboardingProgress};
use crate::ui::theme::{self, h2, Theme, SPACE_2XL, SPACE_M, SPACE_S, SPACE_XS};

#[expect(clippy::too_many_arguments)]
pub(super) fn appearance_tab(
    ui: &mut egui::Ui,
    theme: &mut Theme,
    locale: &mut Option<String>,
    config_dirty: &mut bool,
    onboarding: &mut OnboardingProgress,
    last_seen_whats_new: &mut Option<String>,
    accesskit_enabled: &mut bool,
    accesskit_supported: bool,
    reduced_motion: &mut bool,
    large_bubbles: &mut bool,
    hover_startle: &mut bool,
    on_fullscreen: &mut crate::fullscreen::OnFullscreen,
    step_aside_apps: &mut Vec<String>,
    always_on_top: &mut bool,
    tap_characters: &mut bool,
    show_toggle_button: &mut bool,
    little_effects: &mut bool,
    away: super::AwayControls<'_>,
    sounds: super::SoundControls<'_>,
    bedtime: &mut crate::bedtime::Bedtime,
    moods: &mut bool,
    start_at_login: &mut bool,
    request: &mut Option<super::SceneRequest>,
    // Edit mode's shortcut, as the hints name it.
    edit_chord: &str,
) {
    ui.label(egui::RichText::new(t("appearance-theme-header")).text_style(h2()));
    ui.add_space(SPACE_S);
    if theme_picker(ui, theme) {
        *config_dirty = true;
    }
    ui.add_space(SPACE_S);
    if onboarding::hint(ui, &t("onboarding-theme"), &mut onboarding.theme) {
        *config_dirty = true;
    }
    ui.add_space(SPACE_2XL);

    // ── Language ─────────────────────────────────────────────────────
    ui.label(egui::RichText::new(t("appearance-language-header")).text_style(h2()));
    ui.add_space(SPACE_S);
    if language_picker(ui, locale) {
        *config_dirty = true;
    }
    ui.add_space(SPACE_2XL);

    // ── Accessibility ────────────────────────────────────────────────
    ui.label(egui::RichText::new(t("appearance-accessibility-header")).text_style(h2()));
    ui.add_space(SPACE_S);
    // Disabled, with the reason on hover, where there is no bridge to
    // drive: a checkbox that changes nothing tells a screen-reader user
    // the feature exists here when it does not (same pattern as Span on
    // this backend).
    let accesskit = ui.add_enabled(
        accesskit_supported,
        egui::Checkbox::new(accesskit_enabled, t("appearance-accesskit-label")),
    );
    let accesskit = if accesskit_supported {
        accesskit.on_hover_text(t("appearance-accesskit-hint"))
    } else {
        accesskit.on_disabled_hover_text(t("appearance-accesskit-unsupported"))
    };
    if accesskit.changed() {
        *config_dirty = true;
    }
    ui.add_space(SPACE_S);
    if ui
        .checkbox(reduced_motion, t("appearance-reduced-motion-label"))
        .on_hover_text(t("appearance-reduced-motion-hint"))
        .changed()
    {
        *config_dirty = true;
    }
    // Off here, on anyway: the desktop asks for less motion (`motion_pref`).
    if !*reduced_motion && crate::motion_pref::desktop_asks() {
        ui.label(
            egui::RichText::new(t("appearance-reduced-motion-desktop"))
                .small()
                .color(crate::ui::theme::secondary(ui)),
        );
    }
    ui.add_space(SPACE_S);
    // Bigger text in every bubble, for reading (`crate::speech::LARGE`).
    if ui
        .checkbox(large_bubbles, t("appearance-large-bubbles-label"))
        .on_hover_text(t("appearance-large-bubbles-hint"))
        .changed()
    {
        *config_dirty = true;
    }
    ui.add_space(SPACE_S);
    if ui
        .checkbox(hover_startle, t("appearance-hover-startle-label"))
        .on_hover_text(t("appearance-hover-startle-hint"))
        .changed()
    {
        *config_dirty = true;
    }
    ui.add_space(SPACE_S);
    if fullscreen_picker(ui, on_fullscreen) {
        *config_dirty = true;
    }
    ui.add_space(SPACE_S);
    if chosen_apps_controls(ui, step_aside_apps) {
        *config_dirty = true;
    }
    ui.add_space(SPACE_S);
    // Characters that take taps outside edit mode (`crate::tap`).
    if ui
        .checkbox(tap_characters, t("appearance-tap-label"))
        .on_hover_text(t("appearance-tap-hint"))
        .changed()
    {
        *config_dirty = true;
    }
    ui.add_space(SPACE_S);
    // The ⚙ button outside edit mode (issue #1): edit mode still comes
    // from the tray, the shortcut, or starting the app again.
    if ui
        .checkbox(show_toggle_button, t("appearance-toggle-button-label"))
        .on_hover_text({
            let mut args = fluent::FluentArgs::new();
            args.set("edit", edit_chord.to_string());
            crate::i18n::t_args("appearance-toggle-button-hint", &args)
        })
        .changed()
    {
        *config_dirty = true;
    }
    ui.add_space(SPACE_S);
    // Hearts, dust and z's (`crate::effects`).
    if ui
        .checkbox(little_effects, t("appearance-effects-label"))
        .on_hover_text(t("appearance-effects-hint"))
        .changed()
    {
        *config_dirty = true;
    }
    ui.add_space(SPACE_S);
    if sound_controls(ui, sounds) {
        *config_dirty = true;
    }
    ui.add_space(SPACE_S);
    // On the desktop under the windows rather than over them (1.5).
    let mut behind = !*always_on_top;
    if ui
        .checkbox(&mut behind, t("appearance-behind-windows-label"))
        .on_hover_text({
            let mut args = fluent::FluentArgs::new();
            args.set("edit", edit_chord.to_string());
            crate::i18n::t_args("appearance-behind-windows-hint", &args)
        })
        .changed()
    {
        *always_on_top = !behind;
        *config_dirty = true;
    }
    ui.add_space(SPACE_S);
    if away_controls(ui, away) {
        *config_dirty = true;
    }
    ui.add_space(SPACE_S);
    if bedtime_controls(ui, bedtime) {
        *config_dirty = true;
    }
    // Livelier in the morning, slower at night (`crate::moods`).
    if ui
        .checkbox(moods, t("appearance-moods-label"))
        .on_hover_text(t("appearance-moods-hint"))
        .changed()
    {
        *config_dirty = true;
    }
    if autostart_switch(ui, start_at_login) {
        *config_dirty = true;
    }
    ui.add_space(SPACE_M);

    // ── Back up and restore (`scene_file::backup`) ───────────────────
    // Through the desktop's chooser, so Unix only, as Import… is.
    if cfg!(unix) {
        // Wrapped, not one row: in longer languages a row wider than the
        // panel made the panel grow to fit it.
        ui.horizontal_wrapped(|ui| {
            if ui
                .button(format!("{}  {}", icons::SHARE, t("appearance-backup")))
                .on_hover_text(t("appearance-backup-hint"))
                .clicked()
            {
                *request = Some(super::SceneRequest::BackUp);
            }
            if ui
                .button(format!("{}  {}", icons::IMPORT, t("appearance-restore")))
                .on_hover_text(t("appearance-restore-hint"))
                .clicked()
            {
                *request = Some(super::SceneRequest::Restore);
            }
        });
        ui.add_space(SPACE_M);
    }

    // ── Reset onboarding hints (D.7) ─────────────────────────────────
    // Single button — retakes every progressive hint plus the
    // What's new panel for this version.
    if ui
        .button(t("appearance-reset-onboarding"))
        .on_hover_text(t("appearance-reset-onboarding-hint"))
        .clicked()
    {
        onboarding.reset();
        // As the hint says: the What's new panel too. It stayed seen —
        // the version it was dismissed at is kept apart from the hints.
        *last_seen_whats_new = None;
        *config_dirty = true;
    }
    ui.add_space(SPACE_M);

    // ── Perf-overlay hint (D.7, dev-affordance, gated by onboarding) ─
    if onboarding::hint(
        ui,
        &t("onboarding-perf-overlay"),
        &mut onboarding.perf_overlay,
    ) {
        *config_dirty = true;
    }
    ui.add_space(SPACE_2XL);
    about(ui);
}

/// The app's own licence and every crate's built into it
/// (`scripts/third-party-licenses.py`), in the binary: shown wherever it
/// was installed from, a package's copy beside it or not.
const LICENCE: &str = include_str!("../../../LICENSE");
const THIRD_PARTY: &str = include_str!("../../../data/THIRD-PARTY-LICENSES.txt");

/// Version, licence, that nothing leaves the computer, and the licences
/// of what it is built with — the last in a window of their own.
fn about(ui: &mut egui::Ui) {
    let wrapped = |ui: &mut egui::Ui, text: String| {
        ui.add(egui::Label::new(text).wrap());
    };
    ui.label(egui::RichText::new(t("appearance-about-header")).text_style(h2()));
    ui.add_space(SPACE_S);
    let mut args = fluent::FluentArgs::new();
    args.set("version", env!("CARGO_PKG_VERSION"));
    wrapped(ui, crate::i18n::t_args("about-version", &args));
    wrapped(ui, t("about-licence"));
    wrapped(ui, t("about-privacy"));
    let mut args = fluent::FluentArgs::new();
    args.set("count", component_count());
    wrapped(ui, crate::i18n::t_args("about-components", &args));
    let open_id = licences_id();
    let mut open = ui
        .ctx()
        .data(|d| d.get_temp::<bool>(open_id).unwrap_or(false));
    ui.horizontal_wrapped(|ui| {
        if ui.button(t("about-licences-button")).clicked() {
            open = true;
        }
        // For a bug report: copied, never sent (`crate::diagnostics`).
        let copied_id = egui::Id::new("anima.about.report-copied");
        if ui
            .button(t("about-report-button"))
            .on_hover_text(t("about-report-hint"))
            .clicked()
        {
            ui.ctx().copy_text(crate::diagnostics::report());
            let now = ui.input(|i| i.time);
            ui.ctx().data_mut(|d| d.insert_temp(copied_id, now));
        }
        let copied = ui.ctx().data(|d| d.get_temp::<f64>(copied_id));
        let now = ui.input(|i| i.time);
        if let Some(at) = copied.filter(|at| now - at < 6.0) {
            ui.label(t("about-report-copied"));
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_secs_f64(6.0 - (now - at)));
        }
    });
    if open {
        licences_window(ui.ctx(), &mut open);
    }
    ui.ctx().data_mut(|d| d.insert_temp(open_id, open));
}

/// How many crates `THIRD_PARTY` names: its header says.
fn component_count() -> u32 {
    THIRD_PARTY
        .split("built with the ")
        .nth(1)
        .and_then(|rest| rest.split_whitespace().next())
        .and_then(|n| n.parse().ok())
        .unwrap_or(0)
}

fn licences_id() -> egui::Id {
    egui::Id::new("anima.about.licences")
}

/// Whether the Licences window is open: while it is, the keyboard is its
/// (`panels::keyboard_held`) — the arrows scroll it rather than nudge the
/// selected character. Open and drawn in the last pass: another tab
/// hides it, and it must not keep the keys then.
pub(super) fn licences_open(ctx: &egui::Context) -> bool {
    let drawn = ctx.data(|d| d.get_temp::<u64>(licences_id().with("drawn")));
    ctx.data(|d| d.get_temp::<bool>(licences_id()).unwrap_or(false))
        && drawn.is_some_and(|pass| pass + 1 >= ctx.cumulative_pass_nr())
}

/// The licence texts, a line a row, only the rows in view laid out: the
/// third-party file is some 4000 lines. Read from the keyboard too — the
/// arrows, Page Up and Down, Home and End scroll it, Escape closes it —
/// so that a screen reader, which hears the rows in view, can go on.
fn licences_window(ctx: &egui::Context, open: &mut bool) {
    static LINES: std::sync::OnceLock<Vec<&'static str>> = std::sync::OnceLock::new();
    let lines = LINES.get_or_init(|| {
        LICENCE
            .lines()
            .chain([""])
            .chain(THIRD_PARTY.lines())
            .collect()
    });
    let mut closed = false;
    let pass = ctx.cumulative_pass_nr();
    ctx.data_mut(|d| d.insert_temp(licences_id().with("drawn"), pass));
    egui::Window::new(t("about-licences-title"))
        .open(open)
        .default_size([560.0, 440.0])
        .collapsible(false)
        .show(ctx, |ui| {
            let row = ui.text_style_height(&egui::TextStyle::Monospace);
            let page = (ui.available_height() - row).max(row);
            let step = ui.input_mut(|i| {
                use egui::{Key, Modifiers};
                let mut take = |key| i.consume_key(Modifiers::NONE, key);
                if take(Key::ArrowDown) {
                    -row
                } else if take(Key::ArrowUp) {
                    row
                } else if take(Key::PageDown) {
                    -page
                } else if take(Key::PageUp) {
                    page
                } else if take(Key::End) {
                    f32::NEG_INFINITY
                } else if take(Key::Home) {
                    f32::INFINITY
                } else {
                    0.0
                }
            });
            if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
                closed = true;
            }
            let scrolled = egui::ScrollArea::both()
                .auto_shrink([false, false])
                .show_rows(ui, row, lines.len(), |ui, range| {
                    if step != 0.0 {
                        // Home and End as far as it goes: the scroll area
                        // stops at its ends, row spacing included.
                        ui.scroll_with_delta(egui::vec2(0.0, step.clamp(-1e9, 1e9)));
                    }
                    for line in &lines[range] {
                        ui.add(egui::Label::new(egui::RichText::new(*line).monospace()).extend());
                    }
                });
            crate::ui::focus::note_scroll_area(ui.ctx(), scrolled.id);
        });
    if closed {
        *open = false;
    }
}

/// Locale dropdown. Each option is the locale's *autonym* (its name in
/// its own language) so users see "Română" / "日本語" / "Polski" and
/// can pick theirs without reading English first.
pub(super) fn language_picker(ui: &mut egui::Ui, locale: &mut Option<String>) -> bool {
    use crate::i18n::{current_locale, set_locale, SUPPORTED};
    let mut changed = false;
    let active_code = locale
        .as_deref()
        .map(|s| s.to_string())
        .unwrap_or_else(current_locale);
    let active_label = SUPPORTED
        .iter()
        .find(|(c, _)| *c == active_code)
        .map(|(_, name)| (*name).to_string())
        .unwrap_or_else(|| active_code.clone());

    let combo_value = active_label.clone();
    let combo = egui::ComboBox::from_id_salt("anima.language.picker")
        .selected_text(active_label)
        .show_ui(ui, |ui| {
            // A language whose script the machine has no font for would
            // draw as a row of empty boxes — the whole UI, not one glyph.
            // Offer it disabled with a reason instead of letting someone
            // pick it and lose the ability to read the picker itself.
            let cjk_ok = crate::ui::icons::cjk_font_available();
            // Every entry is labelled with its *own* name — `日本語`, not
            // "Japanese" — and the CJK face is otherwise loaded only once a
            // CJK locale is already active. So the single row a Japanese
            // reader needs to find was the single row drawn as empty boxes
            // (R33). This closure runs only while the dropdown is open, so
            // the face is pulled in on a deliberate act rather than for
            // everyone at startup, which is what R23 was protecting.
            //
            // Requested every frame the list is open: `install_with_cjk` is
            // idempotent, and `set_fonts` takes effect on the next frame,
            // so asking once on the opening frame would leave the list
            // wrong for exactly that frame.
            if cjk_ok && !crate::ui::icons::locale_needs_cjk(&active_code) {
                crate::ui::icons::install_with_cjk(ui.ctx());
            }
            for (code, autonym) in SUPPORTED {
                let selected = *code == active_code;
                let drawable = cjk_ok || !crate::ui::icons::locale_needs_cjk(code);
                let resp = ui.add_enabled(drawable, egui::SelectableLabel::new(selected, *autonym));
                let resp = if drawable {
                    resp
                } else {
                    resp.on_disabled_hover_text(t("appearance-language-no-font"))
                };
                if resp.picked() && !selected {
                    set_locale(code);
                    *locale = Some((*code).to_string());
                    // Fonts are chosen per locale, so the stack has to be
                    // rebuilt here — otherwise switching to Japanese at
                    // runtime keeps the Latin-only fonts and draws boxes.
                    crate::ui::icons::install(ui.ctx());
                    changed = true;
                }
            }
        });
    crate::ui::accessible::name_combo(
        &combo.response,
        &t("appearance-language-header"),
        &combo_value,
    );
    changed
}

/// Render a single persistent warning banner inside the settings
/// panel. Severity drives the accent colour; the message body comes
/// from i18n via the `Warning::i18n_key`. No dismiss button for now —
/// banners auto-clear when the underlying condition resolves.
pub(super) fn warning_banner(ui: &mut egui::Ui, warning: Warning) {
    let accent = match warning.severity() {
        Severity::Warn => egui::Color32::from_rgb(220, 180, 60),
        Severity::Error => egui::Color32::from_rgb(220, 80, 80),
    };
    egui::Frame::group(ui.style())
        .stroke(egui::Stroke::new(1.0_f32, accent))
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new(icons::WARN).color(accent));
                let text = ui
                    .label(egui::RichText::new(t(warning.i18n_key())).text_style(theme::caption()));
                // Read out when it first shows — as the panel opens — and
                // not only when the focus finds it.
                ui.ctx().accesskit_node_builder(text.id, |node| {
                    node.set_live(egui::accesskit::Live::Polite);
                });
            });
        });
    ui.add_space(SPACE_XS);
}

/// Theme dropdown. Returns `true` when the user picked a different
/// theme than the current value, so the caller can flag the config
/// dirty.
fn theme_picker(ui: &mut egui::Ui, theme: &mut Theme) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(format!(
            "{}  {}",
            icons::PALETTE,
            t("appearance-theme-label")
        ));
        let combo_value = theme_label_with_icon(*theme);
        let combo = egui::ComboBox::from_id_salt("theme_picker")
            .selected_text(theme_label_with_icon(*theme))
            .show_ui(ui, |ui| {
                for option in Theme::ALL {
                    if ui
                        .selectable_label(*theme == *option, theme_label_with_icon(*option))
                        .picked()
                        && *theme != *option
                    {
                        *theme = *option;
                        changed = true;
                    }
                }
            });
        crate::ui::accessible::name_combo(
            &combo.response,
            &t("appearance-theme-label"),
            &combo_value,
        );
    });
    changed
}

fn theme_label_with_icon(t: Theme) -> String {
    let icon = match t {
        Theme::Dark | Theme::DarkHighContrast => icons::DARK_MODE,
        Theme::Light | Theme::LightHighContrast => icons::LIGHT_MODE,
    };
    format!("{icon}  {}", t.label())
}

/// Start at login (`crate::autostart`). `granted` is the Flatpak's
/// remembered portal answer; installed natively, the entry on disk is
/// read instead. Returns whether the setting changed.
pub(super) fn autostart_switch(ui: &mut egui::Ui, granted: &mut bool) -> bool {
    let error_key = egui::Id::new("anima.autostart-error");
    let mut on = crate::autostart::is_enabled(*granted);
    let mut changed = false;
    if ui
        .checkbox(&mut on, t("appearance-autostart-label"))
        .on_hover_text(t("appearance-autostart-hint"))
        .changed()
    {
        match crate::autostart::set(on) {
            Ok(()) => {
                // The Flatpak's portal answers later and may say no; until
                // then, what was asked.
                *granted = on;
                changed = true;
                ui.data_mut(|d| d.remove::<String>(error_key));
            }
            Err(e) => {
                let mut args = fluent::FluentArgs::new();
                args.set("error", e.said());
                let message = crate::i18n::t_args("appearance-autostart-failed", &args);
                ui.data_mut(|d| d.insert_temp(error_key, message));
            }
        }
    }
    if let Some(error) = ui.data(|d| d.get_temp::<String>(error_key)) {
        ui.add(
            egui::Label::new(
                egui::RichText::new(error)
                    .text_style(crate::ui::theme::caption())
                    .color(ui.visuals().error_fg_color),
            )
            .wrap(),
        );
    }
    changed
}

/// Apps the characters hide for while one is in front
/// (`crate::chosen_apps`): the ones chosen, each with a way to take it
/// off, and the apps open now to pick from. Returns whether the list
/// changed.
fn chosen_apps_controls(ui: &mut egui::Ui, apps: &mut Vec<String>) -> bool {
    // Keeps the open apps listed while this shows.
    crate::chosen_apps::want_open_list();
    let mut changed = false;
    ui.label(t("appearance-apps-label"))
        .on_hover_text(t("appearance-apps-hint"));
    let mut remove = None;
    for (i, app) in apps.iter().enumerate() {
        ui.horizontal(|ui| {
            ui.label(app);
            let mut args = fluent::FluentArgs::new();
            args.set("app", app.clone());
            if ui
                .small_button(icons::TRASH)
                .on_hover_name(crate::i18n::t_args("appearance-apps-remove", &args))
                .clicked()
            {
                remove = Some(i);
            }
        });
    }
    if let Some(i) = remove {
        apps.remove(i);
        changed = true;
    }
    let open: Vec<String> = crate::chosen_apps::open()
        .into_iter()
        .filter(|a| !crate::chosen_apps::is_chosen(apps, a))
        .collect();
    let add = t("appearance-apps-add");
    let combo = egui::ComboBox::from_id_salt("anima.chosen-apps")
        .selected_text(add.clone())
        .show_ui(ui, |ui| {
            if open.is_empty() {
                ui.label(
                    egui::RichText::new(t("appearance-apps-none-open"))
                        .text_style(theme::caption())
                        .color(crate::ui::theme::secondary(ui)),
                );
            }
            for app in &open {
                if ui.selectable_label(false, app).picked() {
                    apps.push(app.clone());
                    changed = true;
                }
            }
        });
    crate::ui::accessible::name_combo(&combo.response, &add, &add);
    changed
}

/// Bedtime (`crate::bedtime`): a switch, and the hours. Returns whether
/// anything changed.
/// How loud the sounds are — taps, reminders, the focus timer, scripts
/// (`crate::audio`) — and whether there are any.
fn sound_controls(ui: &mut egui::Ui, sounds: super::SoundControls<'_>) -> bool {
    let mut changed = ui
        .checkbox(sounds.muted, t("appearance-sounds-mute"))
        .on_hover_text(t("appearance-sounds-hint"))
        .changed();
    ui.add_enabled_ui(!*sounds.muted, |ui| {
        ui.horizontal(|ui| {
            let label = ui.label(t("appearance-sounds-volume"));
            let mut percent = (*sounds.volume * 100.0).round();
            // No number box beside it: one more stop for Tab, and a
            // field a screen reader found with no name. The slider says
            // its value itself.
            let slider = ui
                .add(egui::Slider::new(&mut percent, 0.0..=100.0).show_value(false))
                .labelled_by(label.id);
            ui.label(format!("{percent:.0}%"));
            if slider.changed() {
                *sounds.volume = percent / 100.0;
                changed = true;
            }
        });
        changed |= ui
            .checkbox(sounds.quiet_at_bedtime, t("appearance-sounds-bedtime"))
            .on_hover_text(t("appearance-sounds-bedtime-hint"))
            .changed();
    });
    changed
}

fn bedtime_controls(ui: &mut egui::Ui, bedtime: &mut crate::bedtime::Bedtime) -> bool {
    let mut changed = ui
        .checkbox(&mut bedtime.enabled, t("appearance-bedtime-label"))
        .on_hover_text(t("appearance-bedtime-hint"))
        .changed();
    ui.add_enabled_ui(bedtime.enabled, |ui| {
        ui.horizontal(|ui| {
            changed |= hhmm_field(ui, &mut bedtime.from, &t("appearance-bedtime-from"));
            ui.add_space(SPACE_S);
            changed |= hhmm_field(ui, &mut bedtime.to, &t("appearance-bedtime-to"));
        });
    });
    changed
}

/// An "HH:MM" as two drag values, labelled `label`. Returns whether it
/// changed.
pub(super) fn hhmm_field(ui: &mut egui::Ui, text: &mut String, label: &str) -> bool {
    let minute = crate::schedule::parse_hhmm(text).unwrap_or(0);
    let (mut hour, mut min) = (minute / 60, minute % 60);
    let caption = ui.label(label);
    let two_digits = |n: f64, _: std::ops::RangeInclusive<usize>| format!("{:02}", n as u32);
    // Switched off (Bedtime's), Tab goes past them (`number_field`).
    let (hour_value, hour_shown) = (f64::from(hour), format!("{hour:02}"));
    let (min_value, min_shown) = (f64::from(min), format!("{min:02}"));
    let h = crate::ui::accessible::number_field(
        ui,
        crate::ui::accessible::whole(egui::DragValue::new(&mut hour))
            .range(0..=23)
            .custom_formatter(two_digits),
        hour_value,
        &hour_shown,
    )
    .labelled_by(caption.id);
    ui.label(":");
    let m = crate::ui::accessible::number_field(
        ui,
        crate::ui::accessible::whole(egui::DragValue::new(&mut min))
            .range(0..=59)
            .custom_formatter(two_digits),
        min_value,
        &min_shown,
    );
    crate::ui::accessible::name_number_field(
        &m,
        &format!("{label} — {}", t("scene-schedule-minute")),
        f64::from(min),
    );
    if h.changed() || m.changed() {
        *text = crate::schedule::format_hhmm(hour * 60 + min);
        true
    } else {
        false
    }
}

/// When to hold the characters still for someone being away
/// (`crate::away`): after how long idle, and on battery. Returns whether
/// either changed.
fn away_controls(ui: &mut egui::Ui, away: super::AwayControls<'_>) -> bool {
    let mut changed = false;
    let label = |minutes: u32| {
        if minutes == 0 {
            t("away-never")
        } else {
            let mut args = fluent::FluentArgs::new();
            args.set("minutes", minutes);
            crate::i18n::t_args("away-after-minutes", &args)
        }
    };
    let can_tell = away.idle_available != Some(false);
    ui.add_enabled_ui(can_tell, |ui| {
        // The label over the choice: side by side they were wider than the
        // panel in longer languages, and the panel grew to fit them.
        ui.label(t("appearance-away-label"));
        {
            let combo_value = label(*away.idle_minutes);
            let combo = egui::ComboBox::from_id_salt("anima.pause_when_idle")
                .selected_text(combo_value.clone())
                .show_ui(ui, |ui| {
                    for minutes in crate::away::IDLE_CHOICES {
                        if ui
                            .selectable_label(*away.idle_minutes == minutes, label(minutes))
                            .picked()
                            && *away.idle_minutes != minutes
                        {
                            *away.idle_minutes = minutes;
                            changed = true;
                        }
                    }
                });
            crate::ui::accessible::name_combo(
                &combo.response,
                &t("appearance-away-label"),
                &combo_value,
            );
            combo.response.on_hover_text(t("appearance-away-hint"));
        }
    });
    if !can_tell {
        ui.add(
            egui::Label::new(
                egui::RichText::new(t("appearance-away-unavailable"))
                    .text_style(crate::ui::theme::caption())
                    .color(crate::ui::theme::secondary(ui)),
            )
            .wrap(),
        );
    }
    if ui
        .checkbox(away.on_battery, t("appearance-battery-label"))
        .on_hover_text(t("appearance-battery-hint"))
        .changed()
    {
        changed = true;
    }
    if frame_rate_picker(ui, away.frame_rate) {
        changed = true;
    }
    if ui
        .checkbox(away.welcome_back, t("appearance-welcome-label"))
        .on_hover_text(t("appearance-welcome-hint"))
        .changed()
    {
        changed = true;
    }
    changed
}

/// How often moving characters are drawn (`crate::pacing::FrameRate`).
/// Returns whether the choice changed.
fn frame_rate_picker(ui: &mut egui::Ui, setting: &mut crate::pacing::FrameRate) -> bool {
    use crate::pacing::FrameRate;
    let mut changed = false;
    // The label over the choice, as the others: side by side they were
    // wider than the panel in longer languages.
    ui.label(t("appearance-frame-rate-label"));
    let combo_value = t(setting.i18n_key());
    let combo = egui::ComboBox::from_id_salt("anima.frame_rate")
        .selected_text(combo_value.clone())
        .show_ui(ui, |ui| {
            for option in FrameRate::ALL {
                if ui
                    .selectable_label(*setting == option, t(option.i18n_key()))
                    .picked()
                    && *setting != option
                {
                    *setting = option;
                    changed = true;
                }
            }
        });
    crate::ui::accessible::name_combo(
        &combo.response,
        &t("appearance-frame-rate-label"),
        &combo_value,
    );
    combo
        .response
        .on_hover_text(t("appearance-frame-rate-hint"));
    changed
}

/// What the overlay does while a full-screen app is in front
/// (`crate::fullscreen`). Returns whether the choice changed.
fn fullscreen_picker(ui: &mut egui::Ui, setting: &mut crate::fullscreen::OnFullscreen) -> bool {
    use crate::fullscreen::OnFullscreen;
    let mut changed = false;
    // The label over the choice: side by side they were wider than the
    // panel in longer languages, and the panel grew to fit them.
    ui.label(t("appearance-fullscreen-label"));
    {
        let combo_value = t(setting.i18n_key());
        let combo = egui::ComboBox::from_id_salt("anima.on_fullscreen")
            .selected_text(combo_value.clone())
            .show_ui(ui, |ui| {
                for option in OnFullscreen::ALL {
                    if ui
                        .selectable_label(*setting == option, t(option.i18n_key()))
                        .picked()
                        && *setting != option
                    {
                        *setting = option;
                        changed = true;
                    }
                }
            });
        crate::ui::accessible::name_combo(
            &combo.response,
            &t("appearance-fullscreen-label"),
            &combo_value,
        );
        combo
            .response
            .on_hover_text(t("appearance-fullscreen-hint"));
    }
    changed
}
