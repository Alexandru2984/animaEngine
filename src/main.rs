// A release build on Windows must not drag a console window along: the
// overlay is a desktop app, and the console would sit on the desktop as a
// black rectangle the user never asked for. Debug builds keep it, because
// that is where the tracing output is read from. Everywhere else the
// process is started from a terminal and this attribute does nothing.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use anima_engine::app::App;
use anima_engine::config::AppConfig;
use anima_engine::crash::{self, RecoverOutcome};
use anima_engine::event::AnimaEvent;
use anima_engine::scene::Scene;
use anima_engine::{demo, hotkeys, window};

// The D-Bus single-instance handshake, the StatusNotifierItem tray and the
// native wlr-layer-shell path are unix-desktop-only. Their Windows
// counterparts (named mutex, Shell_NotifyIcon) land with the backend in C4.
#[cfg(unix)]
use anima_engine::single_instance::{self, AcquireOutcome};
#[cfg(unix)]
use anima_engine::{tray, wayland};
#[cfg(windows)]
use anima_engine::{win_instance, win_tray};

// Force X11 backend — XWayland on Wayland systems.
// This is required because:
// 1. X11 supports _NET_WM_WINDOW_TYPE_DOCK (true always-on-top overlay)
// 2. X11 supports _NET_WM_STATE_ABOVE reliably
// 3. X11 supports input shape (click-through) via XShape
// 4. Wayland compositors don't provide reliable always-on-top for overlay apps
// XWayland is available on virtually all Wayland systems.
#[cfg(target_os = "linux")]
use winit::platform::x11::EventLoopBuilderExtX11;

