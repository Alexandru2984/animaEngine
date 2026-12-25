//! Keybindings tab body. Extracted in I.7.
//!
//! Renders every action's live chord set, lets the user record /
//! remove / reset bindings, and surfaces conflict warnings inline
//! next to the conflicting chord.
//!
//! Recording state lives in `egui::Memory` so it survives the inevitable
//! re-builds of this widget tree without an extra field on `App`.

use crate::i18n::{t, t_args};
use crate::keybindings::{Action, KeyBindings, KeyChord, ModifierNames};
use crate::ui::accessible::AccessibleName;
use crate::ui::icons;
use crate::ui::theme::{self, SPACE_M, SPACE_S, SPACE_XS};

/// The action a shortcut is being recorded for, in egui's memory.
const RECORDING: &str = "anima.kb.recording";
/// The pass the tab was last drawn in.
const SHOWN: &str = "anima.kb.shown";
/// A chord a global shortcut's grab took before the window saw it
/// (`record_grabbed`), for the recording to have.
const GRABBED: &str = "anima.kb.grabbed";

/// Give the recording a chord the global shortcuts' grab took: on X11 the
/// grab gets a grabbed chord before the window does, so recording
/// Ctrl+Shift+P for another action paused everything instead, and
/// recorded nothing (`AnimaEvent::Shortcut`).
pub(super) fn record_grabbed(ctx: &egui::Context, chord: KeyChord) {
    ctx.memory_mut(|m| m.data.insert_temp(egui::Id::new(GRABBED), chord));
    ctx.request_repaint();
}

/// Whether a shortcut is being recorded: the keys are the recorder's
/// then (`panels::keyboard_held`). They were everyone's: Escape cancelled
/// and also left edit mode, and a chord bound elsewhere — `S`, `Delete` —
/// was recorded and did what it was already bound to. Only while the tab
/// is on screen: one left half-recorded would hold every key.
pub(super) fn recording(ctx: &egui::Context) -> bool {
    let pass = ctx.cumulative_pass_nr();
    ctx.memory(|m| {
        m.data
            .get_temp::<Action>(egui::Id::new(RECORDING))
            .is_some()
            && m.data
                .get_temp::<u64>(egui::Id::new(SHOWN))
                .is_some_and(|shown| shown + 1 >= pass)
    })
}

