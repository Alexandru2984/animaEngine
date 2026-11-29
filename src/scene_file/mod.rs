//! Sharing a scene as one file (1.5): `name.animascene`, a zip holding
//! `scene.toml` — the scene as `crate::scenes` saves it — and the images
//! and videos its characters show, so it opens on another machine.
//!
//! What travels is pictures and settings, never code: a character with a
//! behavior script goes out standing still, and one coming in with a
//! script is stood still too. The pictures coming in are held to what a
//! dropped file is (`drop_validate`) — the formats a drop takes, its size
//! cap — and then go through the same decoders and memory budget as any
//! character. The zip itself is read by a reader that takes only what
//! this module writes (`zip`).
//!
//! Imported pictures go to a folder of their own under the data
//! directory (`imports_dir`), and the scene is saved to the shelf like any
//! other; its characters point at that folder.
//!
//! One character goes out the same way, as `name.animachar` — a scene of
//! one, marked so in `scene.toml` — and comes in to join the scene on
//! screen rather than to be a scene of its own (`Imported::character`).
//!
//! The scene's own picture (`crate::scene_thumb`) goes along as
//! `thumbnail.png`, when it has one, and comes in checked like the rest:
//! capped, a PNG, small — or the import fails.

pub mod backup;
mod zip;

use crate::config::{AppConfig, AssetType};
use crate::constants::{MAX_ASSET_FILE_BYTES, MAX_CONFIG_BYTES, MAX_ENTITIES, MAX_SEQUENCE_FILES};
use crate::drop_validate::DROP_EXTENSIONS;
use crate::error::{AnimaError, Result};
use crate::i18n::Msg;
use crate::scenes::SavedScene;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// A scene file's extension.
pub const EXTENSION: &str = "animascene";

/// A shared character's: the same file, of one character.
pub const CHARACTER_EXTENSION: &str = "animachar";

/// The biggest scene file written or read.
pub const MAX_FILE_BYTES: u64 = 512 * 1024 * 1024;

/// At most this many files inside one: a thousand-frame sequence and
/// then some.
const MAX_ENTRIES: usize = 4096;

/// The scene inside, beside its `assets/`.
const MANIFEST: &str = "scene.toml";

/// Its picture, if it has one.
const THUMBNAIL: &str = "thumbnail.png";

/// This layout. A file with a higher number was made by a newer version.
const FORMAT: u32 = 1;

#[derive(Serialize, Deserialize)]
struct Manifest {
    format: u32,
    /// A character to add, not a scene to switch to.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    character: bool,
    scene: SavedScene,
}

/// What an import read: the scene, and its picture if the file has one.
#[derive(Debug, Clone)]
pub struct Imported {
    pub scene: SavedScene,
    pub thumbnail: Option<image::RgbaImage>,
    /// A shared character (`.animachar`): its characters join the scene
    /// on screen…
    pub character: bool,
    /// …there, where it was dropped; set by the caller.
    pub at: Option<(f32, f32)>,
    /// Characters and groups left out: they did not read here — a newer
    /// version's, or mistyped.
    pub left_out: usize,
    /// The folder its pictures were unpacked into, made by [`import`]:
    /// taken away again when nothing of it comes in ([`forget_unpacked`]).
    pub dir: Option<PathBuf>,
}

/// Take away the folder `import` or `backup::read` unpacked pictures into,
/// when nothing that points into it came in — the scene could not be
/// shelved, the characters did not fit, the restore stopped before its
/// first scene. It was left for good (SEC-010).
pub fn forget_unpacked(dir: Option<&Path>) {
    if let Some(dir) = dir {
        if let Err(e) = std::fs::remove_dir_all(dir) {
            tracing::debug!("Unused pictures not taken away: {e}");
        }
    }
}

/// What an export wrote.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exported {
    pub characters: usize,
    /// Characters whose behavior script stayed home.
    pub scripts_left_out: usize,
    pub bytes: u64,
}

/// Whether `path` names a scene file — or a shared character, which is
/// read the same way.
pub fn is_scene_file(path: &Path) -> bool {
    path.extension().and_then(|e| e.to_str()).is_some_and(|e| {
        e.eq_ignore_ascii_case(EXTENSION) || e.eq_ignore_ascii_case(CHARACTER_EXTENSION)
    })
}

/// Write the character `config`, with its pictures, to `to`: a scene of
/// one, marked as a character.
pub fn export_character(config: &crate::config::CharacterConfig, to: &Path) -> Result<Exported> {
    let saved = SavedScene {
        name: config.name.clone(),
        characters: vec![config.clone()],
        groups: Vec::new(),
    };
    export_as(&saved, None, true, to)
}

/// Where imported scenes keep their pictures.
pub fn imports_dir() -> PathBuf {
    crate::asset_library::data_dir().join("imported-scenes")
}

/// A folder for one more import under `root`, named after `name`.
pub fn fresh_dir(root: &Path, name: &str) -> PathBuf {
    let stem = crate::scenes::slug(name);
    std::iter::once(root.join(&stem))
        .chain((2..).map(|n| root.join(format!("{stem}-{n}"))))
        .find(|p| !p.exists())
        .unwrap_or_else(|| root.join(stem))
}

/// Write `saved`, with the pictures its characters show, to `to` — and
/// `thumbnail`, a PNG of it, if given.
pub fn export(saved: &SavedScene, thumbnail: Option<&[u8]>, to: &Path) -> Result<Exported> {
    export_as(saved, thumbnail, false, to)
}

