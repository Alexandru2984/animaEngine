//! Small cross-cutting utilities. Keep this module thin — anything that
//! grows past ~150 lines deserves its own file.

use std::ffi::OsString;
use std::io::Write;
use std::path::{Path, PathBuf};

/// True when `path` resolves to a **regular file** — symlinks are
/// followed, but directories, FIFOs, sockets and devices are rejected.
///
/// Check this before opening any asset path that came from a config or a
/// dropped directory. `stat` on a FIFO returns immediately, but `open`
/// on one blocks until a writer appears, so a `.png` named pipe would
/// otherwise wedge the loading thread indefinitely — the probe that
/// exists to bound work becomes the denial of service.
///
/// Symlinks are deliberately followed here: asset paths are the user's
/// own, so a symlinked sprite is legitimate and only the *kind* of the
/// final target matters. Where a symlink itself is the threat (an
/// untrusted imported pack redirecting a read outside its tree), use an
/// `lstat`-based check instead — see `shimeji::is_regular_file`.
pub fn resolves_to_regular_file(path: &Path) -> bool {
    std::fs::metadata(path)
        .map(|m| m.file_type().is_file())
        .unwrap_or(false)
}

/// Seconds on a clock that goes on through a suspend and never moves with
/// the wall clock: for "in an hour" — a snooze, the focus timer. On the
/// wall clock a DST change or an NTP step moved those an hour or stopped
/// them; on `Instant` (CLOCK_MONOTONIC on Linux) an hour of suspend did
/// not count (BUG-012). CLOCK_BOOTTIME on Linux, GetTickCount64 on
/// Windows, CLOCK_MONOTONIC on the other Unixes.
pub fn steady_secs() -> u64 {
    #[cfg(any(target_os = "linux", target_os = "android"))]
    let clock = libc::CLOCK_BOOTTIME;
    #[cfg(all(unix, not(any(target_os = "linux", target_os = "android"))))]
    let clock = libc::CLOCK_MONOTONIC;
    #[cfg(unix)]
    {
        let mut ts = libc::timespec {
            tv_sec: 0,
            tv_nsec: 0,
        };
        // SAFETY: `clock_gettime` writes only the `timespec` it is given,
        // which lives for the call.
        if unsafe { libc::clock_gettime(clock, &mut ts) } == 0 {
            return u64::try_from(ts.tv_sec).unwrap_or(0);
        }
        0
    }
    #[cfg(windows)]
    {
        // SAFETY: no arguments, no preconditions.
        unsafe { windows_sys::Win32::System::SystemInformation::GetTickCount64() / 1000 }
    }
    #[cfg(not(any(unix, windows)))]
    {
        0
    }
}

/// Whether an opt-in variable such as `ANIMA_USE_WAYLAND_NATIVE` is on:
/// set to anything but nothing, `0`, `false`, `no` or `off`. Set at all
/// was on, so `=0` turned the native path on, while "Start at login"
/// carried it over only for `=1` (BUG-016).
pub fn env_flag_on(value: Option<&std::ffi::OsStr>) -> bool {
    value.is_some_and(|v| {
        let v = v.to_string_lossy();
        let v = v.trim();
        !(v.is_empty()
            || ["0", "false", "no", "off"]
                .iter()
                .any(|off| v.eq_ignore_ascii_case(off)))
    })
}

/// Read a small text file into a `String`, refusing anything larger than
/// `max_bytes`. Config/library files are parsed whole, so an unbounded
/// `read_to_string` would let a runaway or hostile file be slurped into
/// memory before any sanitising runs. A bounded reader (not a pre-stat)
/// means a file that grows between a check and the read still can't
/// exceed the cap.
pub fn read_to_string_capped(path: &Path, max_bytes: u64) -> std::io::Result<String> {
    use std::io::Read;
    let mut buf = String::new();
    let n = std::fs::File::open(path)?
        .take(max_bytes + 1)
        .read_to_string(&mut buf)?;
    if n as u64 > max_bytes {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("file exceeds the {max_bytes}-byte cap"),
        ));
    }
    Ok(buf)
}