pub(super) fn keybindings_tab(
    ctx: &egui::Context,
    ui: &mut egui::Ui,
    bindings: &mut KeyBindings,
    config_dirty: &mut bool,
    hotkey_backend: crate::hotkeys::probe::HotkeyStatus,
) {
    // ── Global-shortcut backend status (T.4) ──────────────────────────
    // Which mechanism delivers the *global* chords this session —
    // resolved at startup, updated live if the deferred portal
    // fallback fires. In-app (edit-mode) chords are unaffected.
    // One under the other, so a long answer wraps: side by side, a row
    // does not wrap and the panel grew to fit it, on this tab only — a
    // translated answer took it to twice its width in French.
    ui.add_space(SPACE_XS);
    ui.label(
        egui::RichText::new(t("keybindings-backend-label"))
            .small()
            .color(crate::ui::theme::secondary(ui)),
    );
    ui.label(egui::RichText::new(hotkey_backend.label()).small().strong())
        .on_hover_text(t("keybindings-backend-tooltip"));
    // The portal remembers the user's approval; Windows' are registered
    // once. X11's grab follows a change at once (`hotkeys::follow`).
    if hotkey_backend.changes_wait_for_restart() {
        let hint = if hotkey_backend.is_portal() {
            "keybindings-portal-restart-hint"
        } else {
            "keybindings-restart-hint"
        };
        ui.label(
            egui::RichText::new(t(hint))
                .small()
                .color(crate::ui::theme::secondary(ui)),
        );
    }
    ui.add_space(SPACE_XS);

    let recording_id = egui::Id::new(RECORDING);
    // A recording the tab was left in the middle of ends there.
    let pass = ctx.cumulative_pass_nr();
    let shown_id = egui::Id::new(SHOWN);
    let was_shown = ctx
        .memory(|m| m.data.get_temp::<u64>(shown_id))
        .is_some_and(|shown| shown + 1 >= pass);
    ctx.memory_mut(|m| m.data.insert_temp(shown_id, pass));
    let mut recording_for: Option<Action> = if was_shown {
        ctx.memory(|m| m.data.get_temp(recording_id))
    } else {
        None
    };
    let grabbed: Option<KeyChord> = ctx.memory_mut(|m| {
        let chord = m.data.get_temp(egui::Id::new(GRABBED));
        m.data.remove::<KeyChord>(egui::Id::new(GRABBED));
        chord
    });
    if let (Some(action), Some(chord)) = (recording_for, grabbed) {
        bindings.add_chord(action, chord);
        *config_dirty = true;
        recording_for = None;
    }

    // While recording, intercept the first non-modifier key press as
    // the chord for the target action. Esc cancels. Repeat events are
    // ignored so holding a key doesn't keep firing captures.
    if let Some(action) = recording_for {
        type Captured = (egui::Key, Option<egui::Key>, egui::Modifiers);
        let captured: Option<Captured> = ctx.input(|i| {
            let mods = i.modifiers;
            i.events.iter().find_map(|e| {
                if let egui::Event::Key {
                    key,
                    physical_key,
                    pressed: true,
                    repeat: false,
                    ..
                } = e
                {
                    // Tab is the panel's, never a shortcut's: it moves on,
                    // as it does everywhere else.
                    if *key == egui::Key::Tab {
                        return None;
                    }
                    Some((*key, *physical_key, mods))
                } else {
                    None
                }
            })
        });
        if let Some((key, physical, mods)) = captured {
            if key == egui::Key::Escape {
                recording_for = None;
            // The physical key goes in too, so a chord is recorded exactly
            // as it will later be dispatched — the number row by position,
            // everything else by label when it has one (`KeyCode::resolve`).
            } else if let Some(chord) = KeyChord::from_egui_event(key, physical, mods) {
                bindings.add_chord(action, chord);
                *config_dirty = true;
                recording_for = None;
            }
        }
    }
    // Persist (or clear) recording state for next frame.
    ctx.memory_mut(|m| match recording_for {
        Some(a) => m.data.insert_temp(recording_id, a),
        None => m.data.remove::<Action>(recording_id),
    });

    // ── Help blurb
    ui.label(
        egui::RichText::new(t("keybindings-help"))
            .text_style(theme::caption())
            .color(crate::ui::theme::secondary(ui)),
    );
    ui.add_space(SPACE_S);

    // Pre-compute conflicts once per frame — the table queries it
    // per chord cell to colour the chip and surface a warning row.
    let conflicts = bindings.conflicts();
    // Looked up once per frame, not four Fluent lookups per chip.
    let mod_names = ModifierNames::localized();

    // ── Per-action rows
    //
    // Deliberately NOT an `egui::Grid`. The chord column wraps, and a
    // `horizontal_wrapped` inside a grid cell reserved height for fewer
    // lines than it actually painted — so the next row's stripe was drawn
    // straight over the tail of the previous row. In practice the "+ Add"
    // button of any action with two chords was completely covered, i.e.
    // invisible and unclickable, in every locale.
    //
    // One `Frame` per action fixes it by construction: a frame reserves its
    // background shape and fills it in *after* laying out its contents, so
    // the stripe can never be smaller than what it sits behind.
    let (warn_color, caption_color, stripe) = {
        let v = ui.visuals();
        (
            crate::ui::theme::palette_of(ui.ctx()).semantic_warn,
            crate::ui::theme::secondary(ui),
            v.faint_bg_color,
        )
    };
    // Label column width. Wrapping keeps long localized labels — German's
    // "Bearbeitungsmodus umschalten" is the worst case — inside the column
    // instead of pushing the chords off the panel.
    let label_w = (ui.available_width() * 0.45).clamp(110.0, 240.0);

    for (i, &action) in Action::ALL.iter().enumerate() {
        let fill = if i % 2 == 1 {
            stripe
        } else {
            egui::Color32::TRANSPARENT
        };
        egui::Frame::new()
            .fill(fill)
            .corner_radius(theme::RADIUS_SM)
            .inner_margin(egui::Margin::symmetric(SPACE_S as i8, SPACE_XS as i8))
            .show(ui, |ui| {
                ui.horizontal_top(|ui| {
                    // ── Column 1: action label (localized)
                    ui.allocate_ui_with_layout(
                        egui::vec2(label_w, 0.0),
                        egui::Layout::top_down(egui::Align::LEFT),
                        |ui| {
                            ui.add(egui::Label::new(t(action.i18n_key())).wrap());
                        },
                    );
                    ui.add_space(SPACE_M);

                    // ── Column 3 first: the reset button pins to the right
                    // edge, and the chord column then wraps inside whatever
                    // width is left.
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                        let reset_label = t("keybindings-reset-one");
                        if ui
                            .small_button(icons::RESET)
                            .named(format!("{reset_label}: {}", t(action.i18n_key())))
                            .on_hover_text(reset_label)
                            .clicked()
                        {
                            bindings.reset_action(action);
                            *config_dirty = true;
                        }

                        ui.with_layout(egui::Layout::top_down(egui::Align::LEFT), |ui| {
                            chord_cell(
                                ui,
                                ctx,
                                bindings,
                                config_dirty,
                                action,
                                recording_for,
                                recording_id,
                                &conflicts,
                                &mod_names,
                                warn_color,
                                caption_color,
                            );
                        });
                    });
                });
            });
    }

    // ── Conflict summary banner
    if !conflicts.is_empty() {
        ui.add_space(SPACE_M);
        ui.separator();
        ui.add_space(SPACE_XS);
        for (chord, actions) in &conflicts {
            // Pick the first action as the "anchor" and list the rest
            // as the conflict source via t_args.
            let mut others = actions.iter().map(|a| t(a.i18n_key())).collect::<Vec<_>>();
            others.remove(0);
            let conflict_with = others.join(", ");
            let mut args = fluent::FluentArgs::new();
            args.set("action", conflict_with);
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(format!(
                        "{}  {}",
                        icons::WARN,
                        chord.display_str(&mod_names)
                    ))
                    .text_style(egui::TextStyle::Monospace)
                    .color(crate::ui::theme::palette_of(ui.ctx()).semantic_warn),
                );
                ui.label(
                    egui::RichText::new(t_args("keybindings-conflict", &args))
                        .text_style(theme::caption()),
                );
            });
        }
    }

    // ── Footer: reset everything
    ui.add_space(SPACE_M);
    ui.separator();
    ui.add_space(SPACE_XS);
    if ui
        .button(format!("{}  {}", icons::RESET, t("keybindings-reset-all")))
        .clicked()
    {
        bindings.reset_all();
        *config_dirty = true;
    }
}