fn export_as(
    saved: &SavedScene,
    thumbnail: Option<&[u8]>,
    character: bool,
    to: &Path,
) -> Result<Exported> {
    let mut scene = saved.clone();
    let mut packer = Packer::default();
    let mut scripts_left_out = 0;
    for c in &mut scene.characters {
        scripts_left_out += usize::from(pack_character(c, &mut packer)?);
    }
    let manifest = toml::to_string_pretty(&Manifest {
        format: FORMAT,
        character,
        scene,
    })?;

    let written = write_zip(to, manifest.as_bytes(), thumbnail, &packer.files);
    if written.is_err() {
        // Half a scene is no use to anyone.
        let _ = std::fs::remove_file(to);
    }
    Ok(Exported {
        characters: saved.characters.len(),
        scripts_left_out,
        bytes: written?,
    })
}

/// Make `c` ready to go out: its pictures packed (paths now inside the
/// file), a script stood still, its sound and monitor left behind.
/// Returns whether a script was left out.
fn pack_character(c: &mut crate::config::CharacterConfig, packer: &mut Packer) -> Result<bool> {
    // Its folder's own walk/, fall/ and drag/ go as states of their own:
    // a file keeps a sequence one folder deep, and they would be left
    // behind — the built-in characters' too (1.5). An empty one stays.
    for (state, dir) in crate::scene::folder_states(c) {
        if has_frames(&dir) {
            c.animations.insert(
                state,
                crate::config::StateSequenceConfig {
                    asset_type: AssetType::PngSequence,
                    asset_path: dir.to_string_lossy().into_owned(),
                    fps: None,
                    spritesheet_columns: None,
                    spritesheet_rows: None,
                    unknown: toml::Table::new(),
                },
            );
        }
    }
    c.asset_path = packer
        .place(&c.asset_type, &c.asset_path)
        .map_err(|e| e.for_(&c.name))?;
    for state in c.animations.values_mut() {
        state.asset_path = packer
            .place(&state.asset_type, &state.asset_path)
            .map_err(|e| e.for_(&c.name))?;
    }
    let script = matches!(c.behavior, crate::behavior::Behavior::Script { .. });
    if script {
        c.behavior = crate::behavior::Behavior::Idle;
    }
    // A tap sound is a file in this library, which stays here.
    c.talk.sound.clear();
    // Monitor names belong to this machine; there, a character lands by
    // where it is.
    c.monitor = None;
    Ok(script)
}

fn write_zip(
    to: &Path,
    manifest: &[u8],
    thumbnail: Option<&[u8]>,
    files: &[(String, PathBuf)],
) -> Result<u64> {
    use std::io::Write;
    // Measured before `to` is opened, which empties it (`files_fit`).
    let extra = manifest.len() as u64 + thumbnail.map_or(0, |t| t.len() as u64);
    files_fit(files, extra, MAX_FILE_BYTES, "error-share-too-big")?;
    // Straight to `to`: in the Flatpak it is the one file the portal
    // opened to us, and a temporary beside it could not be made.
    let out = std::io::BufWriter::new(std::fs::File::create(to)?);
    let mut zip = zip::Writer::new(out);
    zip.add(MANIFEST, manifest)?;
    let mut total = manifest.len() as u64;
    if let Some(png) = thumbnail {
        zip.add(THUMBNAIL, png)?;
        total += png.len() as u64;
    }
    for (name, source) in files {
        let data = read_asset(source)?;
        total += data.len() as u64;
        if total > MAX_FILE_BYTES {
            return Err(AnimaError::said_as(
                Msg::new("error-share-too-big").arg("max", MAX_FILE_BYTES / (1024 * 1024)),
            ));
        }
        zip.add(name, &data)?;
    }
    let mut out = zip.finish()?;
    out.flush()?;
    let file = out.into_inner().map_err(|e| e.into_error())?;
    file.sync_all()?;
    Ok(file.metadata()?.len())
}

/// Whether the folder `dir` holds a PNG frame, as the loader counts them
/// (`png_sequence::is_frame`).
fn has_frames(dir: &Path) -> bool {
    std::fs::read_dir(dir).is_ok_and(|entries| {
        entries
            .flatten()
            .any(|e| crate::animation::png_sequence::is_frame(&e))
    })
}

/// A picture to pack: a regular file within the drop cap.
/// Whether `files`, with `extra` bytes besides, fit in `max`: each a
/// regular file within the picture cap, as [`read_asset`] will find it,
/// and all of them together within the file's cap. Measured before the
/// file being written is opened — opening it truncates it, so a share or
/// a backup refused on a picture used to leave the file it was replacing
/// empty, or (a backup) gone (SEC-010). `too_big` names the message.
pub(crate) fn files_fit(
    files: &[(String, PathBuf)],
    extra: u64,
    max: u64,
    too_big: &'static str,
) -> Result<()> {
    let mut total = extra;
    for (_, path) in files {
        let meta = std::fs::metadata(path).ok().filter(|m| m.is_file());
        let Some(meta) = meta.filter(|m| m.len() <= MAX_ASSET_FILE_BYTES) else {
            return Err(AnimaError::said_as(
                Msg::new("error-picture-not-shareable")
                    .arg("path", crate::drop_validate::redact_path(path)),
            ));
        };
        total = total.saturating_add(meta.len());
        if total > max {
            return Err(AnimaError::said_as(
                Msg::new(too_big).arg("max", max / (1024 * 1024)),
            ));
        }
    }
    Ok(())
}

fn read_asset(path: &Path) -> Result<Vec<u8>> {
    let not_shareable = || {
        AnimaError::said_as(
            Msg::new("error-picture-not-shareable")
                .arg("path", crate::drop_validate::redact_path(path)),
        )
    };
    let meta = std::fs::metadata(path)?;
    if !meta.is_file() || meta.len() > MAX_ASSET_FILE_BYTES {
        return Err(not_shareable());
    }
    // Held to the cap as it is read too (`util::read_capped`).
    crate::util::read_capped(path, MAX_ASSET_FILE_BYTES).map_err(|e| {
        if e.kind() == std::io::ErrorKind::InvalidData {
            not_shareable()
        } else {
            e.into()
        }
    })
}

