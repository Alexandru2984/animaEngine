# Roadmap

animaEngine ships in **thematic minor releases**: each 0.x.0 has one
clear focus area, and patch releases (0.x.y) close anything the audit
or the field uncovers afterwards. Versions land sequentially — no
parallel feature tracks.

## Shipped

| Release | Theme | Highlights |
|---------|-------|------------|
| 0.1.0   | Bootstrap | wgpu sprite quads, transparent X11 window, click-through, drag-drop |
| 0.2.0   | UI / a11y foundation | egui settings panel, themes, i18n, AccessKit, presets, command palette |
| 0.3.0   | Engine polish | multi-monitor, asset library, sprite groups, animation curves, behaviors |
| 0.3.1 / 0.3.2 | Packaging | icon resolution chain on GNOME / Ubuntu (.deb) |
| 0.4.0   | UX completion | rebindable keymap, collapse-state persistence, perf overlay, native-speaker locale review, onboarding 2.0 |
| 0.5.0   | Platform reach | native Wayland parity (wlroots), `cargo-fuzz` harness |
| 0.5.1 – 0.5.4 | Hardening | audit follow-ups: per-asset caps, redaction sweep, path canonicalisation, refactor split, MAX_ENTITIES enforcement, AT-SPI disclosure |

## Candidates for 1.8

Not commitments — what is known to be missing, with where it came from.

- **Windows out of preview.** The build has run under Wine only: run it
  on real Windows (the kit in `packaging/windows/test-kit/`), above all
  the fixes checked there by Wine or by reading alone — the tray,
  starting twice while quitting, recovery after a GPU reset, shortcuts
  registered again when changed (they apply at the next start for now).
  Then sign it; until then SmartScreen asks on every download.
- **Publishing.** Flathub: the manifest builds and passes the linter;
  the submission and the app id's verification token on animaengine.eu
  are still to do ([flatpak/FLATHUB.md](flatpak/FLATHUB.md)). The AUR
  package and the Flathub manifest follow each tag.
- **Decoders out of process.** OpenH264 and symphonia decode in the
  app's own process, behind checks written for each way found to crash
  them or have them allocate without bound
  ([docs/fuzzing.md](docs/fuzzing.md)). A decoder in a process of its
  own would close the ways not found yet — an MP4 sound's `esds`
  descriptor can still ask for 256 MiB. The `video` feature's opt-out
  remains the interim answer for video.
- **One core for both loops.** The X11 and native Wayland loops still
  each hold the session's state and run its steps; seven of the eight
  differences the 2026-11 audit found between them are closed, the last
  being the next item. Merged piece by piece, not in one rewrite.
- **Native Wayland after a lost GPU.** The X11 path and Windows rebuild
  the renderer when its surface keeps failing; the native loop does not
  yet, and the test rig has no way to cause a GPU reset.
- **Verification debt.** The 7-day desktop soak (docs/soak-testing.md)
  has a protocol, not yet results. A native speaker's pass over the nine
  machine-translated languages. A reproducible-build check in CI, in a
  digest-pinned container — the release binary was shown reproducible
  locally in 1.5 ([threat-model.md](docs/threat-model.md)).

## Released

**1.7.1 (current)** — the Windows version starts (2026-12-28). 1.7.0's
Windows files closed at once on every Windows: the toolchain they were
built with broke the program's per-thread data once Windows moved it in
memory, which Wine, where they were tested, never does. They are now
built on Ubuntu 26.04, a check refuses a build with the fault, and the
Windows tests run the program moved. Notes:
[docs/release-notes/v1.7.1.md](docs/release-notes/v1.7.1.md).

**1.7.0** — accessibility (2026-12-26). The settings from the
keyboard alone: a focus ring round whatever has the focus, Tab reaching
every control (no stops on a scroll area's hidden parts or on
switched-off fields) and Shift+Tab on native Wayland, each tab walked
on both backends. WCAG contrast for text and control outlines over any
desktop, a name for every control, Reduce motion following the
desktop's setting, a test against flashing, and a backup restored twice
no longer doubling the scenes. Windows remains a preview. Notes:
[docs/release-notes/v1.7.0.md](docs/release-notes/v1.7.0.md).

**1.6.0** — trust (2026-11-30). After an adversarial audit of
the whole tree and fuzzing of the app's file readers (17 targets, in
CI on every push): crafted videos, sounds and pictures can no longer crash or
freeze the app or have it ask for gigabytes of memory; backups and the
copies of the settings kept aside are private; a restored backup, a
Shimeji pack or a script can no longer reach past its checks; and a
long list of fixes on both backends. Behavior scripts lost function
pointers and capturing closures, which escaped Rhai's memory limits; no
bundled script used them. Windows remains a preview. Notes:
[docs/release-notes/v1.6.0.md](docs/release-notes/v1.6.0.md).

**1.5.2** — Quit works again on sway and Hyprland, and the first-run
tour fits a hidden ⚙ button (2026-11-11).

**1.5.1** — the ⚙ button can be hidden, animated PNGs play, and the
native Wayland overlay comes back when its monitor goes (2026-11-10).

