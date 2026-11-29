//! Shimeji pack importer (U.3). Spec: `docs/shimeji-import.md`.
//!
//! `import_pack(pack_root, dest_root)` parses `conf/actions.xml`,
//! maps the supported action subset onto our animation states, copies
//! the referenced sprites into `dest_root/imported/<slug>/<state>/`
//! as ordered PNG sequences, and returns the `CharacterConfig`s plus
//! a skip report. Best-effort per pack: anything malformed skips the
//! affected piece with a written reason, never aborts the import.
//!
//! Security posture (enforced here, fuzzed in W.4):
//! - quick-xml has **no DTD/entity expansion at all** — XML bombs are
//!   dead by construction; size/depth/attribute caps below bound the
//!   rest.
//! - Every `Image` attribute resolves via canonicalize-and-prefix-
//!   check against the pack root, the same pattern as
//!   `drop_validate::resolve_library_asset`.
//! - Stat-based pack caps run before any pixel is decoded.

use crate::behavior::Behavior;
use crate::config::{AssetType, CharacterConfig, StateSequenceConfig};
use crate::i18n::Msg;
use quick_xml::events::Event;
use quick_xml::Reader;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Caps, per docs/shimeji-import.md.
const MAX_XML_BYTES: u64 = 2 * 1024 * 1024;
const MAX_XML_DEPTH: usize = 32;
const MAX_ATTR_BYTES: usize = 4096;
const MAX_PACK_SPRITES: usize = 512;
const MAX_PACK_BYTES: u64 = 64 * 1024 * 1024;
const MAX_ACTIONS: usize = 256;
const MAX_POSES_PER_ACTION: usize = 256;
/// Aggregate cap on the bytes one import may actually write to disk.
///
/// The pack itself is capped at `MAX_PACK_BYTES`, but that bounds the
/// *input*, not the output: a pose list may reference the same image up
/// to `MAX_POSES_PER_ACTION` times in each of four states, so a single
/// large sprite could expand to tens of gigabytes of identical copies.
/// Deduplication below removes nearly all of that amplification; this is
/// the backstop for whatever it can't (many distinct large sprites).
const MAX_IMPORT_OUTPUT_BYTES: u64 = 256 * 1024 * 1024;

/// One shimeji engine tick, in milliseconds (shimeji-ee default).
const TICK_MS: u32 = 40;
/// Per-frame delay clamp, ms.
const MIN_DELAY_MS: u32 = 20;
const MAX_DELAY_MS: u32 = 10_000;