fn main() {
    // Before any thread is made: the environment is only safe to change
    // while nothing else can read it (`renderer::hybrid`).
    #[cfg(target_os = "linux")]
    let hybrid = anima_engine::renderer::hybrid::spare_discrete_gpu();
    // Before any thread is made, so every one inherits the blocked
    // signals (`quit_signal`).
    #[cfg(unix)]
    anima_engine::quit_signal::start();
    init_tracing();

    // CLI: `anima-engine --recover` restores a crash-recovery snapshot
    // and exits. Anything else runs the app. We deliberately keep the
    // flag handling argv-only (no clap dep) — it's one switch.
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--recover" || a == "-r") {
        match crash::try_recover() {
            RecoverOutcome::NoSnapshot => {
                eprintln!("No crash-recovery snapshot found — nothing to restore.");
                std::process::exit(0);
            }
            RecoverOutcome::Restored { backup } => {
                if let Some(b) = backup {
                    eprintln!(
                        "Snapshot restored. Previous config kept at: {}",
                        b.display()
                    );
                } else {
                    eprintln!("Snapshot restored.");
                }
                std::process::exit(0);
            }
            RecoverOutcome::Failed(e) => {
                eprintln!("Recovery failed: {e}");
                std::process::exit(1);
            }
        }
    }
    if args.iter().any(|a| a == "--help" || a == "-h") {
        print_help();
        std::process::exit(0);
    }
    // On stdout, one line, nothing else: what packagers' smoke checks and
    // bug reports reach for first. It used to answer "Unknown option".
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("anima-engine {}", env!("CARGO_PKG_VERSION"));
        std::process::exit(0);
    }
    // Reject anything flag-shaped we don't recognise instead of
    // silently launching the overlay: pre-fix, a typo like `--recovr`
    // started the app as if nothing was wrong — the worst possible
    // answer to a user who was explicitly asking for crash recovery.
    let unknown = unknown_flags(&args[1..]);
    if !unknown.is_empty() {
        eprintln!("Unknown option(s): {}\n", unknown.join(", "));
        print_help();
        std::process::exit(2);
    }

    // Install before any work — even our own startup can panic.
    crash::install_panic_hook();
    // The desktop's reduced-motion setting, followed from the start
    // (`motion_pref`); Reduce motion in Appearance is the app's own.
    anima_engine::motion_pref::watch();

    tracing::info!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    tracing::info!("  animaEngine v{}", env!("CARGO_PKG_VERSION"));
    tracing::info!("  Linux-first animated desktop overlay engine");
    tracing::info!("  Supported formats: PNG, GIF, WebP (animated), Spritesheets");
    tracing::info!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    // Only now: logged where `--version` and `--help` answer, it came
    // before their answer on stdout.
    #[cfg(target_os = "linux")]
    hybrid.log();

    // Single-instance handshake — must happen before any work, otherwise
    // a redundant launch would do all the setup just to hand off.
    #[cfg(unix)]
    let instance: InstanceHandle = match single_instance::try_acquire() {
        AcquireOutcome::Claimed(conn) => conn,
        AcquireOutcome::HandedOff => {
            tracing::info!("Another instance is already running. Asked it to raise.");
            std::process::exit(0);
        }
    };
    // The same handshake over a named mutex and event (`win_instance`).
    #[cfg(windows)]
    let instance: InstanceHandle = match win_instance::try_acquire() {
        Some(win_instance::Acquire::Claimed(instance)) => Some(instance),
        Some(win_instance::Acquire::HandedOff) => {
            tracing::info!("Another instance is already running. Asked it to raise.");
            std::process::exit(0);
        }
        // The kernel objects could not be created: run anyway, since a
        // second overlay is a smaller failure than none.
        None => None,
    };
    // The log's file, now that this is the instance that runs: a second
    // start, which has just handed over, must not move its log aside.
    #[cfg(windows)]
    if let Some(path) = anima_engine::log_file::attach() {
        tracing::info!(
            "Log file: {}",
            anima_engine::drop_validate::redact_path(&path)
        );
    }
    #[cfg(not(any(unix, windows)))]
    let instance: InstanceHandle = None;

    // Probe native Wayland capabilities before the platform-info log so
    // its Wayland warning can tell whether the native layer-shell path
    // (no XWayland caveats) is actually about to be used, instead of
    // unconditionally telling a sway/Hyprland/river user that
    // click-through doesn't work when it's about to work fine.
    #[cfg(unix)]
    let native_wayland_active = {
        let wayland_caps = wayland::detect();
        let active = wayland_caps.layer_shell
            && anima_engine::util::env_flag_on(
                std::env::var_os("ANIMA_USE_WAYLAND_NATIVE").as_deref(),
            );
        wayland::log_status(&wayland_caps, active);
        active
    };
    #[cfg(not(unix))]
    let native_wayland_active = false;

    window::platform::log_platform_info(native_wayland_active);
    #[cfg(unix)]
    {
        window::linux::check_compositor();
    }

    // First-run demo so users see something on screen. Safe to delete from config.
    demo::generate_assets();

    let mut config = AppConfig::load();
    tracing::info!(
        "Config loaded: {} characters, playback={}",
        config.characters.len(),
        config.global.playback_enabled
    );

    // Bound the on-disk decoded-frame cache (W.2). Editing or swapping
    // assets orphans old cache files; this evicts the oldest once the
    // directory exceeds its cap. Off-thread so a large sweep never
    // delays the window appearing.
    if let Err(e) = std::thread::Builder::new()
        .name("anima-cache-sweep".into())
        .spawn(|| {
            // Said, not dropped: what it freed and kept is what someone
            // asking about the cache's size wants to read (DEAD-001).
            let swept = anima_engine::animation::cache::sweep();
            if swept.removed > 0 {
                tracing::info!(
                    "Frame cache: {} old file(s) removed, {} MB freed, {} MB kept",
                    swept.removed,
                    swept.freed_bytes / (1024 * 1024),
                    swept.kept_bytes / (1024 * 1024)
                );
            }
        })
    {
        tracing::warn!("Cache-sweep thread failed to spawn: {e}");
    }

    // i18n: prefer the explicit setting in config; otherwise detect from
    // the user's environment locale. After this call, anima_engine::i18n::t
    // is available everywhere.
    anima_engine::i18n::init(config.global.locale.as_deref());
    tracing::info!("Active locale: {}", anima_engine::i18n::current_locale());
    // A first run's demo characters, named in that language — the config
    // was made before the language was known.
    if anima_engine::config::first_run() && config.name_demo_characters() {
        if let Err(e) = config.save() {
            tracing::warn!("Config save failed: {e}");
        }
    }
    // Seed the crash-recovery slot so a panic between now and the first
    // user-driven save still produces a useful snapshot.
    crash::record_known_good(&config);

    let scene = Scene::from_config(&config);

    // Opt-in native Wayland path. Requires:
    //   - ANIMA_USE_WAYLAND_NATIVE=1 in the environment
    //   - A compositor that advertises zwlr_layer_shell_v1 (wlroots, sway,
    //     Hyprland, river, …). Mutter / KWin will fail the probe and we
    //     fall through to the X11 path.
    //
    // On success this never returns. On failure we log a warning and
    // continue with winit + XWayland as if the flag weren't set.
    #[cfg(unix)]
    {
        if native_wayland_active {
            tracing::info!("ANIMA_USE_WAYLAND_NATIVE=1 set — trying native layer-shell path");
            // The overlay first, and only then what is wired to it
            // (`run_native_session`): those services are each taken once
            // per process, and a failure here falls back to the X11 path,
            // which takes them itself (BUG-004).
            match wayland::start_native(scene, config.clone()) {
                Ok(session) => {
                    run_native_session(session, &config, instance);
                    return;
                }
                Err(e) => {
                    tracing::warn!("Native Wayland init failed: {e}. Falling back to X11 path.");
                    // Re-load scene because the previous one was consumed.
                    let scene = Scene::from_config(&config);
                    run_winit_path(config, scene, instance);
                    return;
                }
            }
        }
    }

    run_winit_path(config, scene, instance);
}

