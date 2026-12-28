# English — canonical reference. Every other locale ships the same keys.
# Keep alphabetical within sections so diffs stay easy to review.

# ── App chrome ────────────────────────────────────────────────────────
app-name = animaEngine

# ── Settings sidebar ──────────────────────────────────────────────────
settings-tab-inspector = Inspector
settings-tab-scene = Scene
settings-tab-appearance = Appearance
settings-tab-library = Library

# ── Asset library tab ────────────────────────────────────────────────
library-empty-headline = No assets indexed
library-empty-hint = Drop files into { $path } or set ANIMA_ASSETS_DIR to point at your collection.
library-no-asset-root = No asset directory found. Create one at { $path }
library-search-placeholder = Search assets…
library-no-match = Nothing matches the search
library-add-to-scene = Add to scene
library-builtin-header = Built-in characters
library-builtin-hint = Drawn by the app itself. Click one to add it to the scene.
library-kind-image = Image
library-kind-animated = Animated
library-kind-video = Video
library-asset-added-toast = Added { $name } to the scene
library-count = { $n ->
        [one] { $n } asset indexed
       *[other] { $n } assets indexed
    }

entity-count-zero = No characters
entity-count-singular = { $n } character
entity-count-plural = { $n } characters

# ── Inspector tab ─────────────────────────────────────────────────────
inspector-section-position = Position
inspector-section-appearance = Appearance
inspector-section-animation = Animation
animation-easing-label = Easing
easing-linear = Linear
easing-ease-in-quad = Ease in
easing-ease-out-quad = Ease out
easing-ease-in-out-quad = Ease in / out
easing-sine = Sine
easing-bounce-out = Bounce out
inspector-section-behavior = Behavior
inspector-section-talk = Says
inspector-talk-hint = One phrase per line. A tap on the character in edit mode makes it say one, and it can speak up on its own too.
inspector-talk-placeholder = Hello there!
inspector-talk-pace = Speaks up
inspector-talk-only-poked = Only when tapped
inspector-talk-every = About every { $minutes } min
inspector-talk-say-now = Say one now
placeholders-hint = In a line, { $time }, { $day }, { $date } and { $name } are filled in when it is said.
placeholder-date = { $month } { $day }
weekday-0 = Sunday
weekday-1 = Monday
weekday-2 = Tuesday
weekday-3 = Wednesday
weekday-4 = Thursday
weekday-5 = Friday
weekday-6 = Saturday
month-1 = January
month-2 = February
month-3 = March
month-4 = April
month-5 = May
month-6 = June
month-7 = July
month-8 = August
month-9 = September
month-10 = October
month-11 = November
month-12 = December
inspector-sound-label = Sound on a tap
inspector-sound-none = None
inspector-sound-play = Play
inspector-sound-hint = Sound files (.ogg, .wav, .flac, .mp3) put in { $path } show up here.
inspector-bubble-colour = Bubble color
inspector-bubble-size = Text size
inspector-bubble-reset = Default
inspector-hours-label = Only at certain hours
inspector-hours-hint = Outside these hours it is not on screen — the ghost at night, the sun by day. In edit mode everyone is there, to be edited.
inspector-hours-from = from
inspector-hours-to = to
inspector-visible = Visible
inspector-gravity = Gravity
inspector-scale = Scale
inspector-behavior-speed = Speed
inspector-follow-target = Follows
inspector-follow-distance = Distance
inspector-follow-nobody = (nobody)
inspector-follow-none-free = No one to follow: the others are gone, or already follow this one.
inspector-tag-partner = Plays with
inspector-tag-hint = They chase each other for a while — whoever is it runs after the other — then rest for a minute and a half. The other one needs no setting of its own.
inspector-behavior-comfort = Comfort distance
inspector-behavior-amplitude = Amplitude
inspector-behavior-period = Period
inspector-double-click-reset-hint = Double-click to reset to default.
inspector-opacity = Opacity
inspector-fps = FPS
inspector-playing = Playing
inspector-x = X
inspector-y = Y
inspector-z-index = z-index
inspector-nothing-selected-headline = Nothing selected
inspector-nothing-selected-hint = Click a character in the Scene tab, or press N to cycle through them.

