//! Telling the user that the app cannot go on, where they will see it.
//!
//! On Windows a release build has no console, so a start that failed
//! (no renderer, no window) or a crash ended the process without a word:
//! the overlay never appeared, or vanished, and nothing said why. There
//! [`tell`] shows a message box with what happened and where the log and
//! the crash report are. Elsewhere the same lines are in the terminal or
//! the journal, and [`tell`] does nothing: the callers log as before.
//!
//! What it cannot reach is a fault in Rust's own start-up, before `main`
//! runs (1.7.0's, `docs/porting-windows.md`): no code of the app's has
//! run yet. The release build checks for that kind
//! (`scripts/pe-relocs.py`), and Windows records it in its event log.

use std::path::Path;

/// What went wrong, in the words the user is given.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fatal<'a> {
    /// The renderer could not be made at start.
    StartGraphics,
    /// No window, or no event loop: nothing to draw into.
    StartDesktop,
    /// Drawing failed while running (the GPU's memory, or a lost surface
    /// that could not be rebuilt).
    StoppedGraphics,
    /// A panic on the main thread, or the event loop failing; `report` is
    /// the crash report written, if one was.
    Stopped { report: Option<&'a Path> },
}

/// The message box's text: what happened, the technical `detail` the
/// caller has, then where to look.
pub fn message(what: Fatal<'_>, detail: &str, log: Option<&Path>) -> String {
    use crate::i18n::{t, t_args};
    // A panic can come before the language is set up.
    if !crate::i18n::ready() {
        crate::i18n::init(None);
    }
    let path_args = |path: &Path| {
        let mut args = fluent::FluentArgs::new();
        args.set("path", path.display().to_string());
        args
    };
    let mut text = match what {
        Fatal::StartGraphics => t("fatal-start-graphics"),
        Fatal::StartDesktop => t("fatal-start-desktop"),
        Fatal::StoppedGraphics => t("fatal-stopped-graphics"),
        Fatal::Stopped { .. } => t("fatal-stopped"),
    };
    let detail = detail.trim();
    if !detail.is_empty() {
        text.push_str("\n\n");
        text.push_str(detail);
    }
    if let Fatal::Stopped {
        report: Some(report),
    } = what
    {
        text.push_str("\n\n");
        text.push_str(&t_args("fatal-crash-report", &path_args(report)));
    }
    if let Some(log) = log {
        text.push_str("\n\n");
        text.push_str(&t_args("fatal-log", &path_args(log)));
    }
    text
}

/// Say it: a message box on Windows, nothing elsewhere. Blocks until the
/// user closes it, since the process ends right after.
pub fn tell(what: Fatal<'_>, detail: &str) {
    #[cfg(windows)]
    {
        // The log may not be on disk yet: a failure before the
        // single-instance check (`log_file`).
        let log = crate::log_file::attach();
        let text = std::panic::catch_unwind(|| message(what, detail, log.as_deref()))
            .unwrap_or_else(|_| format!("animaEngine stopped.\n\n{detail}"));
        windows::show(text);
    }
    #[cfg(not(windows))]
    let _ = (what, detail);
}

#[cfg(windows)]
mod windows {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        MessageBoxW, MB_ICONERROR, MB_OK, MB_SETFOREGROUND, MB_TOPMOST,
    };

    /// The box is shown from a thread of its own, and this one waits for
    /// it: a message box pumps its thread's messages, and on the main
    /// thread those would reach the overlay's window procedure in the
    /// middle of a failure or a panic.
    pub(super) fn show(text: String) {
        let shown = std::thread::Builder::new()
            .name("anima-fatal".into())
            .spawn(move || {
                let text = crate::util::wide(&text);
                let title = crate::util::wide("animaEngine");
                // SAFETY: both strings are NUL-terminated UTF-16 that
                // outlive the call; no owner window.
                unsafe {
                    MessageBoxW(
                        0,
                        text.as_ptr(),
                        title.as_ptr(),
                        MB_OK | MB_ICONERROR | MB_SETFOREGROUND | MB_TOPMOST,
                    );
                }
            });
        match shown {
            Ok(thread) => {
                let _ = thread.join();
            }
            Err(e) => tracing::warn!("No thread for the error message ({e})"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // The language is global and shared with tests that switch it: the
    // wording is not asserted, only its parts and that every key resolves.

    #[test]
    fn the_message_says_what_happened_then_where_to_look() {
        crate::i18n::init(Some("en"));
        let log = Path::new("C:/logs/anima-engine.log");
        let report = Path::new("C:/crashes/crash-1.txt");
        let text = message(
            Fatal::Stopped {
                report: Some(report),
            },
            "panicked at src/x.rs:1:1: oops",
            Some(log),
        );
        let parts: Vec<&str> = text.split("\n\n").collect();
        assert_eq!(parts.len(), 4, "{text}");
        assert!(!parts[0].starts_with('?'), "an untranslated key: {text}");
        assert_eq!(parts[1], "panicked at src/x.rs:1:1: oops");
        assert!(parts[2].contains("C:/crashes/crash-1.txt"), "{text}");
        assert!(parts[3].contains("C:/logs/anima-engine.log"), "{text}");
    }

    #[test]
    fn what_is_not_known_is_left_out() {
        crate::i18n::init(Some("en"));
        for what in [
            Fatal::StartGraphics,
            Fatal::StartDesktop,
            Fatal::StoppedGraphics,
            Fatal::Stopped { report: None },
        ] {
            let text = message(what, "  ", None);
            assert!(!text.contains("\n\n"), "{what:?}: {text}");
            assert!(
                !text.starts_with('?'),
                "{what:?}: an untranslated key: {text}"
            );
        }
    }
}
