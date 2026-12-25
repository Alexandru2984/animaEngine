//! Multi-monitor pickers + topology helpers + selection-pulse curve.
//! Extracted in I.11 — last piece of Phase I.
//!
//! Two pickers live here:
//! - **Global `MonitorMode`** picker for the Scene tab (PerMonitor /
//!   Span / Single { name }).
//! - **Per-entity monitor pin** picker for the Inspector's Position
//!   section.
//!
//! Plus the keyboard-driven `cycle_entity_monitor` (Ctrl+M), the
//! design-system "selection pulse" curve, and a couple of label
//! helpers (`entity_count_label`, `monitor_topology_summary`).

use crate::i18n::t;
use crate::monitor::{MonitorInfo, MonitorMode};
use crate::ui::accessible::ComboOption;
use crate::ui::theme::{self, SPACE_S};

/// Scene-tab section that picks the global monitor distribution
/// (`PerMonitor` / `Span` / `Single { name }`). Returns nothing —
/// flips `config_dirty` directly on change.
pub(super) fn monitor_mode_picker(
    ui: &mut egui::Ui,
    mode: &mut MonitorMode,
    monitors: &[MonitorInfo],
    // Whether one overlay can actually cover every monitor. True on
    // winit/X11, where the root window is one big screen; false on native
    // Wayland, where a layer surface belongs to a single output.
    span_supported: bool,
    config_dirty: &mut bool,
) {
    if monitors.is_empty() {
        ui.label(
            egui::RichText::new(t("monitor-no-monitors-detected"))
                .text_style(theme::caption())
                .color(crate::ui::theme::secondary(ui)),
        );
        return;
    }

    ui.horizontal(|ui| {
        ui.label(t("monitor-mode-label"));
        let combo_value = monitor_mode_label_localised(mode);
        let combo = egui::ComboBox::from_id_salt("anima.monitor.mode")
            .selected_text(monitor_mode_label_localised(mode))
            .show_ui(ui, |ui| {
                let mut new_mode = mode.clone();
                if ui
                    .selectable_label(
                        matches!(mode, MonitorMode::PerMonitor),
                        t("monitor-mode-per-monitor"),
                    )
                    .picked()
                {
                    new_mode = MonitorMode::PerMonitor;
                }
                // With one monitor, "span all" and "cover this one" are
                // the same thing, so the mode is honest there regardless of
                // backend. It only misleads once a second monitor exists
                // and the characters on it would silently vanish.
                let span_honest = span_supported || monitors.len() <= 1;
                let span_resp = ui.add_enabled(
                    span_honest,
                    egui::SelectableLabel::new(
                        matches!(mode, MonitorMode::Span),
                        t("monitor-mode-span"),
                    ),
                );
                let span_resp = if span_honest {
                    span_resp
                } else {
                    span_resp.on_disabled_hover_text(t("monitor-mode-span-unsupported"))
                };
                if span_resp.picked() {
                    new_mode = MonitorMode::Span;
                }
                // Single-mode requires a named monitor; offer one entry
                // per monitor so the user picks both the mode and the
                // target in one click.
                for m in monitors {
                    let is_current =
                        matches!(mode, MonitorMode::Single { name } if name == &m.name);
                    let label = format!("{} — {}", t("monitor-mode-single"), m.name);
                    if ui.selectable_label(is_current, label).picked() {
                        new_mode = MonitorMode::Single {
                            name: m.name.clone(),
                        };
                    }
                }
                if &new_mode != mode {
                    *mode = new_mode;
                    *config_dirty = true;
                }
            });
        crate::ui::accessible::name_combo(&combo.response, &t("monitor-mode-label"), &combo_value);
    });

    // Compact list of detected monitors for orientation.
    ui.add_space(SPACE_S);
    ui.label(
        egui::RichText::new(monitor_topology_summary(monitors))
            .text_style(theme::caption())
            .color(crate::ui::theme::secondary(ui)),
    );
}