# ── Behaviors ─────────────────────────────────────────────────────────
behavior-idle = Idle
behavior-walk = Walk around
behavior-follow = Follow cursor
behavior-follow-edit-mode-only = This desktop tells the app where the pointer is only in edit mode: outside it, the character goes to where the pointer last was.
behavior-follow-character = Follow a character
behavior-play-tag = Play tag
behavior-wander = Bounded wander
behavior-bounce = Bounce
behavior-bounce-axis = Axis
behavior-bounce-horizontal = Horizontal
behavior-bounce-vertical = Vertical
behavior-bounce-both = Both (circle)
behavior-script = Script
behavior-script-path-label = Path
behavior-script-path-hint = Relative to your asset library — { $path }
behavior-script-params = Parameters
behavior-script-param-name = name
behavior-script-add-param = Add
behavior-script-remove-param = Remove this parameter
script-failed-toast = Behavior script { $script } failed: { $error }
sound-failed-toast = The sound { $sound } could not be played: { $error }

# ── Scene tab ─────────────────────────────────────────────────────────
scene-empty-headline = Empty scene
scene-empty-hint = Drop a PNG / GIF / WebP / MP4 onto the overlay — or try a preset below.
scene-drop-hint = Drop a PNG / GIF / WebP onto the overlay to add one.
# A hidden character's row in the Scene tab, as a screen reader reads it.
scene-character-hidden = { $name } (hidden)
scene-add-file = Add file…
scene-add-file-tooltip = Choose images or videos to add as characters.
scene-paste = Paste
scene-paste-tooltip = Add the copied characters to this scene. Copied: { $count }
scene-paste-empty = Paste an image or files copied elsewhere — or characters: select some and press Ctrl+C, or right-click them and choose Copy, in this scene or another one.
file-chooser-title = Add characters
file-chooser-filter = Images and videos
share-chooser-title = Share a scene
gif-chooser-title = Save a GIF
character-chooser-title = Share a character
backup-chooser-title = Back up animaEngine
restore-chooser-title = Restore a backup
restore-chooser-filter = animaEngine backups
import-chooser-title = Import a scene
import-chooser-filter = animaEngine scenes and characters
file-chooser-unavailable-toast = The file chooser could not be opened. It needs xdg-desktop-portal.
scene-presets-header = Presets
scene-groups-header = Groups
scene-characters-header = Characters
scene-together-header = Together
scene-preset-append = Append
scene-preset-replace = Replace
scene-preset-replace-tooltip = Wipes the current scene before adding

# ── Monitor / scene distribution ──────────────────────────────────────
monitor-section-header = Monitors
monitor-mode-label = Distribution
monitor-mode-per-monitor = Per monitor
monitor-mode-span = Span all monitors
monitor-mode-span-unsupported = One overlay cannot cover several monitors on this backend — use per-monitor instead.
monitor-mode-single = Single monitor
scene-window-awareness = Land on windows (X11)
scene-window-awareness-tooltip = Physics-enabled characters land on and walk along the top edges of your open windows. X11 sessions only — Wayland offers no window positions, so this does nothing there.
scene-window-awareness-unavailable = Unavailable on native Wayland — no protocol exposes window positions.
monitor-pin-label = Pin to monitor
monitor-pin-auto = Auto (follow position)
monitor-pinned-toast = Character pinned to { $name }
monitor-pin-cleared-toast = Character now follows its position
monitor-no-monitors-detected = No monitors detected

# ── Appearance tab ────────────────────────────────────────────────────
appearance-theme-header = Theme
appearance-theme-label = Theme
appearance-language-header = Language
appearance-language-no-font = No font for this script is installed — install a Noto CJK package first.
theme-dark = Dark
theme-light = Light
theme-dark-hc = Dark · High contrast
theme-light-hc = Light · High contrast

# ── Onboarding hints ──────────────────────────────────────────────────
onboarding-tabs = Settings live across five tabs — Inspector, Scene, Library, Appearance, Keybindings.
onboarding-quick-toggles = Tip: V toggles visibility, G toggles gravity — no need to open this panel.
onboarding-theme = Themes apply instantly — no restart needed.
onboarding-coach-step1 = Welcome! Your characters live on the desktop. Click the gear button in the top-right corner to enter edit mode.
onboarding-coach-step1-hidden-button = Welcome! Your characters live on the desktop. Press { $edit } to enter edit mode, or use the tray, or start animaEngine again from your apps.
onboarding-coach-step2 = Drop a PNG, GIF, WebP or MP4 anywhere on the screen to add it as a character. The side panel edits everything you select.
onboarding-coach-step3 = { $palette } opens the command palette. { $edit } toggles edit mode from anywhere, { $hide } hides the overlay.
onboarding-coach-next = Next
onboarding-coach-skip = Skip tour
onboarding-coach-done = Got it
first-run-title = Welcome to animaEngine
first-run-intro = Choose who lives on your desktop. You can change all of this later in the settings.
first-run-characters = Characters
first-run-characters-hint = Click one to put it on the desktop, or to take it off.
first-run-preset = Or start from a scene
first-run-preset-pick = Choose a scene
first-run-continue = Continue
palette-replace-row = Replace scene with: { $preset }
palette-append-row = Append preset: { $preset }
palette-footer-hint = Esc to close · Ctrl+K to toggle · ↑↓ + Enter to pick
onboarding-dismiss = Dismiss