/// Gathers the pictures a scene shows, each once, under `assets/<n>/`.
#[derive(Default)]
struct Packer {
    /// Each picture's source and where it went in the file.
    placed: Vec<(PathBuf, String)>,
    /// (name in the file, source file).
    files: Vec<(String, PathBuf)>,
}

impl Packer {
    /// Pack the picture `asset_path` shows, if not yet, and say where it
    /// is in the file: `assets/<n>` for a sequence's folder,
    /// `assets/<n>/asset.<ext>` for one file.
    fn place(&mut self, asset_type: &AssetType, asset_path: &str) -> Result<String> {
        let source = AppConfig::resolve_asset_path(asset_path);
        if let Some((_, at)) = self.placed.iter().find(|(s, _)| *s == source) {
            return Ok(at.clone());
        }
        let dir = format!("assets/{}", self.placed.len());
        let at = if *asset_type == AssetType::PngSequence {
            // The frames the loader plays (`png_sequence::is_frame`):
            // `.PNG` ones too, or such a character went out empty.
            let mut frames: Vec<PathBuf> = std::fs::read_dir(&source)?
                .filter_map(|e| e.ok())
                .filter(crate::animation::png_sequence::is_frame)
                .map(|e| e.path())
                .take(MAX_SEQUENCE_FILES)
                .collect();
            if frames.is_empty() {
                return Err(AnimaError::EmptyAsset(source));
            }
            // Numbered in the order the loader plays them.
            frames.sort();
            for (i, frame) in frames.into_iter().enumerate() {
                self.files.push((format!("{dir}/{i:04}.png"), frame));
            }
            dir
        } else {
            let ext = source
                .extension()
                .and_then(|e| e.to_str())
                .map(str::to_ascii_lowercase)
                .filter(|e| DROP_EXTENSIONS.contains(&e.as_str()))
                .ok_or_else(|| {
                    AnimaError::said_as(
                        Msg::new("error-picture-not-shareable")
                            .arg("path", crate::drop_validate::redact_path(&source)),
                    )
                })?;
            let name = format!("{dir}/asset.{ext}");
            self.files.push((name.clone(), source.clone()));
            name
        };
        self.placed.push((source, at.clone()));
        Ok(at)
    }
}

/// A file of ours that does not read as one this version writes:
/// damaged, or made by hand. The user is told so in their language; what
/// exactly is wrong goes to the log.
pub(crate) fn damaged(detail: impl std::fmt::Display) -> AnimaError {
    tracing::warn!("Not read: {detail}");
    AnimaError::said_as(Msg::new("error-file-damaged"))
}

/// A file too big to open, past [`MAX_FILE_BYTES`].
pub(crate) fn too_big_to_open() -> AnimaError {
    AnimaError::said_as(Msg::new("error-file-over").arg("max", MAX_FILE_BYTES / (1024 * 1024)))
}

/// What the archive reader's `e` means to the user: not one of our
/// files at all (`not_ours`, the message for which kind), or one damaged.
pub(crate) fn not_ours_or_damaged(e: &str, not_ours: &'static str) -> AnimaError {
    if e == zip::NOT_A_ZIP {
        AnimaError::said_as(Msg::new(not_ours))
    } else {
        damaged(e)
    }
}

/// Read the scene file `file`, and put its pictures in `into` — a folder
/// that does not exist yet. Returns the scene, its characters pointing
/// there, and its own picture. On failure nothing is left in `into`.
pub fn import(file: &Path, into: &Path) -> Result<Imported> {
    let bytes = read_archive(file)?;
    let entries = zip::read(&bytes, MAX_ENTRIES)
        .map_err(|e| not_ours_or_damaged(&e, "error-not-a-scene-file"))?;
    let text = manifest_in(
        &entries,
        MANIFEST,
        MAX_CONFIG_BYTES,
        "error-not-a-scene-file",
    )?;
    // Read as a table first: a newer format says so before anything in
    // it fails to read, and a character or group that does not read is
    // left out, not the whole file (`scenes::from_table`).
    let mut manifest: toml::Table = text
        .parse()
        .map_err(|e| damaged(format!("scene.toml: {e}")))?;
    let format = manifest
        .get("format")
        .and_then(toml::Value::as_integer)
        .and_then(|f| u32::try_from(f).ok())
        .ok_or_else(|| damaged("scene.toml: no format"))?;
    if format > FORMAT {
        return Err(AnimaError::said_as(Msg::new("error-file-newer")));
    }
    let character = manifest
        .get("character")
        .and_then(toml::Value::as_bool)
        .unwrap_or(false);
    let Some(toml::Value::Table(scene)) = manifest.remove("scene") else {
        return Err(damaged("scene.toml: no scene"));
    };
    let (mut scene, left_out) =
        crate::scenes::from_table(scene).map_err(|e| damaged(format!("scene.toml: {e}")))?;

    let mut assets = Vec::new();
    let mut thumbnail = None;
    for entry in &entries {
        if entry.name == MANIFEST {
            continue;
        }
        if entry.name == THUMBNAIL {
            thumbnail = Some(crate::scene_thumb::decode(entry.data)?);
            continue;
        }
        check_asset(entry)?;
        assets.push(*entry);
    }

    tidy(&mut scene);
    for c in &mut scene.characters {
        point_into(c, &assets, into)?;
    }

    unpack(&assets, into)?;
    Ok(Imported {
        scene,
        thumbnail,
        character,
        at: None,
        left_out,
        dir: Some(into.to_path_buf()),
    })
}