/// [`read_to_string_capped`] for bytes: a file read whole, refused past
/// `max_bytes` by a bounded reader — not by a size looked up first, which
/// a file growing in between gets past (SEC-010).
pub fn read_capped(path: &Path, max_bytes: u64) -> std::io::Result<Vec<u8>> {
    use std::io::Read;
    let mut buf = Vec::new();
    let n = std::fs::File::open(path)?
        .take(max_bytes + 1)
        .read_to_end(&mut buf)?;
    if n as u64 > max_bytes {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("file exceeds the {max_bytes}-byte cap"),
        ));
    }
    Ok(buf)
}

/// Write `contents` to `path` atomically: data goes into a sibling
/// `<path>.anima.tmp`, gets `fsync`-ed, then `rename`d over the target.
/// On Linux `rename` within the same filesystem is atomic, so either the
/// reader sees the old contents or the new ones — never a half-written
/// file (which is what a plain `fs::write` can leave on a crash or
/// power loss).
///
/// On rare filesystems where rename crosses devices the `rename` call
/// returns `Err(ErrorKind::CrossesDevices)`; callers can decide to fall
/// back to `fs::write` if they care.
pub fn atomic_write_bytes(path: &Path, contents: &[u8]) -> std::io::Result<()> {
    atomic_write_with(path, |w| w.write_all(contents))
}

/// Copy `from` to `to` as [`atomic_write_with`] writes: `0600`, through
/// a temp of our own and a rename — so a link at `to` is replaced, not
/// written through, and no half copy is left. Streamed, whatever the size.
/// Only a regular file is read (a FIFO would block). For the config's
/// copies aside (`.bak`, `.bak-corrupt`, `.bak-v<n>`, `.before-restore`):
/// `fs::copy` gave them the source's mode — 0644 from the umask, readable
/// by every account — followed a link at `to`, and could leave half a file
/// (SEC-010). Returns the bytes copied.
pub fn copy_private(from: &Path, to: &Path) -> std::io::Result<u64> {
    if !resolves_to_regular_file(from) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "not a regular file",
        ));
    }
    let mut source = std::fs::File::open(from)?;
    let mut copied = 0;
    atomic_write_with(to, |w| {
        copied = std::io::copy(&mut source, w)?;
        Ok(())
    })?;
    Ok(copied)
}

/// Like [`atomic_write_bytes`], but the caller **streams** the payload
/// into a `BufWriter` over the temp file, so a large serialized blob (the
/// frame cache — hundreds of MiB) never has to exist in memory alongside
/// the data it was built from. Same temp → fsync → rename atomicity and
/// `0600` permissions.
pub fn atomic_write_with<F>(path: &Path, write: F) -> std::io::Result<()>
where
    F: FnOnce(&mut std::io::BufWriter<std::fs::File>) -> std::io::Result<()>,
{
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    // A temp of our own, never one already there (`create_private`); a
    // name left by a process that died with our pid is passed over.
    let (tmp, file) = {
        let mut tries = 0;
        loop {
            let tmp = tmp_sibling(path);
            match create_private(&tmp) {
                Ok(file) => break (tmp, file),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists && tries < 8 => {
                    tries += 1;
                }
                Err(e) => return Err(e),
            }
        }
    };
    // Removed however this ends short of the rename: only a failed
    // rename removed it, and a write that failed — a full disk — left
    // the temp behind (SEC-010).
    struct Litter<'a>(Option<&'a Path>);
    impl Drop for Litter<'_> {
        fn drop(&mut self) {
            if let Some(tmp) = self.0 {
                let _ = std::fs::remove_file(tmp);
            }
        }
    }
    let mut litter = Litter(Some(&tmp));

    {
        // Scope so the file is flushed + closed before we rename.
        let mut w = std::io::BufWriter::new(file);
        write(&mut w)?;
        w.flush()?;
        // fsync the underlying file before the rename so a crash can't
        // leave a renamed-but-unwritten target.
        w.into_inner().map_err(|e| e.into_error())?.sync_all()?;
    }

    std::fs::rename(&tmp, path)?;
    litter.0 = None;
    // And the directory, so the rename itself outlives a crash (best
    // effort: not every filesystem lets a directory be synced).
    #[cfg(unix)]
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        if let Ok(dir) = std::fs::File::open(parent) {
            let _ = dir.sync_all();
        }
    }
    Ok(())
}