/// Import outcome: zero or more characters plus the skip ledger.
#[derive(Debug)]
pub struct ImportReport {
    pub pack_name: String,
    pub characters: Vec<CharacterConfig>,
    /// (what was skipped, why) — surfaced verbatim in the UI report.
    pub skipped: Vec<(String, String)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ActionKind {
    Stay,
    Move,
    Animate,
    Other,
}

#[derive(Debug)]
struct ParsedPose {
    image: String,
    velocity_x: f32,
    duration_ticks: u32,
}

#[derive(Debug)]
struct ParsedAction {
    name: String,
    kind: ActionKind,
    poses: Vec<ParsedPose>,
}

/// Import one pack directory. `dest_root` is the asset-library root;
/// sprites land under `dest_root/imported/<slug>/`.
///
/// What stops a whole pack is said to the user in their language where
/// it is something they can act on — no actions, no idle pose, an
/// encoding, a size — and in the reader's own words otherwise.
pub fn import_pack(pack_root: &Path, dest_root: &Path) -> Result<ImportReport, Msg> {
    let pack_root = pack_root.canonicalize().map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            Msg::new("error-asset-not-found")
                .arg("path", crate::drop_validate::redact_path(pack_root))
        } else {
            format!("pack root unreachable: {e}").into()
        }
    })?;
    // Escaped: the folder's name names the characters, and goes into the
    // log and a toast, so a bidi override or an ANSI escape in it would
    // act there (SEC-013).
    let pack_name = pack_root
        .file_name()
        .map(|n| crate::drop_validate::escape_untrusted(&n.to_string_lossy()))
        .unwrap_or_else(|| "pack".into());
    let slug = slugify(&pack_name);

    let mut report = ImportReport {
        pack_name: pack_name.clone(),
        characters: Vec::new(),
        skipped: Vec::new(),
    };

    // ── A pack at all: its actions.xml, before anything walks it ────
    // The walk below came first, so a folder that was no pack — a home
    // folder, `/etc` — was walked eight levels down before being told
    // so, or failed on the first folder it could not read, in English.
    let actions_xml = find_actions_xml(&pack_root)?;

    // ── Stat-based pack caps, before any decode ─────────────────────
    let (sprite_count, pack_bytes) = pack_stats(&pack_root)?;
    if sprite_count > MAX_PACK_SPRITES || pack_bytes > MAX_PACK_BYTES {
        tracing::warn!(
            "Shimeji pack too big: {sprite_count} sprites (cap {MAX_PACK_SPRITES}), {} MiB (cap {} MiB)",
            pack_bytes / (1024 * 1024),
            MAX_PACK_BYTES / (1024 * 1024)
        );
        return Err(Msg::new("shimeji-too-big")
            .arg("sprites", MAX_PACK_SPRITES)
            .arg("max", MAX_PACK_BYTES / (1024 * 1024)));
    }

    // ── Parse actions.xml ───────────────────────────────────────────
    let xml_text = read_capped_utf8(&actions_xml)?;
    let actions = parse_actions(&xml_text)?;

    // ── Map actions → states ────────────────────────────────────────
    let idle = actions
        .iter()
        .find(|a| a.kind == ActionKind::Stay && !a.poses.is_empty());
    let Some(idle) = idle else {
        return Err(Msg::new("shimeji-no-idle"));
    };
    let walk = actions
        .iter()
        .filter(|a| a.kind == ActionKind::Move && !a.poses.is_empty())
        .find(|a| a.name.to_ascii_lowercase().contains("walk"))
        .or_else(|| {
            actions.iter().find(|a| {
                a.kind == ActionKind::Move && a.poses.iter().any(|p| p.velocity_x.abs() > 0.0)
            })
        });
    let fall = actions
        .iter()
        .find(|a| a.name.to_ascii_lowercase().contains("fall") && !a.poses.is_empty());
    let drag = actions.iter().find(|a| {
        let n = a.name.to_ascii_lowercase();
        (n.contains("dragged") || n.contains("pinched")) && !a.poses.is_empty()
    });

    // ── Copy sprites + build per-state sequence configs ─────────────
    // Into a folder of its own, put in place once idle has copied: the
    // last import's frames stay until then (BUG-014). The paths the
    // character keeps are where the folder goes.
    let imported = dest_root.join("imported");
    let (slug, import_dir) = place_for(&imported, &slug, &pack_name);
    std::fs::create_dir_all(&imported).map_err(|e| format!("create imported dir: {e}"))?;
    let staging = fresh_sibling(&import_dir, "importing");
    std::fs::create_dir(&staging).map_err(|e| format!("create staging dir: {e}"))?;

    // One budget for the whole import: the dedup map and the output cap
    // have to span all four state sequences, since the amplification
    // comes from the *same* image being referenced across them.
    let mut budget = CopyBudget::default();

    if let Err(e) = copy_state_sequence(
        &pack_root,
        &staging,
        "idle",
        &idle.poses,
        &mut report,
        &mut budget,
    ) {
        let _ = std::fs::remove_dir_all(&staging);
        return Err(e.into());
    }
    let idle_dir = import_dir.join("idle");
    let idle_fps = fps_from_poses(&idle.poses);

    let mut animations: BTreeMap<crate::animation::StateId, StateSequenceConfig> = BTreeMap::new();
    for (state, action, label) in [
        (crate::animation::StateId::Walk, walk, "walk"),
        (crate::animation::StateId::Fall, fall, "fall"),
        (crate::animation::StateId::Drag, drag, "drag"),
    ] {
        let Some(action) = action else {
            report.skipped.push((
                label.to_string(),
                "no matching action in pack; idle will be used".into(),
            ));
            continue;
        };
        match copy_state_sequence(
            &pack_root,
            &staging,
            label,
            &action.poses,
            &mut report,
            &mut budget,
        ) {
            Ok(_) => {
                animations.insert(
                    state,
                    StateSequenceConfig {
                        asset_type: AssetType::PngSequence,
                        asset_path: import_dir.join(label).to_string_lossy().into_owned(),
                        fps: Some(fps_from_poses(&action.poses)),
                        spritesheet_columns: None,
                        spritesheet_rows: None,
                        unknown: toml::Table::new(),
                    },
                );
            }
            Err(e) => report.skipped.push((label.to_string(), e)),
        }
    }

    let placed = std::fs::write(staging.join(PACK_MARKER), &pack_name)
        .map_err(|e| format!("mark the import: {e}"))
        .and_then(|()| put_in_place(&staging, &import_dir));
    if let Err(e) = placed {
        let _ = std::fs::remove_dir_all(&staging);
        return Err(e.into());
    }

    // Walk speed from pose velocities: |vx| px/tick × 25 ticks/s.
    let behavior = match walk {
        Some(w) => {
            let speeds: Vec<f32> = w
                .poses
                .iter()
                .map(|p| p.velocity_x.abs())
                .filter(|v| *v > 0.0)
                .collect();
            if speeds.is_empty() {
                Behavior::Idle
            } else {
                let avg = speeds.iter().sum::<f32>() / speeds.len() as f32;
                Behavior::WalkAround {
                    speed: (avg * 1000.0 / TICK_MS as f32).clamp(10.0, 400.0),
                }
            }
        }
        None => Behavior::Idle,
    };

    report.characters.push(CharacterConfig {
        id: slug.clone(),
        name: pack_name,
        asset_type: AssetType::PngSequence,
        asset_path: idle_dir.to_string_lossy().into_owned(),
        x: 100.0,
        y: 100.0,
        scale: 1.0,
        opacity: 1.0,
        fps: idle_fps,
        visible: true,
        playing: true,
        z_index: 0,
        physics_enabled: false,
        behavior,
        spritesheet_columns: None,
        spritesheet_rows: None,
        monitor: None,
        easing: None,
        animations,
        talk: Default::default(),
        hours: None,
    });

    Ok(report)
}

/// `My Mascot (v2)!` → `my-mascot-v2`
fn slugify(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    let mut last_dash = true;
    for c in name.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
            last_dash = false;
        } else if !last_dash {
            out.push('-');
            last_dash = true;
        }
    }
    let trimmed = out.trim_matches('-');
    let base = if trimmed.is_empty() { "pack" } else { trimmed };
    // A name with letters ASCII has not lost them above, and two such
    // names one slug: every Japanese pack was "pack", and each import
    // wrote over the last (BUG-014). A stable hash of the whole name
    // tells them apart.
    if name.chars().any(|c| c.is_alphanumeric() && !c.is_ascii()) {
        format!("{base}-{:08x}", fnv1a(name))
    } else {
        base.into()
    }
}

/// FNV-1a, 32 bits: stable across runs and versions, as a slug must be.
fn fnv1a(text: &str) -> u32 {
    text.bytes().fold(0x811c_9dc5, |h, b| {
        (h ^ u32::from(b)).wrapping_mul(0x0100_0193)
    })
}

/// The file in an imported pack's folder that says which pack it is.
const PACK_MARKER: &str = ".anima-pack";

/// The slug and folder under `imported` for the pack `pack_name`: its
/// own folder if it has one, a free one otherwise — `base`, then
/// `base-2` and up past folders another pack owns. Two packs of one slug
/// (`My Mascot`, `my_mascot`) shared a folder, the second writing over
/// the first (BUG-014). A folder from before the marker is taken for
/// this pack's, as it always was.
fn place_for(imported: &Path, base: &str, pack_name: &str) -> (String, PathBuf) {
    for n in 1..=1000 {
        let slug = if n == 1 {
            base.to_string()
        } else {
            format!("{base}-{n}")
        };
        let dir = imported.join(&slug);
        match crate::util::read_to_string_capped(&dir.join(PACK_MARKER), 4096) {
            Ok(owner) if owner.trim_end() != pack_name => continue,
            _ => return (slug, dir),
        }
    }
    (base.to_string(), imported.join(base))
}