/// Fuzz entry point (1.5): everything a scene, character or backup file
/// goes through on the way in, short of writing — the zip reader, each
/// entry's name, a manifest of either kind parsed and tidied, the scene
/// pictures decoded. Exposed only for the `scene_file_read` fuzz target;
/// not part of any supported API.
#[doc(hidden)]
#[cfg(fuzzing)]
pub fn fuzz_read(data: &[u8]) {
    let Ok(entries) = zip::read(data, MAX_ENTRIES) else {
        return;
    };
    for entry in &entries {
        let _ = is_asset_name(entry.name);
        let _ = backup::fuzz_thumb_index(entry.name);
        if entry.name == THUMBNAIL || entry.name.starts_with("thumbs/") {
            let _ = crate::scene_thumb::decode(entry.data);
        }
        let Ok(text) = std::str::from_utf8(entry.data) else {
            continue;
        };
        if entry.name == MANIFEST {
            // As `import` reads it: a table, then its scene leniently.
            if let Ok(mut manifest) = text.parse::<toml::Table>() {
                if let Some(toml::Value::Table(scene)) = manifest.remove("scene") {
                    if let Ok((mut scene, _)) = crate::scenes::from_table(scene) {
                        tidy(&mut scene);
                    }
                }
            }
        } else {
            backup::fuzz_manifest(text);
        }
    }
}

/// Fit a scene laid out for someone else's screens into `bounds`, the
/// area the overlay covers here. Along each axis, an arrangement that
/// fits stays as it is; one that would not is moved as a block, the least
/// distance; one too wide or tall for the area is squeezed into it —
/// who stands left of whom, and on what, kept. Returns whether anything
/// moved.
///
/// A scene from two big monitors opened on one laptop screen otherwise
/// put half its characters off the edge, where nobody could see them.
pub fn fit_onto(scene: &mut crate::scene::Scene, bounds: crate::monitor::DesktopBounds) -> bool {
    if scene.entities.is_empty() {
        return false;
    }
    let widest = scene
        .entities
        .iter()
        .map(|e| e.scaled_width())
        .fold(0.0, f32::max);
    let tallest = scene
        .entities
        .iter()
        .map(|e| e.scaled_height())
        .fold(0.0, f32::max);
    let xs: Vec<f32> = scene.entities.iter().map(|e| e.x).collect();
    let ys: Vec<f32> = scene.entities.iter().map(|e| e.y).collect();
    let new_xs = fit_axis(&xs, widest, bounds.min_x, bounds.max_x);
    let new_ys = fit_axis(&ys, tallest, bounds.min_y, bounds.max_y);
    if new_xs == xs && new_ys == ys {
        return false;
    }
    for (e, (x, y)) in scene
        .entities
        .iter_mut()
        .zip(new_xs.into_iter().zip(new_ys))
    {
        e.x = x;
        e.y = y;
    }
    true
}

/// Positions `pos` (left or top edges) of sprites up to `size` long, put
/// within `lo..hi` as [`fit_onto`] says.
///
/// In `f64`: in `f32`, places ±2e38 apart have a span of infinity, and
/// `inf × 0` put them at NaN (BUG-007). Any two finite `f32`s are apart
/// by a finite `f64`.
fn fit_axis(pos: &[f32], size: f32, lo: f32, hi: f32) -> Vec<f32> {
    let (size, lo, hi) = (f64::from(size), f64::from(lo), f64::from(hi));
    let first = pos
        .iter()
        .map(|&p| f64::from(p))
        .fold(f64::INFINITY, f64::min);
    let last = pos
        .iter()
        .map(|&p| f64::from(p))
        .fold(f64::NEG_INFINITY, f64::max);
    let room = (hi - lo - size).max(0.0);
    if first >= lo && last <= lo + room {
        return pos.to_vec();
    }
    let span = last - first;
    if span <= room {
        let shift = if first < lo {
            lo - first
        } else {
            lo + room - last
        };
        return pos.iter().map(|&p| (f64::from(p) + shift) as f32).collect();
    }
    let squeeze = room / span;
    pos.iter()
        .map(|&p| (lo + (f64::from(p) - first) * squeeze) as f32)
        .collect()
}

/// A scene or backup file read whole: a regular file, within
/// `MAX_FILE_BYTES` by its size and as it is read — the size was looked up
/// before, and the file may have grown since. What [`import`] and
/// [`backup::read`] both start with.
fn read_archive(file: &Path) -> Result<Vec<u8>> {
    let meta = std::fs::metadata(file)?;
    if !meta.is_file() {
        return Err(AnimaError::said_as(Msg::new("error-not-a-file")));
    }
    if meta.len() > MAX_FILE_BYTES {
        return Err(too_big_to_open());
    }
    read_whole(file)
}

/// The manifest `name` among `entries`, as text of at most `max` bytes.
/// Without one, the file is not ours: `not_ours` says what it is not.
fn manifest_in<'a>(
    entries: &[zip::Entry<'a>],
    name: &str,
    max: u64,
    not_ours: &'static str,
) -> Result<&'a str> {
    let manifest = entries
        .iter()
        .find(|e| e.name == name)
        .ok_or_else(|| AnimaError::said_as(Msg::new(not_ours)))?;
    if manifest.data.len() as u64 > max {
        return Err(damaged(format!("its {name} is too big")));
    }
    std::str::from_utf8(manifest.data).map_err(|_| damaged(format!("its {name} is not text")))
}

/// Any other entry of a scene or backup file: a picture, by its name
/// (`is_asset_name`) and its size.
fn check_asset(entry: &zip::Entry<'_>) -> Result<()> {
    if !is_asset_name(entry.name) {
        return Err(damaged(format!(
            "unexpected file inside: {}",
            crate::drop_validate::redact_path(Path::new(entry.name))
        )));
    }
    if entry.data.len() as u64 > MAX_ASSET_FILE_BYTES {
        return Err(damaged(format!(
            "{} is over the {} MB a picture may be",
            entry.name,
            MAX_ASSET_FILE_BYTES / (1024 * 1024)
        )));
    }
    Ok(())
}