**1.5.0** — the characters come to life, and the overlay finds a place
in your day (2026-11-10): tapping them, their own lines and sounds,
tag, following, greetings, moods, hours of their own; reminders, a focus
timer, bedtime, snooze, dozing while you are away; undo, several
characters at once, groups and alignment; named scenes with pictures and
a schedule, shared as files, and backups. The first release with a
Windows installer, as a preview. 1.4 reads a 1.5 config only while it
holds nothing new to 1.4, such as a character playing tag.

**1.4.0** — screen readers, a file chooser, and a command
palette that runs actions (2026-09). Orca and other AT-SPI screen
readers can read and operate the settings on both backends — for the
first time: the bridge described since 0.2 had never been connected.
"Add file…" picks characters through the desktop's file chooser, and
Ctrl+K runs any action. Additive only.

**1.3.0** — editing on every monitor, and input methods on
native Wayland (2026-09). Characters on a second monitor were drawn but
could not be touched on the native backend; now they can be selected
and dragged across screens on both. Chinese, Japanese and Korean input
methods reach the native backend through text-input-v3. Additive only.

**1.2.1** — fixes from running what 1.2 had only tested
(2026-09): the sound device is held only while there is sound, the
Flatpak starts on Wayland sessions, the AppImage uses the system's
libxkbcommon, and a relaunch right after Quit takes over from the
exiting instance.

**1.2.0** — scripting (2026-09). A character's behavior can be
a sandboxed Rhai script that plays position-panned sounds and reads
aggregate machine load — three of the four post-1.0 roadmap items,
delivered as script capabilities rather than one-off behaviors.
Shortcuts became layout-independent. The native Wayland backend gained
the file drops and tray icon its feature list had claimed, the two
backends' event handling was merged into one copy, and the Windows port
now compiles in CI with a tray and a single instance (not yet run on
Windows). Additive only: no change to the 1.x config, D-Bus, CLI or path
guarantees.

**1.1.0** — the first release after 1.0 (2026-09), and the
first shaped by running the overlay rather than only testing it. A
headless-compositor harness with a virtual pointer and keyboard found
eighteen defects the suite could not see; two new interactions (poke,
hover-startle) ship alongside the fixes. No change to the 1.x config,
D-Bus, CLI or path guarantees.

**1.0.0** — the first stable release (2026-08). The config stability
guarantee holds across the whole 1.x line; shipped after an RC bake
(rc1 → rc3) and two external audit/hardening rounds. `.deb` + AppImage
(built on glibc 2.35 for broad reach) are live on GitHub Releases; the
Flathub/AUR bumps are in progress. Full history in
[CHANGELOG.md](CHANGELOG.md).

## The road to 1.0 — delivered

Full engineering plan with sub-phases, sizing, risks and
definition-of-done per release: [docs/roadmap-1.0.md](docs/roadmap-1.0.md).

| Release | Theme | Headline |
|---------|-------|----------|
| 0.6.0 | Platform completeness | Portal global shortcuts (GNOME/KDE Wayland), real window-per-monitor rendering, hotplug, suspend/resume |
| 0.7.0 | Content & features | Shimeji pack import, multi-state animations, library thumbnails, group composition |
| 0.8.0 | UI/UX polish | Audit-driven polish pass: motion, first-run, inspector ergonomics, a11y re-audit |
| 0.9.0 | Stability freeze | Config versioning + migrations, soak harness, perf HUD completion, fuzz expansion, docs audit |
| 1.0.0 | The contract | Config stability guarantee, three live install channels, RC bake |

1.0 is a contract, not a number: configs stay compatible across 1.x,
nothing in the UI is half-built, global shortcuts work natively on
GNOME, KDE and wlroots, and a documented multi-day soak shows flat
memory.

## Non-goals (for now)

- **A macOS port, and running on the BSDs** — the engine assumes
  Linux idioms (XDG paths, AT-SPI, D-Bus, wl_compositor). FreeBSD
  compiles in CI (the `cross` job) but has never been run, and macOS
  has no backend. A port is welcome as a community PR; the maintainer
  has no hardware to test on, so it is not scheduled.
- **Network features** — telemetry, asset CDN, auto-update, remote
  control. animaEngine makes zero network calls and intends to keep
  it that way; see [docs/threat-model.md](docs/threat-model.md).
- **Bundled assets** — the project ships five small demo characters
  (ghost, slime, heart, star, cat) for the first run and the presets.
  Curated asset packs are out of scope; users point `ANIMA_ASSETS_DIR`
  at their own collection.

## How releases are cut

1. The theme is picked when the previous release closes its audit.
2. Sub-phases are sized so each is one self-contained commit (CI
   green, fmt + clippy + tests). 8–10 sub-phases per minor is the
   sweet spot.
3. After the last sub-phase: bump `Cargo.toml`, write the CHANGELOG
   entry, add `docs/release-notes/v<version>.md`, rebuild `.deb` /
   AppImage / Flatpak with refreshed SHA256SUMS.
4. A security audit runs against the unreleased tree before tagging.
   Findings either land in the same release or schedule the next
   patch series.

See [CHANGELOG.md](CHANGELOG.md) for the per-release detail.