/// Put the import made in `staging` where `import_dir` is, the last one
/// there going only once this is in: the frames used to be deleted
/// before the new ones were copied, and an import that failed partway
/// left a character with none (BUG-014).
fn put_in_place(staging: &Path, import_dir: &Path) -> Result<(), String> {
    if !import_dir.exists() {
        return std::fs::rename(staging, import_dir).map_err(|e| format!("put in place: {e}"));
    }
    let old = fresh_sibling(import_dir, "replaced");
    std::fs::rename(import_dir, &old).map_err(|e| format!("set the last import aside: {e}"))?;
    if let Err(e) = std::fs::rename(staging, import_dir) {
        let _ = std::fs::rename(&old, import_dir);
        return Err(format!("put in place: {e}"));
    }
    let _ = std::fs::remove_dir_all(&old);
    Ok(())
}

/// A name beside `dir` that nothing has: `.<name>.<what>-<pid>-<n>`.
fn fresh_sibling(dir: &Path, what: &str) -> PathBuf {
    let name = dir
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let parent = dir.parent().unwrap_or(dir);
    (0u32..)
        .map(|n| parent.join(format!(".{name}.{what}-{}-{n}", std::process::id())))
        .find(|p| !p.exists())
        .unwrap_or_else(|| parent.join(format!(".{name}.{what}")))
}

/// Count PNG sprites + total byte size of the pack (recursive, depth-
/// capped walk; symlinks not followed).
fn pack_stats(root: &Path) -> Result<(usize, u64), String> {
    fn walk(dir: &Path, depth: usize, count: &mut usize, bytes: &mut u64) -> Result<(), String> {
        if depth > 8 {
            return Err("pack directory nesting too deep".into());
        }
        let entries = std::fs::read_dir(dir).map_err(|e| format!("read_dir: {e}"))?;
        for entry in entries.flatten() {
            // Over a cap is all the caller needs to know: walking on
            // through a folder that big only costs time.
            if *count > MAX_PACK_SPRITES || *bytes > MAX_PACK_BYTES {
                return Ok(());
            }
            // `DirEntry::file_type` does NOT traverse the symlink — unlike
            // `DirEntry::metadata`, which returns the *target's* type and
            // made the old `is_symlink()` check dead code (always false),
            // silently following links right out of the pack. Detect the
            // link itself and skip it.
            let ft = entry.file_type().map_err(|e| {
                format!(
                    "stat {}: {e}",
                    crate::drop_validate::redact_path(&entry.path())
                )
            })?;
            if ft.is_symlink() {
                continue; // never follow symlinks inside a pack
            }
            if ft.is_dir() {
                walk(&entry.path(), depth + 1, count, bytes)?;
            } else if ft.is_file() {
                // Safe now that symlinks are excluded: this reads the
                // regular file's own size, not a link target's.
                let len = entry
                    .metadata()
                    .map_err(|e| {
                        format!(
                            "stat {}: {e}",
                            crate::drop_validate::redact_path(&entry.path())
                        )
                    })?
                    .len();
                *bytes = bytes.saturating_add(len);
                let p = entry.path();
                if p.extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| e.eq_ignore_ascii_case("png"))
                {
                    *count += 1;
                }
            }
        }
        Ok(())
    }
    let mut count = 0;
    let mut bytes = 0;
    walk(root, 0, &mut count, &mut bytes)?;
    Ok((count, bytes))
}

/// `conf/actions.xml` by convention; otherwise the first `conf/*.xml`
/// whose root element local-name is `Mascot`.
/// The `conf/*.xml` files read looking for the actions, when there is no
/// `conf/actions.xml`: a pack has a handful, and every one was read,
/// however many, before the pack's size was checked (SEC-007).
const MAX_CONF_XML_LOOKED_AT: usize = 64;

fn find_actions_xml(root: &Path) -> Result<PathBuf, Msg> {
    find_actions_xml_counting(root, &std::cell::Cell::new(0))
}

/// [`find_actions_xml`], counting in `looked` the files it reads.
fn find_actions_xml_counting(root: &Path, looked: &std::cell::Cell<usize>) -> Result<PathBuf, Msg> {
    let conf = root.join("conf");
    // A folder of the pack's own, not a link: the no-follow checks below
    // look at the file, not at the folders above it, so a `conf` linked
    // elsewhere had a file outside the pack found and read (SEC-007).
    let is_dir = std::fs::symlink_metadata(&conf)
        .map(|m| m.file_type().is_dir())
        .unwrap_or(false);
    if !is_dir {
        return Err(Msg::new("shimeji-no-actions"));
    }
    let conventional = conf.join("actions.xml");
    if is_regular_file(&conventional) {
        return Ok(conventional);
    }
    let entries = std::fs::read_dir(&conf).map_err(|_| Msg::new("shimeji-no-actions"))?;
    for entry in entries.flatten() {
        let p = entry.path();
        if p.extension().and_then(|e| e.to_str()) != Some("xml") {
            continue;
        }
        if looked.get() >= MAX_CONF_XML_LOOKED_AT {
            break;
        }
        looked.set(looked.get() + 1);
        if let Ok(text) = read_capped_utf8(&p) {
            let mut reader = Reader::from_str(&text);
            loop {
                match reader.read_event() {
                    Ok(Event::Start(e)) => {
                        let is_mascot = e.local_name().as_ref() == b"Mascot";
                        if is_mascot {
                            return Ok(p);
                        }
                        break;
                    }
                    Ok(Event::Eof) | Err(_) => break,
                    _ => continue,
                }
            }
        }
    }
    Err(Msg::new("shimeji-no-actions"))
}