/// `<path>.<pid>-<n>.anima.tmp` — kept verbose so we never collide with a
/// real asset called e.g. `config.tmp`.
///
/// The process id keeps two animaEngine instances racing through a missed
/// single-instance lock from truncating each other's temp files mid-write
/// (M5 hardening, 0.5.2). It does **not** separate two threads of the
/// *same* process: the pid names the process, so concurrent writes to one
/// path — two frame-cache writers for the same key, two threads panicking
/// at once into the crash report — derived the identical temp name and
/// scribbled over each other, with the loser's rename publishing a file
/// half-written by the winner. The counter closes that; together the two
/// are unique everywhere.
///
/// The rename target stays the unchanged final path, so atomicity
/// guarantees aren't affected, and the sweeper in `animation::cache`
/// matches on [`TMP_SUFFIX`] alone, so the added field is invisible to it.
fn tmp_sibling(path: &Path) -> PathBuf {
    static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let n = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let mut name: OsString = path.as_os_str().to_owned();
    name.push(format!(".{}-{n}{TMP_SUFFIX}", std::process::id()));
    PathBuf::from(name)
}

/// Trailing marker on every [`atomic_write_with`] temp file.
///
/// Public so sweepers can recognise (and reclaim) temps abandoned by a
/// process that died mid-write — the cleanup in `atomic_write_with` only
/// covers a failed rename, not a SIGKILL.
pub const TMP_SUFFIX: &str = ".anima.tmp";

/// Create a new file, readable and writable by the owner only. Config,
/// library index and crash reports carry the user's asset paths and
/// state; the umask default (usually `0644`) would leave them readable by
/// every other local account. `mode(0o600)` sets the bits at creation
/// (atomic — no world-readable window before a chmod). No-op on non-Unix.
fn create_private(path: &Path) -> std::io::Result<std::fs::File> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        // O_NOFOLLOW: the temp name is `<path>.<pid>.anima.tmp`. If another
        // local user pre-plants a symlink there (in a world-writable dir
        // like a degraded /tmp), `create+truncate` would follow it and
        // truncate whatever it targets. O_NOFOLLOW makes open fail with
        // ELOOP instead, so the atomic write fails closed rather than
        // clobbering an attacker-chosen file.
        // And O_EXCL (`create_new`): the temp is new, never a file — or
        // a hard link to one — someone put at its name first (SEC-010).
        std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .custom_flags(libc::O_NOFOLLOW)
            .open(path)
    }
    #[cfg(not(unix))]
    {
        std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
    }
}