/// The native Wayland session, made ([`wayland::start_native`]): wire the
/// app's outside services to it and run it to its end.
#[cfg(unix)]
fn run_native_session(
    session: wayland::NativeSession,
    config: &AppConfig,
    mut instance: InstanceHandle,
) {
    // One channel into the native loop, fed by the D-Bus activation
    // service (so compositor bindings on sway/Hyprland can dispatch
    // the same actions the X11 path's global hotkeys produce) and by
    // the tray, which this path never used to start.
    let (event_tx, event_rx) = single_instance::wayland_event_channel();
    if let Some(conn) = instance.take() {
        single_instance::install_wayland_service(conn, event_tx.clone());
    }
    // The battery, for holding still while on it; the compositor
    // says when the user is away (`anima_engine::away`).
    anima_engine::away::spawn_watch(
        anima_engine::event::EventSink::Channel(event_tx.clone()),
        false,
    );
    anima_engine::quit_signal::connect(anima_engine::event::EventSink::Channel(event_tx.clone()));
    let _tray_thread = tray::spawn(anima_engine::event::EventSink::Channel(event_tx));
    // T.2: the portal is the only global-hotkey mechanism that
    // exists on the native path — XGrabKey has no X server here.
    let portal_strategy = hotkeys::probe::resolve(
        config.global.hotkey_backend,
        hotkeys::probe::portal_version(),
        false,
    );
    tracing::info!("Hotkey strategy (native): {}", portal_strategy.describe());
    let portal_rx = match portal_strategy {
        hotkeys::probe::HotkeyStrategy::Portal { .. } => {
            Some(hotkeys::portal::spawn_bg(&config.keybindings))
        }
        _ => None,
    };
    match session.run(Some(event_rx), portal_rx) {
        Ok(()) => tracing::info!("Native Wayland session ended cleanly."),
        Err(e) => {
            // Past the start there is no falling back: the services are
            // this session's, and a compositor gone takes XWayland too.
            // Unsaved edits were saved on the way out.
            tracing::error!(
                "Native Wayland session failed: {e}. Unset ANIMA_USE_WAYLAND_NATIVE \
                 to use the X11 path."
            );
            std::process::exit(1);
        }
    }
}

