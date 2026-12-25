//! Keyboard focus that can be seen (WCAG 2.4.7, 2.4.11): every egui pass
//! ends with a ring round whatever has the focus
//! ([`crate::ui::theme::paint_focus_ring`]), and Tab never rests where
//! nothing shows.
//!
//! egui (0.31) lets Tab stop on two parts of a [`egui::ScrollArea`] whose
//! contents do not fit. One is the area that is dragged to scroll, before
//! the contents. The other is the scroll bar, after them. Neither draws
//! focus, and a screen reader hears of neither: on the Scene, Appearance
//! and Keybindings tabs, two Tabs of each round went nowhere. So each
//! scroll area's parts are noted ([`note_scroll_area`]). When the focus
//! lands on one, the next pass gets one more Tab, the way the last one
//! went ([`step_past_hidden`]).

use egui::{Context, Event, Id, Key, Modifiers};

/// The parts noted so far, in the context's memory.
fn parts_id() -> Id {
    Id::new("anima.focus.hidden-parts")
}

/// Whether the last Tab went back (Shift+Tab).
fn went_back_id() -> Id {
    Id::new("anima.focus.went-back")
}

/// The hidden part a step went from, while it is under way: egui moves
/// the focus back a pass late, so the focus is still there on the next.
fn stepped_from_id() -> Id {
    Id::new("anima.focus.stepped-from")
}

/// At most this many parts are remembered (three per scroll area).
const MAX_PARTS: usize = 48;

/// Note the parts of the scroll area `id` (its [`egui::scroll_area::ScrollAreaOutput::id`])
/// that Tab may stop on with nothing to show: the area dragged to scroll,
/// and the two scroll bars. They are what egui names them.
pub fn note_scroll_area(ctx: &Context, id: Id) {
    ctx.data_mut(|d| {
        let parts = d.get_temp_mut_or_default::<Vec<Id>>(parts_id());
        for part in [id.with("area"), id.with(0_usize), id.with(1_usize)] {
            if !parts.contains(&part) {
                parts.push(part);
            }
        }
        let extra = parts.len().saturating_sub(MAX_PARTS);
        parts.drain(..extra);
    });
}

/// Whether the focus is on a part [`note_scroll_area`] noted.
fn on_hidden_part(ctx: &Context) -> bool {
    let Some(focused) = ctx.memory(|m| m.focused()) else {
        return false;
    };
    ctx.data(|d| d.get_temp::<Vec<Id>>(parts_id()))
        .is_some_and(|parts| parts.contains(&focused))
}

/// Before a pass, with its input `events`: if the focus rests on a hidden
/// part, one Tab more, the way the last went, so it goes on to a control.
pub fn step_past_hidden(ctx: &Context, events: &mut Vec<Event>) {
    if !on_hidden_part(ctx) {
        return;
    }
    let focused = ctx.memory(|m| m.focused());
    if ctx
        .data(|d| d.get_temp::<Option<Id>>(stepped_from_id()))
        .flatten()
        == focused
    {
        return;
    }
    ctx.data_mut(|d| d.insert_temp(stepped_from_id(), focused));
    let back = ctx
        .data(|d| d.get_temp::<bool>(went_back_id()))
        .unwrap_or(false);
    let modifiers = Modifiers {
        shift: back,
        ..Modifiers::NONE
    };
    for pressed in [true, false] {
        events.push(Event::Key {
            key: Key::Tab,
            physical_key: Some(Key::Tab),
            pressed,
            repeat: false,
            modifiers,
        });
    }
}