/// True only for a *regular* file — not a symlink, FIFO, socket,
/// directory or device. Uses `symlink_metadata`, so a symlink is judged
/// as itself and never followed (the classic pack-escape vector), and a
/// named pipe (`evil.xml`, `frame.png`) is rejected before any `fs::read`
/// / `fs::copy` can block forever and freeze the synchronous import.
fn is_regular_file(path: &Path) -> bool {
    std::fs::symlink_metadata(path)
        .map(|m| m.file_type().is_file())
        .unwrap_or(false)
}

/// Read a file with the XML size cap, requiring valid UTF-8.
fn read_capped_utf8(path: &Path) -> Result<String, Msg> {
    // Reject symlinks / FIFOs / sockets / devices before touching the
    // bytes: `symlink_metadata` doesn't follow, so a `conf/*.xml` symlink
    // can't redirect the read outside the pack, and a named pipe can't
    // wedge `fs::read`.
    let meta = std::fs::symlink_metadata(path).map_err(|e| format!("stat: {e}"))?;
    if !meta.file_type().is_file() {
        return Err("not a regular file".into());
    }
    if meta.len() > MAX_XML_BYTES {
        return Err(format!(
            "XML is {} KiB; cap is {} KiB",
            meta.len() / 1024,
            MAX_XML_BYTES / 1024
        )
        .into());
    }
    // Open with O_NOFOLLOW on Linux/BSD: even if `path` were swapped for a
    // symlink between the stat above and here (TOCTOU), the open fails
    // rather than following it out of the pack. Read through `take(MAX+1)`
    // so a file that grew past the cap after the stat still can't blow
    // memory.
    #[cfg(unix)]
    let bytes = {
        use std::io::Read;
        use std::os::unix::fs::OpenOptionsExt;
        let f = std::fs::OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_NOFOLLOW)
            .open(path)
            .map_err(|e| format!("open: {e}"))?;
        let mut buf = Vec::new();
        f.take(MAX_XML_BYTES + 1)
            .read_to_end(&mut buf)
            .map_err(|e| format!("read: {e}"))?;
        if buf.len() as u64 > MAX_XML_BYTES {
            return Err(format!("XML exceeds {} KiB cap", MAX_XML_BYTES / 1024).into());
        }
        buf
    };
    // Capped here too: a file that grew past the cap after the stat was
    // read whole (SEC-007).
    #[cfg(not(unix))]
    let bytes = {
        use std::io::Read;
        let f = std::fs::File::open(path).map_err(|e| format!("open: {e}"))?;
        let mut buf = Vec::new();
        f.take(MAX_XML_BYTES + 1)
            .read_to_end(&mut buf)
            .map_err(|e| format!("read: {e}"))?;
        if buf.len() as u64 > MAX_XML_BYTES {
            return Err(format!("XML exceeds {} KiB cap", MAX_XML_BYTES / 1024).into());
        }
        buf
    };

    String::from_utf8(bytes).map_err(|_| Msg::new("shimeji-not-utf8"))
}

/// Stream-parse the `<ActionList>` into our intermediate shape.
/// Fuzz entry point (W.4): run the actions.xml parser over arbitrary
/// text and discard the (private) result. Exposed only so the
/// `shimeji_xml` fuzz target can assert panic-freedom on adversarial
/// markup; not part of any supported API.
#[doc(hidden)]
#[cfg(fuzzing)]
pub fn fuzz_parse_actions(xml: &str) {
    let _ = parse_actions(xml);
}

fn parse_actions(xml: &str) -> Result<Vec<ParsedAction>, String> {
    let mut reader = Reader::from_str(xml);
    let mut actions: Vec<ParsedAction> = Vec::new();
    let mut depth = 0usize;
    let mut current: Option<ParsedAction> = None;

    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => {
                depth += 1;
                if depth > MAX_XML_DEPTH {
                    return Err("XML nesting exceeds depth cap".into());
                }
                if e.local_name().as_ref() == b"Action" {
                    if actions.len() >= MAX_ACTIONS {
                        return Err("too many actions in pack".into());
                    }
                    current = Some(action_from_attrs(&e)?);
                }
            }
            Ok(Event::Empty(e)) => {
                // Empty elements don't change depth.
                if e.local_name().as_ref() == b"Pose" {
                    if let Some(action) = current.as_mut() {
                        if action.poses.len() >= MAX_POSES_PER_ACTION {
                            return Err(format!("action '{}' has too many poses", action.name));
                        }
                        if let Some(pose) = pose_from_attrs(&e)? {
                            action.poses.push(pose);
                        }
                    }
                } else if e.local_name().as_ref() == b"Action" {
                    // Pose-less self-closed action (references etc.) —
                    // record it so name-based lookups see it as empty.
                    if actions.len() >= MAX_ACTIONS {
                        return Err("too many actions in pack".into());
                    }
                    actions.push(action_from_attrs(&e)?);
                }
            }
            Ok(Event::End(e)) => {
                depth = depth.saturating_sub(1);
                if e.local_name().as_ref() == b"Action" {
                    if let Some(action) = current.take() {
                        actions.push(action);
                    }
                }
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(format!("XML parse error: {e}")),
            _ => {}
        }
    }
    Ok(actions)
}

fn attr_value(e: &quick_xml::events::BytesStart, name: &[u8]) -> Result<Option<String>, String> {
    for attr in e.attributes() {
        let attr = attr.map_err(|e| format!("bad attribute: {e}"))?;
        if attr.key.local_name().as_ref() == name {
            if attr.value.len() > MAX_ATTR_BYTES {
                return Err("attribute exceeds length cap".into());
            }
            // quick-xml 0.41 deprecated `unescape_value` in favour of
            // spec-correct attribute-value normalisation. Shimeji packs
            // are XML 1.0 with no declaration → Implicit1_0.
            let v = attr
                .normalized_value(quick_xml::XmlVersion::Implicit1_0)
                .map_err(|e| format!("attribute decode: {e}"))?;
            return Ok(Some(v.into_owned()));
        }
    }
    Ok(None)
}