/// What the single-instance handshake hands back to be kept alive for the
/// process lifetime: on unix the owned D-Bus connection the activation
/// service is installed on, on Windows the named mutex and raise event.
#[cfg(unix)]
type InstanceHandle = Option<zbus::Connection>;
#[cfg(windows)]
type InstanceHandle = Option<win_instance::Instance>;
#[cfg(not(any(unix, windows)))]
type InstanceHandle = Option<()>;

/// X11 / XWayland path — the default. Factored into its own function so
/// the native-Wayland branch above can fall back to it cleanly.
fn run_winit_path(config: AppConfig, scene: Scene, instance: InstanceHandle) {
    // winit loads libxkbcommon-x11 with dlopen() for X11 keyboard input,
    // and panics when it is missing. The AppImage uses the system's copy
    // (scripts/build-appimage.sh says why), and a desktop without any Qt
    // app may not have it: say what to install, instead of a panic.
    #[cfg(target_os = "linux")]
    if xkbcommon_dl::x11::xkbcommon_x11_option().is_none() {
        let msg = "animaEngine needs libxkbcommon-x11, which is not installed. \
                   Install the package (Debian/Ubuntu: libxkbcommon-x11-0; Fedora: \
                   libxkbcommon-x11; Arch: libxkbcommon-x11) and start it again.";
        tracing::error!("{msg}");
        eprintln!("{msg}");
        std::process::exit(1);
    }

    // Force X11 backend for reliable overlay support.
    // On Wayland systems, XWayland provides all the window hints we need.
    // Use `with_user_event` so the tray (and future global hotkeys) can
    // post commands back to the UI thread.
    // And whether it is X11's: winit's default, when X11's cannot be
    // made, is Wayland's, where there is no X server for XGrabKey or the
    // full-screen watch.
    #[cfg(target_os = "linux")]
    let (event_loop, has_x11) = {
        let mut builder = winit::event_loop::EventLoop::<AnimaEvent>::with_user_event();
        builder.with_x11();
        match builder.build() {
            Ok(el) => {
                tracing::info!("Event loop created with X11 backend (XWayland if on Wayland)");
                (el, true)
            }
            Err(e) => {
                tracing::error!("Failed to create X11 event loop: {e}");
                tracing::info!("Falling back to default event loop…");
                match winit::event_loop::EventLoop::<AnimaEvent>::with_user_event().build() {
                    Ok(el) => {
                        use winit::platform::x11::EventLoopExtX11;
                        let x11 = el.is_x11();
                        (el, x11)
                    }
                    Err(e2) => {
                        tracing::error!("Failed to create fallback event loop: {e2}");
                        std::process::exit(1);
                    }
                }
            }
        }
    };

    #[cfg(not(target_os = "linux"))]
    let (event_loop, has_x11) =
        match winit::event_loop::EventLoop::<AnimaEvent>::with_user_event().build() {
            Ok(el) => (el, true),
            Err(e) => {
                tracing::error!("Failed to create event loop: {e}");
                anima_engine::fatal::tell(anima_engine::fatal::Fatal::StartDesktop, &e.to_string());
                std::process::exit(1);
            }
        };

    // Spawn the tray on its own thread. It posts AnimaEvent commands back
    // to us via this proxy; ignore the join handle — the tray dies with
    // the process.
    #[cfg(unix)]
    {
        anima_engine::quit_signal::connect(anima_engine::event::EventSink::Winit(
            event_loop.create_proxy(),
        ));
        let _tray_thread = tray::spawn(anima_engine::event::EventSink::Winit(
            event_loop.create_proxy(),
        ));
        // Stepping aside for full-screen apps (`anima_engine::fullscreen`).
        if has_x11 {
            anima_engine::window::x11_windows::spawn_fullscreen_watch(
                anima_engine::event::EventSink::Winit(event_loop.create_proxy()),
            );
        }
        // Holding still while nobody is there (`anima_engine::away`).
        anima_engine::away::spawn_watch(
            anima_engine::event::EventSink::Winit(event_loop.create_proxy()),
            true,
        );
    }
    // Held to the end of this function: dropping it removes the icon,
    // which Windows would otherwise leave behind as a dead entry.
    #[cfg(windows)]
    let _tray = win_tray::spawn(event_loop.create_proxy());

    // T.2: resolve the hotkey backend (config preference + portal
    // probe) and wire whichever mechanism won. The portal handshake
    // can sit behind a system permission dialog for minutes, so it
    // runs on a background bridge thread — startup never blocks, and
    // a handshake failure triggers the *deferred* XGrabKey fallback
    // (or the warning banner, via AnimaEvent::HotkeysUnavailable).
    let strategy = hotkeys::probe::resolve(
        config.global.hotkey_backend,
        hotkeys::probe::portal_version(),
        // An X server (native or XWayland) when the event loop above is
        // X11's, as it is unless that could not be made.
        has_x11,
    );
    tracing::info!("Hotkey strategy: {}", strategy.describe());

    // Each arm yields (controller, available): the controller has to
    // outlive the app — dropping it un-registers every binding — and the
    // flag drives the warning banner below.
    let (_hotkeys, hotkeys_available): (Option<hotkeys::HotkeyController>, bool) = match strategy {
        hotkeys::probe::HotkeyStrategy::Portal { .. } => {
            #[cfg(unix)]
            {
                let rx = hotkeys::portal::spawn_bg(&config.keybindings);
                let proxy = event_loop.create_proxy();
                let bindings = config.keybindings.clone();
                let spawned = std::thread::Builder::new()
                    .name("anima-portal-bridge".into())
                    .spawn(move || portal_bridge(rx, proxy, &bindings));
                let started = match spawned {
                    Ok(_) => true,
                    Err(e) => {
                        tracing::warn!("Portal bridge thread failed to spawn: {e}");
                        false
                    }
                };
                // Banner decisions for this branch arrive later through
                // AnimaEvent::HotkeysUnavailable — assume available now.
                (None, started)
            }
            // Only reachable off unix when the user pinned
            // `hotkey_backend = "portal"` in config — the probe never
            // returns a version there. Say so instead of going silent.
            #[cfg(not(unix))]
            {
                tracing::warn!(
                    "hotkey_backend = portal is unix-only; no global hotkeys this session"
                );
                (None, false)
            }
        }
        hotkeys::probe::HotkeyStrategy::X11Grab => {
            // Grab the user's globally-bound chords (ToggleEditMode,
            // HideOverlay, PauseAll — anything else with a modifier) off
            // the way to the first frame, on a thread that then sleeps in
            // the X server's socket until one is pressed
            // (`hotkeys::x11_grab`). None grabbed, the banner says so.
            #[cfg(unix)]
            {
                let proxy = event_loop.create_proxy();
                let bindings = config.keybindings.clone();
                let spawned = std::thread::Builder::new()
                    .name("anima-hotkeys".into())
                    .spawn(move || {
                        match hotkeys::x11_grab::Grabber::new(hotkeys::global_chords(&bindings)) {
                            Some(grabber) => {
                                grabber.serve(|action, chord| {
                                    let _ =
                                        proxy.send_event(AnimaEvent::Shortcut(action, Some(chord)));
                                });
                            }
                            None => {
                                let _ = proxy.send_event(AnimaEvent::HotkeysUnavailable);
                            }
                        }
                    });
                (None, spawned.is_ok())
            }
            // On Windows the hotkeys belong to the thread that registers
            // them, and only the event loop's runs a message loop.
            #[cfg(not(unix))]
            {
                let ctrl = hotkeys::register(event_loop.create_proxy(), &config.keybindings);
                let registered = ctrl.is_some();
                (ctrl, registered)
            }
        }
        hotkeys::probe::HotkeyStrategy::DbusOnly => (None, false),
    };

    // Now that we have a proxy, install the single-instance service so a
    // future redundant launch can ask us to raise instead of starting up.
    #[cfg(unix)]
    {
        if let Some(conn) = instance {
            single_instance::install_service(conn, event_loop.create_proxy());
        }
    }
    #[cfg(windows)]
    {
        if let Some(instance) = instance {
            instance.listen(event_loop.create_proxy());
        }
    }
    #[cfg(not(any(unix, windows)))]
    let _ = instance;

    let partly_unread = config.set_aside.unread();
    let mut app = App::new(config, scene);
    if anima_engine::config::loaded_defaults_over_unreadable_config() {
        app.push_warning(anima_engine::ui::Warning::ConfigUnreadable);
    }
    if partly_unread {
        app.push_warning(anima_engine::ui::Warning::ConfigPartlyUnread);
    }
    if hotkeys_available {
        app.set_hotkey_backend_status(strategy.status());
    } else {
        // hotkeys::register returned None — typically a native Wayland
        // session without XGrabKey. The tray + ⚙ button still work;
        // the banner makes the loss discoverable, and the Keybindings tab
        // says the same instead of naming a backend that did not start.
        app.set_hotkey_backend_status(hotkeys::probe::HotkeyStatus::TrayOnly);
        app.push_warning(anima_engine::ui::Warning::GlobalHotkeysUnavailable);
    }

    tracing::info!("Starting event loop…");
    tracing::info!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    tracing::info!("  PASS-THROUGH MODE (default)");
    tracing::info!("  Clicks go through to desktop. Characters float on top.");
    tracing::info!("");
    tracing::info!("  ⚙ Click the button in the top-right corner to toggle EDIT MODE");
    tracing::info!("");
    tracing::info!("  In edit mode:");
    tracing::info!("    Click+Drag  — Move characters");
    tracing::info!("    Escape      — Return to pass-through mode");
    tracing::info!("    Space       — Toggle play/pause animations");
    tracing::info!("    S           — Save config");
    tracing::info!("    Q           — Save and quit");
    tracing::info!("");
    tracing::info!(
        "  Config: {}",
        anima_engine::drop_validate::redact_path(&AppConfig::config_path())
    );
    tracing::debug!("  Config (full): {}", AppConfig::config_path().display());
    tracing::info!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");

    if let Err(e) = event_loop.run_app(&mut app) {
        tracing::error!("Event loop error: {e}");
        anima_engine::fatal::tell(
            anima_engine::fatal::Fatal::Stopped { report: None },
            &e.to_string(),
        );
        std::process::exit(1);
    }
}