/// Point `c` and each of its states at its picture as unpacked into
/// `into` (`local_path`); one the file does not have fails the file.
fn point_into(
    c: &mut crate::config::CharacterConfig,
    assets: &[zip::Entry<'_>],
    into: &Path,
) -> Result<()> {
    let missing = |name: &str| damaged(format!("{name}: its picture is not in the file"));
    c.asset_path =
        local_path(&c.asset_type, &c.asset_path, assets, into).ok_or_else(|| missing(&c.name))?;
    for state in c.animations.values_mut() {
        state.asset_path = local_path(&state.asset_type, &state.asset_path, assets, into)
            .ok_or_else(|| missing(&c.name))?;
    }
    Ok(())
}

/// [`read_archive`]'s read, held to `MAX_FILE_BYTES` as it goes
/// (`util::read_capped`).
fn read_whole(file: &Path) -> Result<Vec<u8>> {
    crate::util::read_capped(file, MAX_FILE_BYTES).map_err(|e| {
        if e.kind() == std::io::ErrorKind::InvalidData {
            too_big_to_open()
        } else {
            e.into()
        }
    })
}

/// Claim `into` — made here, never one already there: it was looked for
/// and then made, and another could come in between (SEC-010) — and write
/// the pictures into it, each then held to what a drop is. On failure the
/// folder is taken away again, and nothing is left.
fn unpack(assets: &[zip::Entry<'_>], into: &Path) -> Result<()> {
    if let Some(parent) = into.parent() {
        std::fs::create_dir_all(parent)?;
    }
    match std::fs::create_dir(into) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
            return Err(AnimaError::other("the folder for its pictures is taken"));
        }
        Err(e) => return Err(e.into()),
    }
    let written = write_pictures(assets, into);
    if written.is_err() {
        let _ = std::fs::remove_dir_all(into);
    }
    written
}

fn write_pictures(assets: &[zip::Entry<'_>], into: &Path) -> Result<()> {
    for entry in assets {
        let path = into.join(entry.name);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&path, entry.data)?;
        crate::drop_validate::pre_validate_dropped_file(&path)
            .map_err(|why| AnimaError::said_as(why).for_(entry.name))?;
    }
    Ok(())
}

/// `assets/<number>/<name>.<ext>`, nothing else: short plain names, one
/// folder deep, and an extension a drop takes.
fn is_asset_name(name: &str) -> bool {
    let mut parts = name.split('/');
    let (Some("assets"), Some(number), Some(file), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return false;
    };
    let plain = |s: &str| {
        !s.is_empty()
            && s.len() <= 64
            && !s.starts_with('.')
            && s.chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    };
    number.len() <= 6
        && !number.is_empty()
        && number.chars().all(|c| c.is_ascii_digit())
        && plain(file)
        && file
            .rsplit_once('.')
            .is_some_and(|(_, ext)| DROP_EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str()))
}