fn action_from_attrs(e: &quick_xml::events::BytesStart) -> Result<ParsedAction, String> {
    let name = attr_value(e, b"Name")?.unwrap_or_default();
    let kind = match attr_value(e, b"Type")?.as_deref() {
        Some("Stay") => ActionKind::Stay,
        Some("Move") => ActionKind::Move,
        Some("Animate") => ActionKind::Animate,
        _ => ActionKind::Other,
    };
    Ok(ParsedAction {
        name,
        kind,
        poses: Vec::new(),
    })
}

fn pose_from_attrs(e: &quick_xml::events::BytesStart) -> Result<Option<ParsedPose>, String> {
    let Some(image) = attr_value(e, b"Image")? else {
        return Ok(None); // pose without an image carries nothing for us
    };
    let velocity_x = attr_value(e, b"Velocity")?
        .and_then(|v| v.split(',').next().map(|s| s.trim().to_string()))
        .and_then(|s| s.parse::<f32>().ok())
        .unwrap_or(0.0);
    let duration_ticks = attr_value(e, b"Duration")?
        .and_then(|s| s.trim().parse::<u32>().ok())
        .unwrap_or(6);
    Ok(Some(ParsedPose {
        image,
        velocity_x,
        duration_ticks,
    }))
}

/// Average pose duration → fps, clamped to [1, 60].
fn fps_from_poses(poses: &[ParsedPose]) -> f32 {
    if poses.is_empty() {
        return 8.0;
    }
    let total_ticks: u64 = poses.iter().map(|p| p.duration_ticks as u64).sum();
    let avg_ms = ((total_ticks * TICK_MS as u64) / poses.len() as u64)
        .clamp(MIN_DELAY_MS as u64, MAX_DELAY_MS as u64);
    (1000.0 / avg_ms as f32).clamp(1.0, 60.0)
}

/// Resolve one `Image` attribute against the pack root, enforcing
/// containment — the same canonicalize-and-prefix-check pattern as
/// `drop_validate::resolve_library_asset`.
fn resolve_pack_image(pack_root: &Path, image: &str) -> Result<PathBuf, String> {
    // Shimeji image refs start with `/` meaning "relative to img/".
    let rel = image.trim_start_matches('/');
    let candidate = pack_root.join("img").join(rel);
    let canonical = candidate
        .canonicalize()
        .map_err(|e| format!("sprite {image:?} unreachable: {e}"))?;
    if !canonical.starts_with(pack_root) {
        return Err(format!("sprite {image:?} escapes the pack root"));
    }
    // Containment isn't enough: a FIFO named `frame.png` sitting inside
    // `img/` canonicalises to itself, passes the prefix check, and would
    // then wedge `fs::copy` forever. Require a regular file.
    if !is_regular_file(&canonical) {
        return Err(format!("sprite {image:?} is not a regular file"));
    }
    if canonical
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| !e.eq_ignore_ascii_case("png"))
        .unwrap_or(true)
    {
        return Err(format!("sprite {image:?} is not a PNG"));
    }
    Ok(canonical)
}

/// Copy a pose sequence into `<import_dir>/<state>/frame_NNN.png`,
/// preserving pose order (the PNG-sequence loader sorts by name).
/// Returns the sequence directory.
/// Import-wide copy accounting, shared across every state sequence.
#[derive(Default)]
struct CopyBudget {
    /// Bytes actually written so far across the whole import.
    written: u64,
    /// First destination each source image was materialised at. A pose
    /// list that references one image many times links to this instead
    /// of writing the same bytes again.
    seen: BTreeMap<PathBuf, PathBuf>,
}