fn print_help() {
    eprintln!(
        "animaEngine v{} — animated desktop overlay engine

USAGE:
    anima-engine [OPTIONS]

OPTIONS:
    -h, --help       Print this help and exit
    -V, --version    Print the version and exit
    -r, --recover    Restore a crash-recovery snapshot over the live
                     config (the live config is backed up to
                     config.toml.bak), then exit.

ENVIRONMENT:
    RUST_LOG=anima_engine=debug    Verbose logs
    ANIMA_NO_CACHE=1               Bypass the on-disk RGBA cache
    ANIMA_USE_WAYLAND_NATIVE=1     Try native wlr-layer-shell
    __NV_PRIME_RENDER_OFFLOAD=1    Draw on a laptop's NVIDIA GPU (or use
                                   prime-run) where it can draw transparently
                                   (not on X11); otherwise it is left asleep

See README.md for more.",
        env!("CARGO_PKG_VERSION")
    );
}

/// Initialize tracing-subscriber with millisecond timestamps and RUST_LOG support.
/// Default level: info. Override with `RUST_LOG=debug` (or any standard env-filter syntax).
fn init_tracing() {
    use tracing_subscriber::{fmt, prelude::*, EnvFilter};

    let env_filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));

    let registry = tracing_subscriber::registry().with(env_filter).with(
        fmt::layer()
            .with_target(false)
            .with_timer(fmt::time::uptime()),
    );
    // On Windows also to a file: a release build has no console, so the
    // terminal's copy goes nowhere (`log_file`).
    #[cfg(windows)]
    let registry = registry.with(anima_engine::log_file::layer());
    registry
        // What Appearance -> About's diagnostic report says it saw.
        .with(anima_engine::diagnostics::Layer)
        .init();
}