# ── Context menu ──────────────────────────────────────────────────────
menu-duplicate = Duplicate
menu-copy = Copy
menu-save-gif = Save as GIF…
menu-share-character = Share character…
menu-cut = Cut
menu-reset-transform = Reset transform
menu-toggle-gravity = Toggle gravity
menu-bring-forward = Bring forward
menu-send-backward = Send backward
menu-delete = Delete

# ── Toggle button ─────────────────────────────────────────────────────
toggle-enter-edit = Enter edit mode
toggle-exit-edit = Exit edit mode

# ── Command palette ───────────────────────────────────────────────────
palette-search-placeholder = Type to search actions, themes and presets…
palette-switch-theme = Switch to { $theme } theme

# ── Keybindings tab (D.1) ─────────────────────────────────────────────
settings-tab-keybindings = Keybindings
keybindings-unbound = (unbound)
keybindings-add = Add
keybindings-recording = Press a chord… (Esc to cancel)
keybindings-conflict = Conflicts with { $action }
keybindings-reset-all = Reset all to defaults
keybindings-reset-one = Reset to default
keybindings-remove-chord = Remove this binding
keybindings-help = Custom shortcuts persist in config.toml
# Modifier names as this language's keyboards print them. Display only:
# config.toml always stores the English names.
key-mod-ctrl = Ctrl
key-mod-shift = Shift
key-mod-alt = Alt
key-mod-super = Super
# The named keys as this language's keyboards label them, in the
# Keybindings tab and the command palette. The config file keeps English.
key-escape = Esc
key-space = Space
key-tab = Tab
key-enter = Enter
key-backspace = Backspace
key-delete = Del
key-home = Home
key-end = End
key-page-up = PgUp
key-page-down = PgDn

# ── Action labels (D.1.7) ─────────────────────────────────────────────
# Used by the Keybindings tab and the command palette. Keep aligned
# with `Action::label()` defaults in src/keybindings.rs.
action-toggle-edit-mode = Toggle edit mode
action-hide-overlay = Hide / show overlay
action-pause-all = Pause all animations
action-toggle-focus = Start or stop the focus timer
action-toggle-snooze = Snooze 15 minutes or wake up
action-toggle-mute = Mute or unmute sounds
action-quit-with-save = Quit (save config)
action-save-now = Save config now
action-open-command-palette = Command palette
action-undo = Undo
action-redo = Redo

# Groups (1.5)
action-group-selected = Group selection
action-ungroup-selected = Ungroup selection
menu-group = Group
menu-ungroup = Ungroup
group-default-name = Group { $number }
group-copy-name = { $name } copy
toast-grouped = Grouped as { $name }
toast-ungrouped = Groups dissolved: { $count }
toast-nothing-to-ungroup = Nothing selected is in a group
scene-groups-empty-hint = Select several characters and press Ctrl+G — or right-click them and choose Group.
scene-group-members = Characters: { $count }
scene-group-select-tooltip = Select the characters in this group
scene-group-rename = Rename group
scene-group-show = Show group
scene-group-hide = Hide group
scene-group-ungroup = Ungroup — the characters stay

# Arrange and snap (1.5)
arrange-align-left = Align left edges
arrange-align-center = Centre on one vertical line
arrange-align-right = Align right edges
arrange-align-top = Align top edges
arrange-align-middle = Centre on one horizontal line
arrange-align-bottom = Align bottom edges
arrange-distribute-horizontally = Space evenly across
arrange-distribute-vertically = Space evenly down
scene-snap = Snap while dragging
scene-snap-tooltip = Edges and centres snap to the monitors’ and to other characters’. Hold Alt while dragging to place freely.
scene-bump = Characters bump into each other
scene-bump-tooltip = With gravity on (G), characters land on each other’s heads; walkers turn around when they meet.
scene-greet = Characters say hello when they meet
scene-greet-tooltip = Two who come together — walking, following, landing on one another — stand still a moment and greet each other, with a heart. Not too often.
greet-hi = Hi!
greet-hello = Hello!
greet-hey = Hey there!

