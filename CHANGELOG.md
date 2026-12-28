# Changelog

All notable changes to animaEngine are recorded here. Format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versions
follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- **Windows says why it stopped.** The Windows version has no console,
  so until now it closed without a word when it could not start. It now
  shows a message box when drawing fails to start (with a hint about the
  graphics driver), when its window cannot be opened, when drawing is
  lost for good, or when it stops on an error; the box names the crash
  report, if one was saved, and the log. The log is kept in
  `%LOCALAPPDATA%\animaEngine\cache\logs\anima-engine.log`, at most
  8 MiB a run, with the run before kept as `anima-engine.previous.log`.
  A second start, which only hands over to the running copy, leaves the
  log alone. The Windows test kit now copies that log and any crash
  report into its folder; it used to save an empty log, as it caught the
  wrong stream.

### Changed

- Building from source needs Rust 1.89 or newer (was 1.88): zbus 6.9
  and ksni 0.4, below, ask for it.

### Security

- The app's own D-Bus is on zbus 6.9, where RUSTSEC-2026-0724 is fixed:
  the tray (through ksni 0.4), the second-launch handshake, the portals
  (shortcuts, file dialogs, start at login, reduced motion),
  notifications and the away and battery watch. A program running as the
  user can no longer cut them off by sending a message with a header
  field zbus does not know. The screen-reader bridge is the one part
  still on an affected zbus: egui's AccessKit adapter has no release on
  zbus 6 yet (AccessKit issue #881), so the advisory stays accepted for
  that copy alone, as `.github/workflows/ci.yml` explains.

## [1.7.1] — 2026-12-28

A fix for Windows, where 1.7.0 did not start at all. Linux is the same
as in 1.7.0.

### Fixed

- **The Windows version starts again.** 1.7.0's installer and ZIP
  installed, but the app closed at once, without a word, on every
  Windows. The linker on the machine that built it got the program's
  per-thread data wrong in a way only Windows trips over: Windows moves
  a program in memory as it starts it, and Wine, where the Windows
  build had been tested, does not. The Windows files now come from a
  newer toolchain, a check refuses a build with that fault, and the
  Windows tests run the program moved, as Windows runs it.

### Security

- Accepted RUSTSEC-2026-0724, published on 26 December: zbus, the D-Bus
  library of the Linux version, stops reading from the bus at a message
  with a header field it does not know, so a program running as the user
  can cut the app off from D-Bus (tray, portal shortcuts, notifications,
  the second-launch handshake, the screen-reader bridge) until it
  restarts. The fix is only in zbus 6.9, which the tray library and
  egui's screen-reader bridge are not on yet; the rationale is in
  `.github/workflows/ci.yml`. 1.7.0 is affected the same way; the
  Windows version has no zbus.

## [1.7.0] — 2026-12-26

A release about accessibility. A ring now shows what has the keyboard
focus, Tab reaches every control in the settings and Shift+Tab comes
back, the settings hold WCAG's contrast over any desktop, and Reduce
motion follows your desktop's own setting. Windows is still a preview:
tested under Wine, not yet on a real machine.

### Added

- **Reduce motion follows the desktop.** When your desktop asks for less
  motion, the app now reduces it too, even if its own checkbox is off.
  This is the "Reduce animation" or "Animations" switch in GNOME, KDE
  and other desktops that publish it through the Settings portal, and
  "Show animations in Windows" on Windows. A change applies at once,
  with no restart. A line under the checkbox says when the desktop is
  the reason.

### Changed

- **The settings are easier to read, over any desktop.** Hints,
  captions, counts and placeholders were a faded mix of the text and
  panel colours; they now use the theme's secondary text colour. Links,
  errors and the warning, success and info colours moved a little
  lighter or darker, in the same hues, and the outlines of checkboxes,
  text fields and drop-down lists are solid. Text and control outlines
  now hold WCAG's contrast through the see-through panel, whatever the
  desktop behind it. In edit mode the ⚙ glyph takes whichever of the theme's
  dark and light text reads better on its green.

### Fixed

- **Shift+Tab moves back through the settings on native Wayland.** With
  Shift held, the keyboard reports Tab under another name, which the
  native Wayland backend did not know. So Shift+Tab did nothing there,
  and the focus could only go forward. The X11 backend was not
  affected.
- **You can always see which control has the keyboard focus.** A ring
  in the theme's focus colour now goes round whatever has the focus.
  Before, the settings tabs showed no focus at all. A slider showed
  only a faint tint on its handle, and a section's header only a
  slightly bigger arrow. The ring is thicker in the high-contrast
  themes. It stays on screen at its edges, so the ⚙ in the corner
  shows it whole.
- **Tab no longer stops where nothing shows.** On the Scene,
  Appearance and Keybindings tabs, Tab stopped twice each round on
  parts of the scroll area that show nothing, and a screen reader said
  nothing there.
- **Tab goes on past Bedtime when Bedtime is off.** It stopped on
  nothing at the switched-off hours, and the next Tab went back to the
  top of the panel. So Moods, Start at login, Back up…, Restore…,
  Licences… and the diagnostic report could only be reached with
  Shift+Tab.
- **Restoring the same backup twice no longer doubles your scenes.**
  Each scene came again as "Name (2)". A scene already saved, with the
  same characters and the same pictures, is now left out. One that
  changed still comes, under a new name.

## [1.6.0] — 2026-11-30

A release about trust. Files from elsewhere — videos, sounds, pictures,
scenes, backups, Shimeji packs — can no longer crash the app, freeze it
or have it ask for gigabytes of memory; files the app keeps for you are
yours alone; and a long list of rough edges on both backends is gone.
Windows is still a preview: tested under Wine, not yet on a real
machine.

### Security

- **A crafted MP4 video can no longer end the app.** A video of about
  2 KB whose time table said it held four billion frames made the MP4
  reader panic on its first frame, which ended the app when the video
  was dropped in or its scene opened. Such a video is refused now. Found
  by fuzzing.
- **A crafted FLAC sound can no longer ask for gigabytes of memory.** A
  sound file under a kilobyte whose picture said it was 3 GB long made
  the decoder set aside that much before reading it — enough to end the
  app on a machine with little memory. FLAC metadata is now checked
  against what the file holds before it is decoded. Found by fuzzing.
- **Nor can a crafted MP3 or Ogg sound.** An 82-byte MP3 whose tag said
  one of its fields was 4 GB long did the same, and so did Ogg Vorbis
  and Opus files of a few kilobytes whose comments, or the cover picture
  in one, said so. Those lengths are now checked against what the file
  holds before it is decoded; a Vorbis file whose comments say more than
  it holds is refused, rather than played without them.
- **A crafted MP4 sound can no longer end the app.** An M4A of under 2 KB
  whose sample table said it had four billion entries made the decoder
  set aside 64 GB for them before reading one; no machine had that, and
  the app ended. An MP4's tables and sizes are now checked against what
  the file holds before its sound is decoded — the sound of a video
  dropped in as a sprite, which a behavior script can play, included.
- **Nor can a crafted WAV ask for gigabytes.** A WAV of a few kilobytes
  whose header and tag list said they were 4 GB long made the decoder set
  that much aside for one tag. A WAV's tags are now checked against what
  the file holds.
- **A crafted MP4 can no longer freeze the app for a minute.** A video
  of under a kilobyte whose data-reference list sent the MP4 reader
  back over the same entry, a hundred million times over, held the
  overlay for well over half a minute when it was dropped or opened.
  Such a file is now refused at once. Found by fuzzing.
- **The copies of your settings kept aside are readable by you alone.**
  The copy made before a migration, before a restore, of an unreadable
  config and of the live config on crash recovery took the file's mode —
  usually readable by every account on the machine — and wrote through
  a link left at its name. They are now made private (0600), whole or
  not at all, and replace such a link rather than follow it.
- **A backup is readable by you alone, and a failed backup or share no
  longer destroys the file it would replace.** A backup — the settings
  and every scene — was made with the system's default mode, readable
  by every account on the machine. And one written over an older file
  that then failed on a picture left that file empty (a share) or
  removed it (a backup); the pictures are now measured first. Files the
  app saves no longer leave a temporary file behind when the write
  fails.
- **A flood of D-Bus calls can no longer make a logout lose unsaved
  changes on native Wayland.** The native loop's commands, the tray's
  and a signal's quit share one queue, and the D-Bus calls had no limit
  there: with the queue full, a logout's quit did not go in, and the app
  ended without saving. D-Bus calls are now held to 20 a second, as on
  X11, and a quit from a signal reaches the loop whatever the queue
  holds.
- **Your home folder's path, and names from files, are kept out of the
  log and the diagnostic report.** A few messages still carried a whole
  path — the library's, among them in an error toasts showed — and
  names read from a backup, a config or a Shimeji pack went in as they
  were, so an escape sequence or a right-to-left override in one acted
  on the terminal or the report. Paths are now the file's name only, and
  such characters are written out.
- **"Start at login" can no longer write a second line into its entry.**
  The app's own path went into the autostart entry as it was, so a path
  with a line break in it wrote a key of its own on the next line. Such
  a path is now refused, and an empty `APPIMAGE` no longer gives an
  entry that starts nothing.
- **A Shimeji pack can no longer have files outside it read.** A pack
  whose `conf` folder was a link elsewhere had the actions file found
  and read there: the checks against links looked at the file, not at
  the folder above it. `conf` must now be a folder of the pack's own;
  and at most 64 of its XML files are read looking for the actions.
- **A malformed MP4 can no longer hang or crash the app.** A 32-byte
  file looped the UI thread forever, and files under a kilobyte panicked
  inside the MP4 demuxer or had it allocate gigabytes. The container is
  now checked before it is demuxed, and such files are refused with an
  error.
- **Behavior scripts can no longer use function pointers** (`Fn`,
  `curry`) **or closures that capture variables.** Rhai left a pointer's
  curried arguments out of its memory limits, so a short loop of
  `f = f.curry(f)` could take gigabytes in one frame. No bundled script
  used them; an anonymous function that captures nothing still works.
- **A restored backup can no longer slip settings past the checks.** A
  character or setting the app could not read was kept as written — a
  script, a file outside the backup, a sound — and a backup whose
  settings were larger than a config may be was restored, then failed to
  load. What a backup holds that this version cannot read now stays
  behind, and oversized settings are refused before anything is written.
- **A script can no longer flood the log or memory through sounds.** A
  script naming a new missing sound on every call had each one looked
  up, logged and reported, without end, and `./a.wav` was a different
  sound from `a.wav`: decoded again, and past the other's cooldown.
  Sounds are now known by the file they name; at most 16 new names are
  looked up a tick, and 256 failures kept; at most 16 sounds play at
  once; and a sound sampled slower than 8 kHz is refused.
- **The Windows installer and uninstaller no longer run a program left
  beside them.** They closed a running copy with `taskkill`, `tasklist`,
  `find` and `cmd` named bare, which Windows looks for first in the
  folder the installer was started from — Downloads, as a rule — so a
  `taskkill.exe` saved there ran in place of Windows' own. They are now
  run from the Windows folder, by their full path, and CI checks that
  every program the installer runs is.

### Fixed

- **Native Wayland: the performance overlay's frame times are the
  frames' own.** They counted the waits between frames too — up to two
  seconds each with the scene still — so the average and the 95th
  percentile showed seconds instead of milliseconds.
- **Loading large characters takes far less memory.** A sequence of
  big pictures could take over a gigabyte for a moment while it loaded,
  five times what it keeps; it now stays close to the 256 MB a
  character's frames may take. A character with walk, fall, drag and
  sleep animations loaded all of them before being told it did not fit
  the memory budget; it now stops at the first that does not.
- **Settings a newer version added to a reminder, a scheduled scene, a
  character's walk, fall or drag animation, or a character's behavior
  are kept.** They were dropped when this version read the file and
  lost at its next save. A behavior's go back only while it is still the
  same kind of behavior.
- **X11, several monitors: the overlay follows a change of monitor
  mode, and Center on screen stays on its monitor.** Switching from one
  monitor to every monitor left the main overlay window where it was, on
  top of the new one there, so clicks and drawing no longer matched; it
  now moves to its monitor (also when a monitor is plugged in or out).
  Center on screen, the arrow keys' limits and a character added from
  the Library worked as if the overlay always started at the first
  monitor: on the second, a centred character vanished onto the first.
- **A character you hold stays under the pointer.** A walking, bouncing
  or scripted character went on moving between two moves of the
  pointer, slid out from under it and jumped back; flinching from the
  pointer it could also leave the top of the screen.
- **X11: poking a character in edit mode no longer saves the settings
  and says "Config saved" each time.** A tap changes nothing of yours;
  a drag that moves a character is still saved at once.
- **X11: a global shortcut changed while the app runs works at once.**
  Changed in the Keybindings tab or in `config.toml`, it was grabbed
  only at the next start — the old one went on working, the new one did
  nothing — and the tab said nothing of a restart. The keys are now
  grabbed anew as soon as they change. On Windows, where they are still
  registered once, the tab says a change applies at the next launch, as
  it already did for the desktop's portal.
- **X11: the hide shortcut hides the overlay when pressed in edit mode.**
  Bound to a key without a modifier — never taken from the other apps,
  so it reaches the overlay instead — or held by another app, it did
  nothing in edit mode, where native Wayland hid the overlay. It hides
  it now, as there.
- **A folder of frames named `.PNG` loads, and shares.** A frame folder
  from Windows or a camera names its pictures in capitals: dropping it
  was accepted, then loading found no frames in it, and sharing a scene
  with it failed. Frames are now counted the same way everywhere — by
  the drop, the loader and the share — in any case; a folder holding
  only links to pictures is refused when it is dropped rather than
  failing after.
- **A preset added a second time comes in again, and "Replace" starts
  the scene over.** The second "Append" of the same preset added nobody
  — its characters got the same names as the first time and were
  skipped as there already — and still said "Preset loaded". "Replace"
  kept the old scene's groups over characters that were gone, still
  named the saved scene that was on (so "Next scene" went on from it),
  and loaded the preset past the memory budget a saved scene keeps to.
  A full scene now says so once, not once a character.
- **Two characters playing tag no longer stop to greet each other at a
  catch.** On the tick of a catch they were briefly out of the game, so
  greetings took them for two that met and stood them still 2.5 seconds
  instead of the game's short breath.
- **A window entry this version cannot read no longer stops the whole
  config from loading.** One written by a newer version — a monitor mode
  this one does not know — made the config unreadable, characters and
  all. It is now set aside like a character or a group would be, and
  kept in the file.
- **A character saved while walking, falling or asleep keeps its own
  speed and easing.** The demo characters walk at their own pace: saved
  mid-walk, that pace became the character's and its easing was lost,
  and walking about made undo steps on its own. Speed, pause and easing
  set while it walks are the character's too, not the walk's alone.
- **A snooze and the focus timer keep their time when the clock is
  changed**: a DST change or a clock set back made them run an hour long
  or stop. They now run on a clock that only goes forward and still
  counts the time the computer slept.
- **Native Wayland: Ctrl+C, Ctrl+X and Ctrl+V work in the panel's text
  fields on Cyrillic, Greek and other non-Latin layouts**, as on X11:
  they were read by the letter typed, which those layouts do not have.
- **Native Wayland: a scene switched from the tray, D-Bus or the
  schedule is saved at once**, as on X11. It was left unsaved: the
  config named another scene than the one shown, an edit of the config
  file was not taken in, and a crash lost the switch. So is a character
  moved by a drag that edit mode ended.
- **A very wide or very high overlay no longer crashes at start.** Past
  8192 pixels a side — a window spanning several monitors, a HiDPI
  screen, or `window_width` set large — the GPU refused the surface
  with a crash. The app now asks for what the GPU really takes, and
  holds a surface to it.
- **X11: a sideways swipe on a touchpad no longer shrinks the selected
  characters.** A scroll with no vertical part was taken for the wheel
  turning down.
- **`ANIMA_USE_WAYLAND_NATIVE=0` now means off.** Set to anything at
  all, the native Wayland path was tried, `0` included, while "Start at
  login" carried it over only for `1`. Empty, `0`, `false`, `no` and
  `off` are off, on both.
- **Windows: starting the app twice while it quits leaves it running,
  and the tray can no longer take the app down.** Two starts overlapping
  a copy that was quitting each kept the other from taking over, and
  both gave up, leaving none running. An error in the tray's menu ended
  the whole app, and a right click with the menu open opened another.
- **Native Wayland: edit mode asked for while the overlay is hidden
  shows it.** Asked for from a shortcut, the tray or D-Bus with the
  overlay hidden, edit mode took every click and key on the screen for
  a panel no one could see, until it was asked for again.
- **Native Wayland: an app that asks for the clipboard and never reads
  it can no longer freeze the overlay**, and drops and pastes no longer
  wait for good. Our copy was written on the main loop, which a reader
  that never read stopped for good; and a drop or a paste whose source
  never wrote held its reader for good — after four such drops, no drop
  was taken again. Each is now written or read with a deadline, off the
  main loop.
- **X11: copy and paste keep working after a very large copy, and a
  paste reads no more than it may.** A copy larger than the X server
  takes in one request ended the clipboard's thread, and copy and paste
  stopped for the rest of the session; it is now refused on its own.
  And a paste read up to 64 MB of anything an app offered, a list of
  types or of files included, before seeing it was too much.
- **Importing a Shimeji pack no longer wipes another one, or itself.**
  Every pack named in Japanese (or any other script) went into the same
  folder, each import writing over the last, and so did two packs whose
  names differ only in case or punctuation. And a pack imported again
  had its frames deleted before the new ones were checked: if the new
  version failed, the character was left with none. Each pack now has a
  folder of its own, and an import replaces the last only once it has
  succeeded.
- **The clock going back no longer switches scenes, and midnight no
  longer cuts reminders short or makes everyone yawn twice.** When the
  clocks went back an hour, the schedule took it for midnight passing
  and switched to the evening's scene at one in the morning; after a
  week away to the minute, it took it for the same day. A reminder late
  in the evening was gone at midnight, within its two hours; and with
  bedtime just after midnight, every character yawned before it and
  again after. Days are now told apart by their date.
- **A named pipe in the library no longer stalls its thumbnails.** The
  thumbnail maker opened a library file that was a named pipe and waited
  on it for good, and the panel could do the same with its thumbnail
  file. Only regular files are read now, and a thumbnail is written
  whole or not at all.
- **`--recover` takes back a snapshot that holds a newer version's
  character.** The snapshot was checked more strictly than the config is
  read, so one the app would have loaded was refused as "not a valid
  config". It is now checked as the config is loaded.
- **Shift with an arrow key nudges by one pixel again**, on both
  backends. The arrows are bound without Shift, so Shift+Arrow found no
  binding and did nothing at all.
- **A deleted scene's picture no longer stays in memory.** Each saved
  scene's picture was kept, on the GPU too, until the app quit — also
  after the scene was deleted. They now go with their scene, and only
  the rows on screen are read, where opening a long list read every
  picture at once.
- **Without a CJK font installed, Japanese no longer slows the app down
  and fills the log.** With Japanese as the language, or a speech bubble
  in Japanese, and no CJK font on the machine, every frame looked for
  one again, logged a warning and rebuilt every font. It now looks once.
- **Odd numbers in a config, a saved scene or an imported one can no
  longer break the overlay.** A group's offsets and size, and an
  animation state's own fps, were not checked when read, so `nan` or
  `inf` went on into what is drawn and clicked; a character billions of
  pixels away made the input region overflow; two at the far ends of
  `f32` came back from an import at NaN; and a z-order at the top of the
  range overflowed. Places are now held within a million pixels, groups
  and states as characters are, and the sums made with them cannot
  overflow.
- **Windows: the overlay recovers after a GPU reset, and its window
  styles are kept.** A frame that could not be read back from the GPU —
  after a driver reset, or sleep — left the overlay frozen for good; it
  is now taken as a lost surface, and the renderer is rebuilt as on the
  other platforms. The click-through tracker is stopped before its
  window goes, so it can no longer touch the next window given the same
  handle; a style that cannot be read is no longer written back as 0;
  the bitmap's handles are checked; and the window's size is held to
  what the GPU takes.
- **An overlay on another monitor no longer stands still for good after
  a display change.** On the X11 path only a lost surface was set up
  again; an outdated one, after a mode or scale change, failed every
  frame from then on. Both are now set up again, on every monitor. The
  GPU state also goes in order on the way out and when it is rebuilt
  after a GPU reset: the other monitors' windows and the panels before
  the device they were made on, and the old surfaces before new ones
  are made on the same window.
- **When native Wayland could not start, the X11 path it fell back to
  had lost its quit-saves, its single instance and its tray.** They had
  been wired to the native overlay before it was made: a second launch
  raised nothing, Ctrl+C or a logout ended the app without saving, and
  a second tray icon appeared. They are now wired only once the native
  overlay has started. A native session that fails later saves first,
  then ends, instead of starting the X11 path halfway through a session
  whose services are its own.
- **A backup restored with unsaved edits is no longer lost.** The app
  waited to see the restored config change on disk, and did not look
  while the scene had unsaved edits, so it never loaded the backup —
  and the next save wrote those edits over it. A restore now drops the
  unsaved edits it replaces and loads the backup at once. And a save
  made while an edit of the config file was still loading is no longer
  undone when that load finishes.
- **A picture of no pixels can no longer crash the app.** A 35-byte GIF
  whose screen is 0×0 passed every check — nothing in it was over a
  limit — and decoded to a frame of no pixels, which the GPU refused
  with a crash the moment it was dropped on the desktop. It is now
  refused as an unreadable picture, as is any frame of no pixels or with
  fewer bytes than its size, and the renderer skips one that gets past.
- **A broken sound file can no longer crash the app.** An MP3 holding
  only a header frame made the decoder divide by zero, taking the app
  down the moment a character, a reminder or a script played it. It now
  fails to load, reported once, like any other unplayable sound.
- **On native Wayland, a save never updated the crash-recovery
  snapshot**, so after a crash the config offered back was the one the
  app had started with. Both backends now save through one function
  (`ConfigWatcher::save`) that keeps it current.
- **`prime-run` and the desktop's "Launch using Discrete Graphics Card"
  drew on the integrated GPU anyway.** The app loaded NVIDIA's driver
  when asked but still picked the low-power GPU. A PRIME offload
  (`__NV_PRIME_RENDER_OFFLOAD=1`, `DRI_PRIME`) now gets the discrete GPU
  where it can draw the overlay transparently, and the log says when it
  cannot: NVIDIA's Vulkan under X11 offers an opaque surface only.
- **The GPU is picked for a transparent overlay.** Of the Vulkan
  adapters, one whose surface can be transparent comes first, then the
  GPU wanted, software last; before, an adapter whose surface could only
  be opaque was taken over one that could, and the app would not start.
  Each adapter is logged with what its surface offers.

### Changed

- **Delete, duplicate and cut no longer save the config at once on the
  X11 path**, with a "Config saved" toast each time. Like every other
  edit, on both backends, they are saved on leaving edit mode, or with
  S. Internal: the five actions that were written once per backend and
  had drifted — delete, duplicate, cut, save, the perf overlay — run
  through `keybindings::shared` for both.

## [1.5.2] — 2026-11-11

### Fixed

- **On sway, Hyprland and other wlroots compositors (native Wayland), Quit
  did not quit** — from the tray, with the Quit shortcut, or the session's
  SIGTERM at logout: since 1.5.1 the overlay was made again instead, as if
  the compositor had closed it. A quit ends the app again, saving first;
  only the compositor closing the overlay makes it again.
- **The first-run tour no longer points at a hidden ⚙ button.** With
  Appearance → "Show the ⚙ button" off, its first step named the button
  in the top-right corner; it names the edit-mode shortcut as it is bound,
  the tray and starting animaEngine again, and sits in that corner. In all
  ten languages, on both paths.

### Changed

- Internal: the native Wayland loop is split into phases — its state a
  `Native`, one turn `Native::iteration`, each phase a method in a file of
  `src/wayland/run/` (docs/architecture.md, "The native loop"); the X11
  frame into steps (`src/app/render_loop.rs`); the settings panel takes
  `&mut AppConfig` and a `Supports` instead of 37 field references. No
  behaviour changes; a smoke test of both paths in the test rig passes
  before and after.

## [1.5.1] — 2026-11-10

### Added

- **The ⚙ button can be hidden** (issue #1): Appearance → "Show the ⚙
  button", `show_toggle_button` in the config. Off, the top-right corner
  passes clicks like the rest of the overlay outside edit mode; edit mode
  opens from the tray, the edit-mode shortcut, a compositor binding over
  D-Bus, or by starting animaEngine again, which then opens it — a way
  back on every desktop, with a tray and shortcuts or without. In edit
  mode the button shows either way, as the way out. On both paths.

- **Animated PNG (APNG)** (issue #2). A PNG with an animation plays as a
  GIF does: every frame, each held its own delay, a smaller frame drawn
  over the one before at its place, within the same limits on frames and
  memory. It stays a `png_static` character, so configs, scenes and
  shared files are as they were; one added under 1.5.0, shown still, is
  decoded again with its frames. The drop says "Animated PNG".

### Fixed

- **The native Wayland overlay quit when its monitor went.** A compositor
  closes a layer surface whose output is gone — a monitor unplugged, or
  on Hyprland the stand-in for none replaced by a real one, which ended
  an app started from `exec-once` before the monitors were up — and the
  app took that as the end of the session. It makes the overlay again
  now, on the monitor the compositor gives it, with its layer, keyboard
  mode and input region as they were, and waits while there is no
  monitor at all. A compositor that closes it more than five times in a
  minute ends the app as before.
- **Upgrading from 1.2.0 kept the old drawings.** 1.2.0 made the built-in
  characters' pictures in the folder it was started from — the home
  folder, from a launcher — and a character's `assets/demo/…` was looked
  for there before the data directory, where 1.5 draws them: the old
  pictures stayed, with no walk, fall or sleep. A built-in character's
  folder beside the program or in the current directory is taken now only
  when drawn as this version draws it (its `.art`); the old one is left on
  disk, and used only when nothing else is there.

## [1.5.0] — 2026-11-10

The characters come to life, and the overlay finds a place in your day.
They can be tapped, talk in bubbles of their own, greet each other, play
tag and follow one another; they doze while you are away and at bedtime,
keep their own hours and step aside for full-screen apps. Reminders come
every so often or at a set time, beside a focus timer. Editing gains
undo, several characters at once, groups and alignment; scenes get names,
pictures and a schedule, and travel as files — a scene, a character, or
everything in one backup.

Every new setting is optional, so a 1.4 config loads unchanged — tests
now hold configs written by 1.0 and 1.4 themselves to that. Going back
is rougher: 1.4 and earlier read a 1.5 config only while it holds
nothing they do not know — a character with one of 1.5's behaviors,
following another or playing tag, makes the whole file unreadable to
them, and they start with the default scene, keeping it beside as
`config.toml.bak-corrupt`; 1.5 is the first to read a newer version's
config as far as it can. Most
of what is new is off until you turn it on; five things are on from the
start, and each has its switch: the characters step aside for
full-screen apps, doze after ten minutes away and greet you back, little
effects play, and a drag snaps. New D-Bus methods (`StartFocus`,
`StopFocus`, `Snooze`, `Wake`, `NextScene`, `SetMuted`, `ToggleMute`)
join the old ones, which are unchanged. The Flatpak asks for two more
read-only D-Bus names, for the idle time
(`org.gnome.Mutter.IdleMonitor`) and the battery
(`org.freedesktop.UPower`).

### Added

#### Editing

- **Undo and redo.** `Ctrl+Z` takes back the last edit to the scene,
  `Ctrl+Shift+Z` (or `Ctrl+Y`) puts it back; both are in the command
  palette and rebindable. A drag, a slider moved across many frames or a
  burst of arrow-key nudges is one step; so is a delete, a drop, an added
  file or a preset's Replace. Characters that walk or fall are not
  pulled back to where they were, and a poke's hop is not an edit. A
  character deleted from a sprite group comes back in it. Up to 100
  steps; a reload of the config file starts the history over.
- **Several characters at once.** Shift+click adds a character to the
  selection or takes it out; dragging over empty space selects what the
  rectangle touches (with Shift, adding to what is selected). A drag
  then moves them together, and Delete, Duplicate, the arrow keys, V, G,
  P, the z-order and opacity keys and the right-click menu act on all of
  them; centring moves them as one block. The Inspector edits one and
  says so. Undo brings deleted characters back selected.
- **Groups, from the selection.** `Ctrl+G` makes a group of the selected
  characters and `Ctrl+Shift+G` dissolves it; both are also on the
  right-click menu and in the command palette. A click on a grouped
  character takes the whole group, so a drag moves it as one; a second
  click takes just that character. The Scene tab lists the groups: a
  click on one selects it, and each can be renamed, hidden and shown, or
  dissolved. Nothing moves when a group is made or dissolved.
  Duplicating a whole group makes a group of the copies; deleting a
  group's last character removes the group. Groups used to exist only
  for those who wrote them into `config.toml` by hand, and the Scene tab
  listed them read-only, in English whatever the language.
- **Align, space and snap.** With several characters selected, a row in
  the Inspector and on the right-click menu lines them up on an edge or
  a centre — Align bottom edges puts them on one floor — or spaces them
  evenly across or down. A drag now snaps the selection's edges and
  centre to the monitors' and to other characters' within 8 px, and a
  thin line shows what it snapped to; hold Alt to place freely, or turn
  it off in the Scene tab.
- **Copy, cut and paste characters.** `Ctrl+C`, `Ctrl+X` and `Ctrl+V`
  in edit mode (rebindable), Copy and Cut on the right-click menu, and
  Paste in the Scene tab. A copy keeps everything about the character —
  its animations, behavior, size — and a whole group comes back as a
  group. It lasts until the app quits, so cutting in one saved scene and
  pasting in another moves characters between them; a paste lands where
  they were, or steps aside when something is already there.
- **Paste images from the clipboard.** Copy a picture anywhere — a
  browser, an image viewer, a screenshot tool — and press `Ctrl+V` in
  edit mode: it becomes a character where the pointer is. Files copied
  in a file manager come in as if dropped. Both are checked like a
  dropped file. Copying characters here puts their names on the
  desktop's clipboard, so whatever was copied last is what `Ctrl+V`
  brings. Native Wayland and X11 (XWayland included).
- **Throw characters.** Let go of one mid-drag while the mouse is still
  moving and it flies: up and across, off the screen's sides, down onto
  the floor, a window or — with bumping on — someone's head, then
  slides to a stop. It works with physics off too; the character then
  stays where it landed. Grab it mid-air to catch it. Undo puts it back
  where you picked it up. Off with Reduce motion.
- **The right-click menu from the keyboard.** `Shift+F10` opens it for
  the selection, as does the Menu key — Save as GIF, Share and Arrange
  were the mouse's alone — and `Ctrl+A` selects every character, so a
  keyboard can group and arrange them too; both chords are rebindable
  (the Menu key is not: egui has no name for it). Opened from the
  keyboard, the menu shows on the monitor with the settings panel,
  nearest the character, wherever the character is. The F-keys can be
  bound, F1 to F12: one bound by hand used to make the whole config
  unreadable.

#### Scenes and files

- **Named scenes.** Save what is on screen — the characters and their
  groups — under a name ("Work", "Stream"), and switch between scenes
  from the Scene tab, the command palette or the tray's new "Next scene"
  (also `NextScene` over D-Bus, for a compositor binding). Undo switches
  back. Each scene is a TOML file in `~/.config/animaengine/scenes/`,
  loaded under the same limits as `config.toml`. They can also switch
  on a schedule: "Work" at 09:00 on weekdays, "Evening" at 18:00 every
  day. A rule fires when its time comes, so a scene picked by hand stays
  until the next one; a start catches up on the latest rule already
  passed today, and edit mode is never switched under you — the rule
  waits until you leave it.
- **Scene pictures.** Each saved scene in the Scene tab shows a small
  picture of its characters, taken when it is saved, so "Work" and
  "Evening" can be told apart at a glance. It goes along when the scene
  is shared, and comes in with one that is imported.
- **Share a scene as one file.** Each saved scene in the Scene tab has
  a Share button that writes it, pictures and all, to one
  `.animascene` file wherever you choose; Import… (or dropping the file
  on the overlay) opens one someone sent you, as a saved scene of its
  own, fitted onto your screens if it was made for bigger or more of
  them. Pictures and settings travel, behavior scripts do not — a
  scripted character arrives standing still — and a file coming in is
  checked like a dropped picture, and more (see the threat model).
- **Share one character.** "Share character…" on the right-click menu
  writes a character as one `.animachar` file — its pictures, lines and
  behavior, never a script or a sound. Dropped on the overlay, pasted
  from a file manager, or opened with the Scene tab's Import…, it joins
  the scene on screen where it was dropped, under a name of its own.
  It is checked as a shared scene is.
- **Save a character as a GIF.** "Save as GIF…" on the right-click
  menu writes its animation as it plays — at its size on screen, up to
  400 pixels a side, facing the way it faces — as a GIF that loops
  forever, wherever you choose (Downloads where there is no chooser).
- **Back up everything, restore it anywhere.** Appearance's "Back up…"
  writes one `.animabackup` file: the settings, every saved scene with
  its picture, and the pictures they show, once each. "Restore…" brings
  one back: its scenes join yours under names of their own, its settings
  replace these — the old file kept as `config.toml.before-restore` —
  and the app picks them up at once. Read with the same checks as a
  shared scene: scripts stand still, sounds stay behind.

#### What the characters say

- **Speech bubbles and reminders.** A character can say something in a
  bubble: behavior scripts call `say("…")`, and the Scene tab sets up
  reminders — "Time for a short break!" every 50 minutes, a glass of
  water, a stretch, or your own text — said by a character you pick or
  the frontmost one. Time away from the computer counts as the break and
  starts the reminder over; one due while the overlay is hidden waits.
  Bubbles show on every monitor.
- **Characters say their own lines.** The Inspector's new "Says"
  section takes a phrase per line: a tap on the character in edit mode
  makes it say one, it can speak up on its own about every 1, 5, 15 or
  60 minutes, and "Say one now" tries them out. Never the same line
  twice in a row; nothing while the scene is paused or asleep. The lines
  travel with copies and shared scenes.
- **Bubbles of their own, and large text.** The Inspector's "Says"
  section gives a character's bubbles a colour and a text size — the
  text turns light on a dark bubble — and Appearance has "Large text in
  bubbles", which makes every bubble's text larger for reading at a
  distance or with low vision.
- **Placeholders in lines.** `{time}`, `{day}`, `{date}` and `{name}` in
  a character's lines, in reminders and in a script's `say` are filled in
  when it is said — "It's {time}, tea time!" — the day and date in your
  language, the name the speaker's.
- **Screen readers hear what the characters say.** Their lines,
  reminders, the focus timer, greetings and a welcome back are announced
  over AT-SPI as they are said, so Orca reads them out — politely, after
  what it is saying. Only with a screen reader listening and the
  accessibility tree switched on in Appearance. Toasts are announced
  the same way — a warning or an error at once — in either mode, and a
  banner when the panel opens on it.

#### What they do

- **Tap them without edit mode.** With "Characters can be tapped" on in
  Appearance (off by default), a click on a character pokes it — a hop,
  and one of its lines — while a click anywhere else still goes to the
  window underneath, as before; over a full-screen app, even one they
  only pause for, every click does. A tap leaves the keyboard with the
  app you are typing in. Native Wayland and X11.
- **A sound on a tap.** The Inspector's "Says" section can give a
  character a sound — any `.ogg`, `.wav`, `.flac` or `.mp3` in the asset
  library, picked from a list — played when it is tapped, in edit mode
  or out of it, from where it stands on the screen. Picking one plays
  it; "Play" plays it again. None by default; a shared scene leaves its
  sounds behind. A sound that cannot be played says so, rather than
  calling itself a behavior script.
- **Volume and mute.** Appearance has a volume for every sound — taps,
  reminders, the focus timer, scripts — that a sound already playing
  follows at once, "Mute sounds", which plays nothing and leaves the
  sound device closed, and "Quiet at bedtime". The tray and the command
  palette mute and unmute too, the Inspector's "Says" section gives each
  character a volume of its own under that one — a loud cat, a quiet
  ghost — and Keybindings has an unbound shortcut for it that works from
  anywhere once given a key; D-Bus has `SetMuted(b)` and `ToggleMute`,
  for a compositor binding. A mute from the tray, a shortcut or D-Bus is
  saved at once.
- **Little effects.** A few hearts rise from a character you tap, a
  puff of dust goes up where one lands hard, and z's float up as they
  fall asleep. A switch in Appearance turns them off, and Reduce motion
  does too. They last a moment; a sleeping scene goes back to holding
  still once they are over.
- **Characters bump into each other**, when switched on in the Scene
  tab (off by default): one falling with gravity lands on another's head
  — on what can be seen of it, not the empty rows of its image — and a
  walker turns around when it meets someone.
- **Characters follow each other — when you say so.** A new behavior in
  the Inspector, "Follow a character": pick whom, how far behind and how
  fast, and a kitten trails the cat, a ghost haunts the heart. Nobody
  follows anyone on their own; a character cannot follow itself, and the
  list leaves out anyone who would close a circle. One whose leader is
  gone or hidden stands still.
- **Characters play tag — when you say so.** A new behavior in the
  Inspector, "Play tag", with a partner: whoever is "it" runs after the
  other, which runs a little slower; a catch makes both stop for a
  breath and swaps them, the new runner with a head start. After twenty
  seconds they rest for a minute and a half, then play again. The
  partner needs no setting of its own and goes back to what it was doing
  between games. When one is held to the ground by gravity and the other
  flies, the flier comes down to run along the floor, so either can be
  caught.
- **Greetings when they meet**, when switched on in the Scene tab (off
  by default): two characters who come together — walking, following,
  one landing on the other — stand still a moment and say hello, one
  answering the other, with a heart between them. A character with
  lines of its own says one of those. Each pair at most every couple of
  minutes, and nobody talks over someone already talking.
- **Characters fade in and out.** Coming and going — at their own
  hours, hidden with V or the Visible switch, a group hidden, a new one
  added, a scene switched, the overlay back from hidden, a snooze or a
  full-screen app — they fade over a third of a second instead of
  popping. Hiding the overlay itself is still at once. None with Reduce
  motion.
- **Characters with their own hours.** "Only at certain hours" in the
  Inspector keeps a character off the screen outside the hours you give
  it — the ghost from 22:00 to 06:00, the sun the other way round. Edit
  mode shows everyone, so all can still be edited.
- **Moods by the time of day**, if you want them (Appearance, off by
  default): the characters walk and animate a little faster in the
  morning and slower at night, smoothly through the day, and — with
  bedtime set — each yawns once in the half hour before it.

#### Around your day

- **Reminders at a set time.** Besides every so many minutes, a
  reminder can come at a time of day — every day, on weekdays or at
  weekends ("10:00: stand-up") — or on a date each year ("12 October:
  Ana's birthday"). Once that day; if the computer was off or asleep
  then, still within two hours (a date's, until midnight); and if you are
  away, when you come back. Several due at once go to several
  characters, and one that names no speaker goes to someone not already
  talking, so one bubble does not cover another.
- **A focus timer.** Work for 25 minutes, and a character says it is
  time for a break; 5 minutes later, that it is time to get back to it;
  and round again until you stop it. Start and stop it from the tray,
  the command palette or the Scene tab, which sets the lengths, or over
  D-Bus (`StartFocus(minutes)`, `StopFocus`). Reminders wait while you
  work, and the break counts as a break for them. A line that comes
  while the characters are out of sight waits for them, and goes to one
  not already saying something.
- **A sound with reminders and the focus timer.** Under the Focus
  section of the Scene tab, pick what plays when a reminder or a turn of
  the focus timer is said: nothing (as it comes), the speaker's own tap
  sound, or any sound file in the asset library. Picking one plays it.
- **Desktop notifications, if you want them.** "Also as desktop
  notifications" in the Scene tab sends reminders and the focus timer to
  the desktop's notifications as well — and, with the characters out of
  sight (hidden, snoozed, stepped aside for a full-screen app), sends
  them there at once instead of waiting. While the focus timer's work
  lasts, reminders wait there as they do on screen. A `{name}` in one is
  the name of the character who says it. Off by default. Natively
  through `org.freedesktop.Notifications`, in the Flatpak through the
  Notification portal.
- **Shortcuts for the focus timer and snoozing.** Two new actions in
  Keybindings — start or stop the focus timer, snooze for a quarter of
  an hour or wake up — that work from anywhere once given a key: through
  the GlobalShortcuts portal on Wayland (GNOME and KDE also let you set
  them in their own shortcut settings), `XGrabKey` on X11. They come
  unbound, so they take no key from other apps until you choose one.
- **Snooze.** "Snooze 15 minutes", "Snooze 1 hour" and "Snooze until
  morning" in the tray and the command palette put the characters out
  of sight and still; they come back on their own — the tray shows until
  when, with "Wake up now". D-Bus has `Snooze(minutes)` and `Wake` for
  a key binding of your own.
- **Bedtime.** Pick hours in Appearance — 23:00 to 07:00 to begin
  with — and the characters doze off then, Zzz… and all, whoever is at
  the keyboard. Edit mode wakes them while it lasts; the night counts
  as a break for the reminders. Off by default.
- **The characters doze off while you are away.** After ten minutes with
  no mouse or keyboard input, by default, they stop walking, anyone in
  the air lands, and each settles into its idle pose with a "Zzz…" —
  then the scene holds still, as cheap as a pause. Your next input wakes
  them. With a full-screen app in front — a film — nobody is taken to be
  away: no Zzz over it, the scene only pauses. Appearance offers 1, 5,
  10 or 30 minutes, or never, and pausing on battery as well (a plain
  pause: you are there). The idle time comes from GNOME (on X11 or
  Wayland), a real X server, or a Wayland compositor with idle
  notifications (sway, Hyprland, KDE) — on either path, so on KDE
  Plasma also through XWayland, the default there, which had none
  before; elsewhere the setting says it is unavailable. The Flatpak asks for the two read-only D-Bus names it
  needs.
- **Welcome back.** After a while away from the computer, the character
  in front greets you as you return — "Good morning!" when you come back
  in the morning after the night. Not at bedtime, nor while the
  characters are out of sight; a switch in Appearance turns it off.
- **Thirty frames a second, if you like.** While characters walk,
  bounce or follow, the overlay is drawn about sixty times a second, the
  whole screen each time. Appearance → "Frames a second while they
  move" draws thirty instead, always or only on battery; they go as
  fast. On a laptop's AMD integrated GPU under GNOME, five moving
  characters took 13.6 % of its time at sixty — the app and the
  compositor about half each — and 6.9 % at thirty; in the test rig the
  app's CPU halved on both backends (X11 98 % → 47 %, Wayland 90 % →
  46 %). Edit mode always draws sixty. `[global] frame_rate`.

#### On the desktop

- **The overlay steps aside for full-screen apps.** While the window in
  front is full screen — a game, a video, a presentation — the
  characters hide and hold still, by default, and come back when it is
  not; Appearance offers pausing them instead, or carrying on. Never in
  edit mode, and your own hide and pause are left as they were. On
  wlroots compositors (sway, Hyprland) the overlay used to draw over
  full-screen windows. Seen on X11 and on those compositors; under GNOME
  or KDE on Wayland only X11 apps running through XWayland are.
- **Step aside for apps you choose.** Under the full-screen setting in
  Appearance, pick apps from the ones open now — a video call, a
  streaming tool, a game — and the characters hide while one of them is
  the window in front, full screen or not. X11, and Wayland compositors
  such as sway and Hyprland; under GNOME and KDE on Wayland, apps that
  run through XWayland.
- **Behind your windows.** A switch in Appearance puts the characters on
  the desktop, under your windows, instead of over them. Edit mode
  brings them to the front while it lasts. Native Wayland uses the
  bottom layer; X11 asks the window manager to keep the overlay below.
- **Start at login.** A switch in Appearance: installed natively it
  writes a standard autostart entry (the one the desktop's "Startup
  Applications" lists too), and in the Flatpak it asks the Background
  portal, which may ask you. Off by default.
- **A new icon**, drawn as the characters are: the ghost waving on a
  violet badge, with an outline, light and a sparkle — in the menus, the
  Windows `.exe` and its installer, and on the site.
- **Five more characters of the app's own**: a bunny that hops, a frog
  puffing its throat, a robot with a blinking antenna, a raining cloud
  and a swaying toadstool, drawn like the first five. Library opens with
  **Built-in characters**, all ten as picture buttons — a click adds one
  — even before a picture of your own is in the library; the **Meadow
  friends** preset brings the five new ones. The first run's scene is
  unchanged. Their names in all ten languages.
- **The built-in characters walk, fall and are held.** Each of the ten
  has a walk — a step up and a lean forward, the face turned the way it
  goes, the robot and the cat lifting a foot, the frog and the bunny
  hopping —, a fall — stretched, eyes wide, an "o" of a mouth, the ghost
  and the robot with their arms up, the cat's tail up — and a drawing
  for being held up with the pointer: swinging from its top, eyes shut
  in a smile, laughing, legs and tail hanging. Twelve frames each,
  drawn by the app at its first start beside the standing ones, which
  are unchanged (the `.art` marker is 3, so pictures from an earlier
  1.5 build are made again). **Any picture folder** can do the same: a
  `walk/`, `fall/` or `drag/` folder of frames beside its own is that
  state, unless the config gives one (docs/config.md). Shared — a scene,
  a character, a backup — they go along as states of their own. With
  Reduce motion, the swing while held and the wobble in a fall hold
  their first frame. **And they sleep**: dozing — away, or at bedtime —
  each takes a sleeping drawing, eyes shut and a small open mouth, the
  ghost sunk low with its arms down, the cat's tail wrapped round its
  paws, the bunny's ears drooping, the robot's screen and antenna dark,
  the cloud's rain stopped; a `sleep/` folder does it for any picture.
- **A welcome on the first run.** The first time edit mode opens, a
  window beside the panel: the ten characters as toggles, the first
  run's five pressed — a click puts one on the desktop or takes it off —
  or a ready-made scene in their place; the language; start at login.
  Continue, and the tour goes on where it was. From the keyboard, which
  starts in it, and to a screen reader, each character a toggle button
  that says whether it is on; in all ten languages. An upgrade does not
  see it, and "Reset onboarding hints" brings it back. A built-in
  character added from it or from the Library stands at a spot of its
  own below the middle of the screen, not on the last one added.
- **The first characters, drawn again.** The ghost, the slime, the
  heart, the star and the cat were hard-edged flat shapes; they are
  anti-aliased, outlined, lit from the upper left with a gloss, with a
  shadow on the ground, eyes that catch the light and blink, and twelve
  frames a loop instead of six or eight — the ghost bobs and waves, the
  slime squashes and stretches with bubbles rising, the heart beats
  twice, the star rocks among sparkles, the cat breathes, swishes its
  tail and twitches an ear. Still drawn by the app at its first start,
  same size; pictures of the old drawing are made again (a `.art` file
  in each folder says which). The screenshots, the demo GIF and the
  site show them.
- **A product page and a privacy policy**, in `site/`: static HTML and
  CSS that load nothing from anywhere else, light and dark, readable on a
  phone, with 1920×1080 screenshots. A Website workflow publishes them to
  GitHub Pages, by hand only. `docs/store-listing.md` has the text and
  images for a store page. Both pages are in the app's ten languages,
  each naming the others and listing them by their own names, made by
  `scripts/site-pages.py` from `site-src/` (CI checks they match).
- **"Screen reader support"** is what Appearance's accessibility switch
  is called now, in every language; it read "Generate AccessKit tree
  updates", a library's name for it.
- **A diagnostic report, for asking for help.** Appearance → About →
  "Copy diagnostic report" puts on the clipboard the version, the
  system and session, how it was installed, what the log said about the
  graphics card, the backend and the shortcuts, and the last 30 warnings
  and errors — never a file's path, the home directory written `~`. The
  app sends nothing; the GitHub issue form asks for it to be pasted. A
  FAQ (`docs/faq.md`) answers the common questions and lists the known
  problems, and `SUPPORT.md` says where to go.
- **Windows: an installer and a portable ZIP.** Built from Linux by
  `scripts/build-windows.sh` and attached to each release, checksummed
  and attested like the Linux packages. The installer (NSIS) asks for no
  administrator rights, installs per user, adds a Start-menu entry and
  an uninstaller in Settings -> Apps, and speaks the app's ten
  languages; uninstalling keeps the settings. The `.exe` needs only
  Windows' own DLLs, carries its icon — the tray's too — and version
  details, and "Start at login" works there now, through the user's
  `Run` key. Run under Wine: installed, started, a second start raised
  the first, uninstalled clean; not yet on a real Windows.
- **About, and every licence.** Appearance ends with About: the version,
  the MIT licence, that the app makes no network connection, and a
  Licences window with its own licence and those of the 352 crates
  built into it — egui's fonts and the H.264 decoder among them. The
  same text, `data/THIRD-PARTY-LICENSES.txt`, is installed by every
  package (the `.deb`, the AppImage, both Flatpak manifests, the AUR
  package and `make install`); none carried it before, though MIT,
  BSD, Apache, OFL and MPL ask for it. `scripts/third-party-licenses.py`
  writes it from `Cargo.lock`, with the standard text for the 39 crates
  published without one, and CI fails while it is out of date.

### Changed

- **The app id is `eu.animaengine.Anima`**, after animaengine.eu, the
  project's domain. `com.animaengine.Anima` named animaengine.com, which
  the project never held, and so was an id Flathub could never verify.
  The desktop file and the metainfo are named by the new id, and the
  metainfo says it replaces the old one. A launcher pinned under the old
  id is pinned again once, and global shortcuts a desktop's portal
  granted are asked for again once. The D-Bus name and path from before,
  `com.animaengine.Anima` at `/com/animaengine/Anima`, still answer
  outside Flatpak, so compositor bindings keep working; a copy from
  before 1.5 still running through the upgrade is raised, not joined by
  a second. An autostart entry a 1.5 build wrote under the old name reads
  as on, and is replaced the next time the switch moves.
- **The global shortcuts are Super+Alt+A, H and P** (Win+Alt on
  Windows) for edit mode, hiding and pausing, in a new config. Ctrl+Shift+A,
  H and P were taken from every app while this one ran: KDE's standard
  Deselect, Firefox's add-ons, history and private window, VS Code's block
  comment, replace in files and command palette. Super+Alt is free on
  GNOME, KDE and Windows, and types nothing through AltGr
  (docs/global-shortcuts-decision.md). A config from before keeps its
  shortcuts. The tour and the hints name the shortcuts as they are bound,
  not as they used to be; a chord with Super records in the Keybindings tab
  (egui carries Super only on macOS — the backends now say when it is
  held); Super is written first, as the desktops write it, and is "Win" on
  Windows.
- **A laptop's NVIDIA GPU is left asleep.** With one beside an
  integrated AMD or Intel GPU, the app draws on the integrated one, but
  the Vulkan loader loaded NVIDIA's driver too, and that woke the NVIDIA
  GPU at start and again at quit: on an RTX 5060 laptop the renderer was
  ready 2.75 s after start instead of 0.1, and the process went 2.7 s
  after quitting instead of 0.1, the GPU awake some 20 s each time. When
  the NVIDIA GPU sleeps as the app starts, its Vulkan driver is not
  loaded now. `prime-run`, a desktop's "Launch using Discrete Graphics
  Card", `DRI_PRIME` or the loader's own variables still choose; the
  log says which it did.
- **Fewer frames with nothing moving.** Characters playing at the same
  rate change frames at the same instant now. Each one's clock started
  when its pictures had loaded, so five at 10 frames a second drew 30
  frames a second between them, and on Wayland the compositor drew the
  whole screen again for each. They draw 10: in the rig, with five
  characters still, the compositor's share of an integrated GPU went from
  8.4% to 2.1%, and the app's CPU from 1.2% to 0.5% of a core. The first
  frame after a start or a change of state is held from half a frame to
  one and a half; frames held over half a second are left as they were.
- **Characters at the screen's scale on X11.** With a scale factor
  above 1 (`Xft.dpi: 192`, or a desktop's scaling) the panel grew, but
  the characters kept their pictures' pixels — half the size native
  Wayland draws them at 200 %. They are drawn, hit, tapped and moved at
  the factor now; positions in the config are unchanged.
- **Messages show outside edit mode too.** A toast raised in
  pass-through — a reload, a refused file, pausing from the tray —
  showed only in the settings panel, so it was gone before anyone opened
  it. It shows in the corner now, and clicks go through it to the window
  beneath. Its frames are paced: it draws while it slides in and fades
  out, about thirty frames for a toast, where it drew sixty a second for
  as long as it showed. Pausing from the tray, a shortcut or D-Bus says
  so on native Wayland too, as it did on X11.
- **Cycle character is on `N`.** Its `Tab` belonged to the settings
  panel's focus: on X11 it never cycled, on native Wayland only once.
  A config that still had `Tab` there as it came moves to `N`; one set
  by hand stays. `Tab` is never a shortcut now, on either backend.
- **Less work while nothing moves.** Native Wayland's loop woke every
  16 ms to look for messages; it now sleeps until it has something to do,
  and D-Bus, the tray, shortcuts and screen readers wake it — 2 to 3
  times a second, hidden, snoozed, paused or asleep, where it was 70. On
  X11 a hidden overlay drew as often as a shown one (23% of a core in
  the test rig, 1% now), a toast kept both backends drawing every frame
  for seconds, the full-screen watch asked the X server a dozen times a
  second instead of waiting to be told, and the global shortcuts'
  library looked for a press twenty times a second — the app grabs them
  itself now, and waits. With several monitors, each overlay draws only
  when what it shows changes — the one with the settings panel too,
  outside edit mode: anything moving on one used to redraw them all (two
  outputs in the rig, the characters walking on the panel's: X11 from
  54% to 33% of a core, native Wayland from 44% to 31%; walking on the
  other: 41% to 25% and 35% to 25%).
- **A config written by a newer version no longer costs the whole
  file.** A character, group, reminder or schedule rule this version
  cannot read — a behavior or asset type from a later release, or a
  typo — is set aside: not shown, and written back as it was when the
  config is saved. So is a `[global]` setting it cannot read, at its
  default meanwhile unless you change it here, and a shortcut for an
  action it does not have. A banner in the settings panel says so. Each
  of these used to make the whole file unreadable, and the app started
  with the default scene. Keys a newer version added inside a table
  this one knows — a setting, a character's option — are kept too, and
  were dropped at the first save. Named scenes, shared scene and
  character files and backups read the same way: a character that does
  not read is left out, with a toast, rather than failing the whole
  file; a named scene saved over keeps it, as the config does, and a
  backup carries what the config set aside.
- **The overlay appears sooner.** On X11 the global shortcuts were
  registered one after another before the window was made — 50 ms each
  in the library that does it, a tenth of a second for the defaults —
  and the asset library was read and scanned there too: 45 to 150 ms
  more for a library of 3000 files. Both happen in the background now;
  the Library tab fills in as the scan ends. In the test rig, with the
  frame cache warm, the renderer is ready at about 100 ms instead of
  280. Under GNOME or KDE on Wayland the log no longer opens with ten
  warnings that click-through is unsupported — it is, through XWayland.
- **The Scene tab folds into sections**, each remembered open or closed
  across restarts: the characters, their groups and the saved scenes
  first, open; then reminders, the focus timer, how the characters
  behave together, and the monitors, closed, their headers saying how
  many each holds. The reminders' sound and notifications sit with the
  reminders. Grown over 1.5, the tab had become one long scroll that
  opened on monitor settings.
- **Code nothing called is gone**, or kept for the tests alone: a helper
  that read settings older than 0.3 as one window, three icons, and a
  dozen others. Twelve copied blocks
  are one each now — the panel's paint pass, the demo characters' frame
  writing, the portal connection autostart and the file chooser share.
  Nothing a user sees changes.
- **Characters as sharp as the screen.** On a screen at 200 % a
  character's picture was kept at 256 pixels a side and drawn twice as
  large, its detail lost. A picture larger than that is kept at the
  screen's scale now, up to 512 a side — the same size on screen, twice
  the pixels — on both backends. It is loaded again once the screen's
  scale is known, or when it grows; within the decode budget, or as
  before.
- **Dependencies at their latest compatible versions.** 88 crates moved
  within their semver range — `libc`, `bytemuck`, `wayland-client`,
  `regex`, `zune-jpeg` and others — and three left the build
  (`multiversion`, `multiversion-macros`, `target-features`), as did a
  third copy of `quick-xml`. No crate is new. Held back: the updates
  that would bring in crates the build does not have (`zbus` and
  `zvariant`, `serde`, `thiserror`, `ksni`, `rhai`, `toml`, `flate2`,
  `openh264` and a few more pull `syn` 3 or new ones), and `uuid` at
  1.26, the last before Rust 1.89. The fuzz targets' lockfile has the
  same versions. `flatpak/cargo-sources.json` is now written from
  `Cargo.lock` by `scripts/cargo-sources.py`, which CI runs to fail
  while the two disagree.

### Fixed

- **In the dark high-contrast theme, text on the accent's tint** — a
  selected row, the active tab, a hint — **was 5:1, not the theme's
  7:1.** The overlay's GPU blends in linear light, where a quarter of the
  cyan comes out much lighter than the same blend of its numbers, which
  the contrast tests had checked. The tint is thinner (7.3:1), and a test
  now blends as the screen does, in all four themes.
- **Logging out, shutting down or Ctrl+C lost what was not yet saved.**
  The app saved on the tray's Quit, but a logout or a shutdown (SIGTERM),
  a terminal's Ctrl+C (SIGINT) or a closed terminal (SIGHUP) ended it
  where it stood: edits still in edit mode, the tour just finished,
  where the walkers had got to and a pause from the tray were gone at
  the next start. The first such signal now quits as the tray does,
  saving first; a second ends it at once. Checked in the test rig on
  both backends, an edit made in edit mode on disk a quarter of a second
  after the signal.
- **A security audit of the whole code (October 2026)** found no way in
  from outside, and seven things to tighten:
  - a behavior script's `print` and `debug` wrote to the app's output,
    unbounded — a loop could put hundreds of MB a second into the
    journal of an app started at login; they go to the debug log now,
    shortened, a few lines a run;
  - a surface that kept failing logged a warning every frame, sixty a
    second; each error is said once now, its repeats counted. On native
    Wayland an outdated surface was not reconfigured at all, and a
    timeout was a warning rather than a skipped frame;
  - an X11 clipboard answer over the 64 MB cap was signalled with a
    64 MB buffer of zeros, and one in pieces (`INCR`) had no overall
    deadline; neither now;
  - notification bodies were read as markup by servers that take it, so
    a reminder from a restored backup or a character's name from a
    shared scene could carry links or images; they are escaped;
  - a `file://` URI without an absolute path became a path relative to
    wherever the app was started; it is skipped;
  - egui-winit's `links` feature was on though the app opens no link: it
    is off, and 23 crates — URL, IDNA and ICU parsing, `webbrowser` —
    are out of the build;
  - the fuzz targets' lockfile still held `crossbeam-epoch`,
    `event-listener`, `memmap2` and `anyhow` versions with advisories
    the app's own lockfile had left behind.
- **Three kinds of drop were refused that should not be.** A folder of
  PNG frames — how the demo characters are kept, and how an editor
  exports an animation — was "not a file", though the engine always
  loaded one; it is added as one animation now, and a folder without
  PNG frames says what it should hold. A picture under the wrong
  extension, as browsers save them — a WebP or a JPEG named `.png` — went
  to the decoder its name chose and was refused; pictures are known by
  their first bytes now, among the four formats the app decodes. And an
  unreadable picture's refusal showed the decoder's own words, in
  English, with the file's whole path and its internal structures; it
  says, in the user's language and by the file's name, that it cannot be
  read as a picture.
- **Tabbing down the settings panel went out of sight.** egui moves the
  keyboard's focus with Tab but does not scroll to it, so on a long tab —
  the Inspector, Appearance — the focused control went on below the
  panel's edge: a keyboard or screen-reader user could not see where
  they were, the Inspector's rows for speaking, sounds and bubbles among
  them. The panel scrolls to the control that gets the focus now.
- **The command palette's search wanted the letters' marks.** Typed
  without them, as most do on a keyboard with no key for them, a query
  found nothing: "atip" not Romanian *Ațipește*, "theme" not French
  *thème*. Both sides are compared without their marks now, and the
  themes answer to "theme" in every language, as snoozing does to
  "snooze".
- **The tray's menu read as before a click for up to three seconds.**
  Snoozed from the tray, it still offered to snooze rather than to wake;
  the focus timer stopped, it still offered to stop it. The menu is
  drawn again right after a click, but the click takes effect in the
  app's loop a moment later, and the menu caught up only at its next
  look, every three seconds. A click now has it look again until the
  change shows.
- **`H` and `I` did nothing you could see.** The Keybindings tab lists
  them as *Show keyboard help* and *Show character info*, and the README
  said to press `H` for the full keyboard reference, but both only wrote
  to the log — the help in English and out of date, still cycling
  characters with Tab. `H` opens the Keybindings tab now, every shortcut
  as it is bound, and `I` the Inspector with the selection.
- **`+` did not raise a character's opacity on a US keyboard.** `+` is
  bound by its label, which German types unshifted; on a US keyboard it
  takes Shift, and Shift++ was bound to nothing. A symbol typed with
  Shift alone now finds the bare symbol's binding when its own chord has
  none.
- **On native Wayland, `Ctrl+Shift+H` in edit mode did nothing**, the
  keys being the overlay's there rather than the portal's; it hides the
  overlay now, as on X11. And an overlay hidden in edit mode — from the
  tray too — left the edit-mode bar, a green line, across the top of
  the screen.
- **On Wayland, starting the app again did nothing when it was hidden.**
  A second start hands over to the one running and leaves; on X11 that
  one comes back into sight, but the native Wayland backend ignored the
  request, so with the characters hidden from the tray or snoozed,
  starting it from the menu looked broken. It now shows them, as on
  X11. Checked in the test rig, along with a second start, the tray's
  Quit saving an unsaved edit and a start right after, on both backends.
- **An installed app made an `assets` folder wherever it was started.**
  The demo characters' pictures were generated into `assets/demo/` under
  the current directory, which for a `.deb` or an AppImage started from
  the desktop's menu is the home directory — and where it was not
  writable, the first characters had no pictures. They are made in the
  app's data directory now (`~/.local/share/animaengine/demo`), and a
  config's `assets/demo/…` finds them there. An `~/assets/demo` folder
  left by an earlier version can be deleted. Found running the packaged
  binary in the test rig from another directory.
- **Native Wayland on a hi-DPI output**: at a scale above 1 the settings
  panel came out at twice its size, larger than a small screen, a click
  reached whatever was drawn at twice its distance from the top-left
  corner (nothing, past the middle of the screen), and sprites and text
  were blurred: the compositor stretched a buffer of one pixel a unit.
  Each surface is now drawn at its own output's scale, fractional ones
  too (125 %, 150 %, through `wp_fractional_scale_v1` and
  `wp_viewporter`), so two monitors at different scales each get theirs,
  and a screen reader is told where each control is in the same units.
  Checked in the test rig at 1, 1.5 and 2, on two outputs at 1 and 2
  with the panel on either, and with the scale changed while it ran:
  clicks, taps, file drops and the screen reader's positions all where
  the controls are drawn.
- **Some text stayed English in every language**: the presets in the
  Scene tab and the command palette — their names, what they say they
  are, the characters they add — the tray icon's tooltip, the shortcuts'
  descriptions the desktop's settings show, a first run's demo
  characters, and why a file was not taken: a dropped file of a kind or
  a size that cannot be shown; a scene, character or backup file that is
  damaged, not one, or from a newer version; a Shimeji pack with no
  idle pose, no `actions.xml` or in Shift-JIS. A system's or a library's
  own error text still comes as it is, and the log stays in English.
- **After an upgrade, a new action's default could take a shortcut you
  had set.** 1.5's Undo comes with Ctrl+Z; had you given Ctrl+Z to
  another action, Undo won it. A shortcut you set now keeps its action,
  and the new one goes without it. A chord recorded in the Keybindings
  tab that is an untouched action's default still shows as a conflict.
- **The Keybindings tab could not take a default chord off an action
  you had never changed** — after an upgrade, every new one: its ×
  did nothing.
- **The settings panel's footer covered the last row of a long tab.**
  The character count sat over it, and it could not be scrolled into
  view — in the Inspector, the bottom of the "Says" section.
- **The panel's text fields had no copy and paste**, on either
  backend: Ctrl+C, Ctrl+X and Ctrl+V did nothing in a scene's name, a
  reminder's text or the palette's search. They now go through the
  desktop's clipboard, as plain text.
- **Native Wayland drew sixty frames a second whatever the scene did.**
  With everything paused, that was 84% of a core in the test rig
  (software rendering), against 0.9% on X11. It now draws only when
  something changes, as the X11 path does: 1% paused, animations at
  their own frame rate, nothing while the overlay is hidden (R54).
- **Edit mode drew sixty frames a second too**, on both backends,
  whatever the panel was doing — 148% of a core in the rig with nothing
  moving. It now draws on input and when the panel asks for a frame (a
  hover, a tooltip's delay, an animation): 1–2% idle.
- **Leaving edit mode in the middle of a drag** — Escape, the tray or a
  shortcut with the button still down — left the character frozen in
  its Drag state on X11, and on native Wayland still attached to the
  pointer: the next move in edit mode made it jump there. Both let go of
  it now.
- **The right-click menu of a character on another monitor** opened on
  the monitor with the panel, pushed to its edge, far from the
  character. A right-click opens it where you clicked now, on both
  backends, and a click on any other monitor or Escape closes it. Opened
  from the keyboard it goes to the panel's monitor on purpose: that
  overlay is where the keys and a screen reader are.
- **Hiding the overlay on native Wayland with several monitors** cleared
  only the main one: characters on the other monitors stayed on screen,
  frozen. They hide with the rest now, and so does stepping aside for a
  full-screen app. X11 was not affected.
- **Saving never wrote the sprite groups back.** Deleting a character in
  a group left its id in the group in `config.toml`, and ids are reused:
  a character added later under the same one joined that group — its
  offset, scale and visibility — at the next start. Found reading the
  code while making groups editable, which needs the save.
- **Hiding the overlay in the middle of a drag**, on X11, lost the
  button's release: the first move after showing it again carried the
  character to the pointer. The drag is let go when the overlay hides.
- The pulse on the selected row in the Scene tab ignored **Reduce
  motion**. It holds still now, and otherwise runs at ten frames a
  second instead of every frame.
- **One thing, two names.** The engine's word "entity" stood in eleven
  messages beside "character" in fifty — "Click an entity in the Scene
  tab", "5 entities" — in every language, and some translations said it
  where the English did not; Romanian, French, Spanish, Italian and
  Portuguese named the overlay two ways, French, Italian and Dutch the
  tray. Each language uses one word for each now, and a test keeps it.
- **The Keybindings tab said what delivers the shortcuts in English**,
  in every language — "none (compositor bindings + D-Bus)", the log's
  words — and "X11 XGrabKey" on Windows, which has no X11. It says it in
  the user's language now: the desktop, the app itself, or none, and
  what to use instead. It stood beside its label on a row that does not
  wrap, so the panel grew on that tab to fit it; it wraps under its
  label now, and the panel keeps its width on every tab in every
  language.
- **Counts are said as each language says that number.** Each language
  had one plural for every number past one: "1 assets indexed" in
  English, "Ațipește 60 minute" in the Romanian tray for "60 de minute",
  "2 elementów" in Polish for "2 postacie". The counted messages now
  choose by the number, and say only "Monitor … disconnected" when no
  character was pinned to it, and "Imported …" when no part was skipped.
  Dutch called a character "personage" in seven places — among them the
  tour's first two steps — beside "figuur" in sixty, and Polish
  "element" in six beside "postać"; each says it one way now. Spanish
  addressed the user as "usted" in four places. Found reading every
  language on screen, on both backends.
- **A screen reader found some controls without a name**: the
  Inspector's "Speaks up" and "Sound on a tap", the reminders' sound,
  and the number boxes beside the scale, opacity and text-size sliders.
  Every control in the four tabs has one now, on both backends — checked
  with an AT-SPI reader, which also found Tab reaching every control
  that is enabled.
- **The settings panel grew wider in some languages**, and jumped wider
  when a section opened: a label beside its choice or its slider made a
  row wider than the panel, which grows to fit its widest row — up to
  90 pixels in French. The label sits above now, and rows of buttons
  wrap; with every section open, the panel keeps its width on every tab
  in all ten languages. Two hints still quoted the tray's items in
  English.
- **The tray menu was in English, whatever the language.** Every item
  is in the app's language now, and follows it when it changes. The
  menu also kept showing "Start focus" while the focus timer ran: it
  was shown again only when snoozing began or ended, and now whenever
  what it says would change.
- **A language set in `config.toml` by hand, or by a restored backup,
  waited for the next start.** It applies as the file is reloaded, the
  panel's fonts included — Japanese draws at once, not as boxes.
- **Sounds stopped for good when the sound server restarted.** A stream
  whose PipeWire went away stops without a word — no error reaches the
  app — and the app went on playing into it: every sound after it
  silent, and with a script playing every few seconds, for as long as it
  ran. A silent count in the mixer now notices a stream that stopped
  taking sound; it is closed, and the next sound opens the device again,
  within seconds of the server coming back (a failed open is retried
  after 10 s, not 60). Found by giving the test rig a sound server of its
  own: until then sounds could only be decoded there.
- **Setting up the GPU cost memory and threads for nothing.** The
  renderer asked for Vulkan and GL at once, which sets GL up too — on
  Linux every vendor's EGL driver, and on Wayland a second context for
  the window — though Vulkan is what nearly every machine uses. GL is
  now tried only when Vulkan has no GPU to offer: on an AMD laptop,
  14.5 MB and 11 threads less. And a PNG sequence was decoded on rayon's
  global pool, which kept one thread per core for the life of the app —
  32, idle, on a 16-core machine. Its decoding has a pool of its own now,
  up to 8 threads, gone when the load is done.
- **A time with a huge hour** — `"122412244:1"` in a reminder, bedtime
  or own hours, by hand or from a restored backup — crashed a debug
  build working out the minutes; a release build refused it, as both do
  now. Found by three new fuzz targets, over the readers of the files
  1.5 opens (scenes, characters, backups, thumbnails) and its small
  parsers (colours, times, dates, sound names, placeholders). Two more
  hold that a config, and a named scene saved over its file, are written
  back as they were read, what this version cannot read included
  (`config_round_trip`, `scene_save_over`); the second found a scene
  rewriting a list it does not read, before release.
- **`cargo test` wrote into the developer's own cache.** The library's
  tests load pictures from temporary directories named per run, and the
  decoded frames went to the real `~/.cache/animaengine/textures` under
  new keys each time, never read again — a dozen files a run, most of
  the 486 MB there on the maintainer's machine. Five thumbnail tests
  also left a directory each in `/tmp` every run. The tests touch
  neither now; a whole run, both feature sets, leaves nothing behind
  outside the checkout.
- **"Reset onboarding hints" brings back "What's new" too**, as it says
  it does; a tour re-armed that way starts at its beginning, not its
  last step; and the Keybindings hint says the row's Add comes before
  the keys.
- **The frame cache keeps frames at the size they are shown** — at most
  256 px a side, as every picture is cut to on loading. It kept them at
  full size and cut them again at every start: a 24-frame animation at
  1024×1024 took 96 MB of disk for 6 MB used. Cut once, said once per
  animation, where each frame was a line of the log. Old cache files
  are read again and written over once.
- **At 64 characters, adding one more says so in your language** — "At
  most 64 characters can be on screen" — rather than "entity limit
  reached", in English everywhere. Checked with 64 characters on both
  backends: memory flat, nothing logged after starting.
- **GNOME's dialog asking to allow the shortcuts had 15 seconds** before
  the app gave up on the desktop's portal. 1.5 asks for six shortcuts
  where 1.4 asked for three, so GNOME asks again on the first start; it
  is waited for ten minutes now, and the Keybindings tab says it is
  waiting for your approval meanwhile.
- **Global shortcuts on GNOME went through an X11 grab** instead of the
  desktop's portal — so Ctrl+Shift+A, H and P worked only while an X
  window had the keyboard. 1.5 starts fast enough to ask the portal for
  its shortcuts a few milliseconds before GNOME has put it in the scope
  the portal reads its id from, and was refused for having none. It says
  its id to the portal first now. Found in the journal of the app
  installed on a GNOME laptop.
- **"Follow cursor" says why it stands still on native Wayland.** A
  Wayland app learns where the pointer is only over its own window, so
  outside edit mode a character goes where the pointer last was, and
  waits; the Inspector now says so beneath the behavior. Every other
  behavior was run and watched on both backends and two monitors, and
  does what it says.
- **Two more warnings that could repeat with the frames** say a streak
  once: an extra monitor's window on the X11 path whose frames kept
  failing, and a Windows layered window whose readback kept failing. A
  config made to break every way it could logs 18 KB on starting and a
  few hundred bytes a minute after (docs/soak-testing.md).
- **A GIF cut short froze the app and filled the log.** Its decoder
  answers every frame after the cut with the same error, and the loop
  reading the frames went on past errors, logging each — a 55-byte file,
  dropped or added from the library, held the app with a warning per
  turn, for good. The frames stop at the first that fails, those before
  it kept, and one with none is said to be unreadable; animated WebPs
  share the loop. And an 8×8 GIF whose frame claimed 46003×46003 pixels
  had 8.4 GB asked for at once — the header's size is checked, a frame's
  was not: every picture is decoded within the app's limits now, 4096
  pixels a side and 256 MiB — the same GIF saved as `.png` reached the
  still-picture decoder, which allowed 512 MiB at any size. Found by a new fuzz target over
  what a dropped file's bytes decide (`content_sniff`), beside one over
  dropped folders — named pipes, links to `/dev/zero`, thousands of
  frames (`folder_drop`).
- **Duplicate failed for the demo characters** in an app started from the
  desktop's menu — "asset not found: …/assets/demo/ghost": a copy was
  loaded again from the picture's path as written, against the current
  directory. And it kept only the size and opacity. Duplicate is a copy
  and a paste now: the whole character — behavior, speech, hours, sounds,
  a Shimeji's walk and fall — beside the original.
- **Keys are named in your language** in the Keybindings tab and the
  command palette, as your keyboard labels them — Entf, Leertaste, Bild↑
  in German, Suppr, Échap in French, Spațiu in Romanian — where they were
  English everywhere beside translated modifiers (`Strg+Del`). "Bksp"
  reads "Backspace" in English. The config file keeps the English names.
- **A key pressed to record a shortcut also did its old job.** Escape
  cancelled the recording and left edit mode; `S` was recorded and saved
  the config; `Delete` would have deleted the selected character on its
  way to being recorded. While the Keybindings tab waits for a chord the
  keys are its own — a global one too: on X11, recording Ctrl+Shift+P
  paused every animation and recorded nothing. Each "Remove this binding" button names its row too,
  so the two a key bound twice shows read differently.
- **The Library tab would not open with more than 256 pictures.** Its
  thumbnails were kept one by one in the panel's shared memory, and past
  256 that memory was cleared whole — the open tab with it, so the panel
  went back to the Inspector — every frame. They are kept apart now,
  loaded only for the rows on screen, the oldest let go past the cap. In
  the same tab: a search finding nothing says so in your language
  rather than "0 / 308 assets"; each "Add to scene" is read out with its
  picture's name; a JPEG saved as `.png` gets its thumbnail; an add that
  fails says why, as a drop does; a file deleted from the library folder
  is no longer listed after the next start, nor said to be "unreachable"
  before then; and a folder typed into the Shimeji field that is no pack
  is told so at once, not walked eight levels down first.
- **A damaged picture or video said so in the decoder's words** when it
  failed past its header — "image decode error: failed to fill whole
  buffer", "MP4 header: file contains a box with a larger size than it"
  — at a drop or from the library. It says the file cannot be read as a
  picture, or played as a video, in your language.
- **Arrow keys did nothing in the time fields.** A schedule rule's hour
  and minute, a dated reminder's day, the focus timer's minutes, bedtime
  and a character's own hours ignored Up and Down, and a screen reader's
  Increment: egui steps a whole number by a quarter and rounds it back.
  They step by one. The minutes are read as spin buttons, as the hours
  were, not text entries.
- **Seven lists stayed open when a choice was made from the keyboard** or
  by a screen reader, keeping the keys: a reminder's month and sound, a
  character's "Speaks up", sound, follow target and tag partner, and the
  chosen apps. Each closes as its choice is made.
- **The Scene tab, from the keyboard:** renaming a group selects its
  name, so typing replaces it — the field kept its old cursor, and typing
  went in before the name — and Escape takes the rename back. A group
  hidden marks its characters' rows hidden, and a hidden row is read as
  "… (hidden)". A saved scene whose file was deleted meanwhile goes from
  the list without an I/O error.
- **A character in two groups filled the log**, a warning each time the
  app looked it up — several times a frame, 1631 lines in six seconds.
  The app never does this; a config written by hand or a shared scene
  can. It stays in its first group when read, said once.
- **The documentation's config reads as written.** `docs/config.md`
  showed `monitor_mode = "per_monitor"`, a bare string that never read:
  copied, the setting was set aside with a banner. It is a table,
  `{ kind = "span" }`, there now and in `docs/engine-features.md`. A test
  reads every TOML example in the README and `docs/config.md` and fails
  on a key that does not read or a value that is not kept — a misspelt
  behavior setting read silently as its default.
- **Building from source, as the README says.** On a clean Ubuntu its
  steps stopped at `alsa-sys`: `libasound2-dev` was missing, while
  `cmake`, which nothing uses, was asked for. It says now that Rust 1.88
  or newer is needed (a distribution's `rustc` is often older), how to
  check a download against `SHA256SUMS` and its attestation, that the
  Flatpak's runtime comes from Flathub, and how to install from source.
  `sudo make install` rendered the icons again, as root, into `build/`;
  they are rendered only when the SVG changes now, and without a
  release build `make install` says to make one instead of failing on a
  missing file. It names the packages for Fedora and Arch too, and only
  the four a build needs: the binary links xkbcommon and ALSA alone —
  Vulkan, OpenGL, X11 and Wayland it opens at run time — so the six
  other `-dev` packages it listed were never used. Each list was built
  from in a clean container (Ubuntu 24.04, Debian 12, Fedora 42, Arch).
  The AUR package no longer asks for `cmake`, `vulkan-headers`, `libx11`
  and `libxcb` to build — and builds again: makepkg compiles C and C++
  with GCC's LTO by default, and Rust's linker could not read the H.264
  decoder built so ("undefined symbol: WelsCreateDecoder"). It sets
  `!lto` now; `makepkg -s` in a clean Arch container built it and its
  590 tests passed.

## [1.4.0] — 2026-09-28

Screen readers can read animaEngine, on both backends — for the first
time. The documentation has said since 0.2 that they could; the bridge
it described was never connected, and no screen reader ever saw the app.
Two smaller additions: "Add file…" picks characters through the
desktop's file chooser, and the command palette runs any action.

Additive: no change to the config, the D-Bus methods, the CLI or the
file locations. The Appearance setting for screen readers keeps its
name and default; turned off, it now shows a reader an empty window.

### Added

- **Add file…** in the Scene tab opens the desktop's own file chooser
  (through the XDG portal) and adds what you pick as characters, the way
  a drop would. No dragging needed — and in the Flatpak, the way to reach
  files outside Pictures and Downloads, which a drop cannot. Without a
  portal on the session, a message says what is missing.
- **The command palette runs actions.** `Ctrl+K` now lists every action
  that has a shortcut, with the shortcut beside it, and runs the one you
  pick exactly as the shortcut would. The actions on the selected
  character are listed while one is selected. "Add file…" is there too.
- **Screen readers.** Orca and other AT-SPI screen readers can read and
  operate the settings panel, the command palette and the tour, on both
  backends, and follow the focus as Tab moves it. This is new, not a
  repaired regression: the screen-reader bridge the documentation has
  described since 0.2 was never connected, and no screen reader ever
  saw the app (R53). Icon-only buttons have names ("Exit edit mode",
  "Delete: Ghost Demo"), combo boxes and text fields are named after
  their labels, and icons are left out of what is read.

### Changed

- **Appearance → Generate AccessKit tree updates**, turned off, now
  shows a screen reader an empty window instead of doing nothing. With
  it on, the tree is built only while a screen reader is running.

### Fixed

- **Arrow keys in the command palette** moved the highlight, but Enter
  still picked the first row.
- **Keys typed into the command palette could run shortcuts** once its
  search box had lost the focus, as it does after Enter on a search that
  matched nothing: Escape then also left edit mode, and Q would have
  quit. The palette now keeps every key while it is open.
- The command palette no longer reopens filtered by the last search.
- **A list opened from a combo box** (Behavior, Easing, Theme,
  Language, the monitor pickers) stayed open when an option was chosen
  from the keyboard or by a screen reader; it closes now.
- **Escape with a list or the right-click menu open** closed it *and*
  left edit mode. It only closes the list or the menu now, on both
  backends.

## [1.3.0] — 2026-09-27

Two things that were missing for real, not only in the documentation.
Characters on a second or third monitor can now be edited — selected,
dragged, also from one screen to another — on both backends; on native
Wayland they used to be drawn and nothing more. And input methods for
Chinese, Japanese and Korean work on the native Wayland backend, which
until now had none.

Building them turned up two older defects: native Wayland could leave a
monitor uncovered when launched with another one focused, and a context
menu drawn away from the pointer closed itself.

Additive: no change to the config, the D-Bus methods, the CLI or the
file locations.

### Added

- **Input methods on native Wayland** — fcitx5, ibus and others, for
  Chinese, Japanese and Korean — through `text-input-v3`: composition
  text shows in the field and is replaced by the committed text, and the
  candidate window follows the caret. The X11 path already had them.
  On both backends the CJK font is now loaded when a composition needs
  it, instead of the text arriving as empty boxes.
- **Characters on every monitor can be edited** — selected, dragged
  (across monitors too), poked, and dropped onto — on both backends.
  The settings panel stays on the primary monitor; a right-click on
  another opens the menu at the primary's nearest edge. On native
  Wayland those characters used to be drawn but could not be touched,
  and on X11 a file dropped on another monitor was ignored.

### Fixed

- Native Wayland with several monitors: launched while a monitor other
  than the first was focused, the overlay covered one output twice and
  another not at all, so the characters there were invisible (R50).
- A context menu drawn away from the pointer closed as soon as the
  right-click that opened it was released (R51). On X11 it was also
  misplaced when the primary monitor is not at the desktop's top-left.

## [1.2.1] — 2026-09-27

A patch release: fixes found by finally checking the parts of 1.2 that
had only been tested, not run. Script sounds were verified end to end,
and doing so showed the app holding a sound device open for as long as
it ran — sometimes a raw one, behind PipeWire. The first Flatpak built
from the current code could not start on a Wayland session and had no
tray; both are fixed, and the Flatpak now asks for less. The AppImage
uses the system's libxkbcommon, and a relaunch right after Quit no
longer leaves nothing running. The metainfo gained the screenshots
Flathub requires.

No change to the config, the D-Bus methods, the CLI or the file
locations.

### Added

- The log names the audio output the app opened (channels and rate), next
  to the GPU adapter line, for bug reports about sound.

### Fixed

- The app held a sound device open from start to exit, playing silence,
  even if no character ever made a sound — which kept the sound server's
  output from suspending. The device now opens with the first sound and
  closes 30 s after the last one (R47).
- When the default audio device could not be opened, the app opened
  another output directly — on Linux, the raw hardware behind PipeWire or
  PulseAudio. It now uses the default device or stays silent, and tries
  again a minute later.
- An audio stream that broke (a headset unplugged) printed an error on
  every buffer. It is now reported once, and the next sound reopens the
  default device.
- Launching the app while a previous instance was still exiting — Quit,
  then the launcher straight away — left nothing running: the new launch
  handed off to the dying one and exited. It now waits for the old
  instance to go and starts. A running instance that does not answer
  delays a launch by at most five seconds, not the bus's 25 (R48). The
  same on Windows.
- **The Flatpak could not start on a Wayland session**: its manifest
  asked for X11 in a way that withdraws it whenever Wayland is present,
  and the overlay draws through X11 (XWayland). It now asks for X11
  alone. Its tray icon also failed to register inside the sandbox, and
  now does (R49).

### Packaging

- **The AppImage uses the system's libxkbcommon** instead of the copy
  from its Ubuntu 22.04 build base, which fell behind current keyboard
  data and printed five `xkbcommon: ERROR … dead_hamza` lines on every
  start. Both halves of the library come from the system, because they
  must match: the bundled x11 half over a newer system base crashed on
  the first window. The AppImage now needs `libxkbcommon-x11` installed —
  every desktop with Qt, GNOME or KDE has it — and says which package to
  install if it is missing, instead of the panic 0.2.1 fixed by bundling.
- The Flatpak no longer asks for access to `~/.config/animaEngine`,
  `~/.cache/animaEngine` and `~/.local/share/animaEngine`: inside the
  sandbox the app keeps those under `~/.var/app/com.animaengine.Anima/`,
  so the grants reached nothing. What remains is read-only Pictures and
  Downloads, for dropped files.
- The AppStream metainfo has screenshots — pass-through, edit mode and
  the command palette, in `screenshots/` — which Flathub requires, and a
  description that matches the app as it is now.

### Tests

- Script sounds are verified end to end on a real X server: a script's
  `play()` reaches the audio device on time, panned to the character's
  side (R/L 0.21 at the left edge, as computed). A unit test covers the
  path through rodio's mixer, which the panning tests never exercised.

## [1.2.0] — 2026-09-25

Characters can now be scripted. A behavior can be a small
[Rhai](https://rhai.rs) program from your asset library, and a script can
play sounds that come from where the character is and react to how busy
the machine is — aggregate totals only, never what is running.

The rest is fixes found the way 1.1's were, by running the overlay — and,
for X11 behaviour the test compositor cannot show, on a real X server. A
config that named only some settings was being replaced by the defaults.
The native Wayland backend gets what its feature list had long claimed:
file drops and a tray icon both work there for the first time, as does
hot-reload, and the event handling it used to duplicate from the X11 path
now runs from one shared copy, which ended the places where the two
disagreed. Shortcuts work on non-US keyboard layouts, `Ctrl+M`
no longer makes a character vanish, and a malformed MP4 can no longer
close the app. The Windows port compiles, with a tray icon and a single
instance, but has not been run on Windows yet.

Existing configs, D-Bus methods, CLI flags, accepted asset formats and XDG
paths keep working unchanged; the script behavior and `--version` are
additions, per [the stability policy](docs/stability-policy.md).

### Added

- **Scripted behaviors.** A character's motion can be a
  [Rhai](https://rhai.rs) script from your asset library instead of one of
  the five built-in behaviors, selectable from the Inspector with an
  editor for the script's own tunables. Three worked examples ship in
  [docs/examples/behaviors/](docs/examples/behaviors/); the recipe is in
  CONTRIBUTING.
  - Scripts are sandboxed and bounded: no filesystem, network or process
    access, `import` and `eval` both switched off, and hard caps on
    operations, call depth and container sizes. They run on the UI thread,
    so a runaway script is aborted and the character holds still rather
    than the overlay freezing.
  - A broken script is reported once, not once per frame, and the failure
    clears by itself when the file changes — edit and it recompiles, no
    restart.
  - Measured at ~2.3 µs per scripted entity per frame, roughly 66× a
    native behavior but under 1% of a 60 Hz frame at the 64-entity cap.
    The comparison runs in the scheduled benchmark canary.
  - `docs/threat-model.md` gains a section saying plainly that a script is
    code and a real widening of what an installed file can do.
- **Scripts can see how busy the machine is.** Two new script values,
  `cpu` and `mem`, run from 0.0 to 1.0 — so a mascot can pace faster
  while you compile and doze when you stop
  ([busy_pacing.rhai](docs/examples/behaviors/busy_pacing.rhai)).
  - Totals only, by construction: they are read from `/proc/stat` and
    `/proc/meminfo`, which hold nothing but aggregates, so there is no
    way for a script to learn *what* is running.
  - Linux only. The BSDs report zero, and scripts there see an idle
    machine rather than a wrong number.
- **Sounds, from where the character is.** A script can call
  `play("chirp.ogg")`, and the sound is panned by the character's position
  — a mascot on the left of the desktop is heard on the left
  ([chirpy.rhai](docs/examples/behaviors/chirpy.rhai)). WAV, OGG, FLAC,
  MP3 and the audio track of an MP4 all play.
  - Bounded, because a script runs sixty times a second: four sounds per
    run, eight new voices per tick across the scene, a 150 ms per-character
    cooldown, 4 MB per file and 8 MB decoded.
  - Playback only. The microphone code that the audio library ships by
    default is not compiled in.
  - The `audio` build feature is on by default and needs ALSA headers to
    build. Without it, or without a sound card, `play()` is silent rather
    than an error.
- **The asset library folder is created on first start**
  (`~/.local/share/animaengine/assets/`). Scripts and sounds are looked up
  there, and before this nothing created it, so they could not be used on
  a fresh install. A folder named by `$ANIMA_ASSETS_DIR` is still never
  created for you: a path you gave that does not exist is a mistake worth
  hearing about.
- **`--version` / `-V`** prints `anima-engine <version>` and exits. It
  used to be rejected as an unknown option.
- **Windows: a tray icon and a single instance.** The notification-area
  icon has the same menu as the Linux tray, and a second launch now hands
  off to the running overlay and raises it instead of starting another.
  Both are built on the Win32 bindings the port already links. The
  Windows port compiles and its unit tests pass under Wine, but it has
  **not yet been run on a real Windows machine**; see
  `docs/porting-windows.md`.

### Fixed

- **A config naming only some settings was replaced by the demo scene.**
  Three `[global]` keys (`always_on_top`, `transparent`,
  `playback_enabled`), the `[global]` table and the `characters` list
  were mandatory, though nothing said so. Leave one out and at the next
  launch the file was backed up and overwritten with the defaults, with
  only a log line to say why. They all default now. When a config really
  cannot be read, a banner says so and where the original was kept.
- **Dropping a file on the native Wayland overlay never worked.** The
  overlay never asked the compositor for the object that delivers drag
  events, so no drop reached it; the feature matrix called it stable. It
  works now, and lands where you release it. In pass-through, drag over
  the ⚙ corner first: from there the whole screen accepts the drop for
  the rest of that drag. A successful drop opens edit mode, as on X11,
  and the file manager is told the drop completed.
- **The native Wayland backend had no tray icon.** The tray was only ever
  started on the X11 path, although the feature matrix listed it for
  both. It now appears on native Wayland too, with the same menu.
- **Leaving edit mode from the tray, a D-Bus call or a global shortcut
  did not save** on native Wayland. The ⚙ button and the keyboard now
  save on the way out (below); this third route set the mode without
  saving, so changes stayed in memory until something else wrote them.
- **`Ctrl+M` made a character disappear.** Pinning a character to
  another monitor — with `Ctrl+M` or the Inspector's "Pin to monitor" —
  changed which screen draws it without moving it there, so it was drawn
  off the edge of that screen. It now moves onto the monitor it is pinned
  to, at the same spot relative to the corner.
- **The screen-reader setting pretended to work on native Wayland.** That
  backend has no AT-SPI bridge — egui's comes with winit, which it does
  not use — yet the Appearance checkbox was live and the docs said the
  toggle worked there. It is now disabled on that backend, with the
  reason on hover: use the X11 path (the default) with a screen reader.
  The Wayland docs also stop calling multi-monitor untested and stop
  describing Hide/Show as they worked before hiding was fixed.
- **The hover-startle hint promised mascots "settle back".** They scoot
  away and stay; six languages even said they come back. The hint now
  says what happens.
- **German, Dutch and Spanish addressed you two ways.** German mixed
  "Sie" and "du", Dutch "u" and "je", Spanish "tú" and "usted" — some
  panels one way, the next the other. Each now uses one register
  throughout, and a test keeps it that way.
- **The config reference was missing two settings**: `hover_startle` in
  `[global]`, and the `script` behavior with its `params` table.
  `docs/config.md` now documents both; the README's behavior list names
  all six.
- **Applying a preset on native Wayland kept a stale selection.** With
  *Replace*, the scene is rebuilt from the preset but the selection still
  pointed at the old index — so the Inspector showed, and `Delete` would
  remove, a character you had never selected. The winit backend always
  cleared it.
- **"Loaded preset" was English in every language** on the winit backend.
- **Duplicating with `D` on the winit backend gave no confirmation,**
  while the context menu's Duplicate did.
- **A dead hot-reload worker went unmentioned on native Wayland.** The
  winit backend raises a banner saying edits to `config.toml` will not
  apply until restart; the Wayland loop only wrote a log line, so a saved
  edit simply never took.
- **Hot-reload messages were English in every language,** on both
  backends. A test now fails if any toast is built from untranslated text.
- **Shimeji import on native Wayland froze the overlay** while it copied
  the pack's sprites, and put every character at the same fixed corner.
  It now runs off the UI thread as on X11, and a pack folder can be
  dropped onto the Wayland overlay too, which it used to refuse.
- **The docs named directories that do not exist.** The README, the
  stability policy and most of the docs gave the config and cache
  directories as `~/.config/animaEngine/` and `~/.cache/animaEngine/`.
  On Linux they are lower-case — `~/.config/animaengine/config.toml` —
  and always have been; a config edited at the documented path was never
  read. The docs now give the real paths, and the perf overlay's export
  hint shows the actual directory instead of spelling one out.
- **German showed one shortcut under two names.** The what's-new panel
  said `Strg+K` while every other German string, and the app's own
  shortcut display, said `Ctrl+K`. The app now names modifiers the way
  the language's keyboards print them, so German reads `Strg+K`
  everywhere — the Keybindings tab, the tips and the palette alike.
  `config.toml` keeps the English names in every language, and a
  hand-written `Strg+K` there is accepted and saved back as `Ctrl+K`.
  The other languages keep `Ctrl`/`Shift` until a native speaker
  confirms their convention.
- **The welcome tip pointed at tabs that do not exist** in German,
  Italian, Japanese and Dutch. It told you settings live in five named
  tabs and then named five things two of which were labelled differently
  on screen — German sent you to "Tastenkürzel" and "Inspector" for tabs
  reading "Kurzbefehle" and "Inspektor". Each locale's tip now uses that
  locale's own tab labels.
- **A file dropped on X11 landed at the wrong place.** The character
  appeared wherever the cursor had last been seen over the overlay rather
  than where the file was released — during a drag the pointer is grabbed
  by the source, so the overlay sees no cursor movement at all, and winit
  does not pass the drop position on. The X server is now asked
  directly; confirmed on a real X server.
- **Shortcuts work on non-US keyboard layouts.** The key tables assumed
  a US layout: `Shift`+a digit or `Shift`+`[` could not be recorded at
  all, and on AZERTY — where the 1 key types `&` without Shift — the
  number row either would not record or recorded a shortcut that then
  never fired. A key now means its
  position on the number row, and elsewhere what is printed on it when
  the app knows that name, falling back to its position when it does not
  (`²`, `$`, dead keys, Cyrillic letters). So on AZERTY `Ctrl`+`&` is
  `Ctrl+1` and `Ctrl`+`A` is the key labelled A; on a German keyboard `+`
  is `+`. Recording and firing use the same rule on both backends, so a
  shortcut always fires from the key it was recorded on. Nothing changes
  on a US layout, and saved bindings keep their meaning. Checked on
  AZERTY and German layouts, on both backends.
- **Some messages showed `{$path}` instead of a path.** The Inspector's
  script-path hint and both Shimeji "no asset library" errors printed the
  placeholder rather than filling it in, as did one of the two import
  failure toasts. All of them now name the directory the app is really
  using, and a test fails the build if another message is ever rendered
  without the value it declares.
- **Japanese was unreadable in the language picker.** Every language is
  listed under its own name, and the font that draws `日本語` was loaded
  only once Japanese was already selected — so the one entry a Japanese
  reader needs to find was a row of empty boxes. The font now loads while
  the picker is open; nobody who never opens it pays for it.
- **The Library tab named the wrong folder.** Its empty state told you to
  drop files into `~/.local/share/animaEngine/assets/`, but the directory
  the app actually reads is lower-case `animaengine` — so following the
  instruction created a second folder next to the real one and the tab
  stayed empty. It also ignored `XDG_DATA_HOME` and `ANIMA_ASSETS_DIR`,
  including for the "Copy path to clipboard" button. Both now show the
  path the app is really using. The docs carried the same wrong spelling
  and are corrected.
- **The ✕ next to a shortcut could remove a different one.** In the
  Keybindings tab a chord and its ✕ were separate widgets, so a narrow
  column could wrap them apart and leave the ✕ sitting above the next
  chord — including in the default configuration, in the first rows of the
  tab. Each chord is now one chip you click to remove, which is also what
  the onboarding tip has always said to do.
- **Leaving edit mode with the keyboard discarded your changes** on
  native Wayland. Moving a character, rebinding a shortcut, changing
  opacity — anything done in edit mode and then dismissed with
  `Ctrl+Shift+A` or `Escape` stayed in memory only, while leaving via the
  ⚙ button saved normally. Nothing was lost when you quit, but a crash in
  between took it all; and because an unsaved scene deliberately blocks
  hot-reload, such a session also stopped noticing edits to `config.toml`.
- **`Ctrl+Shift+`` `` had never opened the perf overlay** — on either
  backend, since the shortcut was introduced. Holding Shift changes the
  key's identity before the app sees it (`~` rather than `` ` ``), and only
  the unshifted form was recognised, so the press was discarded before it
  could become a shortcut. The same hole silently swallowed any
  Shift+punctuation chord you tried to record in the Keybindings tab.
- **The perf overlay now works on native Wayland.** That loop had no frame
  sampler at all, so the overlay could not be shown there even once the
  shortcut reached it.
- **Hot-reload now works on native Wayland.** Editing `config.toml` while
  the overlay ran did nothing at all on that backend, although the README
  listed the feature and its parity table called it stable on both. The
  watcher moved to a shared module instead of being copied a third time.
  The parity table's perf-overlay row was wrong the same way and is now
  corrected rather than implemented — that loop has no frame sampler.
- **A malformed MP4 could close the app.** The container parser divides
  and subtracts using numbers taken straight from the file without
  checking them, so a 2.3 KB MP4 declaring zero samples per chunk panicked
  mid-load — and loading runs on the UI thread, so that was the whole
  overlay going down on a file you merely dropped on it. Four such values
  are now refused with an error instead.
- **A small sound file could decode into an enormous one.** Only the file
  was size-capped, and audio compresses: a 43 KB FLAC decodes to about
  50 MB, and silence compresses far better than that, so a file inside the
  4 MB limit could expand into gigabytes before anything objected. The
  decode now stops at 8 MB and reports the sound as unplayable. A sound
  larger than the whole cache budget also used to be cached anyway, after
  evicting everything else to make room it then exceeded.
- **Repeated sounds no longer copy themselves.** Every play duplicated the
  entire decoded sound for the mixer, and the eight-per-tick limit caps
  how many sounds *start*, not how many are still playing — so a script
  triggering that limit every frame stacked full-size copies. Playing now
  shares one buffer.
- **A hot-reload could discard edits you made while it was loading.** The
  reload refused to *start* while you had unsaved changes but applied its
  result unconditionally when it finished, and rebuilding a scene from
  disk is not instant. It now re-checks on arrival and keeps your work,
  saying so.
- **Two threads writing the same file could interleave.** The atomic-write
  temp was named after the path and the process id, which does not
  separate two threads of one process; both derived the same temp name and
  overwrote each other, and the loser's rename published a half-written
  file. Temps are now unique per write.
- **Every Ctrl shortcut you rebound was saved as an unpressable chord.**
  The Keybindings tab captured chords through a converter that read egui's
  `command` modifier as Super — but off macOS `command` is an alias for
  `ctrl`, so rebinding an action to any Ctrl chord recorded, displayed and
  persisted `Ctrl+Super+X`, which cannot be typed on Linux. The binding was
  dead from the moment it was saved. Existing configs are deliberately not
  rewritten (a hand-written Super chord is legitimate and does work on
  X11); anything rebound to a Ctrl chord before this needs rebinding once.
  On native Wayland the same bug also killed the *built-in* Ctrl chords —
  Ctrl+M and Ctrl+Shift+A did nothing there.
- **Typing into any text field also fired the matching global shortcut**
  on native Wayland. Typing `vi` into the command palette searched for
  "vi" *and* turned the selected character invisible and dumped its info;
  the keybinding capture widget had the same problem while it was supposed
  to be reading a chord. The loop now consults the shortcut table only
  when egui is not collecting text, which is what the X11 path has always
  done implicitly.
- **Quit, save, delete and duplicate did nothing on native Wayland.**
  `Q`, `S`, `Del`/`Bksp` and `D` were all inert on that backend — while
  the overlay's own help screen, which works there, listed every one of
  them. Delete and duplicate now go through the same handler the
  right-click menu uses, so the keyboard and the menu cannot drift apart.
  The perf-overlay shortcut is still not available on native Wayland;
  that loop has no frame sampler, and wiring one is a separate change.
- **Centre-on-screen and cycle-monitor did nothing on native Wayland.**
  Both looked window-bound and had been left behind with the X11-only
  actions; centring needs a rectangle rather than a window, and cycling
  needs the monitor list, both of which that backend already has. Six
  actions remain genuinely per-backend.
- `CONTRIBUTING.md` still described the 0.9→1.0 feature freeze as active,
  months after 1.0 and 1.1 shipped, so a contributor reading it would have
  concluded features were still blocked.

### Changed

- **Packages now need ALSA**, for script sounds: the AUR package depends
  on `alsa-lib`, and the `.deb` picks up `libasound2` automatically.
  Building with `--no-default-features --features video` leaves audio out
  and drops the dependency.
- **The Flatpak asks for the PulseAudio socket**, without which it cannot
  make a sound. That socket also carries recording — Flatpak has no
  playback-only permission — so what stands between the app and your
  microphone is that no capture code is compiled in, not the sandbox. See
  `docs/threat-model.md`.
- Accepted RUSTSEC-2026-0249 (`smartstring` unmaintained), which arrives
  transitively with the script engine. Unlike the other accepted
  advisories this one is reachable, so the rationale is recorded
  separately in `.github/workflows/ci.yml`: unmaintained is not
  vulnerable, and script strings are capped inside a sandbox with no I/O.
- The context menu, the Library's "Add to scene" and the command palette
  are now applied by one shared module instead of a copy per backend —
  the drift above is what the copies had produced. About 170 lines fewer.
- Config hot-reload runs on one watcher for both backends, where the
  winit path used to keep its own.
- File drops and Shimeji imports go through that same shared module.
- CI now compiles the Windows and FreeBSD ports on every push — with and
  without audio, lint-clean, docs included. Neither was built anywhere
  before, so a Linux-only change could break them unnoticed.
- The tray menu is defined once, and both platforms' trays render it.

## [1.1.0] — 2026-09-08

The first release after 1.0, and the first one shaped by actually *running*
the application rather than only reading it. A harness that drives the
overlay through a headless compositor — virtual pointer, virtual keyboard,
screenshots — found eighteen defects the test suite could not see, several
of which made whole features unreachable. Those fixes are the bulk of this
release; two new interactions and a build-size option come with them.

Config, D-Bus, CLI flags, accepted asset formats and XDG paths are
unchanged, per [the stability policy](docs/stability-policy.md).

### Added

- **Poke** — tapping a mascot in edit mode (a press and release that
  doesn't move) makes it react, instead of being swallowed as a
  zero-distance drag.
- **Hover-startle** — mascots recoil from an approaching cursor, with an
  Appearance toggle to turn it off, translated in all ten locales.
- **Entity selection and drag on the native Wayland backend.** Previously
  left-click selected nothing there and `DragController` was never
  constructed at all, so dragging a character — the core interaction of a
  desktop-pet overlay — simply did not exist on that path. Its module doc
  claimed otherwise by omission; the limitations list has been corrected.
- **Optional `video` feature.** Building without it compiles OpenH264 out
  entirely, for packagers who don't want the codec.
- **An i18n guard that catches unused keys.**
  `every_en_key_is_referenced_in_the_source` asserts every English message
  is actually asked for by the code. The existing parity test proved
  translations *existed*; nothing proved the app used them.
- **A contrast guard for the ordinary palettes.** `theme.rs` asserted WCAG
  ratios only for the two high-contrast themes, so nothing covered the
  default Dark and Light.

### Fixed

Interaction and UI:

- **Ctrl+K, and every other modifier chord, was dead on native Wayland.**
  `RawInput` was built with a hardcoded `modifiers: Modifiers::default()`,
  leaving `input.modifiers` permanently all-false. The command palette
  never opened; egui's own text-editing chords (Ctrl+A/C/V/X/Z,
  shift-selection) were inert in **every text field**; and the keybindings
  tab, which reads the same field when capturing a chord, recorded
  "Ctrl+Shift+X" as a bare "X".
- **The context menu closed on the release of the click that opened it,**
  making six entity actions reachable only while the button was held down.
- **Keybinding rows painted over each other.** The "+ Add" button of any
  action with two chords was completely covered — invisible and
  unclickable — in every locale.
- **Clicking blank space in the settings panel cleared the selection,** so
  the panel discarded the entity whose Inspector you were reading.
- **Ten complete locales still showed English.** The whole behaviour picker
  and several other controls drew hardcoded strings while their
  translations sat unused in all ten `.ftl` files.
- **Inactive tab icons failed contrast in the Light theme** (2.11:1 against
  a 3:1 requirement). The tab bar is icon-only, so the glyph is the
  control's entire label.
- Arrow glyphs (`→`, `↑↓`) rendered as missing-glyph boxes in proportional
  text; hint banners clipped their text under the close button; the
  keybindings grid broke words mid-token; the what's-new panel silently
  dictated the width of the whole sidebar and greeted 1.0 users with "What's
  new in 0.4"; window-awareness stayed clickable on backends that cannot
  serve it.

Native Wayland and X11:

- `HideOverlay` did not hide the overlay; the scene wasn't synced into the
  config before saving; the event wait was unbounded, so the loop could
  stall on a quiet compositor; the input region ignored UI scale and
  resize; soak metrics were silently a no-op on this backend.
- Two wgpu/Wayland lifetime bugs: the surface could outlive its
  `wl_surface` on a constructor error, and was dropped after its handles.
- X11 sized its input region in points rather than physical pixels, left
  the window-awareness poll unbounded, and leaked on input-shape failure.

Correctness and robustness:

- Entities were clamped to the primary window rather than the covered
  desktop; the primary window ignored the monitor its own plan named; only
  the primary surface was hidden on hide.
- Hardening across the untrusted-input surfaces: bounded reads for config,
  crash reports, Shimeji packs and the asset scanner; rejection of
  symlinks, FIFOs and other non-regular files; `O_NOFOLLOW` on
  `actions.xml`; config and crash files written `0600`; paths redacted from
  warn/error logs; the decode cache keyed on the full descriptor; retained
  animation frames capped; the H.264 `avcC` length-prefix width honoured.
- Exit now runs through a single saving shutdown path; a failed save keeps
  the config dirty so the retry survives; egui and per-monitor surfaces are
  rebuilt on device recovery; flooding D-Bus commands are shed instead of
  growing the event queue; entity ids can no longer collide; the alpha
  hit-test mirrors correctly for left-facing sprites.

Build and tests:

- **`cargo test` deleted and rewrote 34 committed files.** The demo
  generation test pointed the process at the repository, `remove_dir_all`'d
  `assets/demo`, and regenerated it in place — leaving the working tree
  dirty with a diff no review would catch (binary, one pixel, identical
  size), and destroying the shipped assets outright if a generator panicked
  midway. It now works in a scratch directory.
- Line endings normalised to LF and pinned with `.gitattributes`; the stale
  fuzz lockfile refreshed; GitHub Actions and the `actionlint` installer
  pinned by commit SHA and content hash; the release pipeline split into an
  unprivileged build and a separate attest/publish job.

### Changed

- **Cross-platform groundwork.** An `OverlayPlatform` trait now fronts the
  window layer, the Linux/BSD overlay dependencies are target-gated under
  `cfg(unix)`, and the X11 backend is enabled on the BSDs rather than Linux
  alone. A Windows backend skeleton (`WinOverlay`, DX12 in the wgpu mask,
  a layered-window present path) is included but **is not supported and has
  never been built or run on Windows** — it cannot be meaningfully
  cross-compiled from Linux, and no CI job covers it. Treat it as
  scaffolding for the port, not as Windows support.
- Internal consolidation: one keyboard dispatch shared by both window
  branches, one delete path, one X11 input-shape builder, one animation
  frame collector shared by GIF and WebP.

### Notes

- Nine of the ten locales are machine-translated for the strings added here
  and in 1.0.0, and still want a native-speaker pass.
- `docs/runtime-findings.md` records all eighteen runtime findings, how the
  headless harness reproduces them, and the two traps that make driving a
  Wayland compositor harder than it looks. One entry is a **retraction** of
  a defect that turned out to be a measurement error, kept so the mistake
  isn't repeated.

## [1.0.0] — 2026-08-18

The 1.0 stable release. The culmination of the rc1 → rc3 bake — see those
sections below for the full hardening history (single-instance handshake,
config / hot-reload durability, Shimeji import, thumbnail containment,
supply-chain, glibc reach). rc3 ran as a public prerelease for ~12 days
with no regressions. Net changes since rc3:

### Security

- Bumped two transitive deps off freshly-published advisories that the
  weekly audit canary flagged: `webbrowser` 1.2.1 → 1.2.4
  (RUSTSEC-2026-0257, Unix `BROWSER` argument injection) and
  `event-listener` 5.4.1 → 5.4.2 (RUSTSEC-2026-0221, unsound `!Send`
  across threads). Both arrive via egui-winit / accesskit; both are real
  fixes, not new ignores.

### Changed

- The weekly `cargo audit` / `cargo deny` canary no longer fails the
  build red when a new advisory is published against an unchanged
  lockfile — it emits a warning annotation instead. On push / PR the
  audit stays a hard gate. Stops the "CI red every Monday" alert fatigue.

## [1.0.0-rc3] — 2026-07-14

Second bake wave, prompted by an external security/robustness audit of
the rc2 tree. Five real issues, all fixed here; no feature changes. The
memory soak stayed flat and the finding that the published artifacts are
sound still holds — this round is hardening, not a rewrite.

### Security

- **Active dependency advisories patched.** quick-xml 0.37 → 0.41
  (RUSTSEC-2026-0194 quadratic attribute scan, -0195 unbounded
  `NsReader`) — this is the direct dependency that parses untrusted
  Shimeji pack XML, so the only attacker-reachable path is now on a
  fixed release. crossbeam-epoch → 0.9.20 (RUSTSEC-2026-0204). Two
  transitive quick-xml copies that take no untrusted input (a build-time
  proc-macro; accesskit's own introspection XML) can't be bumped without
  upstream and carry documented, reachability-justified ignores, now
  mirrored between the `cargo audit` job and `deny.toml`.
- **Shimeji symlink guard actually works.** The pack stat-walk used
  `DirEntry::metadata()`, which follows symlinks, so its `is_symlink()`
  check never fired — a link inside a pack was silently followed out of
  the tree. Switched to `DirEntry::file_type()`. (The sprite copy path
  was already contained by canonicalisation.)
- **Thumbnail write path is contained.** A hand-edited `library.toml`
  could carry an asset id like `../../x`, and the thumbnail written to
  `<id>.png` would escape the cache directory. Ids are now restricted to
  a safe filename component. The decoder also gained the scene loader's
  `MAX_IMAGE_DIM` gate so a small file declaring huge dimensions can't
  OOM the thumbnail thread.

### Fixed

- **A malformed config `version` can no longer panic the loader.**
  `version = 4294967296` wrapped to 0 through an `as u32` cast and hit
  an `unreachable!` during migration. Bounded conversion now sends it —
  along with negatives and zero — down the documented "treat as current,
  skip migration" path.
- **A future config schema is loaded read-only, never downgraded.** A
  config written by a newer build is no longer re-stamped to the current
  version (which would drop fields it doesn't model on the next save);
  the file is left untouched.
- **Hot-reload never rewrites your config.** It previously called the
  startup loader, which backs up and writes defaults over an
  unparseable file — so a mid-save read or a typo could replace the
  running scene with defaults. Hot-reload now uses a read-only load; on
  failure it keeps the current scene and surfaces a notice.

## [1.0.0-rc2] — 2026-07-02

Release-candidate bake fixes. A post-rc1 audit of the shipped product —
live error-path probes, a memory soak (verdict: flat), and verification
of the published artifacts themselves — surfaced four real defects, all
fixed here. No feature changes.

### Fixed

- **Single-instance handshake was broken** (the most serious one).
  Launching the app while it was already running started a full
  duplicate overlay — two tray icons, two config writers — instead of
  raising the first instance. zbus 5 reports an already-taken bus name
  as `Err(NameTaken)` rather than the `Ok(Exists)` reply the handshake
  matched on, so the "already running" branch was unreachable. A second
  launch now hands off in ~0.1s and the running instance raises, as the
  stability policy's `Activate` contract promises.
- **Corrupted config no longer destroys the user's file.** A
  `config.toml` that exists but fails to parse (a hand-edit typo) used
  to be silently overwritten by defaults — losing the whole scene. The
  unreadable original is now copied to `config.toml.bak-corrupt` first.
- **Unknown CLI flags are rejected.** A typo like `--recovr` silently
  launched the overlay instead of erroring; flag-shaped arguments
  outside `-h/--help` / `-r/--recover` now print an error plus help and
  exit 2.
- **`sha256sum -c` works against published releases.** GitHub renames
  `~` to `.` in uploaded asset filenames, so the rc1 SHA256SUMS listed
  a `.deb` name that didn't match the published asset (content was
  identical). Release artifacts are renamed to GitHub-safe names before
  checksumming, starting with this tag.
- Corrected a stale doc comment claiming `build_wgpu_surface` leaks
  handle memory (it doesn't; verified as part of the memory audit —
  9-minute 16-entity soak, steady-state RSS slope 0.28 KiB/min, flat).

## [1.0.0-rc1] — 2026-06-29

First 1.0 release candidate. The X11 and native-Wayland paths are
brought level, the overlay is hardened on GNOME/XWayland (the hardest
mainstream target), and the settings panel is modernised — alongside a
batch of correctness, security, and docs fixes found by building and
running from source on Kali, Fedora, Arch, and Alpine. See
[docs/stability-policy.md](docs/stability-policy.md) for what the 1.x
line guarantees.

### Added

- **Native Wayland feature parity.** On `ANIMA_USE_WAYLAND_NATIVE=1`
  (wlroots compositors), the asset library, the right-click context
  menu, and `MonitorMode::PerMonitor` multi-monitor distribution (one
  sprite-only layer surface per `wl_output`) now all work, matching the
  X11 path. Exercised against a real headless `sway` including output
  hotplug.
- **`FollowCursor` in pass-through mode (X11).** The behavior now tracks
  the global pointer via `XQueryPointer` even when the overlay is
  click-through, not only in edit mode.

### Changed

- **Settings panel redesign.** An icon-only segmented tab bar — active
  tab named as the page title — replaces the cramped icon+text tabs, and
  the panel is now frosted/semi-transparent so the desktop reads through
  behind it.

### Fixed

- **Overlay sized in physical pixels.** On fractional / HiDPI scaling the
  window came out oversized and pushed the ⚙ toggle button off-screen; it
  now matches the monitor exactly. (Matches the per-monitor windows,
  which were already correct.)
- **Always-on-top + click-through on GNOME/XWayland.** Mutter dropped
  `_NET_WM_STATE_ABOVE` on focus changes (sprites sank behind the focused
  window) and could reset the click-through region; the overlay now
  re-asserts on every focus/occlusion change and self-heals the
  click-through shape, so characters stay on top without ever grabbing
  every click.
- **Native-Wayland multi-monitor robustness.** Fixed a
  configure-before-first-commit crash when an output is added, the
  output-hotplug teardown path, entity/cursor coordinate translation
  across outputs, and `wgpu::Surface` vs `wl_surface` drop ordering.
- **Crash safety.** Crash snapshots are written atomically and validated
  before recovery; stale entity indices use `get`/`get_mut` instead of
  panicking; a failed D-Bus activation thread spawn degrades instead of
  aborting startup.
- **Security.** Patched `memmap2` for RUSTSEC-2026-0186 (the fixable
  instance; the pinned 0.8.0 transitive is a documented soundness-only
  ignore).
- **Performance.** Stopped cloning each entity's id `String` per quad,
  every frame, in the render hot path.
- **Docs & build.** Corrected the D-Bus interface name in the stability
  policy; added the missing `pkg-config` / `libxkbcommon-x11-dev` apt
  deps and the Alpine/musl `RUSTFLAGS="-C target-feature=-crt-static"`
  build note; fixed several stale comments and startup log messages.

## [0.9.0] — 2026-06-20

Stability freeze (Faza W) — prove the 1.0 contract before promising it.
Feature work stopped; this release is measurement, hardening, and
paperwork: config schema migration, a memory-soak harness and leak
audit, the perf HUD's GPU block, expanded fuzzing, a full docs-vs-code
reality audit, a complete cross-locale audit, the published freeze
rules, and a 1.0-grade re-audit of the whole tree.

### Added

- **Locale placeholder-parity test (W.6)** — a new i18n guard,
  `every_locale_matches_en_placeholder_args`, asserts every locale
  interpolates exactly the same `{ $var }` arguments per key as
  English, so a translator dropping or renaming a placeholder fails CI
  instead of shipping a string that renders broken at runtime.
- **Fuzz expansion (W.4)** — three new cargo-fuzz targets over the
  hand-written parsers closest to untrusted bytes: the on-disk cache
  codec (`deserialize_frames`), the MP4 NALU length-prefix walk
  (`avcc_to_annex_b`), and the Shimeji `actions.xml` reader. Committed
  seed inputs and a schedule-only nightly CI job that runs all six
  targets. `docs/fuzzing.md` updated.
- **Perf HUD GPU block (W.3)** — the perf overlay (Ctrl+Shift+\`) now
  shows a VRAM estimate (decoded asset bytes + GPU texture-cache
  bytes), the live texture count and uploads-per-frame, and draw
  calls per frame — the same memory the soak harness regresses, live.
  GPU pass-time via `TIMESTAMP_QUERY` is feature-detected and logged
  at startup; the timed readback is deferred pending an adapter that
  exposes it (CI's software renderer doesn't).
- **Bounded on-disk decode cache (W.2)** — the content-addressed
  texture cache orphaned a `.bin` file whenever an asset's mtime or
  size changed, and nothing reclaimed them, so a long-lived install
  with edited assets grew the cache dir without bound.
  `cache::sweep` (run once at startup, off-thread) now evicts
  oldest-first once the directory exceeds 1 GiB. The W.2 leak audit
  (docs/soak-testing.md) found every memory-side suspect already
  bounded; this was the only real growth.
- **Memory soak harness (W.1)** — `scripts/soak.sh` runs a 16-entity
  synthetic scene under Xvfb and least-squares-regresses RSS against
  time to catch slow leaks, emitting a `build/soak-report-<date>.md`
  verdict (FLAT/DRIFT) and exiting non-zero on drift so CI can gate.
  The metrics come from a new env-gated `soak` module
  (`ANIMA_SOAK_METRICS` → a CSV of RSS / decoded bytes / texture
  count / frame p95; off and zero-cost otherwise). A 10-minute
  variant runs nightly in CI; `docs/soak-testing.md` gains the 7-day
  real-session protocol.
- **Config schema versioning (W.0)** — a top-level `version` key
  records the config generation; pre-0.9 files (no key) are schema v1
  and migrate on load, with the original copied to
  `config.toml.bak-v<n>` *before* any migration touches it. A
  malformed version is treated as current rather than risking the
  wrong migration. Unknown `[section]` tables (e.g. from a newer
  build) survive a load → save round-trip instead of being dropped.
  v1→v2 is an identity migration — every config change so far was
  additive — but the chain, backup and forward-compat are in place
  and tested for the first non-additive change.

### Fixed

- **GlobalShortcuts portal request now times out** — `portal_request`
  awaited the portal's `Response` signal with no deadline, so a portal
  that accepted the call but never replied (a buggy/hung backend) would
  block the hotkey thread forever and the fallback would never fire. The
  wait is now raced against a 15 s timer. Raised by external audit.
- **X11 frame extents clamped** — `_NET_FRAME_EXTENTS` is writable by any
  X11 client; an absurd value (`u32::MAX`) would have blown the
  window-awareness platform rect (and the physics that rides on it) up to
  nonsensical sizes. Clamped to a sane maximum. Raised by external audit.
- **Cache file stat-guarded before reading** — `cache::try_load` read
  the whole cache file into memory with `fs::read` *before* the
  deserializer's caps applied, so a corrupt or planted oversized file
  could OOM the process before validation. It now stats the file first
  and refuses (and removes) anything larger than a valid cache could
  possibly be. Raised by external audit.
- **Config scalars sanitized against NaN / Inf** — TOML floats accept
  `nan` and `inf` literally, so a hand-edited `config.toml` could put a
  non-finite `scale` / `opacity` / `fps` / `x` / `y` straight into the
  renderer's transform matrices, where the GPU chokes on it. Loaded
  configs are now coerced to finite, in-range values (out-of-range
  scale/opacity/fps clamp; non-finite positions reset). Raised by
  external audit.
- **Aggregate decode budget enforced at startup** — the
  `ANIMA_MEMORY_BUDGET_MB` cap was checked on runtime entity adds but
  *not* on the config-load path, so a hand-edited `config.toml` with many
  large assets (or many per-state animation sets) could decode up to the
  per-asset-cap × `MAX_ENTITIES` worst case the budget exists to bound.
  `Scene::from_config` now accumulates decoded bytes and falls back to a
  placeholder for any entity that would exceed the budget. Raised by
  external audit.
- **Single-instance "raise window" handoff** — the D-Bus proxy was
  built with the bus name (`com.animaengine.Anima`) in the *interface*
  slot, but the service exports interface `org.animaengine.Anima`, so a
  second launch's `Activate` call hit a non-existent interface and
  silently failed (single-instance enforcement still worked; raising the
  existing window didn't). Split out `INTERFACE_NAME` and pinned both
  with a regression test. Raised by external audit.
- **Flatpak sandbox scoped off `$HOME`** — the manifest granted
  `--filesystem=home:ro`, exposing `~/.ssh`, GPG keys, and browser
  profiles read-only to the whole app, so any decoder exploit (the
  accepted openh264-C residual, or `image`) could exfiltrate them.
  Replaced with the app's own asset library (`xdg-data/animaEngine`,
  read+write — which also *fixes* Shimeji import, silently broken by
  the read-only home) plus `xdg-pictures` / `xdg-download` read-only for
  drag-drop and config asset paths. Arbitrary locations now go through
  the library (or a file-chooser portal, post-1.0). `.deb` / AppImage
  installs are unaffected. Raised by external audit.
- **XWayland fractional-scaling click-through, surfaced not silent** —
  under XWayland (default on GNOME/KDE Wayland) a fractional (125 %,
  150 %) or mixed-DPI multi-monitor scale desyncs the `XShape`
  click-through region from the painted overlay — an inherent XWayland
  limitation an X11 client can't correct. The app now detects this at
  startup and logs a clear warning (instead of leaving misaligned clicks
  a mystery), and `docs/wayland.md` documents it with the workarounds
  (native X11 session, or a uniform 100 %/200 % scale).
- **GPU surface-loss recovery** — the render loop now handles a lost
  surface intentionally instead of reconfiguring forever. `Lost` /
  `Outdated` reconfigure in place (the transient case: resize, occlusion,
  the first frames after suspend); a loss that persists past a threshold
  (driver reset, GPU hot-unplug, device lost across S3 resume) rebuilds
  the whole renderer from the retained window — the same path as startup,
  re-uploading textures — and, if even that fails, exits cleanly so the
  session restarts us rather than spinning on a dead device. No panic
  path existed before (the match was exhaustive) but a true device loss
  had no recovery; flagged by two external audits. Escalation policy
  unit-tested; rebuild path validated by reusing the tested init.
- **Forward-compat with the upcoming rustc float-literal change** — 19
  `egui::Stroke::new(<width>, …)` call sites passed an un-suffixed float
  literal that relied on the `f64 → f32` inference fallback being
  removed in a future release (rust#154024). Annotated each as `f32`.
  No behaviour change on stable; the weekly beta-toolchain canary
  caught it before it became a hard error.
- **Soak harness false-positive DRIFT** — a cold start legitimately
  steps RSS once (cache fill + first decode/upload of every entity),
  then plateaus; the single-line least-squares fit reported that
  one-time step as a ~2.4 MiB/min "leak". The regression now fits the
  **steady-state** (post-warmup) samples only — `SOAK_WARMUP_FRAC`,
  default 0.5 — so a true ongoing leak is still caught but a bounded
  warmup is not. Validated against the failing run's own CSV (DRIFT →
  FLAT, steady-state slope 0.00). No app memory regression existed.
- **Weston smoke canary environment** — the headless-Weston job
  asserted a "native Wayland toplevel" fallback the app doesn't have:
  with no wlr-layer-shell it takes the X11/XWayland route, which needs
  an X server the job never provided, so it always failed on "no X
  server". The job now stands up XWayland (via Xvfb) alongside Weston —
  matching a real GNOME/KDE Wayland desktop — so the genuine
  probe → no-layer-shell → X11 fallback chain runs to completion.
- **Six corrupted UI translations (W.6)** — a duplicated-suffix
  artifact from an earlier translation batch left six labels mistyped:
  Spanish `Imagenn`→`Imagen`; Italian `Linearee`→`Lineare`,
  `Verticalee`→`Verticale`, `Recentii`→`Recenti`; Brazilian Portuguese
  `Imagemm`→`Imagem`, `Recenteses`→`Recentes`. Found by the W.6
  cross-locale sweep (194 keys × 10 locales), which otherwise came back
  clean on both key and placeholder parity.

### Documentation

- **`wayland::mod` doc no longer claims "in progress"** — the module
  header still listed the layer surface, event translation, click-through
  and app integration as `⏳`, contradicting the shipped E-phase code (and
  the threat-model / README already corrected). Rewritten to reflect the
  wired, at-parity native backend. Raised by external audit.
- **Stability freeze declared (W.7)** — `CONTRIBUTING.md` gains a
  "Stability freeze (0.9 → 1.0)" section: feature work is closed until
  1.0, and only crash / data-loss / regression / security / doc-error /
  translation fixes land; exceptions need an issue and an explicit
  in-scope decision before the PR; fixes branch off `main`. Stale facts
  in the file fixed along the way (CI runs on Ubuntu 24.04; module
  paths `app.rs`→`app/`, `panels.rs`→`panels/`; dropped the brittle
  hardcoded test count).
- **Full locale audit (W.6)** — `docs/locale-audit/README.md` status
  table corrected from the stale "partial; placeholder English" to the
  verified full-coverage reality; `i18n-pipeline.md` gains the
  placeholder-parity test in its workflow and an honest RTL-status
  section (no RTL locale ships; adding one is gated on egui bidi
  shaping and Fluent isolation, not just a new `.ftl`).
- **Docs reality audit (W.5)** — every `docs/*.md` diffed against the
  code it describes. `config.md` now documents *every* config field —
  the previously-undocumented `theme`, `locale`, `monitor_mode`,
  `accesskit_enabled`, `hotkey_backend`, per-character `monitor` /
  `easing`, the per-state `[characters.animations.*]` sets, and the
  `[[windows]]`, `[[groups]]`, `[keybindings.map]` and `version`
  sections — plus the `bounce` behavior and the `ANIMA_ASSETS_DIR` /
  `ANIMA_MEMORY_BUDGET_MB` / soak env vars. `architecture.md` diagrams
  reconciled with the current tree (module splits `app.rs`→`app/`,
  `keybindings.rs`→`keybindings/`, `panels.rs`→`panels/`,
  `layer_window.rs`→`layer_window/`; `Bounce` added to the behavior
  map; Action count 27→28). `threat-model.md` corrected three stale
  claims now contradicted by shipped code: the AccessKit bridge is a
  live `accesskit_enabled` flag (not a "future" one), global hotkeys
  are user-rebindable with a selectable backend (not hardcoded), and
  release artefacts now carry Sigstore build-provenance attestations +
  embedded SBOMs. `engine-features.md` marks the never-shipped
  `Spinner`/`Reactive` behaviors as dropped from 1.0 scope and the
  perf overlay as shipped. Stale rustdoc on `group.rs` (claiming the
  renderer ignored group offset/scale) corrected.

## [0.8.0] — 2026-06-13

UI/UX polish (Faza V) — the dedicated polish phase promised since 0.2 —
plus the infrastructure and one feature that rode the same cycle. The
polish work started from a heuristic UX audit (`docs/ux-audit-0.8.md`)
whose fix list became the release scope: reduced-motion, a first-run
tour, inspector units, keyboard-navigable command palette, high-
contrast-aware custom widgets, and the closure of every hardcoded UI
string. Alongside it: tag-triggered release automation with build
provenance, on-disk crash reports, a criterion benchmark suite, and
X11 window-awareness (mascots that land on your windows). Every locale
now ships a fully translated UI.

### Added

- **CI hardening** — five new gating jobs: rustdoc with `-D warnings`
  (broken intra-doc links fail the build), MSRV check on Rust 1.88
  (now declared as `rust-version` in Cargo.toml), cargo-machete
  (unused direct dependencies), desktop metadata validation
  (`desktop-file-validate` + `appstreamcli` — the icon-resolution
  regression class from 0.3.2 can no longer land silently), and a
  weekly beta-toolchain canary (schedule-only, never blocks a push).
  The test job now runs under cargo-nextest with `--retries 1`, so an
  intermittent failure is reported FLAKY *by name* instead of
  anonymously failing the run — this pulls the flake-naming harness
  planned for 0.9 (W.1/W.2) forward. The smoke test runs inside
  `dbus-run-session`, exercising the single-instance, tray and portal
  D-Bus paths instead of short-circuiting on "no session bus".
- **CI hardening, round 2** — workflow hygiene: read-only token
  (`permissions: contents: read`), `concurrency` with
  cancel-in-progress (stale runs stop costing minutes), no global
  `RUSTFLAGS: -D warnings` (it leaked into `cargo install` of CI
  tools), `--locked` on every cargo invocation,
  `persist-credentials: false` on every checkout, and an actionlint
  job validating the workflows themselves. The smoke test now runs
  the *release artifact* handed over from the build job instead of
  paying for a second debug build. Two new weekly canaries: headless
  Weston smoke — the first automated environment ever to run the
  pure-Wayland fallback path (field-unvalidated since 0.6) — and an
  lcov coverage artifact via cargo-llvm-cov.
- **Full locale catch-up** — ~110 strings per locale translated for
  de/es/fr/it/ja/nl/pl/pt-BR. The untranslated backlog reached back
  to 0.4 (keybindings tab, action labels, what's-new) and included
  everything added since 0.6. Every locale now ships a fully
  translated UI; the only keys equal to English are genuine cognates.
- **The last hardcoded strings are gone (V.6)** — every toast
  (~20 sites across five files), the entire right-click context menu,
  the ⚙ tooltips and the remaining inspector labels now flow through
  fluent. Notable archaeology: a large share of the needed keys had
  been translated across all 10 locales during the 0.4 locale audit
  and were never referenced by code — this release finally wires
  them. Strings new since 0.6 ship in English + Romanian; the other
  eight locales receive them at the pre-release native-review pass.
- **High-contrast-aware custom widgets (V.5)** — the toggle button,
  keybinding conflict/recording accents and toast success color were
  inline RGB literals invisible to theme switching; they now read the
  active palette (`theme::palette_of`), so the HC variants restyle
  them like everything else. Toggle glyph contrast fixed (dark-on-
  success instead of white-on-green at ~2.1:1).
- **Keyboard-first command palette (V.4)** — ↑↓ + Enter navigation
  over a flat result list, one-shot focus grab (the old per-frame
  grab made Tab unusable), Esc unchanged; the footer hint documents
  the keys. The ⚙ toggle button shows a theme-aware focus ring.
  Palette strings now flow through i18n.
- **First-run tour (V.2)** — three coach-mark bubbles on the overlay
  itself: the gear button (advances when you enter edit mode — the
  action it teaches), drag-and-drop, and the hotkey trio. Skippable,
  one config flag, re-armed by the existing "Reset onboarding hints"
  button. The contextual chip hints stay for per-surface discovery.
- **Reduced motion (V.1)** — `reduced_motion` knob in `[global]` +
  Appearance-tab toggle: disables the settings-panel slide, tab
  cross-fade, toast fade/slide, palette pop and decorative Bounce
  bobbing in one switch; egui's built-in animations are zeroed with
  it. New motion: the settings panel now slides in/out (was a snap),
  toasts rise 8 px while fading in, the palette pops on every open.
- **Window-awareness (X11)** — `window_awareness = true` under
  `[global]` (or the "Land on windows" toggle in the Scene tab) makes
  physics-enabled characters land on and walk along the top edges of
  open windows, falling off at the edges and riding slowly-moved
  windows — the classic Shimeji trick. EWMH-based (`_NET_CLIENT_LIST`
  + frame extents, ~300 ms poll), NORMAL windows only, minimized
  excluded; our own dock-type overlays never qualify. Off by
  default. On Wayland the toggle is inert — the protocol exposes no
  global window geometry; the probe runs once and the feature stays
  silent.
- **Criterion benchmarks** — seven benches over the per-frame hot
  paths (`Scene::tick` at 10/50/100 entities, visible-list rebuild,
  cache codec, window planning, group transform), all synthetic and
  disk/GPU-free. Current numbers: `scene_tick/100` ≈ 8.5 µs against
  the 8 ms engine budget. CI compiles them on every push; a weekly
  canary runs them and archives the criterion history as an artifact.
- **Crash reports** — a panic now writes a local report
  (`~/.cache/animaEngine/crashes/`, version + message + location +
  backtrace, newest five kept) in addition to the existing config
  snapshot; the next launch shows a one-time toast pointing at the
  file. Reports never leave the machine (zero-telemetry policy
  unchanged) — without this, a crash of a desktop-launched instance
  left no trace at all.
- **Release automation** — pushing a `vX.Y.Z` tag now builds the
  .deb + AppImage in CI, generates checksums, attests build
  provenance (Sigstore via GitHub OIDC — verifiable with
  `gh attestation verify`), and opens a *draft* GitHub release with
  the notes from `docs/release-notes/`; publishing stays a human
  click. Both packaging scripts embed a full dependency SBOM in the
  binary when `cargo-auditable` is installed (always, in CI).
- **Video decode round-trip test** — the openh264 decoder FFI was the
  one component no test executed. A programmatic fixture (frames
  encoded with openh264's encoder, muxed by mp4's Mp4Writer — no
  binary lands in the repo) now drives the full `load_video` pipeline
  and asserts pixel colors after the YUV→RGBA conversion.

### Fixed

- **The recurring CI flake has a name and a fix** —
  `perf::tests::p95_returns_top_quantile` asserted p95 ≥ mean over
  100 wall-clock-timed near-zero frames; a single descheduled
  iteration made the mean exceed p95. The test now injects synthetic
  frame totals and asserts exact quantile values. (Named by the
  nextest retry harness on its first occurrence after installation.)
- **MP4 video loading for avcC-only files** — the SPS/PPS parameter
  sets extracted from the container were wiped by a buffer reuse
  before the decoder ever saw them, so any MP4 without in-band
  parameter sets (most of them — mainstream encoders don't repeat
  SPS/PPS in-stream) decoded zero frames and was rejected as empty.
  Present since the video loader first shipped; caught immediately by
  the new round-trip test.

### Changed

- Four unused direct dependencies removed (`wayland-protocols`,
  `wayland-protocols-wlr`, `calloop`, `calloop-wayland-source` — all
  consumed through smithay-client-toolkit's re-exports; sctk's
  `calloop` feature dropped likewise). Doc-comment link fixes
  surfaced by the new rustdoc gate.

## [0.7.0] — 2026-06-12

Content & feature completion (Faza U). The release's spine is the
multi-state animation engine; on top of it, Shimeji pack import gives
animaEngine access to an existing ecosystem of thousands of
community-made desktop mascots. The last two "lands later" promises
from 0.3 (library thumbnails, group composition) are gone — nothing
in the UI is stubbed anymore.

### Added

- **Multi-state animations** — entities carry per-state sequences
  (`idle` / `walk` / `fall` / `drag`) declared as additive
  `[characters.animations.<state>]` TOML tables; legacy
  single-sequence configs load byte-identically and never gain the
  key on save. State selection is behavior-driven with a strict
  priority (drag > falling > walking > idle); missing states fall
  back to idle; switches rewind the target sequence and re-upload
  the texture. Horizontal facing follows motion and persists when
  the entity stops; the renderer mirrors sprites via UV flip — no
  texture duplication.
- **Shimeji pack import** — drop a pack folder (`conf/` + `img/`)
  onto the overlay, or paste its path in the Library tab. The
  importer parses `actions.xml` (quick-xml: no DTD expansion by
  construction; size/depth/attribute caps; image paths
  canonicalised under the pack root), maps Stay/Move/Fall/Dragged
  onto the four states, derives walk speed from pose velocities and
  per-state fps from pose durations, and copies sprites into
  `<library>/imported/<slug>/` so deleting the source folder can't
  orphan the scene. Anything unmappable is skipped with a written
  reason (toast summary + log). Full spec: `docs/shimeji-import.md`.
- **Library thumbnails** (closes C.5) — generated on a background
  thread at startup (first frame, 64 px, mtime-stale-checked), shown
  in the asset rows with a capped texture cache; video assets keep
  the film glyph by design.
- **Group composition** (closes C.9) — a group's `offset_x/y` +
  `scale` now actually transform its members: in the renderer (all
  three paths), in the hit-test (clicks land where pixels are,
  including alpha sampling at effective scale), and in the inspector
  (effective-transform hint).

### Changed

- The library scanner skips the importer-managed `imported/`
  directory — individual frames of imported sequences don't flood
  the asset grid.
- The aggregate memory budget counts every state's frames, not just
  the active one.

## [0.6.0] — 2026-06-12

Platform completeness (Faza T). The two oldest platform gaps close:
global shortcuts on GNOME/KDE Wayland sessions via the desktop
portal, and the multi-monitor data model from 0.3 finally getting a
render-side implementation. Released without the portal/multi-monitor
field validations (no compatible test environment available) — see
"Known limitations" in the release notes; every unvalidated path
carries an automatic fallback to the previously tested behavior.

### Added

- **GlobalShortcuts portal backend** — on sessions exposing
  `org.freedesktop.portal.GlobalShortcuts` (GNOME ≥ 48, KDE Plasma ≥
  5.27), global hotkeys bind through the portal: works on native
  Wayland, no XWayland needed, survives the Flatpak sandbox. The
  handshake runs on a background thread (the permission dialog can't
  block startup); denial falls back to XGrabKey where an X server
  exists, with a toast explaining the downgrade. Strategy override:
  `hotkey_backend = "auto" | "portal" | "x11" | "none"` under
  `[global]`. The Keybindings tab shows the live backend. The native
  Wayland path gains real global hotkeys for the first time.
- **Window-per-monitor rendering** (closes C.3) — `MonitorMode::
  PerMonitor` (the default since 0.3) now spawns one overlay window
  per monitor: entities render on the monitor their position/pin
  resolves to, with global-desktop coordinates translated per
  window. Single-monitor machines degenerate to one window,
  behaviourally identical to before. `Span` keeps the exact pre-0.6
  single-window path.
- **Monitor hotplug** — topology changes are detected on the idle
  heartbeat; windows rebuild, pins naming vanished monitors fall
  back to position resolution, toasts summarise the change.
- **Suspend/resume + stall protocol** (`docs/soak-testing.md`) —
  including the scripted SIGSTOP/SIGCONT stall test and the
  documented fact that Linux suspend freezes `CLOCK_MONOTONIC`, so
  resume creates no animation backlog by construction.

### Changed

- Renderer split into process-wide shared GPU state (device,
  pipeline, entity texture cache) and per-window surface state — an
  entity visible on two monitors uploads its frames once.
- Mouse coordinates are tracked in global desktop space; input from
  any overlay window routes through one translation point.
- Extra (non-primary) windows are fully click-through in
  pass-through mode — the ⚙ toggle is a primary-window affordance.

## [0.5.5] — 2026-06-10

Docs refresh + hardening sweep prompted by two external reviews of the
post-0.5.4 tree, plus an engine-correctness pass that came out of
verifying their claims against the code. The first review flagged
stale wording in README / architecture docs (Wayland status claims
pre-dated the E.1–E.5 work), soft-fail supply-chain checks in CI, a
cache key with second-level granularity that could mask same-second
edits, and a missing *aggregate* memory budget on top of the per-asset
cap. The second caught two subtle animation-timing bugs (multi-frame
skip with per-frame delays; non-monotonic BounceOut producing negative
frame intervals) and the world-writable-`/tmp` weakness in the XDG
fallback dirs. Auditing those claims surfaced three more issues the
reviews missed: a quad-budget off-by-two that silently dropped sprites
from a full 64-entity scene, GPU textures leaking on preset Replace,
and the render loop redrawing at 60 Hz around the clock even for a
fully static overlay. None of these were exploitable on a cold start.

### Performance

- **Idle-aware frame pacing** — the render loop previously requested
  a new frame unconditionally, so the overlay re-rendered an
  unchanged scene at display refresh 24/7. Scheduling is now derived
  from live state each frame: display-refresh only while something
  animates per-tick (edit mode, toasts, autonomous behaviors,
  physics, perf overlay), deadline-based for playing sprite
  animations (an 8 fps sprite wakes the loop 8×/s instead of 60×/s),
  and a 2 s hot-reload heartbeat when the scene is fully static —
  zero GPU work between heartbeats. Input events (mouse, keyboard,
  drag-drop, tray actions, egui interactions) wake the loop
  immediately, and config hot-reload keeps applying while the
  overlay is hidden.

### Fixed

- **Frame skip ignored per-frame GIF/WebP delays** —
  `Animation::tick` computed how many frames to skip by dividing the
  whole elapsed span by the *current* frame's duration, then advanced
  the clock by that same duration × count. Correct for fixed-FPS
  assets; wrong for GIF/WebP per-frame delays (and easing-distorted
  intervals), where a stall could land on the wrong frame with a
  desynced clock. Skipped frames are now walked one at a time, each
  consuming its own duration, bounded at two full loops — beyond that
  (system suspend) the clock resyncs instead of replaying backlog.
- **BounceOut easing shortened the loop** — `bounce_out` is not
  monotonic (the ball descends between bounces), so raw boundary
  deltas in `frame_interval` went negative on descending segments and
  the animation layer clamped them to 1 ms, silently shortening the
  loop below `n / fps`. Intervals are now |delta| normalised by the
  loop's total |delta|: every interval non-negative, sum exactly
  `total`, monotonic curves bit-identical to before.
- **Full scene dropped sprites at the quad cap** — `MAX_QUADS` (64)
  equalled `MAX_ENTITIES`, but the renderer reserves two slots for UI
  overlays mid-loop, so a legal 64-entity scene silently dropped the
  last sprites and logged a warning **every frame** (60 lines/s in
  journald). `MAX_QUADS` is now `MAX_ENTITIES + 3` (worst case: 64
  sprites + selection ring + edit bar with the conservative in-loop
  reservation) and the overflow warning fires once per episode.
- **GPU textures leaked on preset Replace** — `reset_to_configs` (
  preset gallery Replace, palette Replace) swaps the entity list
  wholesale, but none of its three call sites dropped the old
  entities' GPU textures, so VRAM grew on every Replace. Both render
  loops now run `prune_stale_textures` — a two-integer-compare no-op
  in steady state that retains only textures whose entity still
  exists.
- **Stale-index panic trap in action dispatch** — selection-driven
  keyboard actions indexed `entities[idx]` directly; the
  deselect-on-removal invariant holds everywhere today, but any
  future removal path that forgets it would turn a keypress into a
  panic. All dispatch arms now go through `get`/`get_mut` and no-op
  on a stale index.
- **`/tmp` fallback dirs could be pre-created by another local
  user** — when XDG resolution fails, config/cache/data fell back to
  `$TMPDIR/animaEngine-<uid>`; `/tmp` being world-writable (sticky
  bit), another local user could pre-create that exact path and own
  it, landing every atomic write in a directory they control. The
  fallback now prefers `$XDG_RUNTIME_DIR` (0700 + uid-owned by spec)
  and otherwise creates the tmpdir with mode 0700 and verifies it
  (real directory, not a symlink, owned by our uid, no group/other
  bits) before trusting it, retrying once with a pid-suffixed
  sibling on failure.
- **Video loader logged full asset paths** — three `warn!`/`info!`
  lines in `video_loader.rs` missed the M4/G.1 redaction sweep; they
  now log the redacted filename with the full path at `debug!`.
- **Launcher icon rendered as a blank tile since 0.2.0** — the app
  SVG started with an XML prolog + a long design comment, and
  gdk-pixbuf (the pipeline GNOME Shell renders launcher icons
  through) detects format by sniffing the first bytes of the file:
  librsvg's loader signature is anchored at the start and never saw
  `<svg`. Every previous verification used `rsvg-convert` / Inkscape
  / image viewers — all of which parse the XML properly and rendered
  the icon fine, masking the bug. The SVG now starts with the literal
  bytes `<svg` (design notes moved inside the element), the packaged
  icon variants got the same treatment, and the constraint is
  documented in `packaging/icon-variants/README.md`.

### Documentation

- README now declares **Status: 0.5.4**, all `.deb` / AppImage example
  commands use the matching filenames, and the Wayland section ships
  a canonical Feature × Backend table marking the X11/XWayland path
  as stable and the native Wayland path as opt-in beta with explicit
  notes about wlroots coverage and XWayland fallback on GNOME/KDE.
- `docs/architecture.md` Native-Wayland status table now reflects
  E.1 (keyboard) / E.4 (drag-drop) / E.5 (egui events) shipping, and
  flips global hotkeys from `❌` to `⚠ via D-Bus + compositor binding`
  with the rationale (Wayland refuses raw `XGrabKey`-style grabs).
- New `SECURITY.md` documents the reporting channel (private GitHub
  advisory), the supported-version policy (latest minor only), the
  link to the threat model, and the disclosure timeline.
- New `ROADMAP.md` enumerates shipped releases by theme (0.1 →
  0.5.4), the in-flight 0.5.5 hardening, and the 0.6 candidates
  under consideration (renderer polish / portal hotkeys / plugin
  behaviors), plus an explicit non-goals list (macOS / FreeBSD,
  network features, bundled assets).

### Fixed

- **Cache key collisions on same-second edits** — the on-disk asset
  cache hashed `canonical_path + mtime_seconds`, which collapsed
  every sub-second mtime into the same key. A `cargo build && edit
  asset && cargo build` cycle inside one second could load stale
  RGBA on the second run. Key now hashes
  `canonical_path + mtime_nanos + size + child_count`: nanoseconds
  for ext4 / btrfs / xfs / APFS resolution; size to disambiguate
  FAT32 / SMB mtime flooring; child count to catch add / remove of
  a frame in a PNG sequence even when neither mtime nor total size
  moves measurably. Existing cache files become orphans on first
  upgrade and the next decode rebuilds them — no user action needed.
- **Supply-chain checks soft-failed in CI** — `audit` and `deny`
  jobs carried `continue-on-error: true` from the days when the
  exception policy was still being settled. Both now hard-fail; an
  explicit exception policy lives in `docs/threat-model.md`
  §"Supply chain" and `deny.toml`'s `advisories.ignore` list. The
  existing inline ignore for `RUSTSEC-2024-0436` (`paste`
  unmaintained, transitive through wgpu macOS metal + accesskit
  Windows AT bridge, no exposure on Linux X11/Wayland) stays in
  place with the rationale documented inline.

### Added

- **Global decoded-RGBA memory budget** — the per-asset cap
  (`MAX_DECODED_ASSET_BYTES = 512 MB`) multiplied by
  `MAX_ENTITIES = 64` allowed a 32 GB worst case when a hostile
  config (or accidental mass-drop) loaded the maximum on every
  slot. A new aggregate cap defaults to **1 GB total** across the
  scene; `Scene::add_entity_from_path` and
  `Scene::append_character_config` reject loads that would push
  the running total above the cap and surface an error toast.
  Override at startup with `ANIMA_MEMORY_BUDGET_MB=<int>` (for
  high-RAM machines that want headroom for many small assets); the
  variable is read once per push and validated for non-zero
  positive parses, falling back to the default on anything
  malformed. New helper `Scene::total_decoded_bytes()` reports the
  current running total for future perf-overlay surfacing.

## [0.5.4] — 2026-06-09

Follow-up patch after a third-round security audit that ran against
the codebase post-refactor (the `app.rs` / `panels.rs` /
`keybindings.rs` / `layer_window.rs` modules each became a directory
with focused sub-files). The refactor itself introduced no
regressions; the audit caught two HIGH and two MEDIUM gaps that had
been latent since earlier releases and that the prior passes missed,
plus two LOW items found during manual review. Take this update at
your leisure; nothing here is an exploitable hot patch.

### Fixed

- **H1** — `AppConfig::config_path()` had kept the original
  `HOME=.` fallback that the **M3** (0.5.2) pass closed in
  `perf.rs` and `asset_library/mod.rs` but missed in `config.rs`.
  A wrapper script like `HOME=/etc/cron.d anima-engine` could
  therefore still redirect `atomic_write_bytes` on `config.toml`
  into an attacker-chosen directory whenever
  `directories::ProjectDirs` returned `None` (rare but reachable
  in minimal containers / broken envs). Fallback now matches the
  rest of the codebase: `std::env::temp_dir().join("animaEngine-<uid>")`.
- **H2** — runtime entity push paths bypassed `MAX_ENTITIES`.
  The cap was only enforced in `AppConfig::load()`; drag-drop,
  library "Add to scene", duplicate, preset Append, and
  context-menu duplicate all reached `Scene::add_entity_from_path`
  / `Scene::append_character_config` directly. Both functions now
  gate the push against `MAX_ENTITIES` and return an error
  toast when the cap is hit, foreclosing a sustained drop-flood
  scenario from spawning arbitrary entities until OOM.
- **M1** — the **M4** (0.5.2) redaction sweep + **G.1** (0.5.3)
  follow-up missed three info-level traces newly visible after
  the refactor: `scene.rs::add_entity_from_path`,
  `app/lifecycle.rs` asset-library scan summary, and
  `app/render_loop.rs` perf-snapshot export. All three now go
  through `crate::drop_validate::redact_path` at `info!`; full
  paths remain at `debug!`. The perf-snapshot toast still shows
  the full path because the user just requested the export.
- **M2** — `i18n::t()` / `set_locale()` used `.expect("i18n state
  poisoned")` on the inner `RwLock`. `t()` runs on every frame
  from every panel, so a poisoned lock would take the render
  thread down on the next translation. Today no writer can
  poison the lock (only `set_locale` is a writer and it can't
  panic mid-write), but the risk was latent and the inner state
  is trivially recoverable — bundles are immutable `Arc`s. Both
  call sites now recover via `unwrap_or_else(|poisoned|
  poisoned.into_inner())`.
- **L2** — library "Add to scene" log lines used
  `outcome.relative_path` directly. A hand-edited `library.toml`
  with RTL-override or zero-width chars could plant visually
  reversed strings in journald. Same threat model as **G.3**
  but on the log side instead of egui input; redact + downgrade
  to `debug!` for the raw form.
- **L3** — `KeyCode::from_str` had two `.unwrap()` calls whose
  preconditions were enforced by surrounding `if` and match-arm
  guards. Sound today but a refactoring trap; replaced with
  `.expect("…")` strings that name the invariant explicitly.

### Tests

- 231 lib + 25 integration + 1 demo = 257 pass.

## [0.5.3] — 2026-06-08

Follow-up to the 0.5.2 release after a re-audit that scrutinised
the F.x / M.x fixes themselves and swept the parts of the codebase
that hadn't been touched recently. Re-audit verdict: zero
regressions introduced, zero new critical / high. Two medium and
four low findings; all addressed here.

### Fixed

- **G.1** — completes the M4 path-redaction sweep. The first pass
  in 0.5.2 covered the drop / library / Wayland paths but left
  11 more info-level traces leaking absolute paths (`config.rs`
  load + save, `main.rs` startup banner, `scene.rs` instrument
  macro, every `loader.rs` info!, `png_sequence.rs` warnings).
  All now go through `drop_validate::redact_path`; the full path
  is available at `RUST_LOG=anima_engine=debug`.
- **G.3** — extends the F.7 control-character filter on the
  Wayland `egui::Event::Text` path to also strip Unicode
  category Cf (zero-width chars U+200B–U+200F + U+FEFF, the
  bidi-override block U+202A–U+202E, soft hyphen U+00AD, and the
  invisible-format range U+2060–U+206F). Same threat model as the
  original F.7: prevents a process simulating keystrokes from
  storing display-spoofing or invisible characters in
  `TextEdit` widgets (preset names, library tags, search field).
- **G.4** — PNG sequence loader applies `MAX_DECODED_ASSET_BYTES`
  *during* the parallel decode (`AtomicUsize` running total +
  per-frame reservation) instead of after. Pre-fix, a hostile
  asset directory of 1 000 × 4 K PNGs could push transient
  decode memory to ~33 GB before the post-hoc cap kicked in.
- **G.5** — search-box `TextEdit` widgets (library tab, command
  palette) gain `char_limit(256)`. Caps an otherwise unbounded
  buffer if a clipboard inject pastes a huge string.
- **G.6** — D-Bus `try_send` overflow drops on the Wayland
  service path now log at `debug!` with the method name and the
  channel error, so a deluged operator sees in trace output why
  their `gdbus` calls aren't taking effect. Kept at `debug` (not
  `info` / `warn`) so a flood attacker can't amplify their volume
  into our own log.
- **G.7** — asset library scanner canonicalises both root and
  each candidate before recording `LibraryAsset.path`, and drops
  entries whose canonical form escapes the canonical root.
  Library tree containing a symlink to `/etc/` now ignores those
  files at scan time instead of listing them in the UI (the
  M2 "Add to scene" gate already rejected them at decode time).

### Hygiene

- **G.2** — `// SAFETY:` comments added to the three
  `unsafe { libc::getuid() }` blocks introduced in 0.5.2
  (`perf.rs`, `asset_library/mod.rs` ×2) so the codebase's
  unsafe-block convention is honoured uniformly.

### Tests

- 231 lib + 25 integration + 1 demo = 257 pass. Existing PNG
  sequence tests cover the new par-iter early-bail path.

## [0.5.2] — 2026-06-08

Follow-up to the 0.5.1 security patch. Closes the four medium-severity
audit findings that were filed as "accepted / deferred" in 0.5.1 plus
a documentation cleanup. All fixes target small information-disclosure
or race-window surfaces that didn't rise to the urgency of 0.5.1's
critical bundle.

### Fixed

- **M2** — `Path::join` in the asset-library "Add to scene" path
  could lift the resolved target out of `library_root` when a
  hand-edited `library.toml` carried an absolute path or a `../`
  segment. New `resolve_library_asset` helper canonicalises both
  sides and rejects anything that escapes; reachable from
  `app.rs::handle_library_outcome`.
- **M3** — fallback when `directories::ProjectDirs` is unreachable
  no longer honours `$HOME`. The new fallback is
  `std::env::temp_dir().join("animaEngine-<uid>")`, so a wrapper
  script like `HOME=/etc/cron.d anima-engine` can't redirect writes.
  Applies to perf-snapshot exports and the asset-library data/cache
  paths.
- **M4** — info-level traces for drag-drop, asset spawn, and
  library reject paths now log just the file name; the full absolute
  path is downgraded to `debug!` (off by default). Reduces home
  directory + private dir leakage into journald / syslog.
- **M5** — `util::tmp_sibling` now embeds `std::process::id()` so two
  animaEngine instances that race past a missed single-instance lock
  can't truncate each other's temp files mid-write.

### Changed

- Documentation sweep: "Faza X" replaced with "Phase X" in all
  English-language docs (CHANGELOG, release notes, threat model,
  architecture, AppStream metainfo). Stray "Claude" mentions in the
  D.4 locale-audit docs replaced with neutral "automated AI
  cross-check" / "the LLM" language; the audits' methodology is
  unchanged, just the framing.
- `Cargo.toml` promotes `libc` to a direct dependency. It was
  already transitive everywhere; the direct declaration makes the
  `getuid()` call in the M3 fallback honest.

### Tests

- 3 new unit tests in `drop_validate`: library-resolve accepts
  in-root, rejects absolute outside root, rejects `../` escape.
- 231 lib + 25 integration + 1 demo = 257 pass.

## [0.5.1] — 2026-06-08

Security patch following an audit of the 0.5.0 native Wayland
backend. Eight findings addressed — three critical, four high,
one informational. All issues are specific to the opt-in
`ANIMA_USE_WAYLAND_NATIVE=1` path; the default X11 backend is
unaffected.

Users on the default X11 backend can take this update at their
leisure. **Users running `ANIMA_USE_WAYLAND_NATIVE=1` should
upgrade promptly** — three of the fixes close DoS / unbounded-
allocation paths reachable by other local processes.

### Fixed

- **C1 (critical)** — Wayland drag-drop now runs the same
  `pre_validate_dropped_file` gate as the X11 path: 200 MB size
  cap, extension whitelist, regular-file check. Pre-0.5.1 the
  Wayland path skipped this gate, so an oversized file with a
  whitelisted extension could reach the decoder.
- **C2 (critical)** — drop-reader worker thread bounded: payload
  capped at 64 KiB via `Read::take`, at most 4 concurrent worker
  threads (enforced by an `AtomicUsize` counter with a RAII
  decrement guard), and the result channel switched from
  `mpsc::channel` (unbounded) to `mpsc::sync_channel(16)` with
  `try_send` so a stuck consumer can't grow memory.
- **C3 (critical)** — D-Bus `org.animaengine.Anima` queue on the
  Wayland path switched from unbounded to `sync_channel(64)`,
  with `try_send` at the publisher and idempotent-toggle
  coalescing at the consumer. A spammy session-bus peer
  (`gdbus call … ToggleEditMode` in a tight loop) drops overflow
  events instead of growing memory between frames.
- **H2 (high)** — URI-list parser caps paths at `MAX_URI_LIST_PATHS
  = 256`. Previously a payload of arbitrary-many `file://` lines
  produced an arbitrary-large `Vec<PathBuf>`.
- **H3 (high)** — `percent_decode` on the Wayland drag-drop path
  now reconstructs UTF-8 properly instead of folding each escaped
  byte into a Latin-1 codepoint. Files with diacritics in their
  names (`anima%C8%9Bie.png` → `animație.png`) now drop correctly;
  pre-fix they silently failed. Strict UTF-8 — malformed sequences
  are rejected rather than substituted.
- **L1 (informational)** — control characters from xkbcommon's
  `KeyEvent::utf8` are filtered out before `egui::Event::Text` so
  a `TextEdit` doesn't store `\x01` etc.

### Documentation

- **H1** — `docs/threat-model.md` updated for the expanded D-Bus
  surface. The pre-0.5.0 "single-method invariant" is replaced by
  an explicit accepted-threat section documenting that
  same-user processes can spam any method, the per-frame
  coalescing + bounded queue together bound the blast radius,
  and any future method needs a threat-model review entry.

### Tests

- New unit tests in `wayland::data_device`: cap-at-256, multi-byte
  UTF-8 round-trip, invalid-UTF-8 rejection.
- New unit tests in `drop_validate`: regular-file / extension /
  size / missing-extension cases (moved + expanded from app.rs).
- Fuzz harness upgraded — `uri_list_parse` now asserts the output
  bound; `keychord_parse` now asserts canonical-string round-trip.

Test suite: 228 lib + 25 integration + 1 demo = 254 pass.
`cargo clippy --all-targets -- -D warnings` clean.

## [0.5.0] — 2026-06-08

Phase E — platform reach (Linux-first half). The native Wayland
backend reaches feature parity with the X11 path on wlroots
compositors; a small `cargo-fuzz` harness covers the parsers that
sit closest to untrusted input. macOS and FreeBSD ports are
explicitly **out of scope for 0.5** — without hardware to verify
on, scaffolding those would be promising support we can't honour.

### Added — native Wayland backend (`ANIMA_USE_WAYLAND_NATIVE=1`)

- **Keyboard input** via sctk's `xkbcommon` feature — full keysym
  decoding, UTF-8 composition through xkb dead-key engine,
  modifier tracking. Letters, digits, named keys we dispatch on,
  and the five punctuation symbols animaEngine binds all map onto
  `egui::Key`. Bare-letter chords stay in-app (the X11
  `XGrabKey` global path doesn't exist on Wayland).
- **Pointer input** wired all the way through to egui with the
  cached modifier mask, so `Shift+Click` etc. work.
- **Click-through input region** flips in lock-step with edit-mode
  (`Action::ToggleEditMode`) — pass-through reveals only the ⚙
  corner, edit-mode opens the whole surface.
- **Drag-drop** via `wl_data_device` accepting `text/uri-list` from
  any GTK/Qt/Nautilus/Nemo source. A worker thread drains the
  receive pipe so the wayland event queue doesn't block; the parsed
  paths route through the same `Scene::add_entity_from_path`
  validation gate as the X11 path.
- **Egui paint integration** on top of the sprite layer. New
  `WaylandEguiRenderer` wires `egui::Context` + `egui_wgpu::Renderer`
  to the layer surface; settings panel, command palette, toasts,
  context menu — all painted.
- **Settings panel parity** with the X11 path: Inspector, Scene,
  Library (display only — index population deferred), Appearance,
  Keybindings tabs all available. The Ctrl+K command palette works,
  toasts render, banners appear.
- **D-Bus global-shortcut bridge** — `org.animaengine.Anima`
  exposes `ToggleEditMode`, `HideOverlay`, `ShowOverlay`,
  `ToggleGlobalPlayback`, `Activate`. Compositor bindings (sway /
  Hyprland / river) call these via `gdbus` to mimic X11 global
  hotkeys. See [docs/wayland.md](docs/wayland.md) for snippets.
- **Multi-monitor info** via `wl_output` enumeration (logical
  position / size / scale). The inspector's monitor picker shows
  the live list; per-monitor placement on the layer surface itself
  is queued for a later release.
- **HiDPI**: egui's `pixels_per_point` follows the largest
  compositor scale advertised among bound outputs.

### Added — infrastructure

- **`cargo-fuzz` harness** under [`fuzz/`](fuzz/) with three
  initial targets: chord-string parser, drag-drop URI list parser,
  asset-type detector. Invariant: never panic on adversarial input.
  Runtime requires nightly; see [docs/fuzzing.md](docs/fuzzing.md)
  for the CI snippet.

### Docs

- [docs/wayland.md](docs/wayland.md) — when to prefer the native
  backend, full feature matrix, compositor binding examples for
  sway / Hyprland / river, compatibility list.
- [docs/fuzzing.md](docs/fuzzing.md) — running and extending the
  fuzz harness.
- [docs/accessibility.md](docs/accessibility.md) §4 — AT-SPI gap
  on the native Wayland path (still flagged as something to revisit
  upstream of egui-winit).

### Explicit non-goals for 0.5

- **No macOS or FreeBSD port.** The maintainer has only Linux
  hardware; advertising those targets without verification would
  ship broken claims. PRs welcome from contributors with the
  matching boxes.

### Upgrade notes

`config.toml` files saved by 0.4 decode unchanged. The Wayland
backend stays **opt-in via `ANIMA_USE_WAYLAND_NATIVE=1`** —
defaults haven't moved. If the probe finds no `zwlr_layer_shell_v1`
(GNOME Mutter, KWin), the binary silently falls back to the X11
path, same as before.

```bash
# Debian / Ubuntu
sudo apt install ./anima-engine_0.5.0-1_amd64.deb
ANIMA_USE_WAYLAND_NATIVE=1 anima-engine     # opt-in native Wayland

# AppImage
chmod +x animaEngine-0.5.0-x86_64.AppImage
./animaEngine-0.5.0-x86_64.AppImage
```

## [0.4.0] — 2026-06-07

Phase D — UX completion. Ten sub-phases focused on giving every UX
surface a coherent story: rebindable shortcuts, persistent panel
state, runtime accessibility control, native-speaker review
pipeline, surfaced failure paths, live perf instrumentation,
onboarding polish, opinionated empty states, locale + tooltip
sweep.

### Added

- **Rebindable keyboard map** (D.1): every action animaEngine
  dispatches lives in `src/keybindings.rs` as one variant of `Action`
  (27 user-facing + 1 dev `TogglePerfOverlay`). The Keybindings tab
  in the settings sidebar shows the live chord table; clicking
  **Record** captures the next chord, conflicts colour the offending
  binding yellow, per-row + global "Reset to defaults" buttons. The
  bindings persist in `config.toml` under `[keybindings.map]` —
  hand-editing is supported, chord strings round-trip through
  `KeyChord::FromStr` (`"Ctrl+Shift+A"`, `"Esc"`, `"ArrowUp"`, …).
- **Persistent collapse state** (D.2): the four inspector sections
  (Position / Appearance / Animation / Behavior) and the Scene-tab
  preset gallery remember their open/closed flag across sessions.
  Stored under `[collapse_state]`; defaults match the pre-D.2
  open-state heuristics so upgrading users see no visual shuffle.
- **Runtime AccessKit toggle** (D.3): Appearance → Accessibility
  hosts a checkbox driving `Context::enable_accesskit()` /
  `disable_accesskit()` per frame. Persisted as
  `[global].accesskit_enabled` (default true). Users on minimal
  setups can shut down the AT-SPI tree-update generation without
  rebuilding from source.
- **Locale review pipeline** (D.4):
  [`docs/i18n-pipeline.md`](docs/i18n-pipeline.md) documents how
  new strings flow from `en.ftl` to the nine translated locales,
  including the placeholder-English convention used while a native
  speaker hasn't reviewed yet. Per-locale audits under
  [`docs/locale-audit/`](docs/locale-audit/) carry glossary
  anchors, suspect-issue lists, and AI-confidence labels.
  GitHub issue template `.github/ISSUE_TEMPLATE/locale-review.md`
  for structured review requests.
- **Error banners + toast wiring** (D.5): the new `Warning` enum
  (`GlobalHotkeysUnavailable`, `HotReloadDisconnected`) renders
  session-lifetime banners at the top of the settings panel — so
  the user notices when `XGrabKey` couldn't grab the global
  chords or the hot-reload worker crashed silently. Toast
  coverage filled in at previously silent failure paths:
  duplicate-via-keypress, palette preset append.
- **Live perf overlay** (D.6): toggleable via `Ctrl+Shift+\``
  (`Action::TogglePerfOverlay`, rebindable). Shows FPS, rolling
  avg + p95 frame time, 60-frame averages for five categories
  (`scene_update`, `egui_paint`, `wgpu_submit`, `present`,
  `idle`), RSS in MiB (Linux), and a 120-frame sparkline with a
  16.7 ms reference line. "Export snapshot" writes a
  chrome-tracing JSON file at
  `~/.cache/animaEngine/perf-<ts>.json` openable in
  `chrome://tracing` or Perfetto.
- **Onboarding 2.0** (D.7): retains the progressive-tooltip
  concept from Phase A; adds the "What's new in 0.4" highlight
  panel anchored by `WHATS_NEW_VERSION = "0.4.0"` (one-shot per
  minor bump), two new hint sites (Keybindings tab,
  perf overlay), and an Appearance → "Reset onboarding hints"
  button so users can retake the tour.
- **Empty-state CTAs** (D.8): the Scene-empty card now offers
  "Browse presets" (opens the preset gallery); the Library
  no-asset-root / empty-index cards offer "Copy path to
  clipboard" so users can paste the documented assets path
  straight into their file manager.

### Changed

- Inspector section headers route through `t()` against the
  `inspector-section-*` keys (D.9). Non-English locales see the
  section labels in their language for the first time.
- `src/ui/keyboard.rs` collapsed to a thin re-export of the new
  `crate::keybindings::Action`; the canonical Action enum + label /
  description / default chords now live in `src/keybindings.rs`.
- Toast for "Library asset add failed" and the global hotkeys
  startup outcome both wire through the new banner / toast paths.

### Removed

- Dead i18n keys `appearance-keyboard-header` and
  `appearance-keyboard-note` from all 10 locale files — the call
  sites went away when D.1.6 replaced the Appearance read-only
  table with the dedicated Keybindings tab.

### Stats

- Locale key count: 128 → 168 (D.1: +34, D.3: +3, D.5: +2, D.7: +8,
  D.8: +2, D.9: +1, −2 dead).
- New modules: `src/keybindings.rs`, `src/perf.rs`,
  `src/ui/banner.rs`, `src/ui/collapse.rs`,
  `src/ui/perf_overlay.rs`, `src/ui/whats_new.rs`.
- Test suite: 210 lib + 25 integration + 1 demo = 236 pass.

### Upgrade notes

Pre-0.4 `config.toml` files decode unchanged — every new field
carries `#[serde(default)]`. The first session after upgrade
shows the "What's new in 0.4" panel; dismissing it stamps the
version into `[global].last_seen_whats_new`. The previously
hard-coded chord set survives intact as the default
`[keybindings.map]`, so muscle memory is preserved.

## [0.3.2] — 2026-06-04

Patch release. 0.3.1 shipped the PNGs at every hicolor size but the
GNOME Shell launcher entry still rendered without an icon on
Ubuntu's Wayland session — the freedesktop-spec compliant theme
lookup found the file fine, but Mutter never wired it to the entry.
Two unrelated spec corners we'd both missed:

### Fixed

- **Rename `data/anima-engine.desktop` →
  `data/com.animaengine.Anima.desktop`** so the `.desktop` filename
  matches the AppStream `<id>` in the metainfo. GNOME Shell 47+ on
  Ubuntu uses that match as a primary key for resolving the icon in
  the dock and launcher — without it, even a correct `Icon=` field
  + correct theme lookup is silently ignored.
- **Set X11 WM_CLASS + Wayland `app_id` to `animaEngine`** explicitly
  in `src/app.rs` via `WindowAttributesExtX11::with_name` and
  `WindowAttributesExtWayland::with_name`. Now the runtime window's
  identity matches `StartupWMClass=animaEngine` in the `.desktop`
  entry, so the dock binds the running window to the pinned entry
  instead of treating them as two separate apps.

`Makefile` and `scripts/build-appimage.sh` both updated to use the
new filename; `make uninstall` also clears the legacy
`anima-engine.desktop` so an upgrading user doesn't end up with two
launcher entries.

### Notes for 0.3.1 downloaders

```bash
sudo apt install ./anima-engine_0.3.2-1_amd64.deb
```

dpkg sees the .desktop filename change and cleans the old one up
automatically on upgrade. After install, the launcher icon should
appear — **on the first session that starts fresh after the
install**. Logout/login is the cheapest path; reboot is the
guaranteed one. (Mutter's in-session app-icon cache is
session-lifetime; nothing we can touch from a post-install hook
invalidates it.)

## [0.3.1] — 2026-06-03

Patch release. The 0.3.0 `.deb` shipped only the scalable SVG at
`/usr/share/icons/hicolor/scalable/apps/`, which Yaru, Adwaita, and
most other freedesktop themes look at only **after** they've walked
their own discrete-size buckets. End result: an entry in the GNOME
app launcher with the right *name* but no icon.

### Fixed

- **Pre-rasterized icons land at 16 / 24 / 32 / 48 / 64 / 128 / 256
  px** under `/usr/share/icons/hicolor/<size>/apps/anima-engine.png`.
  Every freedesktop-spec resolver picks one up before falling back
  to the SVG; GNOME shows the icon in launcher / dock / Activities.
- **`scripts/render-icons.sh`** is the new canonical rasterizer
  (prefers `rsvg-convert`, falls back to Inkscape, then ImageMagick).
  `make icons` runs it explicitly; `make install`,
  `scripts/build-deb.sh`, and AppImage staging all depend on it
  implicitly so `.deb` / AppImage / `make install` ship the PNGs
  out of the box.
- **`make install` and `make uninstall` refresh
  `gtk-update-icon-cache`** so the icon shows up without a logout.

### Notes for 0.3.0 downloaders

If your 0.3.0 install already shows a proper icon in the launcher,
you don't need this update — your desktop happened to find the SVG
on its first lookup pass. If the launcher entry shows the app name
but no icon (the GNOME / Ubuntu default), grab the 0.3.1 `.deb`:

```bash
sudo apt install ./anima-engine_0.3.1-1_amd64.deb
```

`apt` upgrades 0.3.0 → 0.3.1 in place; your config at
`~/.config/animaEngine/config.toml` is untouched.

## [0.3.0] — 2026-06-03

Phase C — **engine polish**. Ten sub-phases across multi-monitor,
multi-window, asset library, behavior expansion, animation curves,
and sprite groups. The renderer pipeline still draws the same way
it did in 0.2 — the engine got a wider model around it instead of
a faster one.

### Added

**Multi-monitor (C.1, C.2):**
- `src/monitor.rs` data layer: `MonitorMode` (PerMonitor / Span /
  Single-by-name) persisted in `GlobalConfig.monitor_mode`
- `MonitorInfo` topology snapshot taken on first `resumed()` with
  HiDPI scale + primary marker
- `resolve_monitor_for_position` pure helper: explicit pin →
  centroid hit-test → primary fallback
- Per-entity `monitor: Option<String>` pin in `CharacterConfig`
  with stale-pin warn + auto-fallback
- Scene tab picker for the global mode, Inspector picker for the
  per-entity pin
- `Ctrl+M` cycles the selected entity through all monitors and
  emits a localised toast

**Multi-window data layer (C.3):**
- `WindowConfig` (id, name, optional per-window `monitor_mode`,
  characters)
- `AppConfig.windows: Vec<WindowConfig>` with serde defaults so
  every 0.2 / 0.2.1 config decodes cleanly
- `AppConfig::windows_normalised()` synthesises a default window
  from top-level `characters` when no explicit windows exist
- Render-side multi-window dispatch (one winit::Window per entry)
  deferred to 0.4 / Phase D

**Asset library (C.4, C.5):**
- `src/asset_library/` module: directory discovery (env override →
  XDG → exe-relative), recursive scan with symlink depth cap 4,
  FNV-1a stable ids (12 hex chars, zero new dep), atomic-written
  `library.toml`, mtime-based thumbnail freshness helpers
- Extension whitelist mirrors `app::DROP_EXTENSIONS` exactly — a
  unit test asserts the two stay aligned (audit invariant L2)
- New "Library" tab in the settings sidebar with search bar,
  per-row kind icon, basename + path-on-hover, "Add to scene"
  button that routes through `Scene::add_entity_from_path` (full
  pre-validation + asset caps preserved)
- Library merge-scan at startup preserves user tags + last_used_at
- Real thumbnail decoding remains a polish opportunity for later;
  rows show typed Phosphor icons for now

**Bounce behavior (C.6):**
- `Behavior::Bounce { amplitude_px, period_sec, axis: BounceAxis }`
  with `BounceAxis` = Horizontal / Vertical (default) / Both
  (cos+sin = circular Lissajous)
- `BehaviorState::bounce_invalidate()` called from drag, arrow-key
  nudge, and Home-center so the sprite never snaps back to a stale
  rest position
- Period clamped to ≥ 50 ms; gravity wins when both bounce and
  physics are on
- Spinner and Reactive variants from the original C.6 spec moved
  to 0.4 — rationale documented in `docs/engine-features.md` §4.1
  and §4.3

**Animation curves (C.7):**
- `src/anim.rs` relocated from `src/ui/anim.rs` (no longer
  UI-specific) with a new `EasingCurve` enum: Linear (default) /
  EaseInQuad / EaseOutQuad / EaseInOutQuad / Sine / BounceOut
- `Animation.easing: Option<EasingCurve>` distorts per-frame
  intervals while preserving total loop duration; GIF / WebP
  per-frame delays remain authoritative when present
- 6-choice picker in the Inspector's Animation section

**Sprite groups (C.8):**
- `src/group.rs` with `GroupConfig` (id, name, member_ids,
  offset_x, offset_y, scale, visible), pure composition helpers
  (`visible_for_member`, `cleanup_after_entity_removal`,
  `first_duplicate_id`), and a manual `Default` impl matching the
  serde defaults
- `Scene::visible_entities()` and `entity_at_point()` honour
  group visibility — members of a hidden group don't render *and*
  can't catch clicks
- `Scene::remove_entity` scrubs the removed id from every group's
  `member_ids` (dangling-membership invariant)
- Read-only Groups section in the Scene tab
- Offset / scale composition in the renderer + UI edit (add /
  remove / rename) deferred to 0.4

**Performance baseline (C.9):**
- `examples/perf_baseline.rs` measures `Scene::tick` +
  `visible_entities` at 10 / 25 / 50 / 100 entities (procedural
  fallback frames, no I/O). On the dev box at 100 entities the
  combined per-frame cost lands at ~0.004 ms — well under the
  engine target of 8 ms and the 60 fps budget of 16.6 ms

### Changed

- `src/anim.rs` graduated from `src/ui/anim.rs`; one import path
  change in `panels.rs`, no behavioural delta
- `CharacterConfig` carries new optional fields `monitor`,
  `easing` — both `#[serde(default, skip_serializing_if = "Option::is_none")]`
- `Animation` gained an `easing: Option<EasingCurve>` field
- `App` tracks `ctrl_held` (used by `Ctrl+M`) alongside
  `shift_held`
- Settings sidebar now has four tabs (Inspector / Scene / Library /
  Appearance) — previously three

### Tests

- **211 total** (up from 195 in 0.2.1) — +9 monitor, +6 panels
  (monitor cycle), +5 windows, +9 asset_library, +9 bounce, +10
  easing, +12 group, +14 documenting C.4/C.5/C.6/C.7/C.8 invariants
  across `tests/` integration
- New CI invariants: i18n key coverage parity (across all ten
  locales); library extension whitelist matches drag-drop
  whitelist; intervals-sum-to-total-duration under every easing
  curve

### i18n

- 10 new monitor keys across all ten locales
- 14 new library keys
- 5 new bounce keys
- 7 new easing keys (label + 6 curve labels)
- Test `every_locale_covers_every_en_key` still green

## [0.2.1] — 2026-06-03

Patch release. Fixes a startup crash on systems that don't have
`libxkbcommon-x11` preinstalled — surfaced when the smoke test on a
minimal Xvfb container panicked while AccessKit tried to `dlopen` the
library. Affected anyone who downloaded the 0.2.0 AppImage on a
distro without the package, or installed the 0.2.0 `.deb` and didn't
already pull in `libxkbcommon-x11-0` transitively.

### Fixed

- **AppImage now bundles `libxkbcommon-x11.so.0` explicitly**.
  `linuxdeploy` walks ELF NEEDED tags, but the library is opened via
  `dlopen` from `accesskit_unix`, so it never showed up.
  `scripts/build-appimage.sh` now resolves a candidate path via
  `ldconfig` on the build host and passes it through `--library`.
- **`.deb` declares `libxkbcommon-x11-0` in `depends`**. Previously
  relied on `$auto`, which only inspects NEEDED tags and missed the
  dlopen.
- **CI installs `libxkbcommon-x11-dev`** across `clippy`, `test`,
  `build`, and `smoke` jobs so the smoke test under Xvfb actually
  reaches the event loop.

### Security hardening (from the post-Phase A audit)

- **AT-SPI exposure documented** in [`docs/threat-model.md`](
  docs/threat-model.md). The AccessKit bridge enabled in 0.2.0
  broadcasts every egui widget label and the Ctrl+K palette query
  on the session bus. Same-UID processes were already in the trust
  boundary; the note makes the *what* visible. Opt-out path is to
  depend on `egui-winit` without the `accesskit` feature and rebuild.
- **Locale rejection now logs** via `tracing::warn!` in
  `i18n::init` (when `config.toml` carries an unknown code) and
  `i18n::set_locale` (when a direct caller passes a non-SUPPORTED
  code). Silent fall-back masked tampering before.
- **SECURITY-tagged comment** added to `Scene::reset_to_configs`
  and `Scene::append_character_config` documenting that callers
  must pre-validate `asset_path` if it comes from outside the
  hardcoded preset set. No code change — preserves the
  drag-drop-validation invariant from 0.1.0's Phase B.
- **AppImage reproducibility envelope** documented and a pinned
  build container shipped at
  [`packaging/Dockerfile.appimage-builder`](
  packaging/Dockerfile.appimage-builder). Maintainers building
  inside the container produce byte-identical artefacts; building
  on a different host is expected to differ from our published
  SHA256SUMS.

### Notes for 0.2.0 downloaders

If your 0.2.0 install runs fine, you don't have to upgrade — your
distro had the library either preinstalled or pulled in by another
package. If it crashed at startup with `Library libxkbcommon-x11.so
could not be loaded`, either install `libxkbcommon-x11-0` manually or
download 0.2.1.

## [0.2.0] — 2026-06-02

UI/UX polish release. Phase A (A.0-A.11) landed on top of the 0.1.0 +
B series — twelve sub-phases focused on coherence, accessibility,
and localisation rather than new sprite features. The engine renders
the same content; the chrome around it is dramatically nicer.

### Added

**Design system (Phase A.0):**
- `docs/design-system.md` — single source of truth for colours,
  typography, spacing, radii, icons, motion, and component patterns
- Every panel now references token constants instead of hardcoded
  hex values / magic numbers

**Theme system (Phase A.1, A.9):**
- Four themes: Dark, Light, Dark · High contrast, Light · High contrast
- Theme persisted in `GlobalConfig.theme`
- HC variants clear WCAG AAA (≥ 7:1) on every text tier, thicken
  the focus ring to 3 px, and zero out animation time for
  motion-sensitive users
- CI enforces contrast thresholds via unit tests

**Iconography (Phase A.2):**
- `egui-phosphor` icon font wired through `src/ui/icons.rs` — every
  in-app glyph is a named constant for grep-ability
- New "Ghost Mascot" app icon ([data/anima-engine.svg](data/anima-engine.svg))
  selected from three exploratory variants in
  [packaging/icon-variants/](packaging/icon-variants/)

**Settings sidebar redesign (Phase A.3):**
- Three tabs (Inspector / Scene / Appearance) with sticky header,
  scrollable body, entity-count footer
- Inspector has collapsible sections (Position / Appearance /
  Animation / Behavior) and quick-toggle row for Visible/Gravity
- Tab selection persists through `egui::Memory`

**Empty / error / loading states (Phase A.4):**
- `src/ui/states.rs` with reusable `empty`, `error`, `spinner`
  helpers
- Toasts redesigned per design-system §7.8: bg.elevated surface,
  semantic-coloured severity icons, radius_lg, theme-aware

**Micro-animations (Phase A.5):**
- `src/ui/anim.rs` with `ease_in_quad` / `ease_out_quad` / `lerp`
- Toast slide-in (200 ms ease-out-quad) + fade-out
  (300 ms ease-in-quad) computed off `Toast::age()`
- Tab cross-fade (100 ms) via `ctx.animate_value_with_time`
- Hover and focus transitions ride egui's built-in animation_time

**Onboarding (Phase A.6):**
- Three dismissible inline hints for fresh users (tabs, V/G shortcuts,
  theme instant-apply)
- Existing users (configs pre-A.6) skip all hints via `#[serde(default = ...)]`

**Preset library (Phase A.7):**
- Six curated presets using only the shipped demo assets:
  Cozy Companion, Productivity Zen, Halloween Party,
  Birthday Confetti, Studio Session, Cursor Follower
- Append / Replace modes; Append suffixes IDs with `_a/_b/...` to
  avoid collisions

**Keyboard map + command palette (Phase A.8):**
- `src/ui/keyboard.rs` Action enum with label + description +
  default combo (21 actions)
- Read-only keyboard reference table in the Appearance tab
- **Ctrl+K command palette** — fuzzy search across themes and
  presets, executes via `PaletteOutcome` back into `App`

**Accessibility (Phase A.9):**
- AccessKit bridge enabled via egui-winit feature → AT-SPI events
  on Linux for every egui widget
- High-contrast theme variants (see Theme system above)
- `docs/accessibility.md` documenting commitments and non-goals

**Internationalisation (Phase A.10):**
- `fluent-rs` backend with `OnceLock<RwLock<State>>` for constant-time
  locale switching
- Ten locales shipped (`en`, `ro`, `es`, `de`, `fr`, `it`, `pt-BR`,
  `pl`, `nl`, `ja`) covering ~45 keys each
- Auto-detect from `LANG` / `LC_ALL` / `LC_MESSAGES` with sensible
  fallback chain (exact match → language-only → English)
- Language picker in Appearance tab with autonyms (Română, 日本語, …)
- Explicit selection persists in `GlobalConfig.locale`

**Polish (Phase A.11):**
- Selection pulse on the active scene-list row (2 s sine, low
  amplitude, accent-coloured left stripe)
- Hardcoded values from earlier sub-phases swept into token
  references where missed

### Changed

- `Theme::label()` returns `String` (was `&'static str`) — locale-aware
- `Toast::expires_at` field replaced by `Toast::age()` / `remaining()`
  helpers backed by `created_at + lifetime`
- `panels::settings()` signature now takes `&mut Theme`,
  `&mut Option<String>`, `&mut OnboardingProgress`
- Settings sidebar default width: 280 px → 320 px

### Tests

- **119 tests** passing (up from 90 in 0.1.0)
- WCAG contrast assertions on every theme variant
- FTL syntax + key coverage parity assertions across all 10 locales

## [0.1.0] — 2026-06-02

First development release. All twelve faze landed end-to-end; the
binary is daily-driver-usable on X11 (and XWayland) with an opt-in
native Wayland path.

### Added

**Foundation (Phase 0-1):**
- Typed `AnimaError` (`thiserror`) — no more `Box<dyn Error>`
- CI: `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test`,
  smoke test under Xvfb
- Procedural demo assets factored into `src/demo/`
- `tracing` everywhere (replaced `log`); spans on non-hot operations

**Bug fixes that became invariants:**
- **Physics opt-in per entity** (default off, `G` to toggle)
- **Alpha hit-testing** — clicks on transparent corners no longer
  select circular sprites
- **`Frame::resized` returns `Result`** — no more silent fallback to
  a zero-filled frame at the wrong dimensions
- **Async hot-reload** — UI thread never blocks on asset decoding
- **Recursive dimension validation** on PNG sequences
- **Input-shape re-apply** on focus regain and unocclude

**Performance (Phase 2):**
- Parallel PNG-sequence decode via rayon
- Cached visibility/z-order (filter + sort runs only on invalidation)
- On-disk RGBA cache at `~/.cache/animaEngine/textures/`
- Spritesheet slicing uses row-stride memcpy

**UI (Phase 3):**
- egui integration via `egui-wgpu`; ⚙ button is now an egui widget
- Right-side settings panel: inspector + scene list
- Right-click context menu (Duplicate / Reset / Gravity / Z-order /
  Delete)
- Toast notifications for save / add / delete / hot-reload

**Behaviors (Phase 4):**
- `Idle` (default), `WalkAround`, `FollowCursor`, `BoundedWander`
- `TickContext` struct, per-entity `BehaviorState`, deterministic
  per-id PRNG seed for bounded wander

**Asset ecosystem (Phase 5):**
- H.264 MP4 video loader (`mp4` + `openh264`, no system deps,
  capped at 20 s / 600 frames)
- Sample pack: ghost, slime, heart, star, cat (all procedural)

**System integration (Phase 6):**
- System tray via `ksni` (StatusNotifierItem, no libappindicator)
- Global hotkeys `Ctrl+Shift+A/H/P` via `global-hotkey`
- Single-instance D-Bus handshake (`com.animaengine.Anima`); a second
  launch raises the existing window

**Native Wayland (Phase 7, opt-in):**
- Compositor probe (logs whether `zwlr_layer_shell_v1` is available)
- `sctk`-driven layer surface + wgpu bridge
- Pointer events translated to `egui::Event` (keyboard deferred)
- `wl_surface::set_input_region` click-through, matching the X11 path
- `ANIMA_USE_WAYLAND_NATIVE=1` to opt in

**Packaging (Phase 8):**
- `.desktop` + scalable SVG icon + AppStream metainfo
- `make install` with `DESTDIR` / `PREFIX` support
- AppImage build via `linuxdeploy` (`make appimage` ≈ 7 MB output)
- `.deb` via `cargo-deb` (`make deb` ≈ 5 MB output)
- Flatpak manifest at `flatpak/com.animaengine.Anima.yml` plus
  `make flatpak`

**Docs + recovery (Phase 9):**
- README rewritten; `CONTRIBUTING.md`, `docs/architecture.md`,
  `docs/config.md` added
- Panic hook + `--recover` flag — last clean config snapshot survives
  a crash; restore copies it back over the live config

### Hardening (Phase B, audit response)

- **`MAX_ANIMATION_FRAMES`**, **`MAX_SEQUENCE_FILES`**,
  **`MAX_DECODED_ASSET_BYTES`**, **`MAX_ASSET_FILE_BYTES`** added to
  `src/constants.rs` and applied at every decoder boundary
- GIF / WebP / PNG sequence / video all truncate at the frame and
  total-bytes caps with explicit warn logs
- Video loader rejects openh264 frames whose dimensions exceed
  `MAX_IMAGE_DIM`; uses `checked_mul` for the pixel-count product
- `validate_single_file` is **fail-closed** on known image
  extensions (PNG / JPEG / GIF / WebP)
- `util::atomic_write_bytes` — `AppConfig::save` and `cache::try_save`
  now write via tmp + rename so a crash mid-save can't truncate
  either file
- Drag-drop pre-validation rejects unsupported extensions, oversized
  files, directories, and files without an extension before the
  decoder spins up
- `cache::deserialize_frames` enforces count / dimension / cumulative
  byte caps — a malicious cache file can't trick us into a huge
  preallocation

### Removed

- `AppConfig::detect_asset_type` — duplicated and inconsistent with
  `animation::loader::detect_asset_type` (which now covers JPEG +
  video too). Callers use the loader version.

### Telemetry

- **Zero.** No network calls, no analytics, no crash reporting back
  home. The `--recover` flag operates strictly on local files.

## Release process

Tags are `vMAJOR.MINOR.PATCH`. Each release should bump
`Cargo.toml::version`, add a new `[X.Y.Z] — YYYY-MM-DD` section
above with the changes since the last tag, then `git tag -a vX.Y.Z`.