/// Bridge the portal message stream onto the winit event loop. First
/// message decides: `Ready` starts the activation pump; anything else
/// runs the deferred XGrabKey fallback, and only when that also fails
/// does the warning banner fire. Runs for the process lifetime.
#[cfg(unix)]
fn portal_bridge(
    rx: std::sync::mpsc::Receiver<hotkeys::portal::PortalMsg>,
    proxy: winit::event_loop::EventLoopProxy<AnimaEvent>,
    bindings: &anima_engine::keybindings::KeyBindings,
) {
    use hotkeys::portal::PortalMsg;

    match rx.recv() {
        Ok(PortalMsg::Ready) => {
            tracing::info!("Portal shortcuts active");
            let _ = proxy.send_event(AnimaEvent::PortalShortcutsActive);
            while let Ok(msg) = rx.recv() {
                let PortalMsg::Activated(action) = msg else {
                    continue;
                };
                // The desktop owns these keys: which chord, it does not say.
                if proxy
                    .send_event(AnimaEvent::Shortcut(action, None))
                    .is_err()
                {
                    return; // event loop gone — exit with it
                }
            }
            tracing::warn!("Portal channel closed; shortcuts inactive");
            let _ = proxy.send_event(AnimaEvent::HotkeysUnavailable);
        }
        _ => {
            // Failed or sender already dropped → deferred fallback.
            tracing::warn!("Portal unavailable; falling back to XGrabKey");
            match hotkeys::x11_grab::Grabber::new(hotkeys::global_chords(bindings)) {
                Some(grabber) => {
                    tracing::info!("XGrabKey fallback active");
                    let _ = proxy.send_event(AnimaEvent::PortalShortcutsDenied);
                    // This thread waits for the shortcuts from now on.
                    grabber.serve(|action, chord| {
                        let _ = proxy.send_event(AnimaEvent::Shortcut(action, Some(chord)));
                    });
                }
                None => {
                    let _ = proxy.send_event(AnimaEvent::HotkeysUnavailable);
                }
            }
        }
    }
}

