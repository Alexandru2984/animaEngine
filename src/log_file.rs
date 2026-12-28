//! The log on disk, for Windows. A release build there has no console
//! (`windows_subsystem` in `main.rs`), so everything the app logged went
//! nowhere: when 1.7.0 could not start, nothing said why. There the log is
//! also written to `%LOCALAPPDATA%\animaEngine\cache\logs\anima-engine.log`,
//! one file per run, with the run before kept beside it as
//! `anima-engine.previous.log`. Elsewhere the process has a terminal or the
//! journal, and this module is not wired in.
//!
//! The file is opened only once this process holds the single-instance
//! lock ([`attach`]): a second start, which hands over and exits, would
//! otherwise move the running instance's log aside. Until then the lines
//! are kept in memory, up to [`EARLY_LIMIT`], and written first.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// The most one run writes: past it the file says it stopped, and the rest
/// of the run is not recorded. Two runs' files are kept, so the logs never
/// take more than twice this.
pub const LIMIT: u64 = 8 * 1024 * 1024;

/// What is kept in memory before [`attach`]: the start's lines, which are
/// few. Past it they are dropped, and the file says so.
pub const EARLY_LIMIT: usize = 256 * 1024;

const NAME: &str = "anima-engine.log";
const PREVIOUS: &str = "anima-engine.previous.log";

enum Sink {
    /// Before [`attach`].
    Early { lines: Vec<u8>, dropped: bool },
    File {
        file: std::fs::File,
        path: PathBuf,
        written: u64,
        full: bool,
    },
    /// The file could not be made or written: logging goes on without it.
    Off,
}

/// A run's log file. One lives in a static ([`layer`], [`attach`]); tests
/// make their own.
pub struct LogFile {
    sink: Mutex<Sink>,
}

impl LogFile {
    pub const fn new() -> Self {
        Self {
            sink: Mutex::new(Sink::Early {
                lines: Vec::new(),
                dropped: false,
            }),
        }
    }

    /// Keep `bytes`: in memory before [`LogFile::attach_at`], in the file
    /// after, up to the limits. Never fails: a log that cannot be written
    /// must not take the app down with it.
    pub fn write_bytes(&self, bytes: &[u8]) {
        let mut sink = self.sink.lock().unwrap_or_else(|p| p.into_inner());
        match &mut *sink {
            Sink::Early { lines, dropped } => {
                if lines.len() + bytes.len() <= EARLY_LIMIT {
                    lines.extend_from_slice(bytes);
                } else {
                    *dropped = true;
                }
            }
            Sink::File {
                file,
                written,
                full,
                ..
            } => {
                if *full {
                    return;
                }
                let ok = if *written + bytes.len() as u64 > LIMIT {
                    *full = true;
                    let note = format!(
                        "… the log stops here, at {} MiB; the rest of this run is not recorded\n",
                        LIMIT / (1024 * 1024)
                    );
                    io::Write::write_all(file, note.as_bytes()).is_ok()
                } else {
                    *written += bytes.len() as u64;
                    io::Write::write_all(file, bytes).is_ok()
                };
                if !ok {
                    *sink = Sink::Off;
                }
            }
            Sink::Off => {}
        }
    }

    /// Start writing to `dir`: the last run's file is moved aside, a new
    /// one made, and what was kept in memory goes in first. Once only; a
    /// later call gives back the file already in use.
    pub fn attach_at(&self, dir: &Path) -> io::Result<PathBuf> {
        let mut sink = self.sink.lock().unwrap_or_else(|p| p.into_inner());
        let (lines, dropped) = match &mut *sink {
            Sink::Early { lines, dropped } => (std::mem::take(lines), *dropped),
            Sink::File { path, .. } => return Ok(path.clone()),
            Sink::Off => return Err(io::Error::other("the log file failed earlier")),
        };
        match open(dir, &lines, dropped) {
            Ok((file, path, written)) => {
                *sink = Sink::File {
                    file,
                    path: path.clone(),
                    written,
                    full: false,
                };
                Ok(path)
            }
            Err(e) => {
                *sink = Sink::Off;
                Err(e)
            }
        }
    }

    /// The file written to, once attached.
    pub fn path(&self) -> Option<PathBuf> {
        match &*self.sink.lock().unwrap_or_else(|p| p.into_inner()) {
            Sink::File { path, .. } => Some(path.clone()),
            _ => None,
        }
    }
}

