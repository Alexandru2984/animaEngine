# Accessibility

What animaEngine commits to, and what it deliberately doesn't.
Companion to [docs/design-system.md](design-system.md) — the design
system is the *what*, this document is the *who*.

## Commitments

### 1. WCAG-graded colour contrast

Every shipped theme is unit-tested against WCAG 2.2 contrast thresholds
(1.4.3, 1.4.6, 1.4.11). See [src/ui/theme.rs](../src/ui/theme.rs)
`tests` module. Text is measured where it is actually seen: on the
frosted settings panel (`PANEL_ALPHA`, about 92 % opaque) over the
darkest and the lightest desktop there is, and on raised rows and cards
(`bg_elevated`) — not on the panel's colour alone.

| Theme | Body and secondary text | Links, status text | Control outlines, tab icons | Accent button label |
|-------|-------------------------|--------------------|-----------------------------|---------------------|
| Dark | ≥ 4.5:1 (AA) | ≥ 4.5:1 | ≥ 3:1 | ≥ 4.5:1 |
| Light | ≥ 4.5:1 (AA) | ≥ 4.5:1 | ≥ 3:1 | ≥ 4.5:1 |
| Dark · High contrast | ≥ 7:1 (**AAA**) | ≥ 4.5:1 | ≥ 3:1 | ≥ 4.5:1 |
| Light · High contrast | ≥ 7:1 (**AAA**) | ≥ 4.5:1 | ≥ 3:1 | ≥ 4.5:1 |

Secondary text — hints, captions, counts, a field's placeholder — is the
palette's `fg_secondary` through `theme::secondary`, never egui's
`.weak()` / `weak_text_color()`: those mix the text halfway into the
panel and fell to 4.4:1 in Dark, 3.2:1 in Light and 4.0:1 in Light · High
contrast. A test fails if either comes back into the settings code. A
glyph on a coloured control (the ⚙ in edit mode) takes whichever of the
palette's dark and light text reads better on its fill
(`theme::readable_on`).

The compositor blends the panel over the desktop on stored (sRGB)
values, as desktop compositors do for ordinary, non-HDR windows; the
tests model that. A compositor blending in linear light would show more
of the desktop through the panel.

CI runs the contrast tests on every PR. A regression that drops
*any* foreground/background pair below its target threshold fails the
build — colour drift can never silently make the UI harder to read.

### 2. Visible focus indicators

Whatever has the keyboard focus gets a ring around it: 2 px of
`border_focus` in the standard themes, 3 px in the high-contrast ones,
2 px clear of the widget (`theme::paint_focus_ring`). Every egui pass
ends by drawing it, on both backends and on every surface (the panel,
a menu on another monitor), so it does not depend on how a widget
paints itself. egui's own "active" look is a 2 px accent border on a
button, but on a slider only its handle tints, and on a collapsing
header only its arrow grows. The settings tabs, painted by hand, showed
no focus at all until the ring was drawn this way (2.4.7). The ring
sits on the focused widget's own layer, so an open popup still covers
it. It goes round the part of the widget that is not scrolled away,
and it is pulled in at the screen's edges, so the ⚙ in the corner shows
it whole (2.4.11). `border_focus` holds 3:1 against the panel over any
desktop (1.4.11, `control_outlines_and_tab_icons_hold_3_to_1`). The
ring is the sole signal animaEngine sends to keyboard-only users about
"you are here". It is never disabled, never hover-only and never
colour-only (the stroke itself is a shape, not a tint). egui gives
focus on a click only to text and number fields, which show it anyway,
so a mouse user does not see rings appear on buttons.

Tab also never rests where nothing shows. egui lets it stop on two
parts of a scroll area whose contents do not fit: the area that is
dragged to scroll, before them, and the scroll bar, after them. Neither
draws focus, and a screen reader hears of neither.
[src/ui/focus.rs](../src/ui/focus.rs) notes those parts and, when the
focus lands on one, sends one more Tab the same way.