/// Args that look like flags (`-…`) but aren't ones we know. Positional
/// args pass through untouched (there are none today, but a future
/// `anima-engine scene.toml` shouldn't be rejected by this gate).
/// Extracted from `main` so the decision is unit-testable.
fn unknown_flags(args: &[String]) -> Vec<String> {
    const KNOWN: &[&str] = &["-h", "--help", "-V", "--version", "-r", "--recover"];
    args.iter()
        .filter(|a| a.starts_with('-') && !KNOWN.contains(&a.as_str()))
        .cloned()
        .collect()
}

#[cfg(test)]
mod cli_tests {
    use super::unknown_flags;

    fn v(args: &[&str]) -> Vec<String> {
        args.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn known_flags_pass() {
        assert!(unknown_flags(&v(&["--recover"])).is_empty());
        assert!(unknown_flags(&v(&["-h", "--help", "-r"])).is_empty());
        assert!(unknown_flags(&v(&["--version", "-V"])).is_empty());
        assert!(unknown_flags(&v(&[])).is_empty());
    }

    #[test]
    fn typos_and_strangers_are_caught() {
        // The exact failure that motivated this: a --recover typo must
        // not silently launch the overlay.
        assert_eq!(unknown_flags(&v(&["--recovr"])), v(&["--recovr"]));
        assert_eq!(
            unknown_flags(&v(&["--frobnicate", "-x"])),
            v(&["--frobnicate", "-x"])
        );
    }

    #[test]
    fn positional_args_are_not_flags() {
        assert!(unknown_flags(&v(&["scene.toml"])).is_empty());
    }
}