action-cycle-entity = Cycle to next character
action-select-all = Select every character
action-open-context-menu = Open the menu for the selection
action-delete-selected = Delete selected character
action-nudge-up = Nudge selection up
action-nudge-down = Nudge selection down
action-nudge-left = Nudge selection left
action-nudge-right = Nudge selection right
action-center-on-screen = Center selection on screen
action-toggle-visible = Toggle visibility
action-toggle-gravity = Toggle gravity
action-toggle-playback = Toggle play/pause
action-duplicate-selected = Duplicate selection
action-copy-selected = Copy selection
action-cut-selected = Cut selection
action-paste = Paste
action-reset-transform = Reset scale / opacity
action-bring-forward = Bring selection forward
action-send-backward = Send selection backward
action-fps-up = Increase FPS
action-fps-down = Decrease FPS
action-opacity-up = Increase opacity
action-opacity-down = Decrease opacity
action-cycle-monitor = Cycle character monitor pin
action-show-entity-info = Show character info
action-show-help = Show keyboard help

# ── Accessibility section in Appearance tab (D.3) ─────────────────────
appearance-accessibility-header = Accessibility
appearance-accesskit-label = Screen reader support
appearance-accesskit-hint = Lets screen readers (Orca and others, over AT-SPI) read and operate the panels. Off, a screen reader sees an empty window. Note: while one is running, text you type in the panels is on the AT-SPI bus, where any process running as your user can read it.
appearance-accesskit-unsupported = Screen readers are not supported on this system yet.
appearance-reduced-motion-label = Reduce motion
appearance-reduced-motion-hint = Skips UI transitions (panel slide, fades, palette pop) and stops decorative bouncing. Animations that convey state still play.
appearance-reduced-motion-desktop = On because your desktop asks for less motion.
appearance-large-bubbles-label = Large text in bubbles
appearance-large-bubbles-hint = Every speech bubble's text is larger, for reading at a distance or with low vision.
appearance-hover-startle-label = Startle on hover
appearance-hover-startle-hint = Mascots scoot away from the mouse pointer when it comes near them. Cursor tracking is X11-only, so on native Wayland this only reacts in edit mode.
appearance-fullscreen-label = When an app is full screen
appearance-fullscreen-hint = Games, videos and presentations that fill the screen. Works on X11 and on Wayland compositors such as sway and Hyprland; on GNOME and KDE under Wayland, only for apps that run through XWayland.
appearance-apps-label = Also hide for these apps
appearance-apps-hint = While one of them is the window in front — a video call, a stream, a game — the characters hide, as for a full-screen app. X11 and Wayland compositors such as sway and Hyprland; on GNOME and KDE under Wayland, only apps that run through XWayland.
appearance-apps-remove = Remove { $app }
appearance-apps-add = Add an open app…
appearance-apps-none-open = No app this session can see is open.
appearance-behind-windows-label = Behind your windows
appearance-behind-windows-hint = The characters live on the desktop, under your windows, instead of on top of them. Edit mode brings them to the front; if the ⚙ button is covered, { $edit } or the tray opens it.
appearance-tap-label = Characters can be tapped
appearance-tap-hint = Outside edit mode too: a tap on a character pokes it — a hop, and a line of its own. Clicks anywhere else still reach your windows, and the app you are typing in keeps the keyboard.
appearance-toggle-button-label = Show the ⚙ button
appearance-toggle-button-hint = The button in the top-right corner that opens edit mode. Hidden, it takes no clicks: open edit mode with { $edit }, from the tray, or by starting animaEngine again from your apps.
appearance-effects-label = Little effects
appearance-effects-hint = Hearts when a character is tapped, a puff of dust where one lands hard, and z's as they fall asleep. None with Reduce motion.
appearance-bedtime-label = Bedtime
appearance-bedtime-hint = The characters doze off between these hours, whoever is at the keyboard; edit mode wakes them while it lasts. The night counts as a break for the reminders.
appearance-moods-label = Moods by the time of day
appearance-moods-hint = Livelier in the morning, slower in the evening — walking and animation follow the clock — and, with bedtime on, a yawn in the half hour before it.
appearance-sounds-mute = Mute sounds
appearance-sounds-hint = Taps, reminders, the focus timer and scripts. Muted, nothing plays and the sound device stays closed.
appearance-sounds-volume = Volume
appearance-sounds-bedtime = Quiet at bedtime
appearance-sounds-bedtime-hint = No sounds while the characters sleep at bedtime.
mood-yawn = *yawn*
appearance-bedtime-from = from
appearance-bedtime-to = to
fullscreen-hide = Hide the characters
fullscreen-pause = Pause them
fullscreen-ignore = Keep them going
# Pausing when away (1.5): dozing off
appearance-away-label = Pause when I’m away
appearance-away-hint = With no mouse or keyboard input for this long, the characters stop, land and doze off; your next input wakes them.
away-never = Never
away-after-minutes = After { $minutes } min
appearance-away-unavailable = This session cannot tell when you are away: that takes GNOME, a real X server, or a Wayland compositor with idle notifications.
appearance-battery-label = Pause on battery
appearance-battery-hint = Hold the characters still while the computer runs on battery.
appearance-frame-rate-label = Frames a second while they move
appearance-frame-rate-hint = A character that walks, bounces or follows redraws the whole overlay every frame. At 30 a second the graphics card has half the work, and they go as fast. Edit mode always draws 60.
frame-rate-smooth = 60, the smoothest
frame-rate-light = 30, lighter
frame-rate-light-on-battery = 30 on battery, else 60
appearance-welcome-label = Say hello when I come back
appearance-welcome-hint = After a while away from the computer, a character greets you as you return — “Good morning!” after the night. Not at bedtime.
appearance-backup = Back up…
appearance-backup-hint = Everything in one file — settings, saved scenes, their pictures — to keep, or to take to another computer.
appearance-restore = Restore…
appearance-restore-hint = Bring back a backup: its scenes are added beside yours, and its settings replace these (the old ones are kept as config.toml.before-restore).
welcome-back = Welcome back!
welcome-morning = Good morning!
# Start at login (1.5)
appearance-autostart-label = Start at login
appearance-autostart-hint = Start animaEngine when you log in to the desktop.
appearance-autostart-reason = To start animaEngine when you log in.
appearance-autostart-failed = Could not change it: { $error }
# Named scenes (1.5)
scene-scenes-header = Scenes
scene-scenes-hint = Save what is on screen under a name, and switch back to it here, from the command palette, or with “Next scene” in the tray.
scene-scene-name-hint = Scene name
scene-scene-save-new = Save as a scene
scene-scene-load-tooltip = Switch to this scene — Undo switches back
scene-scene-save-over = Save what is on screen as { $name }
scene-scene-share = Share { $name } as one file, pictures included
scene-import = Import…
scene-import-tooltip = Open a scene someone shared with you (an .animascene file). Dropping the file on the overlay works too.
scene-scene-delete = Delete scene
scene-scene-delete-confirm = Delete?
scene-scene-delete-cancel = Keep it
scene-scene-save-failed = Not saved: { $error }
scene-scene-delete-failed = Not deleted: { $error }
toast-scene-loaded = Scene: { $name }
toast-scene-partly-read = Some characters in it could not be read — made by a newer version, or mistyped — and were left out.
toast-scene-failed = Scene not loaded: { $error }
toast-scene-shared = Scene ready to share: { $path }
toast-scene-shared-scripts = Behavior scripts are not shared; characters standing still in the file: { $count }
toast-scene-share-failed = Sharing failed: { $error }
toast-gif-saved = GIF saved: { $path }
toast-gif-failed = The GIF could not be saved: { $error }
toast-character-shared = Character ready to share: { $path }
toast-character-shared-script = Its behavior script is not shared: it stands still in the file.
toast-character-added = Added { $name }
toast-characters-added = Characters added: { $count }
toast-backup-saved = Backed up: { $path }
toast-backup-failed = Backup or restore failed: { $error }
toast-restored = Restored: the settings, and scenes added: { $count }
toast-scene-imported = Scene imported: { $name }
toast-scene-import-failed = Import failed: { $error }
toast-no-scenes = No saved scenes yet — save one in the Scene tab.
palette-load-scene = Switch to scene: { $name }
palette-snooze-minutes = Snooze for { $minutes } minutes
palette-focus-start = Start the focus timer
palette-focus-stop = Stop the focus timer
palette-snooze-morning = Snooze until morning
tray-next-scene = Next scene
tray-show-overlay = Show overlay
tray-hide-overlay = Hide overlay
tray-snoozing-until = Snoozing until { $until }
tray-wake = Wake up now
tray-quit = Quit
palette-mute = Mute sounds
palette-unmute = Unmute sounds
# Reminders (1.5)
scene-reminders-header = Reminders
scene-reminders-hint = A character says it every so often, in a bubble. Time away from the computer counts as a break and starts it over.
scene-focus-header = Focus timer
scene-focus-hint = Work for a while, then a character says it is time for a break — and when to get back to it. Reminders wait meanwhile. Also from the command palette, or with “Start the focus timer” in the tray.
scene-focus-work = Work
scene-focus-break = Break
scene-focus-start = Start
scene-focus-stop = Stop
scene-focus-working = Focusing until { $until }
scene-focus-on-break = On a break until { $until }
reminder-sound-label = Sound with reminders and the focus timer
reminder-sound-none = None
reminder-sound-speaker = The speaker's tap sound
reminder-notify-label = Also as desktop notifications
reminder-notify-hint = Reminders and the focus timer also go to the desktop's notifications — at once, when the characters are out of sight, rather than waiting for them.
focus-said-started = Focus time — until { $until }.
focus-said-break = Break time! Back to it at { $until }.
focus-said-back = Break's over — back to it until { $until }.
scene-reminder-every = every { $minutes } min
scene-reminder-anyone = any character
scene-reminder-delete = Delete reminder
scene-reminder-text-hint = What to say
scene-reminder-minutes = Every (minutes)
scene-reminder-timed = At a set time
scene-reminder-at = at
scene-reminder-on-date = on a date
scene-reminder-days = Days
scene-reminder-date = Date
scene-reminder-who = Who says it
scene-reminder-add = Add reminder
reminder-break = Time for a short break!
reminder-water = Have a glass of water.
reminder-stretch = Stand up and stretch.
# Scenes by time of day (1.5)
scene-schedule-header = Switch automatically
scene-schedule-hint = Switch to a saved scene at set times — Work at 09:00 on weekdays, say. Not while you are editing: then it waits.
scene-schedule-needs-scene = Save a scene above to switch to it on a schedule.
scene-schedule-row = { $time } · { $days } → { $scene }
scene-schedule-every-day = every day
scene-schedule-weekdays = weekdays
scene-schedule-weekends = weekends
scene-schedule-at = At
scene-schedule-minute = Minute
scene-schedule-days = Days
scene-schedule-scene = Scene
scene-schedule-add = Add
scene-schedule-delete = Delete rule