/// At the end of a pass: remember which way Tab went, ask for the next
/// pass at once if the focus rests on a hidden part, and draw the focus
/// ring round anything else.
pub fn end_pass(ctx: &Context) {
    let tab = ctx.input(|i| {
        i.events.iter().rev().find_map(|e| match e {
            Event::Key {
                key: Key::Tab,
                pressed: true,
                modifiers,
                ..
            } => Some(modifiers.shift),
            _ => None,
        })
    });
    if let Some(back) = tab {
        ctx.data_mut(|d| d.insert_temp(went_back_id(), back));
    }
    if on_hidden_part(ctx) {
        ctx.request_repaint();
    } else {
        ctx.data_mut(|d| d.insert_temp::<Option<Id>>(stepped_from_id(), None));
        crate::ui::theme::paint_focus_ring(ctx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A scroll area too short for its ten buttons, and a button after it.
    /// Returns the buttons' ids, the last one the button after.
    fn panel(ctx: &Context) -> Vec<Id> {
        let mut ids = Vec::new();
        egui::CentralPanel::default().show(ctx, |ui| {
            let out = egui::ScrollArea::vertical()
                .max_height(100.0)
                .show(ui, |ui| {
                    for n in 0..10 {
                        ids.push(ui.button(format!("button {n}")).id);
                    }
                });
            note_scroll_area(ctx, out.id);
            ids.push(ui.button("after").id);
        });
        ids
    }

    fn tab(back: bool) -> Vec<Event> {
        let modifiers = Modifiers {
            shift: back,
            ..Modifiers::NONE
        };
        [true, false]
            .into_iter()
            .map(|pressed| Event::Key {
                key: Key::Tab,
                physical_key: Some(Key::Tab),
                pressed,
                repeat: false,
                modifiers,
            })
            .collect()
    }

    /// Where the focus is after one Tab (or Shift+Tab) and the passes a
    /// renderer runs after it, `with` the step past hidden parts or not.
    fn press(ctx: &Context, back: bool, with: bool) -> (Option<Id>, Vec<Id>) {
        let mut events = tab(back);
        let mut ids = Vec::new();
        // A renderer runs the next pass at once while egui asks for one.
        for _ in 0..5 {
            if with {
                step_past_hidden(ctx, &mut events);
            }
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(400.0, 400.0),
                )),
                events: std::mem::take(&mut events),
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| {
                ids = panel(ctx);
                end_pass(ctx);
            });
        }
        (ctx.memory(|m| m.focused()), ids)
    }

    /// Tab goes from button to button, all eleven, and round again; it
    /// never rests where nothing shows. Shift+Tab goes back the same way.
    /// Without the step, egui still stops on the scroll area's parts: if
    /// an egui upgrade stops doing that, this says so, and the step can go.
    #[test]
    fn tab_never_rests_on_a_scroll_areas_hidden_parts() {
        let ctx = Context::default();
        let (_, ids) = press(&ctx, false, true);
        // The first press only lays out (nothing had the focus before);
        // start from nothing focused.
        ctx.memory_mut(|m| {
            if let Some(id) = m.focused() {
                m.surrender_focus(id);
            }
        });
        let mut seen = Vec::new();
        for _ in 0..13 {
            seen.push(press(&ctx, false, true).0);
        }
        let stops: Vec<Id> = seen.iter().flatten().copied().collect();
        assert!(
            stops.iter().all(|s| ids.contains(s)),
            "a stop off the buttons"
        );
        assert_eq!(&stops[..ids.len()], &ids[..], "in order");
        // Back, from the first button: the last, then up.
        ctx.memory_mut(|m| m.request_focus(ids[0]));
        let _ = press(&ctx, false, true);
        ctx.memory_mut(|m| m.request_focus(ids[0]));
        let back: Vec<Option<Id>> = (0..3).map(|_| press(&ctx, true, true).0).collect();
        let back: Vec<Id> = back.into_iter().flatten().collect();
        let n = ids.len();
        assert_eq!(back, [ids[n - 1], ids[n - 2], ids[n - 3]], "back, in order");

        // Without the step, egui rests on a part.
        let ctx = Context::default();
        let _ = press(&ctx, false, false);
        let rests = (0..13)
            .filter_map(|_| press(&ctx, false, false).0)
            .any(|s| !ids.contains(&s));
        assert!(rests, "egui no longer stops on them: remove the step");
    }
}
