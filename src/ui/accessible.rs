//! Names for screen readers where egui has none to give.
//!
//! egui names a widget after its text. An icon-only button's text is one
//! glyph from the icon font — a private-use character a screen reader
//! reads as nothing — and a combo box built without a label has no name
//! at all. These give each the name a sighted user gets from its tooltip
//! or from the label beside it. (Icons *next to* text are dropped from
//! names further down, in `crate::a11y`.)

/// Accessible names for `egui::Response`.
pub trait AccessibleName {
    /// Hover text that is also the control's name for screen readers.
    /// For icon-only buttons, whose glyph names nothing.
    fn on_hover_name(self, text: impl Into<String>) -> Self;

    /// The button's name for screen readers, when it has to say more than
    /// its tooltip: which of several identical icons this one is.
    fn named(self, name: impl Into<String>) -> Self;
}

impl AccessibleName for egui::Response {
    fn on_hover_name(self, text: impl Into<String>) -> Self {
        let text = text.into();
        self.named(text.clone()).on_hover_text(text)
    }

    fn named(self, name: impl Into<String>) -> Self {
        let name = name.into();
        let enabled = self.enabled();
        self.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, &name));
        self
    }
}

/// Options in a combo box's list.
pub trait ComboOption {
    /// Whether the option was picked this frame; if it was, the list
    /// closes. egui closes it only on a pointer click: picked from the
    /// keyboard or by a screen reader, it stayed open over the panel.
    fn picked(&self) -> bool;
}

impl ComboOption for egui::Response {
    fn picked(&self) -> bool {
        let clicked = self.clicked();
        if clicked {
            self.ctx.memory_mut(|m| m.close_popup());
        }
        clicked
    }
}

/// Name a text field that has no label of its own, only an icon beside
/// it and a hint inside. A hint is not a name to a screen reader; the
/// field read as an unnamed entry. What was typed stays its value.
pub fn name_text_field(response: &egui::Response, name: &str) {
    let enabled = response.enabled();
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::TextEdit, enabled, name));
}

/// Name a number field that has no label of its own — the minutes after
/// an hour's ":" — as the spin button it is. Named as a text field, it
/// was read as an entry, the hour beside it as a spin button.
pub fn name_number_field(response: &egui::Response, name: &str, value: f64) {
    let enabled = response.enabled();
    response.widget_info(|| {
        let mut info = egui::WidgetInfo::drag_value(enabled, value);
        info.label = Some(name.to_string());
        info
    });
}