/// The chord column for one action: a chip per bound chord, each with its
/// own remove button, followed by the record affordance.
///
/// Every item is `TextWrapMode::Extend`. This column is narrow — the panel
/// starts at 320px and the label and reset button take their share — so
/// egui otherwise breaks text *inside* items, and chords came out as
/// "Ctrl+ / Shift / +H" with the add button's own label as "+ / Ad / d".
/// `Extend` stops the intra-item break so `horizontal_wrapped` wraps
/// between chips instead.
#[expect(clippy::too_many_arguments)]
fn chord_cell(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    bindings: &mut KeyBindings,
    config_dirty: &mut bool,
    action: Action,
    recording_for: Option<Action>,
    recording_id: egui::Id,
    conflicts: &[(KeyChord, Vec<Action>)],
    mod_names: &ModifierNames,
    warn_color: egui::Color32,
    caption_color: egui::Color32,
) {
    ui.horizontal_wrapped(|ui| {
        let chords = bindings.chords_for(action);
        if chords.is_empty() {
            ui.add(
                egui::Label::new(
                    egui::RichText::new(t("keybindings-unbound"))
                        .text_style(theme::caption())
                        .color(caption_color),
                )
                .wrap_mode(egui::TextWrapMode::Extend),
            );
        } else {
            for chord in &chords {
                let conflict = conflicts.iter().any(|(c, _)| c == chord);
                // Chord and ✕ are ONE widget, for two reasons.
                //
                // They used to be a `Label` plus a separate `small_button`,
                // and `horizontal_wrapped` wraps between widgets — so a
                // narrow column could put a chord at the end of one line
                // and its own ✕ at the start of the next, immediately left
                // of a *different* chord. "Pause all animations" does
                // exactly that at the default panel width: the row reads
                // `✕ Space ✕`, and the ✕ a user would take for Space's is
                // Ctrl+Shift+P's. Removal is silent and unconfirmed, so the
                // misclick just costs a binding (R31).
                //
                // It also makes the onboarding coach mark true. That has
                // always said "Click any chord to remove it", while the
                // chord itself was inert and only the ✕ did anything.
                let mut chip = egui::RichText::new(format!(
                    "{}  {}",
                    chord.display_str(mod_names),
                    icons::CLOSE
                ))
                .text_style(egui::TextStyle::Monospace);
                if conflict {
                    chip = chip.color(warn_color);
                }
                if ui
                    .add(
                        egui::Button::new(chip)
                            .small()
                            .wrap_mode(egui::TextWrapMode::Extend),
                    )
                    // Which row too: `Del` is Undo's and Delete's both
                    // once bound twice, and the two read the same.
                    .named(format!(
                        "{}: {} — {}",
                        t("keybindings-remove-chord"),
                        chord.display_str(mod_names),
                        t(action.i18n_key())
                    ))
                    .on_hover_text(t("keybindings-remove-chord"))
                    .clicked()
                {
                    bindings.remove_chord(action, *chord);
                    *config_dirty = true;
                }
            }
        }
        // One "Add" per row: say which action it records a shortcut for.
        let add_name = format!("{}: {}", t("keybindings-add"), t(action.i18n_key()));
        if recording_for == Some(action) {
            ui.add(
                egui::Label::new(
                    egui::RichText::new(t("keybindings-recording"))
                        .text_style(egui::TextStyle::Small)
                        .color(crate::ui::theme::palette_of(ui.ctx()).semantic_info),
                )
                .wrap_mode(egui::TextWrapMode::Extend),
            );
        } else if ui
            .add(
                egui::Button::new(format!("{}  {}", icons::PLUS, t("keybindings-add")))
                    .small()
                    .wrap_mode(egui::TextWrapMode::Extend),
            )
            .named(add_name)
            .clicked()
        {
            ctx.memory_mut(|m| m.data.insert_temp(recording_id, action));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draw(ctx: &egui::Context, bindings: &mut KeyBindings, with_tab: bool) {
        let mut dirty = false;
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            if with_tab {
                egui::CentralPanel::default().show(ctx, |ui| {
                    keybindings_tab(
                        ctx,
                        ui,
                        bindings,
                        &mut dirty,
                        crate::hotkeys::probe::HotkeyStatus::TrayOnly,
                    );
                });
            }
        });
    }

    #[test]
    fn a_recording_holds_the_keys_only_while_its_tab_is_drawn() {
        let ctx = egui::Context::default();
        theme::apply(&ctx, theme::Theme::Dark);
        let mut bindings = KeyBindings::default();
        draw(&ctx, &mut bindings, true);
        assert!(!recording(&ctx));
        ctx.memory_mut(|m| m.data.insert_temp(egui::Id::new(RECORDING), Action::Undo));
        draw(&ctx, &mut bindings, true);
        assert!(recording(&ctx) && super::super::keyboard_held(&ctx));
        // Another tab: the keys are the shortcuts' again…
        draw(&ctx, &mut bindings, false);
        draw(&ctx, &mut bindings, false);
        assert!(!recording(&ctx) && !super::super::keyboard_held(&ctx));
        // …and coming back, the recording is over.
        draw(&ctx, &mut bindings, true);
        assert!(!recording(&ctx));
    }

    #[test]
    fn a_chord_a_global_grab_took_goes_to_the_recording() {
        let ctx = egui::Context::default();
        theme::apply(&ctx, theme::Theme::Dark);
        let mut bindings = KeyBindings::default();
        let chord: KeyChord = "Ctrl+Shift+P".parse().unwrap();
        // Not recording: a grabbed chord is nobody's.
        draw(&ctx, &mut bindings, true);
        record_grabbed(&ctx, chord);
        draw(&ctx, &mut bindings, true);
        assert!(!bindings.chords_for(Action::Redo).contains(&chord));
        // Recording Redo: it is Redo's, and the recording is over.
        ctx.memory_mut(|m| m.data.insert_temp(egui::Id::new(RECORDING), Action::Redo));
        draw(&ctx, &mut bindings, true);
        record_grabbed(&ctx, chord);
        draw(&ctx, &mut bindings, true);
        assert!(bindings.chords_for(Action::Redo).contains(&chord));
        assert!(!recording(&ctx));
    }
}