fn copy_state_sequence(
    pack_root: &Path,
    import_dir: &Path,
    state: &str,
    poses: &[ParsedPose],
    report: &mut ImportReport,
    budget: &mut CopyBudget,
) -> Result<PathBuf, String> {
    let dir = import_dir.join(state);
    std::fs::create_dir_all(&dir).map_err(|e| format!("create {state} dir: {e}"))?;

    let mut copied = 0usize;
    for (i, pose) in poses.iter().enumerate() {
        let src = match resolve_pack_image(pack_root, &pose.image) {
            Ok(p) => p,
            Err(why) => {
                report.skipped.push((format!("{state} pose {i}"), why));
                continue;
            }
        };
        let dest = dir.join(format!("frame_{i:03}.png"));

        // Already materialised this exact source? Hard-link to that copy
        // rather than writing identical bytes again. Animations reuse
        // frames heavily (a walk cycle cycling shime1/shime2/shime1…),
        // and without this a pack referencing one sprite from every pose
        // of every state multiplies a 60 MiB image into ~60 GiB of
        // writes. Both paths live under `import_dir`, so the link is
        // always same-filesystem; anything unexpected falls through to a
        // normal copy below.
        if let Some(first) = budget.seen.get(&src) {
            if std::fs::hard_link(first, &dest).is_ok() {
                copied += 1;
                continue;
            }
        }

        let len = std::fs::metadata(&src).map(|m| m.len()).unwrap_or(0);
        if budget.written.saturating_add(len) > MAX_IMPORT_OUTPUT_BYTES {
            return Err(format!(
                "{state}: import would write more than {} MiB of sprites",
                MAX_IMPORT_OUTPUT_BYTES / (1024 * 1024)
            ));
        }
        std::fs::copy(&src, &dest).map_err(|e| format!("copy frame {i}: {e}"))?;
        budget.written = budget.written.saturating_add(len);
        budget.seen.insert(src, dest);
        copied += 1;
    }
    if copied == 0 {
        let _ = std::fs::remove_dir(&dir);
        return Err(format!("{state}: no usable sprites"));
    }
    Ok(dir)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::animation::StateId;

    const ACTIONS_XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<Mascot>
  <ActionList>
    <Action Name="Stand" Type="Stay" BorderType="Floor">
      <Animation>
        <Pose Image="/shime1.png" Velocity="0,0" Duration="250" />
      </Animation>
    </Action>
    <Action Name="Walk" Type="Move" BorderType="Floor">
      <Animation>
        <Pose Image="/shime1.png" Velocity="-2,0" Duration="6" />
        <Pose Image="/shime2.png" Velocity="-2,0" Duration="6" />
      </Animation>
    </Action>
    <Action Name="Fall" Type="Move">
      <Animation>
        <Pose Image="/shime3.png" Velocity="0,4" Duration="2" />
      </Animation>
    </Action>
    <Action Name="Dragged" Type="Embedded" Class="com.example.Dragged">
      <Animation>
        <Pose Image="/shime4.png" Velocity="0,0" Duration="4" />
      </Animation>
    </Action>
    <Action Name="ClimbWall" Type="Embedded" Class="com.example.Climb" />
  </ActionList>
</Mascot>
"#;

    fn write_png(path: &Path, shade: u8) {
        let img = image::RgbaImage::from_pixel(2, 2, image::Rgba([shade, 0, 0, 255]));
        img.save(path).unwrap();
    }

    /// A pose list that references the same image over and over must not
    /// write that image once per pose. The pack size cap bounds the
    /// input, not the output, so without deduplication one sprite
    /// referenced from every pose of every state multiplies into orders
    /// of magnitude more bytes on disk than the pack itself.
    #[test]
    #[cfg(unix)]
    fn repeated_poses_are_deduplicated_not_recopied() {
        use std::os::unix::fs::MetadataExt;

        let base = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join("shimeji_tests")
            .join("dedup");
        let _ = std::fs::remove_dir_all(&base);
        let pack = base.join("RepeatMascot");
        let dest = base.join("library");
        std::fs::create_dir_all(pack.join("img")).unwrap();
        std::fs::create_dir_all(pack.join("conf")).unwrap();
        std::fs::create_dir_all(&dest).unwrap();
        write_png(&pack.join("img").join("shime1.png"), 10);

        // 12 poses, every one pointing at the same sprite.
        let poses = (0..12)
            .map(|_| r#"<Pose Image="/shime1.png" Velocity="0,0" Duration="6" />"#)
            .collect::<Vec<_>>()
            .join("\n        ");
        let xml = format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<Mascot>
  <ActionList>
    <Action Name="Stand" Type="Stay" BorderType="Floor">
      <Animation>
        {poses}
      </Animation>
    </Action>
  </ActionList>
  <BehaviorList>
    <Behavior Name="Stand" Frequency="100" />
  </BehaviorList>
</Mascot>"#
        );
        std::fs::write(pack.join("conf").join("actions.xml"), xml).unwrap();

        let report = import_pack(&pack, &dest).unwrap();
        let idle_dir = PathBuf::from(&report.characters[0].asset_path);

        let frames: Vec<PathBuf> = (0..12)
            .map(|i| idle_dir.join(format!("frame_{i:03}.png")))
            .collect();
        for f in &frames {
            assert!(
                f.exists(),
                "every pose still produces a frame: {}",
                f.display()
            );
        }
        // All twelve frames must share one inode — copied once, linked after.
        let first_ino = std::fs::metadata(&frames[0]).unwrap().ino();
        for f in &frames[1..] {
            assert_eq!(
                std::fs::metadata(f).unwrap().ino(),
                first_ino,
                "{} should share storage with frame_000, not be a fresh copy",
                f.display()
            );
        }
        let _ = std::fs::remove_dir_all(&base);
    }

    /// Re-importing a pack reuses the slug and writes into the existing
    /// directory, so a shorter animation must not leave the previous
    /// import's higher-numbered frames behind to be picked up as part of
    /// the new sequence.
    #[test]
    fn reimport_clears_higher_numbered_stale_frames() {
        let (pack, dest) = build_pack("reimport");
        let report = import_pack(&pack, &dest).unwrap();
        let idle_dir = PathBuf::from(&report.characters[0].asset_path);

        // Simulate a longer previous import leaving frames behind.
        let stale = idle_dir.join("frame_099.png");
        write_png(&stale, 200);
        assert!(stale.exists());

        let _ = import_pack(&pack, &dest).unwrap();
        assert!(
            !stale.exists(),
            "stale frame_099.png from the previous import must be cleared"
        );
    }

    /// A symlink inside a pack must not be followed during the capped
    /// stat walk. The old `entry.metadata()` returned the *target's*
    /// type, so `is_symlink()` never fired and the walk recursed straight
    /// out of the pack (inflating counts, and on a huge external tree a
    /// cheap import-time DoS).
    #[test]
    #[cfg(unix)]
    fn pack_stats_does_not_follow_symlinks() {
        use std::os::unix::fs::symlink;
        let base = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join("shimeji_tests")
            .join("symlink_walk");
        let _ = std::fs::remove_dir_all(&base);
        let pack = base.join("pack");
        std::fs::create_dir_all(&pack).unwrap();
        write_png(&pack.join("real.png"), 1);

        // An external tree the pack must not pull in through a link.
        let outside = base.join("outside");
        std::fs::create_dir_all(&outside).unwrap();
        write_png(&outside.join("secret1.png"), 2);
        write_png(&outside.join("secret2.png"), 3);
        symlink(&outside, pack.join("link")).unwrap();

        let (count, _bytes) = pack_stats(&pack).unwrap();
        assert_eq!(count, 1, "only the real sprite counts, not linked ones");
        let _ = std::fs::remove_dir_all(&base);
    }

    /// `conf` a link to a folder outside the pack: its actions.xml was
    /// found and read through it, the link being the folder above the
    /// file, which is all the no-follow checks looked at (SEC-007).
    #[test]
    #[cfg(unix)]
    fn a_conf_folder_linked_out_of_the_pack_is_not_read() {
        use std::os::unix::fs::symlink;
        let base = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join("shimeji_tests")
            .join("conf_link");
        let _ = std::fs::remove_dir_all(&base);
        let pack = base.join("LinkedMascot");
        let dest = base.join("library");
        let outside = base.join("outside");
        std::fs::create_dir_all(pack.join("img")).unwrap();
        std::fs::create_dir_all(&outside).unwrap();
        std::fs::create_dir_all(&dest).unwrap();
        for (i, shade) in [(1u8, 10u8), (2, 20), (3, 30), (4, 40)] {
            write_png(&pack.join("img").join(format!("shime{i}.png")), shade);
        }
        std::fs::write(outside.join("actions.xml"), ACTIONS_XML).unwrap();
        symlink(&outside, pack.join("conf")).unwrap();
        let result = import_pack(&pack, &dest);
        let _ = std::fs::remove_dir_all(&base);
        assert!(
            result.is_err(),
            "a pack was read through a linked conf folder"
        );
    }

    /// With no `conf/actions.xml`, every `conf/*.xml` was read looking for
    /// one, however many there were, before the pack's size was checked
    /// (SEC-007). A pack whose actions are past the first files looked at
    /// is not a pack.
    #[test]
    fn the_search_for_a_packs_actions_stops() {
        let base = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join("shimeji_tests")
            .join("many_xml");
        let _ = std::fs::remove_dir_all(&base);
        let conf = base.join("conf");
        std::fs::create_dir_all(&conf).unwrap();
        for i in 0..(MAX_CONF_XML_LOOKED_AT + 40) {
            std::fs::write(conf.join(format!("a{i:04}.xml")), "<Other/>").unwrap();
        }
        // Named to come last in any order the directory gives.
        std::fs::write(conf.join("zzzz.xml"), ACTIONS_XML).unwrap();
        let looked = std::cell::Cell::new(0);
        let found = find_actions_xml_counting(&base, &looked);
        let _ = std::fs::remove_dir_all(&base);
        assert!(
            looked.get() <= MAX_CONF_XML_LOOKED_AT,
            "{} files read",
            looked.get()
        );
        let _ = found;
    }

    /// A named pipe named like an XML/sprite must be rejected as a
    /// non-regular file, never opened — `fs::read`/`fs::copy` on a FIFO
    /// blocks forever waiting for a writer and would freeze the import.
    #[test]
    #[cfg(unix)]
    fn special_files_are_rejected_not_read() {
        use std::ffi::CString;
        let base = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join("shimeji_tests")
            .join("fifo_reject");
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();

        let ok = base.join("ok.xml");
        std::fs::write(&ok, "<Mascot/>").unwrap();
        assert!(is_regular_file(&ok), "a real file is a regular file");
        assert!(read_capped_utf8(&ok).is_ok());

        let fifo = base.join("evil.xml");
        let c = CString::new(fifo.to_str().unwrap()).unwrap();
        assert_eq!(
            // SAFETY: `c` is a NUL-terminated path that outlives the call.
            unsafe { libc::mkfifo(c.as_ptr(), 0o644) },
            0,
            "mkfifo failed"
        );
        assert!(!is_regular_file(&fifo), "a FIFO is not a regular file");
        // Must return Err immediately (via the is_file guard), NOT block.
        assert!(read_capped_utf8(&fifo).is_err(), "FIFO must be rejected");

        assert!(!is_regular_file(&base), "a directory is not a regular file");
        let _ = std::fs::remove_dir_all(&base);
    }

    fn build_pack(name: &str) -> (PathBuf, PathBuf) {
        let base = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join("shimeji_tests")
            .join(name);
        let _ = std::fs::remove_dir_all(&base);
        let pack = base.join("TestMascot");
        let dest = base.join("library");
        std::fs::create_dir_all(pack.join("img")).unwrap();
        std::fs::create_dir_all(pack.join("conf")).unwrap();
        std::fs::create_dir_all(&dest).unwrap();
        for (i, shade) in [(1u8, 10u8), (2, 20), (3, 30), (4, 40)] {
            write_png(&pack.join("img").join(format!("shime{i}.png")), shade);
        }
        std::fs::write(pack.join("conf").join("actions.xml"), ACTIONS_XML).unwrap();
        (pack, dest)
    }

    #[test]
    fn golden_pack_imports_all_four_states() {
        let (pack, dest) = build_pack("golden");
        let report = import_pack(&pack, &dest).unwrap();

        assert_eq!(report.characters.len(), 1);
        let c = &report.characters[0];
        assert_eq!(c.id, "testmascot");
        assert!(matches!(c.asset_type, AssetType::PngSequence));
        // Idle: 250 ticks × 40ms = 10s clamps the fps to 1.
        assert!((c.fps - 1.0).abs() < f32::EPSILON, "idle fps {}", c.fps);
        // Walk: 6 ticks × 40ms = 240ms → ~4.17 fps; speed 2 px/tick → 50 px/s.
        let walk = &c.animations[&StateId::Walk];
        assert!((walk.fps.unwrap() - (1000.0 / 240.0)).abs() < 0.05);
        assert!(matches!(
            c.behavior,
            Behavior::WalkAround { speed } if (speed - 50.0).abs() < 0.5
        ));
        assert!(c.animations.contains_key(&StateId::Fall));
        assert!(c.animations.contains_key(&StateId::Drag));

        // Frames copied in pose order.
        let walk_dir = PathBuf::from(&walk.asset_path);
        assert!(walk_dir.join("frame_000.png").is_file());
        assert!(walk_dir.join("frame_001.png").is_file());
        // ClimbWall (Embedded, no usable mapping) didn't produce a state
        // and the report stayed clean of hard errors.
        assert_eq!(c.animations.len(), 3);
    }

    #[test]
    fn traversal_in_image_attr_is_skipped() {
        let (pack, dest) = build_pack("traversal");
        let evil = ACTIONS_XML.replace("/shime3.png", "/../../outside.png");
        std::fs::write(pack.join("conf").join("actions.xml"), evil).unwrap();
        // Plant the escape target so canonicalize succeeds — the
        // prefix check must still reject it.
        write_png(&pack.parent().unwrap().join("outside.png"), 99);

        let report = import_pack(&pack, &dest).unwrap();
        // Fall state died (its only pose escaped); the rest imported.
        let c = &report.characters[0];
        assert!(!c.animations.contains_key(&StateId::Fall));
        assert!(report
            .skipped
            .iter()
            .any(|(_, why)| why.contains("escapes") || why.contains("no usable")));
        // And nothing got copied out of thin air.
        assert!(!dest.join("imported/testmascot/fall/frame_000.png").exists());
    }

    #[test]
    fn missing_stay_action_fails_with_reason() {
        let (pack, dest) = build_pack("no_stay");
        let no_stay = ACTIONS_XML.replace("Type=\"Stay\"", "Type=\"Animate\"");
        std::fs::write(pack.join("conf").join("actions.xml"), no_stay).unwrap();
        let err = import_pack(&pack, &dest).unwrap_err();
        assert_eq!(err, Msg::new("shimeji-no-idle"));
    }

    #[test]
    fn a_folder_that_is_no_pack_is_told_so_before_it_is_walked() {
        let base = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join("shimeji_tests")
            .join("no_pack");
        let _ = std::fs::remove_dir_all(&base);
        // Deeper than the walk goes: walked first, it said "nesting too
        // deep", or "read_dir: Permission denied", not that it is no pack.
        let mut deep = base.join("folder");
        for i in 0..12 {
            deep = deep.join(format!("d{i}"));
        }
        std::fs::create_dir_all(&deep).unwrap();
        let err = import_pack(&base.join("folder"), &base.join("dest")).unwrap_err();
        let _ = std::fs::remove_dir_all(&base);
        assert_eq!(err, Msg::new("shimeji-no-actions"));
    }

    #[test]
    fn a_missing_folder_is_not_found() {
        let err = import_pack(
            Path::new("/nonexistent/anima/pack"),
            Path::new("/nonexistent"),
        )
        .unwrap_err();
        assert_eq!(err, Msg::new("error-asset-not-found").arg("path", "pack"));
    }

    #[test]
    fn depth_bomb_rejected() {
        let (pack, dest) = build_pack("depth");
        let mut bomb = String::from("<Mascot>");
        for _ in 0..64 {
            bomb.push_str("<a>");
        }
        std::fs::write(pack.join("conf").join("actions.xml"), bomb).unwrap();
        let err = import_pack(&pack, &dest).unwrap_err();
        assert!(err.to_string().contains("depth"), "got: {err}");
    }

    #[test]
    fn non_utf8_xml_rejected() {
        let (pack, dest) = build_pack("sjis");
        std::fs::write(
            pack.join("conf").join("actions.xml"),
            [0x83u8, 0x7B, 0x83, 0x70, 0x83, 0x93],
        )
        .unwrap();
        let err = import_pack(&pack, &dest).unwrap_err();
        assert_eq!(err, Msg::new("shimeji-not-utf8"));
    }

    #[test]
    fn slugify_normalises() {
        assert_eq!(slugify("My Mascot (v2)!"), "my-mascot-v2");
        assert_eq!(slugify("__"), "pack");
        assert_eq!(slugify("Shimeji"), "shimeji");
        // Letters ASCII has not, told apart by a hash of the name: every
        // Japanese pack name was "pack" (BUG-014).
        assert_ne!(slugify("ねこ"), slugify("いぬ"));
        assert!(slugify("ねこ").starts_with("pack-"), "{}", slugify("ねこ"));
        assert_eq!(slugify("ねこ"), slugify("ねこ"), "stable");
    }

    /// A reimport that fails keeps what the last one made: the frames
    /// were deleted before the new ones were checked, and a pack whose
    /// new version did not import left its character with none (BUG-014).
    #[test]
    fn a_failed_reimport_keeps_the_last_frames() {
        let (pack, dest) = build_pack("failed_reimport");
        let report = import_pack(&pack, &dest).unwrap();
        let idle_dir = PathBuf::from(&report.characters[0].asset_path);
        let before: Vec<_> = std::fs::read_dir(&idle_dir)
            .unwrap()
            .map(|e| std::fs::read(e.unwrap().path()).unwrap())
            .collect();
        assert!(!before.is_empty());
        // The new version's idle poses name sprites that are not there.
        let broken = ACTIONS_XML.replace("/shime1.png", "/gone.png");
        std::fs::write(pack.join("conf").join("actions.xml"), broken).unwrap();
        assert!(import_pack(&pack, &dest).is_err());
        let after: Vec<_> = std::fs::read_dir(&idle_dir)
            .unwrap()
            .map(|e| std::fs::read(e.unwrap().path()).unwrap())
            .collect();
        assert_eq!(before.len(), after.len(), "frames lost");
        let imported: Vec<_> = std::fs::read_dir(dest.join("imported"))
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            imported.len(),
            1,
            "a staging folder left behind: {imported:?}"
        );
    }

    /// Two packs whose names make one slug each get a folder of their
    /// own: the second wrote over the first (BUG-014). The same pack
    /// imported again still replaces its own. The names differ by more
    /// than case: on Windows `TestMascot` and `testmascot` are one folder,
    /// one pack.
    #[test]
    fn two_packs_with_one_slug_do_not_share_a_folder() {
        let (first, dest) = build_pack("slug_clash");
        let second = first.with_file_name("testmascot!");
        let _ = std::fs::remove_dir_all(&second);
        std::fs::create_dir_all(second.join("img")).unwrap();
        std::fs::create_dir_all(second.join("conf")).unwrap();
        for (i, shade) in [(1u8, 90u8), (2, 91), (3, 92), (4, 93)] {
            write_png(&second.join("img").join(format!("shime{i}.png")), shade);
        }
        std::fs::write(second.join("conf").join("actions.xml"), ACTIONS_XML).unwrap();
        let a = import_pack(&first, &dest).unwrap();
        let b = import_pack(&second, &dest).unwrap();
        let (a_dir, b_dir) = (
            PathBuf::from(&a.characters[0].asset_path),
            PathBuf::from(&b.characters[0].asset_path),
        );
        assert_ne!(a_dir, b_dir);
        assert_ne!(a.characters[0].id, b.characters[0].id);
        assert!(a_dir.join("frame_000.png").exists() && b_dir.join("frame_000.png").exists());
        let again = import_pack(&first, &dest).unwrap();
        assert_eq!(
            PathBuf::from(&again.characters[0].asset_path),
            a_dir,
            "reimport moved"
        );
        let _ = std::fs::remove_dir_all(&second);
    }
}