# ── Persistent warning banners (D.5) ──────────────────────────────────
warning-global-hotkeys-unavailable = Global hotkeys couldn't register (typical on a native Wayland session). The tray menu and the ⚙ button still work.
warning-hot-reload-disconnected = The hot-reload worker stopped unexpectedly; in-flight config edits won't apply until you restart the app.
warning-config-unreadable = Your config file could not be read, so the default scene was loaded. The original is kept next to it as config.toml.bak-corrupt.
warning-config-partly-unread = Part of your config file could not be read — it may come from a newer version of animaEngine, or have a typo. The app goes on without it: characters in it are hidden and settings in it are at their defaults, but all of it is kept in the file.
action-toggle-perf-overlay = Toggle perf overlay

# ── What's new panel (D.7) ────────────────────────────────────────────
whats-new-header = What's new in 1.5
whats-new-alive = Characters come alive: tap them, and let them greet each other, play tag or follow one another.
whats-new-your-day = Reminders at a set time, a focus timer, bedtime and snooze — and a welcome when you come back.
whats-new-editing = Undo with Ctrl+Z, select several characters at once, group them and line them up.
whats-new-files = Scenes get names, pictures and a schedule; share a scene or one character, or back up everything in one file.
whats-new-sound = Sounds at the volume you want, with one of its own for each character, quiet at bedtime, and mute from the tray or a shortcut.
whats-new-keyboard = All of it from the keyboard too: Shift+F10 opens a character's menu, Ctrl+A selects them all, N steps through them.