/// Where a character's picture `asset_path` — as the file names it — is
/// once unpacked into `into`; `None` when the file does not have it. A
/// sequence names its folder, which must hold frames.
fn local_path(
    asset_type: &AssetType,
    asset_path: &str,
    assets: &[zip::Entry<'_>],
    into: &Path,
) -> Option<String> {
    let found = if *asset_type == AssetType::PngSequence {
        let folder = format!("{asset_path}/");
        is_asset_name(&format!("{asset_path}/x.png"))
            && assets
                .iter()
                .any(|e| e.name.starts_with(&folder) && e.name.ends_with(".png"))
    } else {
        is_asset_name(asset_path) && assets.iter().any(|e| e.name == asset_path)
    };
    found.then(|| into.join(asset_path).to_string_lossy().into_owned())
}

/// What a scene from someone else may hold: at most `MAX_ENTITIES`
/// characters with finite, bounded numbers, distinct ids, no script and
/// no monitor of theirs; a plain name; groups of its own characters.
fn tidy(scene: &mut SavedScene) {
    let name: String = scene
        .name
        .chars()
        .filter(|c| !c.is_control())
        .take(60)
        .collect();
    scene.name = match name.trim() {
        "" => crate::i18n::t("scene-shared-unnamed"),
        trimmed => trimmed.to_string(),
    };
    scene.characters.truncate(MAX_ENTITIES);
    let mut ids = std::collections::BTreeSet::new();
    for c in &mut scene.characters {
        c.sanitize();
        if matches!(c.behavior, crate::behavior::Behavior::Script { .. }) {
            c.behavior = crate::behavior::Behavior::Idle;
        }
        // The sound file stays behind, as a script does.
        c.talk.sound.clear();
        c.monitor = None;
        c.name = c
            .name
            .chars()
            .filter(|ch| !ch.is_control())
            .take(60)
            .collect();
        let mut id: String =
            c.id.chars()
                .filter(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_'))
                .take(40)
                .collect();
        if id.is_empty() {
            id = "character".into();
        }
        let base = id.clone();
        let mut n = 2;
        while !ids.insert(id.clone()) {
            id = format!("{base}-{n}");
            n += 1;
        }
        c.id = id;
    }
    let known: std::collections::BTreeSet<&str> =
        scene.characters.iter().map(|c| c.id.as_str()).collect();
    scene.groups.truncate(MAX_ENTITIES);
    for g in &mut scene.groups {
        g.member_ids.retain(|m| known.contains(m.as_str()));
        g.name = g
            .name
            .chars()
            .filter(|ch| !ch.is_control())
            .take(60)
            .collect();
        g.sanitize();
    }
    scene.groups.retain(|g| !g.member_ids.is_empty());
    // A follower whose leader is not in the file follows nobody: the id
    // was someone on the sender's screen, and here it may be anyone.
    let ids: std::collections::BTreeSet<String> =
        scene.characters.iter().map(|c| c.id.clone()).collect();
    for c in &mut scene.characters {
        let other = match &mut c.behavior {
            crate::behavior::Behavior::FollowCharacter { target, .. } => target,
            // A partner in tag likewise (`crate::tag`).
            crate::behavior::Behavior::PlayTag { partner, .. } => partner,
            _ => continue,
        };
        if !ids.contains(other.as_str()) {
            other.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    /// Two characters at ±2e38: their span overflowed to infinity, and
    /// `inf × 0` put both at NaN (BUG-007). They are fitted in, in order.
    #[test]
    fn places_far_apart_are_fitted_in_not_lost() {
        let fitted = super::fit_axis(&[-2.0e38, 2.0e38, 0.0], 100.0, 0.0, 1920.0);
        assert!(
            fitted
                .iter()
                .all(|p| p.is_finite() && (0.0..=1820.0).contains(p)),
            "{fitted:?}"
        );
        assert!(fitted[0] < fitted[2] && fitted[2] < fitted[1], "{fitted:?}");
    }

    use super::*;
    use crate::config::CharacterConfig;

    fn tmp(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("anima-share-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    /// A share written over an older file that fails on its pictures
    /// leaves the older one as it was: it was truncated first (SEC-010).
    #[test]
    fn a_failed_share_leaves_the_file_it_would_replace() {
        let dir = tmp("failed_share");
        let file = dir.join("old.animascene");
        std::fs::write(&file, b"last week's").unwrap();
        let files = vec![("assets/0/a.png".to_string(), dir.join("gone.png"))];
        assert!(write_zip(&file, b"manifest", None, &files).is_err());
        assert_eq!(std::fs::read(&file).unwrap(), b"last week's");
    }

    /// What a set of pictures adds up to is checked before anything is
    /// written: past the cap, or one not a picture file, is refused.
    #[test]
    fn pictures_are_measured_before_the_file_is_opened() {
        let dir = tmp("fit");
        std::fs::write(dir.join("a.png"), [0u8; 100]).unwrap();
        let ok = vec![("a".to_string(), dir.join("a.png"))];
        assert!(files_fit(&ok, 10, 200, "error-share-too-big").is_ok());
        assert!(files_fit(&ok, 150, 200, "error-share-too-big").is_err());
        let gone = vec![("b".to_string(), dir.join("b.png"))];
        assert!(files_fit(&gone, 0, 200, "error-share-too-big").is_err());
    }

    /// The demo scene: a sequence (the cat), still pictures, all shipped.
    fn demo() -> SavedScene {
        let config = AppConfig::default();
        SavedScene {
            name: "Demo".into(),
            characters: config.characters.clone(),
            groups: Vec::new(),
        }
    }

    #[test]
    fn a_scene_goes_out_and_comes_back() {
        let dir = tmp("round");
        let mut saved = demo();
        saved.characters[0].behavior = crate::behavior::Behavior::Script {
            path: "hello.rhai".into(),
            params: Default::default(),
        };
        saved.characters[1].monitor = Some("HDMI-A-1".into());
        saved.characters[1].talk.sound = "cats/meow.ogg".into();
        let file = dir.join("demo.animascene");
        let exported = export(&saved, None, &file).unwrap();
        assert_eq!(exported.characters, saved.characters.len());
        assert_eq!(exported.scripts_left_out, 1);
        assert!(is_scene_file(&file));

        let into = dir.join("unpacked");
        let back = import(&file, &into).unwrap().scene;
        assert_eq!(back.name, "Demo");
        assert_eq!(back.characters.len(), saved.characters.len());
        for (b, s) in back.characters.iter().zip(&saved.characters) {
            assert_eq!((b.id.as_str(), b.x, b.y), (s.id.as_str(), s.x, s.y));
            assert!(
                Path::new(&b.asset_path).starts_with(&into),
                "{}",
                b.asset_path
            );
            assert!(Path::new(&b.asset_path).exists());
            assert!(b.monitor.is_none());
        }
        assert_eq!(back.characters[0].behavior, crate::behavior::Behavior::Idle);
        assert!(back.characters[1].talk.sound.is_empty(), "no sounds travel");
        // And the pictures load, not the stand-in for a broken one.
        let mut scene = crate::scene::Scene::from_config(&AppConfig::default());
        scene.entities.clear();
        for c in &back.characters {
            scene.append_character_config(c).unwrap();
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A sequence's own walk/, fall/ and drag/ — the built-in characters'
    /// (1.5) — travel as states of their own and come back with frames;
    /// the scene as saved is left as it was.
    #[test]
    fn a_folders_own_states_travel_with_it() {
        use crate::animation::StateId;
        let dir = tmp("states");
        let saved = demo();
        let file = dir.join("s.animascene");
        export(&saved, None, &file).unwrap();
        let into = dir.join("in");
        let back = import(&file, &into).unwrap().scene;
        for c in &back.characters {
            for state in [StateId::Walk, StateId::Fall, StateId::Drag, StateId::Sleep] {
                let s = c
                    .animations
                    .get(&state)
                    .unwrap_or_else(|| panic!("{} came back without {state:?}", c.id));
                let at = Path::new(&s.asset_path);
                assert!(at.starts_with(&into) && has_frames(at), "{}", s.asset_path);
            }
        }
        assert!(saved.characters.iter().all(|c| c.animations.is_empty()));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A folder whose frames are named `.PNG` loads (BUG-016), so it
    /// goes out with them too: the share took `.png` alone and refused
    /// it as empty.
    #[test]
    fn frames_named_in_capitals_go_out() {
        let dir = tmp("capitals");
        let frames = dir.join("frames");
        std::fs::create_dir_all(&frames).unwrap();
        image::RgbaImage::from_pixel(2, 2, image::Rgba([9, 8, 7, 255]))
            .save_with_format(frames.join("FRAME_001.PNG"), image::ImageFormat::Png)
            .unwrap();
        let mut saved = demo();
        saved.characters.truncate(1);
        saved.characters[0].asset_type = AssetType::PngSequence;
        saved.characters[0].asset_path = frames.to_string_lossy().into_owned();
        let file = dir.join("s.animascene");
        export(&saved, None, &file).expect("goes out");
        let back = import(&file, &dir.join("in")).unwrap().scene;
        assert!(has_frames(Path::new(&back.characters[0].asset_path)));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A link where the pictures' folder goes is not a folder of ours: the
    /// import is refused, nothing is written where it points, and the link
    /// is left as it was.
    #[cfg(unix)]
    #[test]
    fn a_link_where_the_folder_goes_is_not_written_through() {
        let dir = tmp("link_into");
        let file = dir.join("s.animascene");
        export(&demo(), None, &file).unwrap();
        let elsewhere = dir.join("elsewhere");
        std::fs::create_dir_all(&elsewhere).unwrap();
        let into = dir.join("in");
        std::os::unix::fs::symlink(&elsewhere, &into).unwrap();
        assert!(import(&file, &into).is_err());
        assert_eq!(std::fs::read_dir(&elsewhere).unwrap().count(), 0);
        assert!(std::fs::symlink_metadata(&into)
            .unwrap()
            .file_type()
            .is_symlink());
        // A link to nowhere: the same.
        let nowhere = dir.join("nowhere");
        std::fs::remove_file(&into).unwrap();
        std::os::unix::fs::symlink(&nowhere, &into).unwrap();
        assert!(import(&file, &into).is_err());
        assert!(!nowhere.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_folder_already_there_is_not_written_into() {
        let dir = tmp("taken");
        let file = dir.join("s.animascene");
        export(&demo(), None, &file).unwrap();
        let into = dir.join("taken");
        std::fs::create_dir_all(&into).unwrap();
        assert!(import(&file, &into).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_arrangement_that_fits_stays_put() {
        assert_eq!(fit_axis(&[100.0, 500.0], 50.0, 0.0, 1920.0), [100.0, 500.0]);
    }

    #[test]
    fn one_off_the_edge_moves_in_as_a_block() {
        // Laid out on a second monitor that is not there.
        assert_eq!(
            fit_axis(&[2000.0, 2300.0], 100.0, 0.0, 1920.0),
            [1520.0, 1820.0]
        );
        assert_eq!(
            fit_axis(&[-300.0, -100.0], 100.0, 0.0, 1080.0),
            [0.0, 200.0]
        );
    }

    #[test]
    fn one_too_wide_is_squeezed_keeping_the_order() {
        let fitted = fit_axis(&[0.0, 1000.0, 3700.0], 140.0, 0.0, 1920.0);
        assert_eq!(fitted[0], 0.0);
        assert_eq!(
            fitted[2], 1780.0,
            "the last one's right edge on the screen's"
        );
        assert!(fitted[0] < fitted[1] && fitted[1] < fitted[2]);
    }

    #[test]
    fn only_plain_asset_names_are_taken() {
        for good in [
            "assets/0/asset.png",
            "assets/12/0003.png",
            "assets/1/asset.MP4",
        ] {
            assert!(is_asset_name(good), "{good}");
        }
        for bad in [
            "assets/../etc/passwd.png",
            "/assets/0/a.png",
            "assets/0/../../x.png",
            "assets/0/a.exe",
            "assets/0/sub/a.png",
            "assets/x/a.png",
            "assets/0/.hidden.png",
            "assets/0/a b.png",
            "assets\\0\\a.png",
            "scripts/0/a.rhai",
            "assets/0/",
        ] {
            assert!(!is_asset_name(bad), "{bad}");
        }
    }

    #[test]
    fn a_hand_made_file_is_tidied() {
        let dir = tmp("tidy");
        let mut saved = demo();
        saved.name = "\u{1b}[31m   ".into();
        let dup = saved.characters[0].clone();
        saved.characters.push(dup);
        saved.characters[0].scale = f32::NAN;
        saved.groups.push(crate::group::GroupConfig {
            id: "g".into(),
            name: "G".into(),
            member_ids: vec!["nobody".into()],
            offset_x: f32::INFINITY,
            offset_y: 0.0,
            scale: 1.0,
            visible: true,
        });
        let file = dir.join("t.animascene");
        export(&saved, None, &file).unwrap();
        let back = import(&file, &dir.join("in")).unwrap().scene;
        assert_eq!(back.name, "[31m");
        let ids: std::collections::BTreeSet<_> =
            back.characters.iter().map(|c| c.id.clone()).collect();
        assert_eq!(ids.len(), back.characters.len(), "ids made distinct");
        assert!(back.characters[0].scale.is_finite());
        assert!(back.groups.is_empty(), "a group of nobody goes");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_scene_s_picture_goes_along_and_a_bad_one_fails_the_import() {
        let dir = tmp("thumb");
        let picture = image::RgbaImage::from_pixel(
            crate::scene_thumb::WIDTH,
            crate::scene_thumb::HEIGHT,
            image::Rgba([10, 200, 30, 255]),
        );
        let png = crate::scene_thumb::encode(&picture).unwrap();
        let file = dir.join("t.animascene");
        export(&demo(), Some(&png), &file).unwrap();
        let back = import(&file, &dir.join("in")).unwrap();
        assert_eq!(back.thumbnail.as_ref(), Some(&picture));

        export(&demo(), None, &file).unwrap();
        assert!(import(&file, &dir.join("in2")).unwrap().thumbnail.is_none());

        let into = dir.join("in3");
        export(&demo(), Some(b"not a png"), &file).unwrap();
        assert!(import(&file, &into).is_err());
        assert!(!into.exists(), "nothing left behind");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The fuzz seeds are real files, so the fuzzer starts deep inside
    /// the reader rather than at its first check.
    #[test]
    fn the_fuzz_seeds_read() {
        let seeds = Path::new(env!("CARGO_MANIFEST_DIR")).join("fuzz/seeds/scene_file_read");
        for name in ["scene.zip", "character.zip", "backup.zip"] {
            let bytes = std::fs::read(seeds.join(name)).unwrap();
            let entries = zip::read(&bytes, MAX_ENTRIES).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert!(entries.len() >= 2, "{name}");
        }
        let scene = std::fs::read(seeds.join("scene.zip")).unwrap();
        let entries = zip::read(&scene, MAX_ENTRIES).unwrap();
        let manifest = entries.iter().find(|e| e.name == MANIFEST).unwrap();
        let parsed: Manifest = toml::from_str(std::str::from_utf8(manifest.data).unwrap()).unwrap();
        assert_eq!(parsed.scene.characters.len(), 1);
        assert!(zip::read(
            &std::fs::read(seeds.join("truncated.zip")).unwrap(),
            MAX_ENTRIES
        )
        .is_err());
    }

    #[test]
    fn one_character_goes_out_and_comes_in_as_a_character() {
        let dir = tmp("character");
        let mut cat = demo().characters[1].clone();
        cat.behavior = crate::behavior::Behavior::Script {
            path: "hello.rhai".into(),
            params: Default::default(),
        };
        cat.talk.sound = "meow.ogg".into();
        let file = dir.join("cat.animachar");
        let mut follower = cat.clone();
        follower.behavior = crate::behavior::Behavior::FollowCharacter {
            target: "ghost".into(),
            distance: 40.0,
            speed: 80.0,
        };
        let follows_file = dir.join("follower.animachar");
        export_character(&follower, &follows_file).unwrap();
        let back = import(&follows_file, &dir.join("in-f")).unwrap();
        assert!(
            matches!(&back.scene.characters[0].behavior,
                crate::behavior::Behavior::FollowCharacter { target, .. } if target.is_empty()),
            "a leader from elsewhere is nobody here"
        );
        let exported = export_character(&cat, &file).unwrap();
        assert_eq!((exported.characters, exported.scripts_left_out), (1, 1));
        assert!(is_scene_file(&file), "read the same way");
        let back = import(&file, &dir.join("in")).unwrap();
        assert!(back.character);
        assert_eq!(back.scene.characters.len(), 1);
        let c = &back.scene.characters[0];
        assert_eq!(c.behavior, crate::behavior::Behavior::Idle);
        assert!(c.talk.sound.is_empty());
        // A scene file says it is none.
        export(&demo(), None, &dir.join("s.animascene")).unwrap();
        assert!(
            !import(&dir.join("s.animascene"), &dir.join("in2"))
                .unwrap()
                .character
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A shared scene with a character a newer version made in it comes
    /// in without that one, and says so; it used to fail whole.
    #[test]
    fn a_newer_versions_character_is_left_out_of_an_import() {
        let dir = tmp("newer_char");
        let file = dir.join("s.animascene");
        export(&demo(), None, &file).unwrap();
        let bytes = std::fs::read(&file).unwrap();
        let entries = zip::read(&bytes, MAX_ENTRIES).unwrap();
        let mut w = zip::Writer::new(Vec::new());
        for entry in &entries {
            if entry.name == MANIFEST {
                let text = std::str::from_utf8(entry.data).unwrap();
                let text = format!(
                    "{text}\n[[scene.characters]]\nid = \"holo\"\nname = \"Holo\"\n\
                     asset_type = \"hologram\"\nasset_path = \"h.holo\"\nx = 0.0\ny = 0.0\n"
                );
                w.add(entry.name, text.as_bytes()).unwrap();
            } else {
                w.add(entry.name, entry.data).unwrap();
            }
        }
        std::fs::write(&file, w.finish().unwrap()).unwrap();
        let imported = import(&file, &dir.join("in")).unwrap();
        assert_eq!(imported.left_out, 1);
        assert_eq!(imported.scene.characters.len(), demo().characters.len());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_character_whose_picture_is_missing_fails_the_import() {
        let dir = tmp("missing");
        let manifest = toml::to_string_pretty(&Manifest {
            format: FORMAT,
            character: false,
            scene: SavedScene {
                name: "M".into(),
                characters: vec![CharacterConfig {
                    asset_path: "assets/0/asset.png".into(),
                    ..demo().characters[1].clone()
                }],
                groups: Vec::new(),
            },
        })
        .unwrap();
        let mut w = zip::Writer::new(Vec::new());
        w.add(MANIFEST, manifest.as_bytes()).unwrap();
        let file = dir.join("m.animascene");
        std::fs::write(&file, w.finish().unwrap()).unwrap();
        let into = dir.join("in");
        assert!(import(&file, &into).is_err());
        assert!(!into.exists(), "nothing left behind");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_newer_format_is_refused_with_a_reason() {
        let dir = tmp("newer");
        let text = "format = 99\n[scene]\nname = \"N\"\n";
        let mut w = zip::Writer::new(Vec::new());
        w.add(MANIFEST, text.as_bytes()).unwrap();
        let file = dir.join("n.animascene");
        std::fs::write(&file, w.finish().unwrap()).unwrap();
        let err = import(&file, &dir.join("in")).unwrap_err().to_string();
        assert!(err.contains("newer"), "{err}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