impl Default for LogFile {
    fn default() -> Self {
        Self::new()
    }
}

fn open(dir: &Path, early: &[u8], dropped: bool) -> io::Result<(std::fs::File, PathBuf, u64)> {
    std::fs::create_dir_all(dir)?;
    let path = dir.join(NAME);
    if path.exists() {
        // Replaces the run before last's, on Windows too.
        std::fs::rename(&path, dir.join(PREVIOUS))?;
    }
    let mut file = std::fs::File::create(&path)?;
    io::Write::write_all(&mut file, early)?;
    let mut written = early.len() as u64;
    if dropped {
        let note = "… some lines from the start were not kept\n".as_bytes();
        io::Write::write_all(&mut file, note)?;
        written += note.len() as u64;
    }
    Ok((file, path, written))
}

static LOG: LogFile = LogFile::new();

/// Where the log goes: beside the crash reports, under the cache directory.
pub fn dir() -> Option<PathBuf> {
    let dirs = directories::ProjectDirs::from("", "", "animaEngine")?;
    Some(dirs.cache_dir().join("logs"))
}

/// Start writing the log to its file ([`LogFile::attach_at`] on [`dir`]).
pub fn attach() -> Option<PathBuf> {
    let dir = dir()?;
    match LOG.attach_at(&dir) {
        Ok(path) => Some(path),
        Err(e) => {
            tracing::warn!(
                "No log file in {}: {e}",
                crate::drop_validate::redact_path(&dir)
            );
            None
        }
    }
}

/// The log file in use, once [`attach`]ed.
pub fn path() -> Option<PathBuf> {
    LOG.path()
}

/// The tracing layer that writes the file: the terminal's line format,
/// without colour.
pub fn layer<S>() -> impl tracing_subscriber::Layer<S> + Send + Sync + 'static
where
    S: tracing::Subscriber + for<'a> tracing_subscriber::registry::LookupSpan<'a>,
{
    layer_to(writer)
}

fn layer_to<S, W>(make_writer: W) -> impl tracing_subscriber::Layer<S> + Send + Sync + 'static
where
    S: tracing::Subscriber + for<'a> tracing_subscriber::registry::LookupSpan<'a>,
    W: for<'w> tracing_subscriber::fmt::MakeWriter<'w> + Send + Sync + 'static,
{
    tracing_subscriber::fmt::layer()
        .with_target(false)
        .with_timer(tracing_subscriber::fmt::time::uptime())
        .with_ansi(false)
        .fmt_fields(PlainFields::default())
        .with_writer(make_writer)
}

/// The fields of the file's lines, formatted by the file's own layer.
/// tracing-subscriber keeps a span's formatted fields once per formatter
/// type, and a second fmt layer with the same type reuses the first one's:
/// the terminal's, in colour, so every span in the file carried escape
/// codes. A type of its own makes it format them again, plainly.
#[derive(Default)]
pub struct PlainFields(tracing_subscriber::fmt::format::DefaultFields);

impl<'writer> tracing_subscriber::fmt::FormatFields<'writer> for PlainFields {
    fn format_fields<R: tracing_subscriber::field::RecordFields>(
        &self,
        writer: tracing_subscriber::fmt::format::Writer<'writer>,
        fields: R,
    ) -> std::fmt::Result {
        self.0.format_fields(writer, fields)
    }
}

/// What the file layer writes each line through.
fn writer() -> Writer {
    Writer
}

/// A handle on the process's log file, for one line.
pub struct Writer;