/// Inspector picker for the per-entity monitor pin. Returns `true`
/// when the user changed the selection.
pub(super) fn entity_monitor_picker(
    ui: &mut egui::Ui,
    pin: &mut Option<String>,
    monitors: &[MonitorInfo],
) -> bool {
    if monitors.is_empty() {
        return false;
    }
    let mut changed = false;
    let active_label = match pin {
        None => t("monitor-pin-auto"),
        Some(name) => name.clone(),
    };
    // The label over the choice: side by side they were wider than the
    // panel in longer languages, and the panel grew to fit them — a combo
    // box does not wrap onto the next line in a wrapped row.
    ui.label(t("monitor-pin-label"));
    {
        let combo_value = active_label.clone();
        let combo = egui::ComboBox::from_id_salt("anima.entity.monitor")
            .selected_text(active_label)
            .show_ui(ui, |ui| {
                if ui
                    .selectable_label(pin.is_none(), t("monitor-pin-auto"))
                    .picked()
                    && pin.is_some()
                {
                    *pin = None;
                    changed = true;
                }
                for m in monitors {
                    let is_current = pin.as_deref() == Some(m.name.as_str());
                    if ui.selectable_label(is_current, &m.name).picked() && !is_current {
                        *pin = Some(m.name.clone());
                        changed = true;
                    }
                }
            });
        crate::ui::accessible::name_combo(&combo.response, &t("monitor-pin-label"), &combo_value);
    }
    changed
}

/// Cycle the entity's monitor pin in declaration order. Used by the
/// `Ctrl+M` hotkey. Returns the localised toast message describing
/// the new state, so the caller can dispatch it.
///
/// Cycle: `None` → first monitor → second → … → last → `None`.
pub fn cycle_entity_monitor(pin: &mut Option<String>, monitors: &[MonitorInfo]) -> String {
    if monitors.is_empty() {
        return t("monitor-no-monitors-detected");
    }
    let next = match pin.as_deref() {
        None => Some(monitors[0].name.clone()),
        Some(current) => match monitors.iter().position(|m| m.name == current) {
            // Currently pinned to a monitor that no longer exists →
            // restart the cycle from the first available.
            None => Some(monitors[0].name.clone()),
            Some(i) if i + 1 < monitors.len() => Some(monitors[i + 1].name.clone()),
            // Last monitor → wrap to auto.
            Some(_) => None,
        },
    };
    *pin = next.clone();
    match next {
        Some(n) => {
            let mut args = fluent::FluentArgs::new();
            args.set("name", n);
            crate::i18n::t_args("monitor-pinned-toast", &args)
        }
        None => t("monitor-pin-cleared-toast"),
    }
}

fn monitor_mode_label_localised(mode: &MonitorMode) -> String {
    match mode {
        MonitorMode::PerMonitor => t("monitor-mode-per-monitor"),
        MonitorMode::Span => t("monitor-mode-span"),
        MonitorMode::Single { name } => format!("{} — {name}", t("monitor-mode-single")),
    }
}

fn monitor_topology_summary(monitors: &[MonitorInfo]) -> String {
    monitors
        .iter()
        .map(|m| {
            let marker = if m.is_primary { " *" } else { "" };
            format!("{}{} ({}×{})", m.name, marker, m.width, m.height)
        })
        .collect::<Vec<_>>()
        .join(" · ")
}

/// Subtle 2s-cycle pulse for the selected scene-list row. Range
/// `[0.45, 1.0]` so the stripe never disappears — it just *breathes*.
/// Matches design-system §6 "selection pulse: sine 2s cycle, low amplitude".
pub(super) fn pulse_alpha_at(t: f64) -> f32 {
    const PERIOD: f64 = 2.0;
    const MIN_ALPHA: f32 = 0.45;
    let phase = ((t / PERIOD).fract() * std::f64::consts::TAU).sin();
    let wave = 0.5 + 0.5 * (phase as f32);
    MIN_ALPHA + (1.0 - MIN_ALPHA) * wave
}

/// Move `entity` onto the monitor it is now pinned to, after its pin
/// changed from `previous`.
///
/// Both ways of pinning — `Ctrl+M` and the Inspector's picker — only ever
/// rewrote the pin. Positions are global, so an entity pinned to a monitor
/// it was not on was drawn off the edge of that monitor's surface: pressing
/// `Ctrl+M` to move a character to the next screen made it disappear. It
/// now keeps its offset from the corner of the monitor it was shown on.
/// Clearing the pin moves nothing — position decides again, and the
/// entity is already where it is.
pub fn move_to_pinned_monitor(
    entity: &mut crate::entity::Entity,
    previous: Option<&str>,
    monitors: &[MonitorInfo],
) {
    let Some(to) = entity
        .monitor
        .as_deref()
        .and_then(|name| monitors.iter().find(|m| m.name == name))
    else {
        return;
    };
    let size = (entity.scaled_width(), entity.scaled_height());
    let centroid = (entity.x + size.0 / 2.0, entity.y + size.1 / 2.0);
    let Some(from) =
        crate::monitor::resolve_monitor_for_position(monitors, centroid.0, centroid.1, previous)
    else {
        return;
    };
    if from.name == to.name {
        return;
    }
    let (x, y) = crate::monitor::carry_to_monitor((entity.x, entity.y), size, from, to);
    entity.x = x;
    entity.y = y;
    entity.behavior_state.bounce_invalidate();
}