# ── New onboarding hints (D.7) ────────────────────────────────────────
onboarding-keybindings = Click any chord to remove it, or Add, then press the keys, to record a new one.
onboarding-perf-overlay = Press Ctrl+Shift+` to open the live perf overlay.
appearance-reset-onboarding = Reset onboarding hints

# ── Empty-state CTAs (D.8) ────────────────────────────────────────────
scene-empty-action-browse-presets = Browse presets
library-empty-action-copy-path = Copy path to clipboard

# ── Tooltips (D.9) ────────────────────────────────────────────────────
appearance-reset-onboarding-hint = Brings back the dismissed progressive hints and the "What's new" panel.
appearance-about-header = About
about-version = animaEngine { $version }
about-licence = Free software, under the MIT licence.
about-privacy = It makes no network connection: nothing you do here leaves this computer.
about-components = Built with { $count } open-source components, each under its own licence.
about-licences-button = Licences…
about-licences-title = Licences
about-report-button = Copy diagnostic report
about-report-hint = The version, the system, the graphics card and the latest warnings, without your files' paths. Nothing is sent: paste it where you ask for help.
about-report-copied = Copied — paste it into your bug report.

# ── Portal shortcuts (T.3) ────────────────────────────────────────────
portal-denied-x11-fallback-toast = Shortcut permission was declined — using X11 hotkeys instead. Retry from the Keybindings tab.
portal-denied-native-toast = Shortcut permission was declined — the tray menu and compositor bindings still work.

# ── Keybindings backend status (T.4) ─────────────────────────────────
keybindings-backend-label = Global shortcuts via:
keybindings-backend-tooltip = Which mechanism delivers the three global chords (toggle edit, hide, pause) while other apps have focus. Resolved at startup; in-app shortcuts are unaffected.
keybindings-backend-portal-waiting = The desktop (waiting for your approval)
keybindings-backend-portal = The desktop
keybindings-backend-grab = The app itself
keybindings-backend-grab-declined = The app itself (shortcut permission was declined)
keybindings-backend-compositor = None — bind keys in your compositor, or use the tray menu
keybindings-backend-tray = None — use the tray menu
keybindings-portal-restart-hint = Trigger changes apply at the next launch (the desktop remembers your approval).
keybindings-restart-hint = Trigger changes apply at the next launch.

# ── Monitor hotplug (T.9) ─────────────────────────────────────────────
monitor-unplugged-toast = { $n ->
        [0] Monitor { $name } disconnected.
        [one] Monitor { $name } disconnected — { $n } pinned character now follows its position.
       *[other] Monitor { $name } disconnected — { $n } pinned characters now follow their position.
    }
monitor-plugged-toast = Monitor { $name } connected.

# ── Shimeji import (U.4) ──────────────────────────────────────────────
library-import-shimeji-header = Import Shimeji pack
library-import-shimeji-hint = Drop a pack folder onto the overlay, or paste its path here. Sprites are copied into the library.
library-import-shimeji-button = Import
shimeji-imported-toast = { $n ->
        [0] Imported { $name }
        [one] Imported { $name } ({ $n } part skipped — see log)
       *[other] Imported { $name } ({ $n } parts skipped — see log)
    }
shimeji-import-failed-toast = Import failed: { $reason }
shimeji-no-library-toast = No asset library root — create { $path } first.
crash-report-found-toast = The previous session crashed. A report was saved at { $path } — please attach it to a GitHub issue.
fatal-start-graphics = animaEngine could not start: drawing on this computer failed. It needs DirectX 12, Vulkan or OpenGL from the graphics driver; updating the driver can help.
fatal-start-desktop = animaEngine could not start: it could not open its window.
fatal-stopped-graphics = animaEngine stopped: drawing on this computer failed and could not be started again. Updating the graphics driver can help.
fatal-stopped = animaEngine stopped because of an error.
fatal-crash-report = A report was saved at { $path } — please attach it to a GitHub issue.
fatal-log = Details are in the log: { $path }

# ── Group composition hint (C.9) ──────────────────────────────────────
inspector-group-hint = Composed by group { $group }: { $transform }
inspector-multi-selected = { $count } selected. This panel edits { $name }; dragging, shortcuts and the right-click menu act on all of them.

# ── App-layer toasts (V.6 — F1 closure) ──────────────────────────────
toast-config-saved = Config saved
toast-config-reloaded = Config reloaded from disk
toast-config-reload-failed = Config not reloaded — the file is invalid or still being written. Keeping the current scene.
toast-config-reload-discarded = Config not reloaded — you edited the scene while it was loading.
toast-save-failed = Save failed: { $error }
toast-rejected = Rejected: { $reason }
toast-added = Added { $name }
toast-load-failed = Load failed: { $error }
toast-entity-load-failed = { $name }: { $error }
toast-theme-switched = Theme: { $theme }
toast-preset-entry-failed = Couldn’t add preset entry: { $error }
toast-preset-loaded = Loaded preset: { $name }
toast-duplicated = Duplicated { $name }
toast-duplicated-many = Characters duplicated: { $count }
toast-duplicate-failed = Duplicate failed: { $error }
toast-deleted = Deleted { $name }
toast-deleted-many = Characters deleted: { $count }
toast-copied = Copied { $name }
toast-copied-many = Characters copied: { $count }
toast-cut = Cut { $name }
toast-cut-many = Characters cut: { $count }
toast-pasted = Pasted { $name }
toast-pasted-many = Characters pasted: { $count }
toast-paste-failed = Paste failed: { $error }
toast-nothing-to-paste = Nothing to paste: copy a character or an image first
pasted-image-name = Pasted image
toast-playback-resumed = Playback resumed
toast-playback-paused = Playback paused
toast-undone = Undone
toast-redone = Redone
toast-nothing-to-undo = Nothing to undo
toast-nothing-to-redo = Nothing to redo
inspector-wander-box = Wander box
toast-perf-snapshot = Perf snapshot: { $path }
toast-perf-snapshot-failed = Snapshot failed: { $error }

# Why a file was not taken, presets, the tray's tooltip, demo names (1.5)
error-file-unreadable = The file could not be read: { $error }
error-not-a-file = That is not a file.
error-image-unreadable = { $name } cannot be read as a picture: it may be damaged, or not the kind of file its name says.
error-video-unreadable = { $name } cannot be played as a video: it may be damaged, or not an MP4 holding H.264.
error-folder-no-frames = { $name } holds no PNG frames. A folder is added as one animation, its PNG files in name order.
error-file-too-big = The file is { $size } MB; at most { $max } MB can be added.
error-file-type = Files ending in .{ $ext } cannot be shown; PNG, JPEG, GIF, WebP and MP4 can.
error-file-no-extension = The file’s name has no extension to tell what it is; PNG, JPEG, GIF, WebP and MP4 can be shown.
error-asset-not-found = Not found: { $path }
error-not-a-folder = Not a folder: { $path }
error-no-frames = No pictures in { $path }
error-image-too-large = The picture is { $width }×{ $height }; at most { $max }×{ $max } can be shown.
error-share-too-big = The scene is over { $max } MB, too big to share as one file.
error-backup-too-big = Everything together is over { $max } MB, too much for one backup.
error-picture-not-shareable = { $path } is not a picture that can be shared.
error-file-over = The file is over { $max } MB.
error-not-a-scene-file = That is not a scene or a character from animaEngine.
error-not-a-backup = That is not an animaEngine backup.
error-file-damaged = The file is damaged, or was not made by animaEngine.
error-file-newer = It was made by a newer animaEngine; update to open it.
error-too-many-characters = At most { $max } characters can be on screen: remove some to add more.
shimeji-no-actions = The pack has no actions.xml in its conf folder.
shimeji-no-idle = The pack has no pose to rest in (a Stay action).
shimeji-not-utf8 = The pack’s XML is not UTF-8; packs in Shift-JIS cannot be read.
shimeji-too-big = The pack is too big: at most { $sprites } pictures and { $max } MiB.
tray-tooltip = Right-click for options
preset-cozy-companion = Cozy Companion
preset-cozy-companion-about = One gentle ghost wandering quietly on the right.
preset-productivity-zen = Productivity Zen
preset-productivity-zen-about = A slime and a heart, still, in a quiet corner.
preset-halloween-party = Halloween Party
preset-halloween-party-about = Three ghosts marching across the bottom edge.
preset-birthday-confetti = Birthday Confetti
preset-birthday-confetti-about = Hearts and stars raining down. Gravity on.
preset-studio-session = Studio Session
preset-studio-session-about = All five demo characters spread across the desktop.
preset-cursor-follower = Cursor Follower
preset-cursor-follower-about = A cat tags along wherever your mouse goes.
preset-meadow-friends = Meadow friends
preset-meadow-friends-about = A bunny, a frog, a robot, a cloud and a mushroom, each up to something.
preset-companion = Companion
preset-zen-slime = Zen slime
preset-zen-heart = Zen heart
preset-ghost-n = Ghost { $n }
demo-ghost = Ghost
demo-slime = Slime
demo-heart = Heart
demo-star = Star
demo-cat = Cat
demo-bunny = Bunny
demo-frog = Frog
demo-robot = Robot
demo-cloud = Cloud
demo-mushroom = Mushroom
demo-name = { $name } Demo
scene-shared-unnamed = Shared scene