/// uid-scoped fallback directory for when XDG resolution fails
/// (minimal containers, stripped env). Used by `config_path`,
/// `perf::snapshot_dir` and the asset-library dirs; never hit on a
/// normally configured desktop.
///
/// Resolution order:
///
/// 1. `$XDG_RUNTIME_DIR/animaEngine<suffix>` — the runtime dir is
///    `0700` and uid-owned **by spec** (pam_systemd creates it), so
///    another local user can't pre-create or swap entries inside it.
/// 2. `$TMPDIR/animaEngine-<uid><suffix>` — `/tmp` is world-writable
///    (sticky bit), so another local user *can* pre-create our entry
///    and own it; everything we write there would land in a directory
///    they control. Create with mode `0700` and verify (directory,
///    not a symlink, owned by our uid, no group/other bits). If the
///    check fails, retry once with a pid-suffixed sibling — turning
///    the attacker's cheap pre-creation into a mkdir race they have
///    to win live — and scream in the log if even that is compromised.
///
/// See the `#[cfg(windows)]` twin below for the Windows resolution.
#[cfg(unix)]
pub fn fallback_scoped_dir(suffix: &str) -> PathBuf {
    // SAFETY: libc::getuid is a POSIX syscall with no preconditions
    // and no failure modes.
    let uid = unsafe { libc::getuid() };

    if let Some(runtime) = std::env::var_os("XDG_RUNTIME_DIR") {
        let runtime = PathBuf::from(runtime);
        if runtime.is_absolute() && runtime.is_dir() {
            let dir = runtime.join(format!("animaEngine{suffix}"));
            // Trust but verify: the runtime dir is 0700 + uid-owned by
            // spec, but the value reaches us through an env var that a
            // wrapper script can point at any world-writable location
            // (`XDG_RUNTIME_DIR=/tmp anima-engine`) — the same redirect
            // class M3/H1 closed for $HOME. The create+verify gate
            // makes a pre-created entry owned by someone else fall
            // through to the tmp path below instead of being trusted.
            if create_and_verify_private_dir(&dir, uid) {
                return dir;
            }
            tracing::warn!(
                "XDG_RUNTIME_DIR subdir failed ownership/mode verification; \
                 falling back to a uid-scoped tmpdir"
            );
        }
    }

    let primary = std::env::temp_dir().join(format!("animaEngine-{uid}{suffix}"));
    if create_and_verify_private_dir(&primary, uid) {
        return primary;
    }
    let fallback = std::env::temp_dir().join(format!(
        "animaEngine-{uid}-{pid}{suffix}",
        pid = std::process::id()
    ));
    if !create_and_verify_private_dir(&fallback, uid) {
        tracing::error!(
            "Fallback dir {} failed ownership/mode verification — writes \
             there may be readable by other local users",
            crate::drop_validate::redact_path(&fallback)
        );
    }
    fallback
}

/// Windows fallback for when the `directories` crate can't resolve the
/// per-user dirs. `%LOCALAPPDATA%` (then `%TEMP%`) is already per-user and
/// ACL-scoped to the account by the OS, so there is no uid to scope by and
/// no `0700` to set: the unix hardening above exists because `/tmp` is a
/// shared, world-writable namespace, and Windows has no equivalent hazard
/// on these paths. Tightening the DACL further is a C4 follow-up, not a
/// prerequisite for compiling.
#[cfg(windows)]
pub fn fallback_scoped_dir(suffix: &str) -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute() && p.is_dir())
        .unwrap_or_else(std::env::temp_dir);

    let dir = base.join(format!("animaEngine{suffix}"));
    if let Err(e) = std::fs::create_dir_all(&dir) {
        tracing::warn!(
            "Fallback dir {} could not be created: {e}; using a pid-suffixed sibling",
            dir.display()
        );
        let pid_dir = base.join(format!(
            "animaEngine-{pid}{suffix}",
            pid = std::process::id()
        ));
        let _ = std::fs::create_dir_all(&pid_dir);
        return pid_dir;
    }
    dir
}