A number field that is switched off is passed over too. egui's own
field asks for the focus even then, and gives it straight back: Tab
from Bedtime, with its hours off, stopped on nothing, and the next Tab
went back to the top, so what came after could not be reached going
forward. Such a field is drawn as a box that looks the same and says
the same to a screen reader, but cannot take the focus
(`accessible::number_field`).

This was checked on the running app, tab by tab, on both backends.
The check Tabs from nothing focused until the focus comes back, reads
each stop from the screen reader's focus event, and looks for the ring
in a screenshot at that place. Then it checks that Shift+Tab walks
back the same way.

### 3. Reduced-motion default for HC

High-contrast themes also imply *no animation*: `Style::animation_time
= 0.0`. Users who enable HC are often using AT software with motion
sensitivity, and egui's built-in hover / tab-switch animations would
strobe under their assistive tech. We turn them off unconditionally,
not as a separate setting — the assumption is that anyone who wants
reduced motion will also want HC, and the reverse is rarely false.

Reduce motion in Appearance (`reduced_motion`) is the setting of its
own, for any theme, and it reaches the characters too: no decorative
bobbing, no recoil from the cursor, no throw when one is let go
mid-drag, no swing while one is held up and no wobble as it falls (the
first frame of each holds: the face, not the movement), none of the
little effects (hearts, dust, z's), and no fades — they come and go at
once (1.5). The selected row's pulse in the Scene
tab holds still. What a character does — walking, a behavior, a game of
tag — is left as it is: that is the scene, not decoration.

The desktop's own setting counts too. On Linux the app reads
`reduced-motion` in `org.freedesktop.appearance` through the Settings
portal (xdg-desktop-portal 1.21 and later). Where that key does not
exist, it falls back to GNOME's `enable-animations`. It also listens
for changes, so flipping the switch in the desktop's settings applies
at once, with no restart. On Windows it polls "Show animations in
Windows" (`SPI_GETCLIENTAREAANIMATION`) every few seconds. The rule is
in [src/motion_pref.rs](../src/motion_pref.rs): motion is reduced when
*either* the app's checkbox *or* the desktop asks for it. The checkbox
keeps the app's own choice. When it is off but the desktop asks, a
line under it says so, so nobody wonders why the characters stopped
bobbing. With no portal (a bare compositor, a sandbox without it), the
desktop counts as asking for nothing and the checkbox alone decides.

### 4. Screen readers, over AT-SPI (both backends since 1.4)

egui describes every widget it draws as an AccessKit tree.
[src/a11y.rs](../src/a11y.rs) publishes that tree on AT-SPI, the Linux
accessibility bus, and hands a screen reader's requests — focus this,
press that — back to egui. Orca and other ATs can read the settings
panel, the command palette and the tour, follow focus as Tab moves it,
and operate the controls. One bridge serves the X11 path and native
Wayland alike; each egui renderer owns one.

**Before 1.4 there was none.** From 0.2 on this page said that
egui-winit's `accesskit` feature was enough. It is not: egui-winit's
adapter exists only once `init_accesskit` is called, and nothing ever
called it. egui built its tree and dropped it, and no screen reader
ever saw the app, on either backend (R53 in
[runtime-findings.md](runtime-findings.md)).

The bridge is idle until an assistive technology turns AT-SPI on
(`org.a11y.Status.IsEnabled`): only then does egui build a tree. Without
one it costs a thread and a session-bus connection watching that flag.

Sprite content (the animated characters themselves) stays
deliberately outside this tree. They are visual decoration with no
semantic meaning; surfacing them as widgets would only pollute the
focus order. The accessible tree describes the *controls*, not the
canvas.

**What they say is read out (1.5).** A speech bubble is drawn, not a
widget, yet it can carry what someone needs to hear: a reminder, the
focus timer's break, a greeting. Every line a character starts saying —
its own, a reminder, the focus timer, a welcome back, a greeting, a
script's `say` — becomes a live label at the top of the tree, "Cat: Time
for a break!", which the bridge announces (`object:announcement`, polite)
the moment it appears ([src/announce.rs](../src/announce.rs),
`ui::speech::announce`). Each line is a new node, so a reminder said
again is read again. The Zzz… of a sleeping scene is not announced. With
the setting off, or no reader listening, nothing is built.

Toasts are announced the same way (`ui::toasts::announce`): each one a
live node of its own while it lasts — polite for news ("Scene:
Evening"), assertive for a warning or an error ("Rejected: …") — in both
modes, as they are shown in both. A banner's text is live too, read out
when the panel opens on it. Checked on both backends with an AT-SPI
listener for `object:announcement`.

**Larger bubbles (1.5).** Appearance → "Large text in bubbles"
(`large_bubbles`) makes every bubble's text 1.4 times larger, wrapping
wider to match; a character's own text size (the Inspector's "Says")
scales with it. A bubble given a dark colour gets light text, picked by
its luminance, so it stays readable.

**Names.** The icons are private-use characters from an icon font, for
which a reader has nothing to say. The bridge drops them from every
name and value, so "+  Add file…" reads "Add file…", and hides what is
left with nothing to read: labels that were only an icon, and the empty
backdrops egui gives its floating areas. Controls that are *only* an
icon are named where they are built — see section 6.

**The Appearance setting** — **Appearance → Accessibility → Screen
reader support** (named "Generate AccessKit tree updates" before 1.5) —
decides whether a listening reader gets the tree. Off, it gets the application's window with nothing in it, so the
last tree does not stay readable and nothing typed in the panels
reaches the bus. Applies from the next frame; persisted in `[global]`
as `accesskit_enabled = true/false`.

**Greyed-out buttons read as enabled.** `accesskit_atspi_common` 0.10
maps a disabled node to AT-SPI's *read-only*, a state buttons do not
have, so a greyed-out button — "Save as a scene" with no name typed — is
announced as available. Pressed, it does nothing. Check boxes and
fields are reported disabled correctly.

**Screen coordinates.** On X11 the reader gets the window's position.
On native Wayland a client is not told where its surfaces are; the
bridge reports the primary output's position in the layout, which is
right for the settings panel. Reading, navigating and pressing do not
depend on either.

### 5. Discoverable & rebindable keyboard model

Every action animaEngine handles has an entry in
[src/keybindings/action.rs](../src/keybindings/action.rs) carrying a
label, description, default chord set, and stable i18n key. Three
surfaces read that table:

- **Keybindings tab** in the settings sidebar — renders the live
  chord table, lets the user record new bindings, surfaces conflicts
  inline, and offers per-row + global "reset to defaults" buttons.
- **Ctrl+K command palette** — lists the actions above, each with its
  first chord beside it (the ones on the selected character only while
  one is selected), then "Add file…", the themes and the presets, and
  runs one from the keyboard: type to filter, ↑↓ + Enter. While it is
  open every key is its own, so nothing typed there fires a shortcut.
- **Config file** (`~/.config/animaengine/config.toml`) — the
  `[keybindings.map]` table mirrors the in-memory `BTreeMap<Action,
  Vec<KeyChord>>`. Chord strings round-trip through
  `KeyChord::FromStr` (`"Ctrl+Shift+A"`, `"Esc"`, `"ArrowUp"`, …) so
  hand-editing is supported.

Bindings introduced after a config was first written fall back to
their defaults at lookup time, so users upgrading from 0.3 don't
silently lose actions added in 0.4.

#### Without a mouse

Everything in edit mode can be reached from the keyboard (1.5, checked
on both backends):

- `Super+Alt+A` opens edit mode. `Tab` moves through the settings
  panel and `Shift+Tab` back, `Enter` or `Space` presses what has the
  focus, and `Esc` gives the keyboard back to the scene, still in edit
  mode.
- A character is picked in the Scene tab's list: `Tab` to its name and
  `Enter`; `Shift+Enter` adds it to the selection, or removes it. With
  the keyboard back on the scene, `N` steps through them and `Ctrl+A`
  selects them all.
- `Shift+F10`, or the Menu key, opens the right-click menu for the
  selection, its first item focused — on the monitor with the settings
  panel, nearest the character, even when the character is on another
  monitor: that is where the keys and a screen reader are. `Tab` moves
  through it, `Enter` picks, `Esc` closes it. Save as GIF, Share,
  Arrange and Group are there.
- `Ctrl+K` runs any action by name.

`Tab` is the panel's, never a shortcut's. Cycle character was bound to
it until 1.5 and never cycled while the panel was open — on X11 the
toolkit took every `Tab`, on native Wayland only the first did — so it
moved to `N`; a config that still had it on `Tab` as it came moves with
it.

#### Global vs in-app chords

Global hotkeys are restricted to chords with at least one modifier
(Ctrl / Alt / Super) — registering a bare letter via `XGrabKey`
would steal the key from every focused app. The default global set
(`Super+Alt+A` / `Super+Alt+H` / `Super+Alt+P`; `Ctrl+Shift` before
1.5) maps onto
`ToggleEditMode` / `HideOverlay` / `PauseAll`; rebinding any of those
onto an unmodifier chord silently demotes it to in-app-only. The focus
timer, the snooze and muting the sounds (`ToggleFocus`, `ToggleSnooze`,
`ToggleMute`, 1.5) can be global too, once given a chord: they ship
unbound.

### 6. Icon-only controls get names

Any control rendered with a Phosphor glyph as its only visible label
(toggle button ⚙, trash button, ✕ dismiss, the per-row reset, tab
switcher chips) carries a tooltip that names the action — and, since
1.4, the same name for screen readers. A tooltip alone is not enough:
egui does not pass hover text to AccessKit, and until 1.4 these
buttons read as nothing. [src/ui/accessible.rs](../src/ui/accessible.rs)
has the helpers:

- `on_hover_name(text)` — the tooltip, and the name.
- `named(name)` — a name that says more than the tooltip, where a
  panel repeats one icon: "Delete: Ghost Demo", "Reset to default:
  Pause all animations", "Append preset: Cozy Companion".
- `name_combo(response, name, value)` — a combo box built without a
  label of its own, named after the label beside it, its current
  choice as the value.
- `name_text_field(response, name)` — a text field with only an icon
  beside it and a hint inside, like the palette's search box. A hint is
  not a name to a screen reader.
- `picked()` in place of `clicked()` on a combo box's options — it also
  closes the list. egui closes it on a pointer click only, so an option
  chosen from the keyboard or by a screen reader left it open. Every
  list in the panels uses it since 1.5; seven did not, and stayed open
  over the panel holding the keys (R70).
- `name_number_field(response, name, value)` — a number field with no
  label of its own, like the minutes after an hour's ":", read as the
  spin button it is. Named with `name_text_field`, it was read as an
  entry.
- `whole(drag_value)` — a whole-number field the arrow keys, and a
  reader's Increment, step by one. egui steps whole numbers by a quarter
  and rounds back, so without it Up and Down did nothing.

A field with a separate label before it — `ui.label(…)`, then a
`DragValue` or `TextEdit` — has no name of its own either; tie the two
with egui's `.labelled_by(label.id)`, as the Inspector's z-index does.

The lint is informal — please keep it.

### 7. Moving content can be paused, stopped and hidden (2.2.2)

The characters move on their own, for as long as the app runs, beside
whatever else is on the screen. That is the case 2.2.2 is about. Pause
and Hide work from any app, with no edit mode; the rest are in edit
mode or the tray menu:

- **Pause:** `Super+Alt+P`, a global shortcut. It is also "Toggle
  play/pause" in the tray menu, and `Space` in edit mode. Pausing stops
  every character's frames and behaviour at once. Pressing it again
  resumes.
- **Hide:** `Super+Alt+H`, global, or "Hide overlay" in the tray menu.
  Nothing is drawn until it is shown again.
- **Snooze:** for some minutes or until morning, in the tray menu or
  the command palette. A key can be bound to it in Keybindings.
- **Less motion:** Reduce motion in Appearance, or the desktop's own
  setting (section 3). Decorative movement stops; the scene goes on.
- **One character:** Visible in the Inspector (`V`), or remove it.
- **Stop:** Quit, in the tray menu, or `Q` in edit mode.

The global shortcuts go through the desktop's GlobalShortcuts portal,
or an X11 grab. Where neither exists (sway, Hyprland, river), the tray
menu and the D-Bus methods (`HideOverlay`, `ToggleGlobalPlayback`) are
still there. [wayland.md](wayland.md) has the lines that bind them to a
key in the compositor.

### 8. No flashing (2.3.1)

At the size it comes in, no built-in character, effect or panel
animation flashes. WCAG 2.3.1 fails content only when both hold: more
than three flashes in a second, and an area larger than a quarter of a
10° field (341 × 256 px at 1024 × 768, so 21,824 px²). A flash is a
pair of opposing changes in relative luminance of 0.1 or more where the
darker is below 0.8, or a change involving saturated red.

- The built-in characters are measured by a test
  (`demo::tests::no_built_in_character_flashes`). It goes through every
  state, every frame round the loop at the default 12 frames a second,
  over a black and a white desktop. It counts the pixels that flash more
  than three times a second *and* flash together, in the same frame.
  That is WCAG's "flashes occurring concurrently", measured strictly,
  pixel by pixel. At the size they come in, the worst is the frog's
  hop over white, at 4% of the threshold. The test fails above 10%.
- Grown to the largest scale (5×, 25 times the area), the same
  measurement puts the frog's hop over a white desktop at the threshold
  (101%), the bunny at 78%, and the rest under 65%. What flashes there
  is the outline of a body moving two hops a second, not a light going
  on and off. Tools that average luminance over an area, as the usual
  flash analysers do, see much less. The robot's antenna blinks every
  frame while it falls, six times a second, but it is small: 21% at
  5×.
- Blinks happen once a loop. The selected row in the Scene tab pulses
  on a 2-second sine at low amplitude. Toasts fade out over 300 ms. The
  little effects (hearts, dust, z's) drift and fade; they do not blink.
- A character's frame rate can be raised in the Inspector (up to 60 in
  the slider, 240 in the file). That speeds up its loop, and its
  blinks, with it.
- Pictures and videos you add play as they are. The app does not
  analyse them. Pause, hide and Reduce motion (section 7) work on them
  as on the built-in ones.

## Non-goals (deliberately not done)

### High-contrast mode on the *sprites*

The overlay is fundamentally a visual product: cartoon-style PNG
characters animating on the user's desktop. We do not recolour or
silhouette-outline asset content based on the active theme. Users who
need to suppress sprite visuals entirely can:

- Use the toggle button ⚙ to enter pass-through mode where only the
  16×16 corner control is visible
- Toggle visibility per entity in the Inspector (V key)
- Hide the whole overlay via the tray menu or `Super+Alt+H`

### Per-user audio cues

animaEngine renders no audio. Notifications appear as visual toasts,
in the bottom-right corner in either mode;
the user's desktop notification daemon (e.g. `dunst`, GNOME Shell
notification stack) handles any system-level sounds for tray
activity.

### Voice control

Out of scope for 0.2. A voice layer would have to feed back through
the same `Action` enum used by keyboard handling, which keeps the
door open without adding the surface area now.

## Tooling

Run the accessibility-relevant tests in isolation:

```bash
cargo test --lib ui::theme    # contrast + HC palettes
cargo test --lib keybindings  # action metadata, chord round-trip, conflict detect
```

```bash
cargo test --lib a11y         # the AT-SPI bridge: activation, requests, names
```

Manual screen-reader smoke test on Linux, on either backend:

```bash
# Start Orca on an empty workspace
orca &
RUST_LOG=anima_engine=info cargo run
# Enter edit mode, Tab through the settings panel; Orca should speak
# each widget's name.
```

Without Orca, any AT-SPI client shows what a reader gets — Python's
`gi.repository.Atspi` lists the application, walks its tree, and can
focus and press nodes, which is how 1.4 was checked.

If a control reads as "unlabelled", or as nothing, give it a name with
the helpers in section 6 at its construction site under
`src/ui/panels/` (one file per tab).