/// Localised footer label like "5 characters". Zero and one have
/// messages of their own; past one, a language whose plural depends on
/// the number — "3 postacie" but "5 postaci" — chooses in its `.ftl`
/// (`{ $n -> … }`).
pub(super) fn entity_count_label(count: usize) -> String {
    use fluent::FluentArgs;
    let mut args = FluentArgs::new();
    args.set("n", count as i64);
    let key = match count {
        0 => "entity-count-zero",
        1 => "entity-count-singular",
        _ => "entity-count-plural",
    };
    crate::i18n::t_args(key, &args)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Shared with `crate::monitor`'s own tests rather than kept as a
    // second, byte-identical copy that could drift.
    use crate::monitor::tests::left_right_setup as two_monitors;

    fn entity_at(x: f32, y: f32) -> crate::entity::Entity {
        let mut cfg = crate::config::AppConfig::default().characters[0].clone();
        cfg.x = x;
        cfg.y = y;
        cfg.monitor = None;
        let frame = crate::animation::frame::Frame::new(vec![0u8; 4 * 40 * 40], 40, 40);
        let anim = crate::animation::Animation::new(vec![frame], 1.0, false);
        crate::entity::Entity::from_config(&cfg, anim)
    }

    /// The defect: Ctrl+M pinned the entity to the next screen without
    /// moving it, so it was drawn off that screen's surface and vanished.
    #[test]
    fn pinning_to_another_monitor_moves_the_entity_there() {
        let monitors = two_monitors();
        let mut e = entity_at(200.0, 300.0);
        let previous = e.monitor.clone();
        e.monitor = Some("HDMI-A-1".into());
        move_to_pinned_monitor(&mut e, previous.as_deref(), &monitors);
        assert_eq!((e.x, e.y), (2120.0, 300.0));
        assert!(monitors[1].contains(e.x, e.y));
    }

    /// Pinning to the monitor it is already on, or clearing the pin,
    /// leaves the entity where it is.
    #[test]
    fn pinning_in_place_or_unpinning_moves_nothing() {
        let monitors = two_monitors();
        let mut e = entity_at(200.0, 300.0);
        e.monitor = Some("eDP-1".into());
        move_to_pinned_monitor(&mut e, None, &monitors);
        assert_eq!((e.x, e.y), (200.0, 300.0));
        e.monitor = None;
        move_to_pinned_monitor(&mut e, Some("eDP-1"), &monitors);
        assert_eq!((e.x, e.y), (200.0, 300.0));
    }

    #[test]
    fn cycle_from_none_picks_first_monitor() {
        let monitors = two_monitors();
        let mut pin = None;
        cycle_entity_monitor(&mut pin, &monitors);
        assert_eq!(pin.as_deref(), Some("eDP-1"));
    }

    #[test]
    fn cycle_walks_in_declaration_order() {
        let monitors = two_monitors();
        let mut pin = Some("eDP-1".to_string());
        cycle_entity_monitor(&mut pin, &monitors);
        assert_eq!(pin.as_deref(), Some("HDMI-A-1"));
    }

    #[test]
    fn cycle_wraps_from_last_to_none() {
        let monitors = two_monitors();
        let mut pin = Some("HDMI-A-1".to_string());
        cycle_entity_monitor(&mut pin, &monitors);
        assert!(pin.is_none(), "expected wrap to None, got {pin:?}");
    }

    #[test]
    fn cycle_on_stale_pin_restarts_from_first() {
        let monitors = two_monitors();
        let mut pin = Some("DP-99".to_string()); // not in monitors
        cycle_entity_monitor(&mut pin, &monitors);
        assert_eq!(pin.as_deref(), Some("eDP-1"));
    }

    #[test]
    fn cycle_with_no_monitors_keeps_pin_unchanged() {
        let empty: Vec<MonitorInfo> = vec![];
        let mut pin = Some("eDP-1".to_string());
        let toast = cycle_entity_monitor(&mut pin, &empty);
        assert_eq!(pin.as_deref(), Some("eDP-1"));
        // Toast should mention the no-monitors state (resolves via i18n
        // fallback if i18n hasn't been initialised in the test runner).
        assert!(!toast.is_empty());
    }

    #[test]
    fn topology_summary_marks_primary() {
        let monitors = two_monitors();
        let summary = monitor_topology_summary(&monitors);
        // Primary monitor gets an asterisk marker; the other one doesn't.
        assert!(summary.contains("eDP-1 *"));
        assert!(!summary.contains("HDMI-A-1 *"));
    }
}