/// A field for a whole number that the arrow keys — and a screen reader's
/// Increment and Decrement — step by one. egui steps whole numbers by a
/// quarter and rounds the result back to where it was, so Up and Down did
/// nothing in the hours, minutes and days fields. A drag moves a unit a
/// pixel, as the fields that already had it do.
pub fn whole(field: egui::DragValue<'_>) -> egui::DragValue<'_> {
    field.speed(1.0)
}

/// A number field — or where `ui` is disabled, a box that looks the same,
/// showing `shown` and saying `value` to a screen reader, which the focus
/// cannot land on. egui's own field asks for the focus even there, and its
/// text field gives it straight back: Tab from the switch before a
/// switched-off one stopped on nothing, and the next Tab went back to the
/// top, so whatever came after could be reached only with Shift+Tab.
pub fn number_field(
    ui: &mut egui::Ui,
    field: egui::DragValue<'_>,
    value: f64,
    shown: &str,
) -> egui::Response {
    if ui.is_enabled() {
        return ui.add(field);
    }
    // How egui draws the field when it is not being typed in.
    let text = egui::RichText::new(shown).text_style(ui.style().drag_value_text_style.clone());
    let response = ui.add(
        egui::Button::new(text)
            .wrap_mode(egui::TextWrapMode::Extend)
            .min_size(ui.spacing().interact_size),
    );
    response.widget_info(|| egui::WidgetInfo::drag_value(false, value));
    response
}

/// Name a combo box after its label, with its current choice as the
/// value — what a screen reader says on reaching it.
pub fn name_combo(response: &egui::Response, name: &str, value: &str) {
    let enabled = response.enabled();
    response.widget_info(|| {
        let mut info = egui::WidgetInfo::labeled(egui::WidgetType::ComboBox, enabled, name);
        info.current_text_value = Some(value.to_string());
        info
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tab() -> Vec<egui::Event> {
        [true, false]
            .into_iter()
            .map(|pressed| egui::Event::Key {
                key: egui::Key::Tab,
                physical_key: Some(egui::Key::Tab),
                pressed,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            })
            .collect()
    }

    /// A switch, two number fields in a disabled ui, and a button after
    /// them; `plain`, egui's own fields. Returns the switch's and the
    /// button's ids, the fields' rects and ids, and egui's output.
    fn row(
        ctx: &egui::Context,
        events: Vec<egui::Event>,
        plain: bool,
    ) -> (egui::Id, egui::Id, Vec<egui::Response>, egui::FullOutput) {
        let mut ids = None;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(400.0, 300.0),
            )),
            events,
            ..Default::default()
        };
        let output = ctx.run(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let mut on = false;
                let switch = ui.checkbox(&mut on, "Bedtime").id;
                let mut fields = Vec::new();
                ui.add_enabled_ui(false, |ui| {
                    ui.horizontal(|ui| {
                        for _ in 0..2 {
                            let mut n = 7_u32;
                            let field = whole(egui::DragValue::new(&mut n));
                            fields.push(if plain {
                                ui.add(field)
                            } else {
                                number_field(ui, field, 7.0, "7")
                            });
                        }
                    });
                });
                let after = ui.button("after").id;
                ids = Some((switch, after, fields));
            });
        });
        let (switch, after, fields) = ids.expect("the panel was drawn");
        (switch, after, fields, output)
    }

    /// Where the focus is after Tab from the switch.
    fn tab_from_switch(plain: bool) -> (Option<egui::Id>, egui::Id) {
        let ctx = egui::Context::default();
        let (switch, after, ..) = row(&ctx, Vec::new(), plain);
        ctx.memory_mut(|m| m.request_focus(switch));
        row(&ctx, Vec::new(), plain);
        row(&ctx, tab(), plain);
        // The passes a renderer runs after it.
        for _ in 0..3 {
            row(&ctx, Vec::new(), plain);
        }
        (ctx.memory(|m| m.focused()), after)
    }

    /// Tab from the switch before two disabled number fields goes on to
    /// the button after them. With egui's own fields there, the focus is
    /// lost instead: if an egui upgrade stops doing that, this says so,
    /// and `number_field` can go.
    #[test]
    fn tab_goes_past_disabled_number_fields() {
        let (focused, after) = tab_from_switch(false);
        assert_eq!(focused, Some(after), "Tab did not reach the button");
        let (focused, _) = tab_from_switch(true);
        assert_eq!(
            focused, None,
            "egui's own disabled field no longer loses the focus: `number_field` can go"
        );
    }

    /// The box stands in for the field: the same size where it is, and to
    /// a screen reader a disabled spin button with its value.
    #[test]
    fn a_disabled_number_field_looks_and_reads_the_same() {
        let rects = |plain| {
            let ctx = egui::Context::default();
            row(&ctx, Vec::new(), plain);
            let (_, _, fields, _) = row(&ctx, Vec::new(), plain);
            fields.iter().map(|f| f.rect).collect::<Vec<_>>()
        };
        assert_eq!(rects(false), rects(true));

        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        row(&ctx, Vec::new(), false);
        let (_, _, fields, output) = row(&ctx, Vec::new(), false);
        let update = output
            .platform_output
            .accesskit_update
            .expect("egui's tree is on");
        for field in &fields {
            let id = egui::accesskit::NodeId::from(field.id.value());
            let (_, node) = update
                .nodes
                .iter()
                .find(|(node_id, _)| *node_id == id)
                .expect("the field is in the tree");
            assert_eq!(node.role(), egui::accesskit::Role::SpinButton);
            assert!(node.is_disabled());
            assert_eq!(node.numeric_value(), Some(7.0));
        }
    }
}