impl io::Write for Writer {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        LOG.write_bytes(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(path: &Path) -> String {
        std::fs::read_to_string(path).unwrap()
    }

    /// A directory of the test's own under `target/`, gone when it ends.
    struct TestDir(PathBuf);

    impl TestDir {
        fn new(name: &str) -> Self {
            let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("target")
                .join("log_file_tests")
                .join(name);
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn the_start_is_kept_until_the_file_exists_then_written_first() {
        let dir = TestDir::new("start_kept");
        let log = LogFile::new();
        log.write_bytes(b"one\n");
        assert_eq!(log.path(), None, "no file before attach");
        assert!(std::fs::read_dir(dir.path()).unwrap().next().is_none());
        let path = log.attach_at(dir.path()).unwrap();
        log.write_bytes(b"two\n");
        assert_eq!(read(&path), "one\ntwo\n");
        assert_eq!(log.path(), Some(path.clone()));
        // Once only: a second attach keeps the same file and its lines.
        assert_eq!(log.attach_at(dir.path()).unwrap(), path);
        assert_eq!(read(&path), "one\ntwo\n");
    }

    #[test]
    fn the_run_before_is_kept_and_the_one_before_it_replaced() {
        let dir = TestDir::new("run_before");
        for run in ["first", "second", "third"] {
            let log = LogFile::new();
            log.attach_at(dir.path()).unwrap();
            log.write_bytes(format!("{run}\n").as_bytes());
        }
        assert_eq!(read(&dir.path().join(NAME)), "third\n");
        assert_eq!(read(&dir.path().join(PREVIOUS)), "second\n");
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 2);
    }

    #[test]
    fn a_run_writes_at_most_the_limit_and_says_where_it_stopped() {
        let dir = TestDir::new("limit");
        let log = LogFile::new();
        let path = log.attach_at(dir.path()).unwrap();
        let line = vec![b'x'; 64 * 1024];
        for _ in 0..(LIMIT as usize / line.len() + 10) {
            log.write_bytes(&line);
        }
        let len = std::fs::metadata(&path).unwrap().len();
        assert!(len <= LIMIT + 200, "{len} bytes");
        assert!(len >= LIMIT - line.len() as u64, "{len} bytes");
        assert!(read(&path).ends_with("the rest of this run is not recorded\n"));
        // And nothing after the note.
        log.write_bytes(b"later\n");
        assert_eq!(std::fs::metadata(&path).unwrap().len(), len);
    }

    #[test]
    fn the_start_kept_in_memory_is_bounded() {
        let dir = TestDir::new("early_bound");
        let log = LogFile::new();
        let line = vec![b'y'; 1024];
        for _ in 0..(EARLY_LIMIT / line.len() + 50) {
            log.write_bytes(&line);
        }
        let path = log.attach_at(dir.path()).unwrap();
        let text = read(&path);
        assert!(text.len() <= EARLY_LIMIT + 100, "{} bytes", text.len());
        assert!(text.ends_with("some lines from the start were not kept\n"));
    }

    /// Beside a coloured terminal layer, as `main` sets them up: the span
    /// fields in the file came out with the terminal's escape codes.
    #[test]
    fn the_file_has_no_colour_even_beside_a_coloured_terminal() {
        use std::sync::{Arc, Mutex};
        use tracing_subscriber::prelude::*;

        #[derive(Clone, Default)]
        struct Buffer(Arc<Mutex<Vec<u8>>>);
        impl io::Write for Buffer {
            fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
                self.0.lock().unwrap().extend_from_slice(buf);
                Ok(buf.len())
            }
            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }

        let terminal = Buffer::default();
        let file = Buffer::default();
        let (t, f) = (terminal.clone(), file.clone());
        let subscriber = tracing_subscriber::registry()
            .with(
                tracing_subscriber::fmt::layer()
                    .with_ansi(true)
                    .with_writer(move || t.clone()),
            )
            .with(layer_to(move || f.clone()));
        tracing::subscriber::with_default(subscriber, || {
            let _span = tracing::info_span!("save", n_chars = 5).entered();
            tracing::info!("Config saved");
        });
        let terminal = String::from_utf8(terminal.0.lock().unwrap().clone()).unwrap();
        let file = String::from_utf8(file.0.lock().unwrap().clone()).unwrap();
        assert!(
            terminal.contains('\x1b'),
            "the control is coloured: {terminal:?}"
        );
        assert!(file.contains("save{n_chars=5}: Config saved"), "{file:?}");
        assert!(!file.contains('\x1b'), "{file:?}");
    }

    #[test]
    fn a_directory_that_cannot_be_made_turns_the_file_off_not_the_app() {
        let dir = TestDir::new("cannot_make");
        let blocker = dir.path().join("not-a-dir");
        std::fs::write(&blocker, b"").unwrap();
        let log = LogFile::new();
        log.write_bytes(b"kept in memory\n");
        assert!(log.attach_at(&blocker.join("logs")).is_err());
        // Writes go on, into nothing; a later attach does not retry.
        log.write_bytes(b"after\n");
        assert_eq!(log.path(), None);
        assert!(log.attach_at(dir.path()).is_err());
    }
}