/// UTF-16, NUL-terminated, for the Win32 `W` functions.
#[cfg(windows)]
pub(crate) fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// mkdir(0700) + lstat verification: the path is a real directory (not
/// a symlink), owned by `uid`, with no group/other permission bits.
/// Returns `false` on any failure — the caller picks a different path.
#[cfg(unix)]
fn create_and_verify_private_dir(path: &Path, uid: u32) -> bool {
    use std::os::unix::fs::{DirBuilderExt, MetadataExt, PermissionsExt};

    let mut builder = std::fs::DirBuilder::new();
    builder.mode(0o700);
    match builder.create(path) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
        Err(_) => return false,
    }
    // symlink_metadata (lstat) so a symlink planted at the path is seen
    // as a symlink instead of being followed to wherever it points.
    let Ok(meta) = std::fs::symlink_metadata(path) else {
        return false;
    };
    meta.is_dir() && meta.uid() == uid && meta.permissions().mode() & 0o077 == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One encoder for the tray, the single-instance names and the `Run`
    /// key: UTF-16 with surrogate pairs, one NUL at the end.
    #[cfg(windows)]
    #[test]
    fn win_wide_is_utf16_with_one_nul() {
        assert_eq!(wide(""), [0]);
        assert_eq!(wide("aé😀"), [0x61, 0xE9, 0xD83D, 0xDE00, 0]);
    }

    /// A bounded read takes a file up to its cap and refuses one past it,
    /// whatever its size said before.
    #[test]
    fn a_capped_read_stops_at_the_cap() {
        let dir = std::env::temp_dir().join(format!("anima-read-capped-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("f");
        std::fs::write(&file, [7u8; 10]).unwrap();
        assert_eq!(read_capped(&file, 10).unwrap(), [7u8; 10]);
        let err = read_capped(&file, 9).unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::InvalidData);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A copy aside of something that is not a regular file is refused at
    /// once: a FIFO would have blocked the open (SEC-010).
    #[cfg(unix)]
    #[test]
    fn a_private_copy_refuses_a_fifo() {
        use std::os::unix::ffi::OsStrExt;
        let dir = std::env::temp_dir().join(format!("anima-copy-fifo-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let fifo = dir.join("config.toml");
        let c = std::ffi::CString::new(fifo.as_os_str().as_bytes()).unwrap();
        // SAFETY: a NUL-terminated path we own, for the call.
        assert_eq!(unsafe { libc::mkfifo(c.as_ptr(), 0o600) }, 0);
        assert!(copy_private(&fifo, &dir.join("config.toml.bak")).is_err());
        assert!(!dir.join("config.toml.bak").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_steady_clock_runs_and_never_goes_back() {
        let a = steady_secs();
        let b = steady_secs();
        assert!(a > 0, "the clock reads");
        assert!(b >= a);
    }

    #[test]
    fn an_opt_in_set_to_off_is_off() {
        use std::ffi::OsStr;
        for off in ["0", "", " ", "false", "No", "OFF"] {
            assert!(!env_flag_on(Some(OsStr::new(off))), "{off:?}");
        }
        for on in ["1", "yes", "true", "on"] {
            assert!(env_flag_on(Some(OsStr::new(on))), "{on:?}");
        }
        assert!(!env_flag_on(None));
    }

    /// A write that fails partway leaves nothing behind: the temp file
    /// was removed only when the rename failed, not the write (SEC-010).
    #[test]
    fn a_failed_atomic_write_leaves_no_temp() {
        let dir = std::env::temp_dir().join(format!("anima-atomic-fail-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.toml");
        std::fs::write(&path, b"as it was").unwrap();
        let failed = atomic_write_with(&path, |w| {
            w.write_all(b"half")?;
            Err(std::io::Error::other("the disk filled"))
        });
        assert!(failed.is_err());
        let left: Vec<_> = std::fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        let _ = std::fs::read(&path).map(|b| assert_eq!(b, b"as it was"));
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(left, ["config.toml"], "litter: {left:?}");
    }

    fn test_dir(name: &str) -> PathBuf {
        // Per-test subdir so cargo's parallel runner doesn't have us
        // racing on the same files.
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join("util_tests")
            .join(name);
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    #[cfg(unix)]
    fn atomic_write_is_owner_only_0600() {
        use std::os::unix::fs::PermissionsExt;
        let dir = test_dir("perms_0600");
        let path = dir.join("secret.toml");
        atomic_write_bytes(&path, b"paths=here").unwrap();
        let mode = std::fs::metadata(&path).unwrap().permissions().mode();
        assert_eq!(
            mode & 0o777,
            0o600,
            "config/crash files must not be world-readable"
        );
    }

    #[test]
    fn atomic_write_creates_file_and_cleans_tmp() {
        let dir = test_dir("creates_file");
        let path = dir.join("data.bin");
        atomic_write_bytes(&path, b"hello").unwrap();

        assert_eq!(std::fs::read(&path).unwrap(), b"hello");
        // Tmp sibling must not survive a successful write. Checked by
        // scanning for the suffix rather than by rebuilding the name:
        // `tmp_sibling` now carries a counter, so asking it again returns
        // a *different* name and the assertion would hold even if the
        // temp were still sitting there.
        let leftovers: Vec<_> = std::fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .map(|e| e.file_name())
            .filter(|n| n.to_string_lossy().ends_with(TMP_SUFFIX))
            .collect();
        assert!(
            leftovers.is_empty(),
            "temp files left behind: {leftovers:?}"
        );
    }

    /// Two writes to the same path must not pick the same temp.
    ///
    /// The name used to be `<path>.<pid>`, which names the *process* — so
    /// two threads writing one path (two frame-cache writers for the same
    /// key, two threads panicking at once into the crash report) landed on
    /// the identical temp and scribbled over each other, and the loser's
    /// rename published a file half-written by the winner.
    #[test]
    fn two_writers_of_one_path_get_different_temps() {
        let path = Path::new("/tmp/anima-util-unique/data.bin");
        let a = tmp_sibling(path);
        let b = tmp_sibling(path);
        assert_ne!(a, b, "same temp handed out twice for one path");
        for t in [&a, &b] {
            let name = t.file_name().unwrap().to_string_lossy().into_owned();
            assert!(name.ends_with(TMP_SUFFIX), "sweeper would not match {name}");
            assert!(
                name.contains(&std::process::id().to_string()),
                "another process's temp must still be distinguishable: {name}"
            );
        }
    }

    /// Across threads too — the counter is what makes that true, and a
    /// `Relaxed` fetch_add is enough because uniqueness is all that is
    /// being claimed, not ordering.
    #[test]
    fn concurrent_writers_get_different_temps() {
        use std::collections::HashSet;
        let path = Path::new("/tmp/anima-util-unique/threaded.bin");
        let names: HashSet<PathBuf> = std::thread::scope(|s| {
            let handles: Vec<_> = (0..8)
                .map(|_| s.spawn(|| (0..32).map(|_| tmp_sibling(path)).collect::<Vec<_>>()))
                .collect();
            handles
                .into_iter()
                .flat_map(|h| h.join().unwrap())
                .collect()
        });
        assert_eq!(names.len(), 8 * 32, "temp names collided across threads");
    }

    #[test]
    fn atomic_write_overwrites_existing() {
        let dir = test_dir("overwrites");
        let path = dir.join("data.bin");
        std::fs::write(&path, b"old contents").unwrap();
        atomic_write_bytes(&path, b"new").unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"new");
    }

    #[test]
    fn atomic_write_creates_parent_dirs() {
        let dir = test_dir("creates_parents").join("nested").join("deep");
        let path = dir.join("data.bin");
        atomic_write_bytes(&path, b"x").unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"x");
    }

    // The private-dir tests below assert unix mode/ownership semantics
    // against `create_and_verify_private_dir`, which only exists there.
    #[cfg(unix)]
    fn current_uid() -> u32 {
        // SAFETY: getuid has no preconditions or failure modes.
        unsafe { libc::getuid() }
    }

    #[test]
    #[cfg(unix)]
    fn private_dir_created_fresh_passes_verification() {
        let dir = test_dir("private_fresh").join("scoped");
        assert!(create_and_verify_private_dir(&dir, current_uid()));
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&dir).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o700);
    }

    #[test]
    #[cfg(unix)]
    fn private_dir_with_lax_mode_fails_verification() {
        // Simulates the pre-created-by-attacker case: the dir exists
        // but with group/other access bits set.
        let dir = test_dir("private_lax").join("scoped");
        std::fs::create_dir(&dir).unwrap();
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755)).unwrap();
        assert!(!create_and_verify_private_dir(&dir, current_uid()));
    }

    #[test]
    #[cfg(unix)]
    fn private_dir_symlink_fails_verification() {
        // A symlink planted at the path must not be followed.
        let base = test_dir("private_symlink");
        let target = base.join("target");
        std::fs::create_dir(&target).unwrap();
        let link = base.join("scoped");
        std::os::unix::fs::symlink(&target, &link).unwrap();
        assert!(!create_and_verify_private_dir(&link, current_uid()));
    }

    #[test]
    #[cfg(unix)]
    fn private_dir_wrong_owner_fails_verification() {
        // Can't chown without root, so probe the check from the other
        // side: verification against a uid that isn't the dir's owner.
        let dir = test_dir("private_owner").join("scoped");
        assert!(create_and_verify_private_dir(&dir, current_uid()));
        assert!(!create_and_verify_private_dir(
            &dir,
            current_uid().wrapping_add(1)
        ));
    }
}
