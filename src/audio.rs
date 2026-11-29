//! One-shot sound playback with stereo panning by on-screen position.
//!
//! Behavior scripts call `play("meow.ogg")`; the sound is panned by where
//! the character is, so a mascot on the left of the desktop is heard on
//! the left. Files live under the asset library and resolve through the
//! same containment helper as sprites and scripts.
//!
//! WAV, OGG/Vorbis, FLAC, MP3 and **MP4** all decode. The last of those
//! means `play("mascot.mp4")` plays the audio track of a video the user
//! already dropped in as a sprite — symphonia handles both the container
//! and AAC, so there is no demuxing code here at all.
//!
//! # Everything here degrades to silence
//!
//! A missing audio device is normal, not exceptional — CI runners, most
//! VMs, and a machine with audio muted at the system level all have none.
//! Nothing here can fail: when the device cannot be opened, that is logged
//! once and the sound is skipped. An overlay that refused to start because
//! it could not open ALSA would be a worse bug than silence.
//!
//! # The device is open only while there is sound
//!
//! `AudioHost::new` opens nothing. The device is opened by the first sound
//! and closed once nothing has played for `LINGER`. rodio cannot pause a
//! stream, so an open device plays silence without end, and a stream that
//! never stops keeps the sound server's sink awake: no power saving, and
//! on some hardware an audible hiss, from an app that may never make a
//! sound. The first sound after a quiet spell pays for the open.
//!
//! Only the *default* device is used. rodio's `open_default_sink` falls
//! back to every other output when the default fails, and on Linux those
//! are raw ALSA hardware: with the sound server out of reach, the overlay
//! opened a GPU's HDMI output directly, behind PipeWire's back, and held it
//! for as long as it ran. Silence is the better failure.
//!
//! # Feature gate
//!
//! The module is always compiled; only the parts that touch `rodio` are
//! behind `feature = "audio"`. Keeping the type present unconditionally
//! means no caller's signature changes with the feature — a build without
//! audio gets a host whose `play` is a no-op, which is the same thing a
//! machine without a sound card gets anyway.
//!
//! # Why the caps exist
//!
//! A script runs sixty times a second and can call `play` on every one of
//! them. Without limits that is an unbounded decode, an unbounded mixer
//! queue, and a genuinely unpleasant noise. The per-sound cooldown and the
//! voice cap below are what make the feature safe to hand to a script.

#[cfg(feature = "audio")]
use std::collections::BTreeMap;
#[cfg(feature = "audio")]
use std::time::{Duration, Instant};

/// Largest sound file accepted. Mascot noises are short; this is the same
/// bound-the-read discipline every other loader here follows.
#[cfg(feature = "audio")]
const MAX_SOUND_BYTES: u64 = 4 * 1024 * 1024;
/// Cap on the *decoded* size of one sound.
///
/// `MAX_SOUND_BYTES` bounds the file, which bounds nothing useful: audio
/// codecs compress, and silence compresses enormously. A 23 KB FLAC
/// decodes to 38 MB of `f32` — a ratio of about 1600:1 — so the file cap
/// alone allowed a multi-gigabyte allocation from a file that passed
/// every check. The decode is stopped at this many samples instead of
/// being run to completion and measured afterwards.
#[cfg(feature = "audio")]
const MAX_DECODED_SOUND_BYTES: usize = 8 * 1024 * 1024;
#[cfg(feature = "audio")]
const MAX_SOUND_SAMPLES: usize = MAX_DECODED_SOUND_BYTES / std::mem::size_of::<f32>();
/// Cap on decoded audio held in memory across all cached sounds.
#[cfg(feature = "audio")]
const MAX_CACHED_BYTES: usize = 32 * 1024 * 1024;
/// One sound must always fit in the cache on its own, or the eviction
/// below would clear everything and still overshoot the budget.
#[cfg(feature = "audio")]
const _: () = assert!(MAX_DECODED_SOUND_BYTES <= MAX_CACHED_BYTES);
/// Minimum gap between two plays of the same sound by the same entity.
///
/// A script calling `play` unconditionally each frame is the expected
/// mistake, not an exotic one. 150 ms still allows deliberate rapid
/// effects while making a per-frame call sound like one deliberate sound.
#[cfg(feature = "audio")]
const RETRIGGER_COOLDOWN: Duration = Duration::from_millis(150);
/// Sounds allowed to start within one tick, across the whole scene.
#[cfg(feature = "audio")]
const MAX_VOICES_PER_TICK: usize = 8;
/// Names looked up for the first time within one tick, found or not.
///
/// Only a failure used to cost nothing: a script naming a new missing
/// sound on every call had each one looked up, logged and reported, 50
/// in a tick from one script and up to 256 from a full scene (SEC-006).
/// A name already looked up costs nothing here, so a scene of characters
/// each playing its own footstep every frame is not held back.
#[cfg(feature = "audio")]
const MAX_ATTEMPTS_PER_TICK: usize = 16;
/// Names and files kept as unplayable, together. Past it a new failure
/// is neither kept nor reported — it is looked up again, within the
/// tick's attempts, and fails again.
#[cfg(feature = "audio")]
const MAX_FAILED: usize = 256;
/// Spellings remembered with the file they name (`a.wav`, `./a.wav`).
/// Cleared when full: a forgotten one is only looked up again.
#[cfg(feature = "audio")]
const MAX_ALIASES: usize = 256;
/// Sounds playing at once, across the scene. The per-tick cap bounds
/// how many start; this bounds what the mixer holds, each voice keeping
/// its decoded sound alive even after the cache has let it go.
#[cfg(feature = "audio")]
const MAX_ACTIVE_VOICES: usize = 16;
/// Slowest sound accepted. With the decode cap it bounds how long one
/// sound can hold a voice: about four and a half minutes of mono at
/// 8 kHz, where a 1 Hz file of the same size would have held one for
/// weeks.
#[cfg(feature = "audio")]
const MIN_SAMPLE_RATE: u32 = 8_000;
/// How long the device stays open after the last sound has finished.
///
/// Long enough that a script chirping every few seconds does not reopen
/// the device for each chirp; short enough that the sound server gets its
/// sink back soon after the scene goes quiet.
#[cfg(feature = "audio")]
const LINGER: Duration = Duration::from_secs(30);
/// How long after a failed open the next sound tries again — so a sound
/// server started, or restarted, after the overlay is picked up within
/// seconds, without a script that plays every frame retrying sixty times
/// a second.
#[cfg(feature = "audio")]
const RETRY_AFTER: Duration = Duration::from_secs(10);
/// How long an open stream may take nothing from the mixer before it is
/// taken for dead — see [`Pulse`].
#[cfg(feature = "audio")]
const STALLED_AFTER: Duration = Duration::from_secs(2);

/// A decoded sound, kept ready to play again without touching the disk.
#[cfg(feature = "audio")]
struct Cached {
    samples: Vec<f32>,
    // rodio models these as non-zero, which is worth keeping rather than
    // unwrapping into plain integers and re-validating later.
    channels: rodio::ChannelCount,
    sample_rate: rodio::SampleRate,
}

#[cfg(feature = "audio")]
impl Cached {
    fn bytes(&self) -> usize {
        self.samples.len() * std::mem::size_of::<f32>()
    }

    fn duration(&self) -> Duration {
        // Both are `NonZero` in rodio 0.22, which is exactly why `Cached`
        // keeps them in that form rather than as plain integers — no
        // zero-guard is needed here.
        let frames = self.samples.len() / self.channels.get() as usize;
        Duration::from_secs_f64(frames as f64 / f64::from(self.sample_rate.get()))
    }
}

/// A `rodio::Source` that reads a cached sound **in place**.
///
/// `SamplesBuffer` owns its `Vec<f32>`, so handing one to the mixer meant
/// copying the whole decoded sound on every play. The per-tick voice cap
/// limits how many sounds *start*, not how many are still running, so a
/// script triggering the cap every frame kept stacking full-size copies
/// of the same buffer for as long as each took to finish. Sharing the
/// `Arc` makes a play cost a refcount bump instead.
#[cfg(feature = "audio")]
struct SharedSamples {
    sound: std::sync::Arc<Cached>,
    pos: usize,
    /// The host's gain, read on every sample, so the volume slider and
    /// mute act on a sound already playing ([`AudioHost::set_level`]).
    gain: std::sync::Arc<std::sync::atomic::AtomicU32>,
    /// The host's count of voices playing, which this one is part of
    /// until the mixer drops it — finished, or with the device.
    live: std::sync::Arc<std::sync::atomic::AtomicUsize>,
}

#[cfg(feature = "audio")]
impl SharedSamples {
    fn new(
        sound: std::sync::Arc<Cached>,
        gain: std::sync::Arc<std::sync::atomic::AtomicU32>,
        live: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    ) -> Self {
        live.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        Self {
            sound,
            pos: 0,
            gain,
            live,
        }
    }
}

#[cfg(feature = "audio")]
impl Drop for SharedSamples {
    fn drop(&mut self) {
        self.live.fetch_sub(1, std::sync::atomic::Ordering::Relaxed);
    }
}

#[cfg(feature = "audio")]
impl Iterator for SharedSamples {
    type Item = rodio::Sample;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        let s = self.sound.samples.get(self.pos).copied();
        if s.is_some() {
            self.pos += 1;
        }
        let gain = f32::from_bits(self.gain.load(std::sync::atomic::Ordering::Relaxed));
        s.map(|s| s * gain)
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        let left = self.sound.samples.len().saturating_sub(self.pos);
        (left, Some(left))
    }
}

#[cfg(feature = "audio")]
impl rodio::Source for SharedSamples {
    // Mirrors `rodio::buffer::SamplesBuffer`: the *total* span, with
    // `Some(0)` once exhausted, rather than the remaining count.
    #[inline]
    fn current_span_len(&self) -> Option<usize> {
        if self.pos >= self.sound.samples.len() {
            Some(0)
        } else {
            Some(self.sound.samples.len())
        }
    }

    #[inline]
    fn channels(&self) -> rodio::ChannelCount {
        self.sound.channels
    }

    #[inline]
    fn sample_rate(&self) -> rodio::SampleRate {
        self.sound.sample_rate
    }

    #[inline]
    fn total_duration(&self) -> Option<Duration> {
        Some(self.sound.duration())
    }
}

/// A silent source that never ends, put in the mixer when the device opens
/// to count what the device takes from it.
///
/// A stream whose sound server went away — PipeWire restarted, say — stops
/// asking for samples without a word: cpal reports no error, and every
/// sound after it played into nothing until the scene had been quiet for
/// [`LINGER`], which a script that plays often never is. Seen in the test
/// rig with a private PipeWire stopped and started again. With the count
/// standing still ([`Liveness`]), the host closes the stream, and the next
/// sound opens whatever device there is by then.
#[cfg(feature = "audio")]
struct Pulse {
    /// Bumped once every [`Pulse::EVERY`] samples taken.
    taken: std::sync::Arc<std::sync::atomic::AtomicU64>,
    channels: rodio::ChannelCount,
    sample_rate: rodio::SampleRate,
    n: u32,
}

#[cfg(feature = "audio")]
impl Pulse {
    const EVERY: u32 = 1024;
}

#[cfg(feature = "audio")]
impl Iterator for Pulse {
    type Item = rodio::Sample;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        self.n += 1;
        if self.n >= Self::EVERY {
            self.n = 0;
            self.taken
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
        Some(0.0)
    }
}

#[cfg(feature = "audio")]
impl rodio::Source for Pulse {
    #[inline]
    fn current_span_len(&self) -> Option<usize> {
        None
    }

    #[inline]
    fn channels(&self) -> rodio::ChannelCount {
        self.channels
    }

    #[inline]
    fn sample_rate(&self) -> rodio::SampleRate {
        self.sample_rate
    }

    #[inline]
    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

/// Why an open stream is closed.
#[cfg(feature = "audio")]
enum Closing {
    Failed,
    Stalled,
    Quiet,
}

/// Whether a [`Pulse`]'s count has stood still for [`STALLED_AFTER`].
#[cfg(feature = "audio")]
#[derive(Debug)]
struct Liveness {
    seen: u64,
    since: Instant,
}

#[cfg(feature = "audio")]
impl Liveness {
    fn new(now: Instant) -> Self {
        Self {
            seen: 0,
            since: now,
        }
    }

    /// `taken` is the pulse's count at `now`.
    fn stalled(&mut self, taken: u64, now: Instant) -> bool {
        if taken != self.seen {
            self.seen = taken;
            self.since = now;
            return false;
        }
        now.duration_since(self.since) >= STALLED_AFTER
    }
}

/// The output device's state. See "The device is open only while there
/// is sound" in the module docs.
#[cfg(feature = "audio")]
enum Output {
    /// Nothing open: no sound has played yet, or the scene went quiet.
    Closed,
    Open {
        sink: rodio::MixerDeviceSink,
        /// When the last sound still playing ends, plus [`LINGER`].
        close_at: Instant,
        /// Set from the audio thread when the stream fails — the device
        /// was unplugged, the sound server went away.
        failed: std::sync::Arc<std::sync::atomic::AtomicBool>,
        /// The [`Pulse`]'s count, and whether it still moves: a stream
        /// can also die without failing.
        taken: std::sync::Arc<std::sync::atomic::AtomicU64>,
        liveness: Liveness,
    },
    /// The last open failed; sounds are skipped until `retry_at`.
    Unavailable { retry_at: Instant },
}

/// Whether the user muted the sounds (`sounds_muted`), as the loops last
/// set it — for the tray and the palette, which say which way a click
/// goes without the config at hand. Not bedtime's quiet: that is no
/// mute to take back.
static MUTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Whether the sounds are muted now (`sounds_muted`).
pub fn muted() -> bool {
    MUTED.load(std::sync::atomic::Ordering::Relaxed)
}

/// The gain for a volume from 0 to 1: its square, nearer how loudness is
/// heard than the volume itself — half way down is about 12 dB quieter,
/// not 6.
pub fn gain_for(volume: f32) -> f32 {
    let v = if volume.is_finite() {
        volume.clamp(0.0, 1.0)
    } else {
        1.0
    };
    v * v
}

/// Owns the output device and the decoded-sound cache.
pub struct AudioHost {
    /// The gain every playing sound reads ([`AudioHost::set_level`]), as
    /// `f32` bits.
    #[cfg(feature = "audio")]
    gain: std::sync::Arc<std::sync::atomic::AtomicU32>,
    /// Muted, at no volume, or quiet for bedtime: nothing new plays.
    silent: bool,
    /// Absent entirely on a build without the `audio` feature, where every
    /// play is a no-op.
    #[cfg(feature = "audio")]
    output: Output,
    /// Whether the device's settings and a failure to open have been
    /// logged — each once per process, not on every reopen.
    #[cfg(feature = "audio")]
    logged_open: bool,
    #[cfg(feature = "audio")]
    logged_unavailable: bool,
    /// Whether a stream found dead ([`Liveness`]) has been logged.
    #[cfg(feature = "audio")]
    logged_stalled: bool,
    /// Decoded sounds by the file they came from, so every spelling of a
    /// name shares one entry.
    #[cfg(feature = "audio")]
    cache: BTreeMap<std::path::PathBuf, std::sync::Arc<Cached>>,
    #[cfg(feature = "audio")]
    cached_bytes: usize,
    /// Last time each (entity, file) pair was triggered, for the
    /// retrigger cooldown; pruned once a pair is past it.
    #[cfg(feature = "audio")]
    last_played: BTreeMap<(String, std::path::PathBuf), Instant>,
    /// Each name played, with the file in the library it resolved to,
    /// under `aliases_root` — see [`AudioHost::file_for`].
    #[cfg(feature = "audio")]
    aliases: BTreeMap<String, std::path::PathBuf>,
    #[cfg(feature = "audio")]
    aliases_root: Option<std::path::PathBuf>,
    /// Names that named no sound in the library, and files that did not
    /// decode, so a broken script is reported once rather than sixty
    /// times a second — same reasoning as `ScriptHost::note_failure`.
    /// [`MAX_FAILED`] between them.
    #[cfg(feature = "audio")]
    failed: std::collections::BTreeSet<String>,
    #[cfg(feature = "audio")]
    broken: std::collections::BTreeSet<std::path::PathBuf>,
    #[cfg(feature = "audio")]
    logged_too_many_failed: bool,
    unreported: Vec<(String, String)>,
    #[cfg(feature = "audio")]
    voices_this_tick: usize,
    #[cfg(feature = "audio")]
    attempts_this_tick: usize,
    /// Voices in the mixer right now ([`MAX_ACTIVE_VOICES`]).
    #[cfg(feature = "audio")]
    live_voices: std::sync::Arc<std::sync::atomic::AtomicUsize>,
}

impl std::fmt::Debug for AudioHost {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AudioHost")
            .field("open", &self.is_open())
            .finish()
    }
}

impl Default for AudioHost {
    fn default() -> Self {
        Self::new()
    }
}

impl AudioHost {
    /// A host with nothing open yet: the device waits for the first sound.
    pub fn new() -> Self {
        Self {
            #[cfg(feature = "audio")]
            gain: std::sync::Arc::new(std::sync::atomic::AtomicU32::new(1.0f32.to_bits())),
            silent: false,
            #[cfg(feature = "audio")]
            output: Output::Closed,
            #[cfg(feature = "audio")]
            logged_open: false,
            #[cfg(feature = "audio")]
            logged_unavailable: false,
            #[cfg(feature = "audio")]
            logged_stalled: false,
            #[cfg(feature = "audio")]
            cache: BTreeMap::new(),
            #[cfg(feature = "audio")]
            cached_bytes: 0,
            #[cfg(feature = "audio")]
            last_played: BTreeMap::new(),
            #[cfg(feature = "audio")]
            aliases: BTreeMap::new(),
            #[cfg(feature = "audio")]
            aliases_root: None,
            #[cfg(feature = "audio")]
            failed: std::collections::BTreeSet::new(),
            #[cfg(feature = "audio")]
            broken: std::collections::BTreeSet::new(),
            #[cfg(feature = "audio")]
            logged_too_many_failed: false,
            unreported: Vec::new(),
            #[cfg(feature = "audio")]
            voices_this_tick: 0,
            #[cfg(feature = "audio")]
            attempts_this_tick: 0,
            #[cfg(feature = "audio")]
            live_voices: std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        }
    }

    /// Whether the output device is open right now. It opens on the first
    /// sound and closes once the scene is quiet, so a fresh host says no —
    /// as does a build without the `audio` feature, always.
    pub fn is_open(&self) -> bool {
        #[cfg(feature = "audio")]
        {
            matches!(self.output, Output::Open { .. })
        }
        #[cfg(not(feature = "audio"))]
        {
            false
        }
    }

    /// Once per scene tick, paused or not: reset the voice and lookup
    /// budgets, forget cooldowns that have run out, and close the device
    /// once nothing has played for `LINGER`.
    pub fn begin_tick(&mut self) {
        #[cfg(feature = "audio")]
        {
            self.voices_this_tick = 0;
            self.attempts_this_tick = 0;
            let now = Instant::now();
            // At most a cooldown's worth of starts, so this stays small;
            // kept forever, it grew by every name a script made up.
            self.last_played
                .retain(|_, at| now.duration_since(*at) < RETRIGGER_COOLDOWN);
            // A failed stream is dropped too, not kept, and so is one that
            // stopped taking sound: the next sound then opens whatever the
            // default device is by then.
            let why = match &mut self.output {
                Output::Open {
                    close_at,
                    failed,
                    taken,
                    liveness,
                    ..
                } => {
                    use std::sync::atomic::Ordering::Relaxed;
                    if failed.load(Relaxed) {
                        Some(Closing::Failed)
                    } else if liveness.stalled(taken.load(Relaxed), now) {
                        Some(Closing::Stalled)
                    } else if now >= *close_at {
                        Some(Closing::Quiet)
                    } else {
                        None
                    }
                }
                _ => None,
            };
            let Some(why) = why else {
                return;
            };
            self.output = Output::Closed;
            match why {
                Closing::Stalled if !self.logged_stalled => {
                    self.logged_stalled = true;
                    tracing::warn!(
                        "Audio output stopped taking sound (the sound server went away?); \
                         it is reopened for the next sound."
                    );
                }
                Closing::Stalled => tracing::debug!("Audio output closed: it stopped taking sound"),
                Closing::Failed => tracing::debug!("Audio output closed after a stream error"),
                Closing::Quiet => {
                    tracing::debug!("Audio output closed: nothing has played for a while")
                }
            }
        }
    }

    /// How loud from now on, and whether at all: the loops call it every
    /// tick with `sound_volume`, `sounds_muted`, and whether it is bedtime
    /// and that is to be quiet. Sounds already playing follow at once; a
    /// silent host plays nothing new and opens no device.
    pub fn set_level(&mut self, volume: f32, muted: bool, bedtime: bool) {
        MUTED.store(muted, std::sync::atomic::Ordering::Relaxed);
        let gain = if muted || bedtime {
            0.0
        } else {
            gain_for(volume)
        };
        self.silent = gain <= 0.0;
        #[cfg(feature = "audio")]
        self.gain
            .store(gain.to_bits(), std::sync::atomic::Ordering::Relaxed);
    }

    /// Drain load failures the user hasn't been told about yet.
    pub fn take_new_failures(&mut self) -> Vec<(String, String)> {
        std::mem::take(&mut self.unreported)
    }

    /// Play `rel` for `entity_id`, panned for a character whose centre sits
    /// at `centre_x` within `[min_x, max_x]`, at that character's `volume`
    /// (0 to 1, applied as [`gain_for`] under the global level).
    ///
    /// Silently does nothing when there is no device, when the same entity
    /// played the same file within the cooldown, when this tick's voice or
    /// lookup budget is spent, or when as many sounds as may are playing.
    /// Load failures are reported once.
    #[expect(clippy::too_many_arguments)]
    pub fn play(
        &mut self,
        root: &std::path::Path,
        rel: &str,
        entity_id: &str,
        centre_x: f32,
        min_x: f32,
        max_x: f32,
        volume: f32,
    ) {
        #[cfg(not(feature = "audio"))]
        {
            let _ = (root, rel, entity_id, centre_x, min_x, max_x, volume);
        }
        #[cfg(feature = "audio")]
        self.play_inner(root, rel, entity_id, centre_x, min_x, max_x, volume);
    }

    #[cfg(feature = "audio")]
    #[expect(clippy::too_many_arguments)]
    fn play_inner(
        &mut self,
        root: &std::path::Path,
        rel: &str,
        entity_id: &str,
        centre_x: f32,
        min_x: f32,
        max_x: f32,
        volume: f32,
    ) {
        let now = Instant::now();
        // Muted: nothing is decoded and no device is opened for it.
        if self.silent
            || rel.is_empty()
            || matches!(self.output, Output::Unavailable { retry_at } if now < retry_at)
        {
            return;
        }
        // A sound already known to be unloadable is not retried; the entry
        // clears only on a fresh host.
        if self.failed.contains(rel) {
            return;
        }
        if self.voices_this_tick >= MAX_VOICES_PER_TICK {
            return;
        }
        let Some(file) = self.file_for(root, rel) else {
            return;
        };
        if self.broken.contains(&file) {
            return;
        }

        let key = (entity_id.to_string(), file);
        if let Some(last) = self.last_played.get(&key) {
            if now.duration_since(*last) < RETRIGGER_COOLDOWN {
                return;
            }
        }
        let file = &key.1;
        if self.live_voices.load(std::sync::atomic::Ordering::Relaxed) >= MAX_ACTIVE_VOICES {
            return;
        }

        if !self.cache.contains_key(file) {
            // Looked up again by name rather than opened by the remembered
            // path, so the containment check is made as the file is opened.
            match load_sound(root, rel) {
                Ok(sound) => {
                    // Evicting on a byte budget rather than a count: one
                    // long sound can outweigh many short ones.
                    //
                    // The clear used to be followed by an unconditional
                    // insert, so a sound bigger than the whole budget was
                    // cached anyway and left `cached_bytes` over the cap
                    // for good. It cannot happen now — `load_sound`
                    // refuses anything past MAX_DECODED_SOUND_BYTES, and
                    // the const assert above pins that below the budget —
                    // so after a clear there is always room.
                    let bytes = sound.bytes();
                    if self.cached_bytes + bytes > MAX_CACHED_BYTES {
                        self.cache.clear();
                        self.cached_bytes = 0;
                    }
                    self.cached_bytes += bytes;
                    self.cache.insert(file.clone(), std::sync::Arc::new(sound));
                }
                Err(e) => {
                    let file = file.clone();
                    self.note_failure(rel, e, |host| host.broken.insert(file));
                    return;
                }
            }
        }

        let Some(sound) = self.cache.get(file).map(std::sync::Arc::clone) else {
            return;
        };
        // Opened only now, once there is a sound that decoded: a script
        // naming a broken file never touches the device.
        self.ensure_open(now);
        let Output::Open { sink, close_at, .. } = &mut self.output else {
            return;
        };

        let (left, right) = pan_gains(centre_x, min_x, max_x);
        // The character's own volume, under the global one (`gain`).
        let own = gain_for(volume);
        let (left, right) = (left * own, right * own);
        tracing::debug!(
            "sound {rel}: x {centre_x:.0} in [{min_x:.0}, {max_x:.0}], gains L {left:.2} R {right:.2}"
        );
        // Shares the decoded buffer rather than copying it — see
        // `SharedSamples`.
        *close_at = (*close_at).max(now + sound.duration() + LINGER);
        let buffer = SharedSamples::new(
            sound,
            std::sync::Arc::clone(&self.gain),
            std::sync::Arc::clone(&self.live_voices),
        );
        sink.mixer().add(panned(buffer, left, right));

        self.last_played.insert(key, now);
        self.voices_this_tick += 1;
    }

    /// The file in the library `rel` names, or `None` if it names none or
    /// this tick's lookups are spent.
    ///
    /// Keyed by the file, `a.wav` and `./a.wav` share a cache entry and a
    /// cooldown; keyed by the name, each spelling decoded the file again
    /// on the UI thread and started over the cooldown (SEC-006). A name
    /// is resolved once and remembered, so a sound played every frame
    /// costs no lookups and no attempts.
    #[cfg(feature = "audio")]
    fn file_for(&mut self, root: &std::path::Path, rel: &str) -> Option<std::path::PathBuf> {
        if self.aliases_root.as_deref() != Some(root) {
            self.aliases.clear();
            self.aliases_root = Some(root.to_path_buf());
        }
        if let Some(file) = self.aliases.get(rel) {
            return Some(file.clone());
        }
        if self.attempts_this_tick >= MAX_ATTEMPTS_PER_TICK {
            return None;
        }
        self.attempts_this_tick += 1;
        match crate::drop_validate::resolve_library_asset(root, std::path::Path::new(rel)) {
            Ok(file) => {
                if self.aliases.len() >= MAX_ALIASES {
                    self.aliases.clear();
                }
                self.aliases.insert(rel.to_string(), file.clone());
                Some(file)
            }
            Err(e) => {
                let name = rel.to_string();
                self.note_failure(rel, e, |host| host.failed.insert(name));
                None
            }
        }
    }

    /// Keep a failure with `keep`, then log and report it — unless
    /// [`MAX_FAILED`] are kept already, when it is dropped.
    #[cfg(feature = "audio")]
    fn note_failure(&mut self, rel: &str, e: String, keep: impl FnOnce(&mut Self) -> bool) {
        if self.failed.len() + self.broken.len() >= MAX_FAILED {
            if !self.logged_too_many_failed {
                self.logged_too_many_failed = true;
                tracing::warn!(
                    "{MAX_FAILED} sounds have failed to play; further failures are not reported"
                );
            }
            return;
        }
        if keep(self) {
            // The file name only, escaped: the name comes from a script.
            let name = crate::drop_validate::redact_path(std::path::Path::new(rel));
            tracing::warn!("sound {name}: {e}");
            self.unreported.push((rel.to_string(), e));
        }
    }
}

#[cfg(feature = "audio")]
impl AudioHost {
    /// Open the device unless it is open already, or failed too recently.
    fn ensure_open(&mut self, now: Instant) {
        match self.output {
            Output::Open { .. } => return,
            Output::Unavailable { retry_at } if now < retry_at => return,
            Output::Closed | Output::Unavailable { .. } => {}
        }
        let failed = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        match open_default_output(std::sync::Arc::clone(&failed)) {
            Ok(sink) => {
                let c = sink.config();
                let taken = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0));
                sink.mixer().add(Pulse {
                    taken: std::sync::Arc::clone(&taken),
                    channels: c.channel_count(),
                    sample_rate: c.sample_rate(),
                    n: 0,
                });
                if !self.logged_open {
                    self.logged_open = true;
                    tracing::info!(
                        "Audio output: {} channel(s) at {} Hz",
                        c.channel_count(),
                        c.sample_rate()
                    );
                } else {
                    tracing::debug!("Audio output reopened");
                }
                self.output = Output::Open {
                    sink,
                    close_at: now + LINGER,
                    failed,
                    taken,
                    liveness: Liveness::new(now),
                };
            }
            Err(e) => {
                if !self.logged_unavailable {
                    self.logged_unavailable = true;
                    // Info, not warn: having no audio device is an
                    // ordinary configuration, not a fault to draw
                    // attention to.
                    tracing::info!("No audio output device ({e}); sounds will be silent.");
                } else {
                    tracing::debug!("Audio output still unavailable ({e})");
                }
                self.output = Output::Unavailable {
                    retry_at: now + RETRY_AFTER,
                };
            }
        }
    }
}

/// The default output device, and only that — see the module docs for
/// why rodio's fallback to other devices is not used. `failed` is set if
/// the stream breaks later.
#[cfg(feature = "audio")]
fn open_default_output(
    failed: std::sync::Arc<std::sync::atomic::AtomicBool>,
) -> Result<rodio::MixerDeviceSink, rodio::DeviceSinkError> {
    // rodio's own error callback prints every error, and a stream whose
    // device is gone errors on every buffer — a hundred lines a second,
    // into a log that may be the journal. Here the first failure of a
    // stream is reported (once per process) and the host closes it.
    let on_error = move |e: rodio::cpal::StreamError| {
        static REPORTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        use std::sync::atomic::Ordering::Relaxed;
        if !failed.swap(true, Relaxed) && !REPORTED.swap(true, Relaxed) {
            tracing::warn!("Audio output failed ({e}); it is reopened for the next sound.");
        }
    };
    let mut sink = rodio::DeviceSinkBuilder::from_default_device()?
        .with_error_callback(on_error)
        .open_sink_or_fallback()?;
    // rodio prints "Dropping DeviceSink, audio playing through this sink
    // will stop" whenever the sink is dropped, to catch one dropped by
    // accident. Here every drop is deliberate — the scene went quiet, or
    // the app is quitting — and the message would be noise on the user's
    // terminal each time.
    sink.log_on_drop(false);
    Ok(sink)
}

/// `sound` as a stereo source at the given gains.
#[cfg(feature = "audio")]
fn panned(sound: SharedSamples, left: f32, right: f32) -> impl rodio::Source + Send + 'static {
    rodio::source::ChannelVolume::new(sound, vec![left, right])
}

/// Per-channel gains for a character centred at `centre_x`.
///
/// Equal-power rather than linear: a linear pan dips ~3 dB in the middle,
/// so a mascot walking across the desktop would sound quieter in the
/// centre of its own journey. Full hard-panning is also avoided — a sound
/// that vanishes entirely from one ear reads as a glitch, so each side
/// keeps a floor.
#[cfg(feature = "audio")]
fn pan_gains(centre_x: f32, min_x: f32, max_x: f32) -> (f32, f32) {
    /// Quietest either channel gets, as a fraction of full gain.
    const FLOOR: f32 = 0.15;

    let span = max_x - min_x;
    // A zero-width desktop is degenerate; centre it rather than divide.
    let t = if span.abs() < f32::EPSILON {
        0.5
    } else {
        ((centre_x - min_x) / span).clamp(0.0, 1.0)
    };

    let angle = t * std::f32::consts::FRAC_PI_2;
    let left = angle.cos();
    let right = angle.sin();
    (FLOOR + (1.0 - FLOOR) * left, FLOOR + (1.0 - FLOOR) * right)
}

/// Whether every FLAC metadata block in `bytes` holds what its fields say:
/// symphonia allocates a picture's media type, description and data, and
/// each Vorbis comment, at the length the file gives — up to 4 GiB each —
/// before it reads them. An 837-byte file asked for 3 GB: past what a small
/// machine has, or any with strict overcommit, and an allocation that
/// fails ends the process, isolated or not (TEST-001's fuzzing). Every
/// `fLaC` is looked at, as symphonia's probe finds one past other bytes.
#[cfg(feature = "audio")]
fn flac_metadata_checked(bytes: &[u8]) -> Result<(), String> {
    const PICTURE: u8 = 6;
    const VORBIS_COMMENT: u8 = 4;
    let refused = |what: &str| Err(format!("FLAC metadata says more than it holds ({what})"));
    let mut from = 0;
    while let Some(found) = bytes[from..].windows(4).position(|w| w == b"fLaC") {
        let mut at = from + found + 4;
        while let Some(header) = bytes.get(at..at + 4) {
            let kind = header[0] & 0x7F;
            let last = header[0] & 0x80 != 0;
            let len = u32::from_be_bytes([0, header[1], header[2], header[3]]) as usize;
            let start = at + 4;
            // Cut short where the file ends: what the reader has to read.
            let body = &bytes[start.min(bytes.len())..start.saturating_add(len).min(bytes.len())];
            let mut fields = Fields(body);
            let held = match kind {
                PICTURE => fields.picture(),
                VORBIS_COMMENT => fields.comments(),
                _ => true,
            };
            if !held {
                return refused(if kind == PICTURE {
                    "a picture"
                } else {
                    "a comment"
                });
            }
            if last {
                break;
            }
            at = start.saturating_add(len);
        }
        from += found + 1;
    }
    Ok(())
}

/// A metadata block's fields, read from the front.
#[cfg(feature = "audio")]
struct Fields<'a>(&'a [u8]);

#[cfg(feature = "audio")]
impl<'a> Fields<'a> {
    fn u32_with(&mut self, from: fn([u8; 4]) -> u32) -> Option<usize> {
        let (head, rest) = self.0.split_first_chunk::<4>()?;
        self.0 = rest;
        Some(from(*head) as usize)
    }

    /// Skip `len` bytes, if there are that many.
    fn skip(&mut self, len: usize) -> Option<()> {
        self.0 = self.0.get(len..)?;
        Some(())
    }

    /// The next `len` bytes, if there are that many.
    fn take(&mut self, len: usize) -> Option<&'a [u8]> {
        let taken = self.0.get(..len)?;
        self.0 = &self.0[len..];
        Some(taken)
    }

    /// A picture: type, media type, description, four sizes, data.
    fn picture(&mut self) -> bool {
        let mut read = || -> Option<()> {
            self.skip(4)?;
            let media = self.u32_with(u32::from_be_bytes)?;
            self.skip(media)?;
            let description = self.u32_with(u32::from_be_bytes)?;
            self.skip(description)?;
            self.skip(16)?;
            let data = self.u32_with(u32::from_be_bytes)?;
            self.skip(data)
        };
        read().is_some()
    }

    /// Vorbis comments, little-endian: a vendor string, then a count of
    /// comments, each a length and its bytes — a picture among them
    /// holding what it says (`embedded_picture_fits`).
    fn comments(&mut self) -> bool {
        let mut read = || -> Option<()> {
            let vendor = self.u32_with(u32::from_le_bytes)?;
            self.skip(vendor)?;
            let count = self.u32_with(u32::from_le_bytes)?;
            for _ in 0..count {
                let len = self.u32_with(u32::from_le_bytes)?;
                embedded_picture_fits(self.take(len)?).then_some(())?;
            }
            Some(())
        };
        read().is_some()
    }

    /// Vorbis comments whose lengths, each one allocated at, fit in what
    /// follows them, and whose pictures hold what they say. Running out
    /// anywhere else does no harm: what reads it fails there, having
    /// allocated nothing (an Ogg stream then skips the packet, plays on).
    fn comments_fit(&mut self) -> bool {
        // `None`: ran out where nothing is allocated.
        let mut fits = || -> Option<bool> {
            let vendor = self.u32_with(u32::from_le_bytes)?;
            self.skip(vendor)?;
            let count = self.u32_with(u32::from_le_bytes)?;
            for _ in 0..count {
                let len = self.u32_with(u32::from_le_bytes)?;
                match self.take(len) {
                    Some(comment) if embedded_picture_fits(comment) => {}
                    _ => return Some(false),
                }
            }
            Some(true)
        };
        fits().unwrap_or(true)
    }

    /// A picture whose media type, description and data, each allocated
    /// at the length it gives, fit in what follows them.
    fn picture_fits(&mut self) -> bool {
        let mut fits = || -> Option<bool> {
            self.skip(4)?;
            // The media type, then the description.
            for _ in 0..2 {
                if !self.allocated_fits(u32::from_be_bytes)? {
                    return Some(false);
                }
            }
            self.skip(16)?;
            self.allocated_fits(u32::from_be_bytes)
        };
        fits().unwrap_or(true)
    }

    /// A length and what it says follows: whether that much does (and is
    /// skipped); `None` when the length itself is cut short.
    fn allocated_fits(&mut self, from: fn([u8; 4]) -> u32) -> Option<bool> {
        let len = self.u32_with(from)?;
        Some(self.skip(len).is_some())
    }

    /// ID3v2 frames as symphonia reads them, after the tag header: past an
    /// extended header, each with an id of capitals and digits — anything
    /// else is the padding — and a size no larger than what follows it.
    fn id3_frames_fit(&mut self, major: u8, flags: u8) -> bool {
        // An extended header symphonia cannot read fails the tag there.
        if major >= 3 && flags & 0x40 != 0 && self.id3_extended(major).is_none() {
            return true;
        }
        let (id_len, header_len) = if major == 2 { (3, 6) } else { (4, 10) };
        loop {
            let Some(header) = self.0.get(..header_len) else {
                return true;
            };
            let id = &header[..id_len];
            if !id
                .iter()
                .all(|b| b.is_ascii_digit() || b.is_ascii_uppercase())
            {
                return true;
            }
            let size = match major {
                2 => u32::from_be_bytes([0, header[3], header[4], header[5]]),
                3 => u32::from_be_bytes([header[4], header[5], header[6], header[7]]),
                _ => syncsafe([header[4], header[5], header[6], header[7]]),
            };
            self.0 = &self.0[header_len..];
            if self.skip(size as usize).is_none() {
                return false;
            }
        }
    }

    /// Past an ID3v2.3 or v2.4 extended header, read as symphonia reads
    /// it; `None` where symphonia's read fails.
    fn id3_extended(&mut self, major: u8) -> Option<()> {
        if major == 3 {
            let size = self.u32_with(u32::from_be_bytes)?;
            let (flags, rest) = self.0.split_first_chunk::<2>()?;
            self.0 = rest;
            let crc = u16::from_be_bytes(*flags) & 0x8000 != 0;
            self.skip(4)?;
            match size {
                6 => {}
                10 if crc => self.skip(4)?,
                10 => {}
                _ => return None,
            }
            return Some(());
        }
        self.skip(4)?;
        let (&[count, flags], rest) = self.0.split_first_chunk::<2>()?;
        self.0 = rest;
        if count != 1 {
            return None;
        }
        // Is an update, a CRC, restrictions: each a length byte, as
        // symphonia wants it, and what follows it.
        for (bit, len, data) in [(0x40, 1, 0), (0x20, 5, 5), (0x10, 1, 1)] {
            if flags & bit != 0 {
                let (&[said], rest) = self.0.split_first_chunk::<1>()?;
                self.0 = rest;
                if said != len {
                    return None;
                }
                self.skip(data)?;
            }
        }
        Some(())
    }
}

/// Whether a Vorbis comment holding a picture — `METADATA_BLOCK_PICTURE=`
/// and a FLAC picture block in base64 — holds what the block's fields say:
/// symphonia decodes it and reads it as a picture block, allocating as one
/// (`Fields::picture_fits`); a 4 KB Vorbis file whose comment was honest
/// asked for 4 GiB that way. Read as symphonia reads it: the bytes as
/// UTF-8, lossily, the key up to the first `=`, in any case. Any other
/// comment holds no picture.
#[cfg(feature = "audio")]
fn embedded_picture_fits(comment: &[u8]) -> bool {
    let text = String::from_utf8_lossy(comment);
    let Some((key, value)) = text.split_once('=') else {
        return true;
    };
    if key.to_lowercase() != "metadata_block_picture" {
        return true;
    }
    base64_decoded(value).is_none_or(|block| Fields(&block).picture_fits())
}

/// RFC 4648 base64 as symphonia decodes a picture comment: the padding at
/// the end trimmed, groups of four symbols, a last group of two or three.
/// A symbol outside the alphabet, or a last group of one, and it is none.
#[cfg(feature = "audio")]
fn base64_decoded(encoded: &str) -> Option<Vec<u8>> {
    let value = |symbol: u8| match symbol {
        b'A'..=b'Z' => Some(symbol - b'A'),
        b'a'..=b'z' => Some(symbol - b'a' + 26),
        b'0'..=b'9' => Some(symbol - b'0' + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    };
    let symbols = encoded.trim_end_matches('=').as_bytes();
    let mut decoded = Vec::with_capacity(symbols.len() / 4 * 3 + 2);
    for group in symbols.chunks(4) {
        let mut v = [0u8; 4];
        for (slot, &symbol) in v.iter_mut().zip(group) {
            *slot = value(symbol)?;
        }
        let bytes = [
            (v[0] << 2) | (v[1] >> 4),
            ((v[1] & 0x0F) << 4) | (v[2] >> 2),
            ((v[2] & 0x03) << 6) | v[3],
        ];
        match group.len() {
            1 => return None,
            n => decoded.extend_from_slice(&bytes[..n - 1]),
        }
    }
    Some(decoded)
}

/// Whether every ID3v2 frame in `bytes` fits in what is left of its tag:
/// symphonia allocates a frame at the size it says — up to 4 GiB in v2.3 —
/// before it reads it, and an 82-byte MP3 asked for 4 GiB, as the FLAC
/// picture above did. A frame larger than its tag fails symphonia's read
/// and the whole decode anyway, so nothing that loaded is refused. Every
/// `ID3` is looked at, as the probe reads a tag wherever it finds one, and
/// its frames are walked as symphonia walks them.
#[cfg(feature = "audio")]
fn id3_frames_checked(bytes: &[u8]) -> Result<(), String> {
    let mut from = 0;
    while let Some(found) = bytes[from..].windows(3).position(|w| w == b"ID3") {
        let at = from + found;
        from = at + 1;
        let Some(&[major, minor, flags, a, b, c, d]) = bytes.get(at + 3..at + 10) else {
            break;
        };
        // What symphonia refuses before it reads a frame.
        if !(2..=4).contains(&major) || minor == 0xFF || (major == 2 && flags & 0x40 != 0) {
            continue;
        }
        let size = syncsafe([a, b, c, d]) as usize;
        let start = at + 10;
        // Cut short where the file ends: what the reader has to read.
        let raw = &bytes[start.min(bytes.len())..start.saturating_add(size).min(bytes.len())];
        // Before v2.4 an unsynchronised tag is read with each 0x00 after
        // a 0xFF dropped (symphonia's `UnsyncStream`).
        let tag: std::borrow::Cow<'_, [u8]> = if flags & 0x80 != 0 && major < 4 {
            let mut kept = Vec::with_capacity(raw.len());
            let mut last = 0;
            for &byte in raw {
                if !(last == 0xFF && byte == 0) {
                    kept.push(byte);
                }
                last = byte;
            }
            kept.into()
        } else {
            raw.into()
        };
        if !Fields(&tag).id3_frames_fit(major, flags) {
            return Err("ID3 tag says more than it holds (a frame)".into());
        }
    }
    Ok(())
}

/// A 28-bit ID3 size, seven bits a byte.
#[cfg(feature = "audio")]
fn syncsafe(bytes: [u8; 4]) -> u32 {
    bytes
        .iter()
        .fold(0, |n, &byte| (n << 7) | u32::from(byte & 0x7F))
}

/// Whether the header packets in `bytes`' Ogg pages hold what their
/// lengths say: symphonia allocates each Vorbis or Opus comment, and an
/// Ogg FLAC picture's fields, at the length the packet gives — up to 4 GiB
/// — before it reads them; a 4 KB Vorbis file asked for 4 GiB. Only such
/// a length is refused: past what follows it, its read fails. The pages
/// are the ones symphonia takes — a version-0 header, its checksum right,
/// looked for again past one that is not — and the packets are put back
/// together by stream as its logical streams do.
#[cfg(feature = "audio")]
fn ogg_headers_checked(bytes: &[u8]) -> Result<(), String> {
    #[derive(Default)]
    struct Stream {
        partial: Vec<u8>,
        flac: Option<bool>,
    }
    let mut streams: std::collections::HashMap<u32, Stream> = Default::default();
    let mut from = 0;
    while let Some(found) = bytes[from..].windows(4).position(|w| w == b"OggS") {
        let at = from + found;
        let Some(header) = bytes.get(at..at + 27) else {
            break;
        };
        if header[4] != 0 || header[5] & 0xF8 != 0 {
            from = at + 27;
            continue;
        }
        let table_at = at + 27;
        let Some(table) = bytes.get(table_at..table_at + usize::from(header[26])) else {
            break;
        };
        let body_at = table_at + table.len();
        let body_len = table
            .iter()
            .map(|&lacing| usize::from(lacing))
            .sum::<usize>();
        let Some(body) = bytes.get(body_at..body_at + body_len) else {
            break;
        };
        let said = u32::from_le_bytes([header[22], header[23], header[24], header[25]]);
        if ogg_crc(&bytes[at..body_at], body) != said {
            from = at + 4;
            continue;
        }
        from = body_at + body_len;

        let serial = u32::from_le_bytes([header[14], header[15], header[16], header[17]]);
        let continued = header[5] & 0x01 != 0;
        let stream = streams.entry(serial).or_default();
        // A page that does not continue a packet drops one in progress; a
        // continuation with none drops its first, incomplete packet.
        if !continued {
            stream.partial.clear();
        }
        let mut dropping = continued && stream.partial.is_empty();
        let mut segment_at = 0;
        for &lacing in table {
            let segment = &body[segment_at..segment_at + usize::from(lacing)];
            segment_at += segment.len();
            if !dropping {
                stream.partial.extend_from_slice(segment);
            }
            if lacing < 255 {
                if !dropping {
                    let packet = std::mem::take(&mut stream.partial);
                    if !ogg_header_fits(&packet, &mut stream.flac) {
                        return Err("Ogg comment header says more than it holds".into());
                    }
                }
                dropping = false;
            }
        }
    }
    Ok(())
}

/// One Ogg packet, as symphonia maps it: a Vorbis or Opus comment header,
/// or after an Ogg FLAC stream's first packet, a metadata block. `flac`
/// says which kind of stream, from its first packet.
#[cfg(feature = "audio")]
fn ogg_header_fits(packet: &[u8], flac: &mut Option<bool>) -> bool {
    let first = flac.is_none();
    let is_flac = *flac.get_or_insert_with(|| packet.starts_with(b"\x7FFLAC"));
    if let Some(comments) = packet
        .strip_prefix(b"\x03vorbis")
        .or_else(|| packet.strip_prefix(b"OpusTags"))
    {
        return Fields(comments).comments_fit();
    }
    if is_flac && !first {
        let body = packet.get(4..).unwrap_or_default();
        return match packet.first().map(|kind| kind & 0x7F) {
            Some(4) => Fields(body).comments_fit(),
            Some(6) => Fields(body).picture_fits(),
            _ => true,
        };
    }
    true
}

/// Whether what symphonia's MP4 reader allocates by holds what it says.
/// Its sample tables reserve room for the count they give before reading
/// an entry — a 1607-byte M4A whose chunk table said four billion entries
/// asked for 64 GiB, which failed and ended the process on a 30 GB
/// machine — a sample is read into a buffer of the size its table gives,
/// and a handler's name or an iTunes tag is read whole at the length its
/// box says. Only a count or a size past the end of the file is refused:
/// its read fails anyway. The boxes are walked as symphonia walks them,
/// which does not hold a box to its parent: from each `ftyp`, where the
/// probe starts the reader, and from the file's start, where playback
/// reads the fragments. A file without `ftyp` is not read as an MP4.
#[cfg(feature = "audio")]
fn mp4_tables_checked(bytes: &[u8]) -> Result<(), String> {
    let mut starts = Vec::new();
    let mut from = 0;
    while let Some(found) = bytes[from..].windows(4).position(|w| w == b"ftyp") {
        let at = from + found;
        from = at + 1;
        if at >= 4 {
            starts.push(at as u64 - 4);
        }
    }
    if starts.is_empty() {
        return Ok(());
    }
    starts.push(0);
    let mut walk = Mp4Walk { bytes, boxes: 0 };
    for start in starts {
        walk.boxes_in(start, bytes.len() as u64, Mp4Parent::Other, 0)?;
    }
    Ok(())
}

/// The walk [`mp4_tables_checked`] makes, and how many boxes it has seen.
#[cfg(feature = "audio")]
struct Mp4Walk<'a> {
    bytes: &'a [u8],
    boxes: u32,
}

/// What the boxes being walked are inside of.
#[cfg(feature = "audio")]
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mp4Parent {
    /// `ilst`: each child an item.
    List,
    /// An `ilst` item: its `data`, `name` and `mean` are read whole.
    Item,
    Other,
}

#[cfg(feature = "audio")]
impl Mp4Walk<'_> {
    /// More boxes than a sound has, in all the walks together; few enough
    /// to walk in milliseconds.
    const MAX_BOXES: u32 = 100_000;
    /// Deeper than symphonia reads (`moov/udta/meta/ilst/©nam/data` is 6).
    const MAX_DEPTH: u32 = 16;

    fn refused(what: &str) -> Result<(), String> {
        Err(format!("MP4 says more than the file holds ({what})"))
    }

    fn u32_at(&self, at: u64) -> Option<u64> {
        let at = usize::try_from(at).ok()?;
        let bytes = self.bytes.get(at..at.checked_add(4)?)?;
        Some(u64::from(u32::from_be_bytes([
            bytes[0], bytes[1], bytes[2], bytes[3],
        ])))
    }

    fn len(&self) -> u64 {
        self.bytes.len() as u64
    }

    /// The boxes from `at` to `end`, as symphonia's `AtomIterator` reads
    /// them: a size of 0 is no data and the last box; one of 1, a 64-bit
    /// size follows; one smaller than its header stops it.
    fn boxes_in(
        &mut self,
        mut at: u64,
        end: u64,
        parent: Mp4Parent,
        depth: u32,
    ) -> Result<(), String> {
        if depth > Self::MAX_DEPTH {
            return Ok(());
        }
        let end = end.min(self.len());
        while at.saturating_add(8) <= end {
            self.boxes += 1;
            if self.boxes > Self::MAX_BOXES {
                return Self::refused("too many boxes");
            }
            let Some(size) = self.u32_at(at) else {
                return Ok(());
            };
            let kind: [u8; 4] = self.bytes[at as usize + 4..at as usize + 8]
                .try_into()
                .expect("four bytes");
            let (header, atom_len) = match size {
                1 => match (self.u32_at(at + 8), self.u32_at(at + 12)) {
                    (Some(high), Some(low)) => (16, (high << 32) | low),
                    _ => return Ok(()),
                },
                n => (8, n),
            };
            let data_len = match size {
                0 => 0,
                _ if atom_len < header => return Ok(()),
                _ => atom_len - header,
            };
            let body = at + header;
            self.check(&kind, body, data_len, parent)?;
            let inside = body.saturating_add(data_len);
            match &kind {
                b"moov" | b"trak" | b"mdia" | b"minf" | b"stbl" | b"edts" | b"dinf" | b"udta"
                | b"mvex" | b"moof" | b"traf" => {
                    self.boxes_in(body, inside, Mp4Parent::Other, depth + 1)?
                }
                // A full box: version and flags, then its boxes.
                b"meta" => self.boxes_in(body + 4, inside, Mp4Parent::Other, depth + 1)?,
                b"ilst" => self.boxes_in(body, inside, Mp4Parent::List, depth + 1)?,
                _ if parent == Mp4Parent::List => {
                    self.boxes_in(body, inside, Mp4Parent::Item, depth + 1)?
                }
                _ => {}
            }
            if size == 0 {
                break;
            }
            at = at.saturating_add(atom_len);
        }
        Ok(())
    }

    /// One box's counts and sizes, for those symphonia allocates by.
    fn check(
        &self,
        kind: &[u8; 4],
        body: u64,
        data_len: u64,
        parent: Mp4Parent,
    ) -> Result<(), String> {
        let file = self.len();
        // A count of entries of `entry` bytes, at `at`, then the entries.
        let table = |at: u64, entry: u64| match self.u32_at(at) {
            Some(count) if count * entry > file.saturating_sub(at + 4) => {
                Self::refused("a sample table")
            }
            _ => Ok(()),
        };
        // A sample that size, read into a buffer that size.
        let sample = |size: Option<u64>| match size {
            Some(size) if size > file => Self::refused("a sample's size"),
            _ => Ok(()),
        };
        // A box read whole, at the length it says.
        let whole = || {
            if body.saturating_add(data_len) > file {
                Self::refused("a box read whole")
            } else {
                Ok(())
            }
        };
        let flags = self.u32_at(body).unwrap_or(0) & 0x00FF_FFFF;
        match kind {
            b"stts" => table(body + 4, 8),
            b"stsc" => table(body + 4, 12),
            b"stco" => table(body + 4, 4),
            b"co64" => table(body + 4, 8),
            b"stsz" => match self.u32_at(body + 4) {
                Some(0) => {
                    table(body + 8, 4)?;
                    let count = self.u32_at(body + 8).unwrap_or(0);
                    (0..count).try_for_each(|i| sample(self.u32_at(body + 12 + 4 * i)))
                }
                constant => sample(constant),
            },
            b"hdlr" if data_len >= 24 => whole(),
            b"data" if parent == Mp4Parent::Item && data_len >= 8 => whole(),
            b"name" | b"mean" if parent == Mp4Parent::Item && data_len >= 4 => whole(),
            // Track id, then the fields its flags say are there, in order.
            b"tfhd" if flags & 0x10 != 0 => {
                let skipped = [(0x01, 8), (0x02, 4), (0x08, 4)]
                    .iter()
                    .filter(|&&(bit, _)| flags & bit != 0)
                    .map(|&(_, len)| len)
                    .sum::<u64>();
                sample(self.u32_at(body + 8 + skipped))
            }
            b"trex" => sample(self.u32_at(body + 16)),
            b"trun" => {
                let count = self.u32_at(body + 4).unwrap_or(0);
                let mut at = body + 8;
                at += 4 * u64::from(flags & 0x01 != 0) + 4 * u64::from(flags & 0x04 != 0);
                let fields = [0x100, 0x200, 0x400, 0x800].map(|bit| u64::from(flags & bit != 0));
                let per_sample = 4 * fields.iter().sum::<u64>();
                if fields[1] == 0 {
                    return Ok(());
                }
                // The sizes that are there: a count past them fails the read.
                let size_at = 4 * fields[0];
                for _ in 0..count {
                    if at + per_sample > file {
                        break;
                    }
                    sample(self.u32_at(at + size_at))?;
                    at += per_sample;
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }
}

/// Whether every entry of a WAV's INFO list fits in the file: symphonia
/// reads each into a buffer of the length it gives, held only to its list
/// and the RIFF header, whose lengths the file gives too — a 4480-byte WAV
/// whose header and list said 4 GiB asked for 4 GiB. An entry past the
/// end of the file fails its read, and the whole file, anyway. Every
/// `RIFF` … `WAVE` is looked at, as the probe finds one past other bytes;
/// its chunks are walked as symphonia's `ChunksReader` walks them, up to
/// the `data` chunk, where the reader stops.
#[cfg(feature = "audio")]
fn wav_info_checked(bytes: &[u8]) -> Result<(), String> {
    let mut from = 0;
    while let Some(found) = bytes[from..].windows(4).position(|w| w == b"RIFF") {
        let at = from + found;
        from = at + 1;
        let Some(header) = bytes.get(at..at + 12) else {
            break;
        };
        if &header[8..] != b"WAVE" {
            continue;
        }
        let riff_len = u32::from_le_bytes([header[4], header[5], header[6], header[7]]);
        for (tag, body, len) in RiffChunks::new(bytes, at + 12, riff_len) {
            if tag == *b"data" {
                break;
            }
            if tag != *b"LIST" || len < 4 || bytes.get(body..body + 4) != Some(b"INFO") {
                continue;
            }
            for (_, entry, entry_len) in RiffChunks::new(bytes, body + 4, len - 4) {
                if entry as u64 + u64::from(entry_len) > bytes.len() as u64 {
                    return Err("WAV INFO list says more than the file holds".into());
                }
            }
        }
    }
    Ok(())
}

/// The chunks of a RIFF list as symphonia's `ChunksReader` reads them:
/// on even offsets, as many as the list's length has room for, each held
/// to what is left of it — except a length of 0xFFFFFFFF in a list of
/// that length, which ffmpeg writes when streaming. Each is its tag, where
/// its body starts and its length; `None` where the reader stops or fails.
#[cfg(feature = "audio")]
struct RiffChunks<'a> {
    bytes: &'a [u8],
    at: usize,
    len: u64,
    consumed: u64,
}

#[cfg(feature = "audio")]
impl<'a> RiffChunks<'a> {
    fn new(bytes: &'a [u8], at: usize, len: u32) -> Self {
        RiffChunks {
            bytes,
            at,
            len: u64::from(len),
            consumed: 0,
        }
    }
}

#[cfg(feature = "audio")]
impl Iterator for RiffChunks<'_> {
    type Item = ([u8; 4], usize, u32);

    fn next(&mut self) -> Option<Self::Item> {
        if self.consumed & 1 == 1 {
            self.at = self.at.checked_add(1)?;
            self.consumed += 1;
        }
        if self.consumed + 8 > self.len {
            return None;
        }
        let header = self.bytes.get(self.at..self.at.checked_add(8)?)?;
        let tag = [header[0], header[1], header[2], header[3]];
        let len = u32::from_le_bytes([header[4], header[5], header[6], header[7]]);
        self.consumed += 8;
        if self.len - self.consumed < u64::from(len)
            && !(self.len == u64::from(len) && len == u32::MAX)
        {
            return None;
        }
        self.consumed = (self.consumed + u64::from(len)).min(u64::from(u32::MAX));
        let body = self.at + 8;
        self.at = body.saturating_add(len as usize);
        Some((tag, body, len))
    }
}

/// The Ogg page checksum: CRC-32, polynomial 0x04C11DB7, not reflected,
/// over the page with its own checksum field taken as zero.
#[cfg(feature = "audio")]
fn ogg_crc(header: &[u8], body: &[u8]) -> u32 {
    const TABLE: [u32; 256] = {
        let mut table = [0; 256];
        let mut i = 0;
        while i < 256 {
            let mut crc = (i as u32) << 24;
            let mut bit = 0;
            while bit < 8 {
                crc = if crc & 0x8000_0000 != 0 {
                    (crc << 1) ^ 0x04C1_1DB7
                } else {
                    crc << 1
                };
                bit += 1;
            }
            table[i] = crc;
            i += 1;
        }
        table
    };
    let zeroed = [0; 4];
    header[..22]
        .iter()
        .chain(&zeroed)
        .chain(&header[26..])
        .chain(body)
        .fold(0, |crc, &byte| {
            (crc << 8) ^ TABLE[usize::from((crc >> 24) as u8 ^ byte)]
        })
}

/// Fuzz entry point: one sound decoded as the app would, from `root`
/// (TEST-001: the decoders behind `rodio` were never fuzzed). Built only
/// for the fuzzer (`--cfg fuzzing`, which cargo-fuzz sets), not into the
/// app. Whether it decoded.
#[cfg(all(fuzzing, feature = "audio"))]
#[doc(hidden)]
pub fn fuzz_load_sound(root: &std::path::Path, rel: &str) -> bool {
    load_sound(root, rel).is_ok()
}

/// Decode one sound from the library into memory.
#[cfg(feature = "audio")]
fn load_sound(root: &std::path::Path, rel: &str) -> Result<Cached, String> {
    use rodio::Source;

    let resolved = crate::drop_validate::resolve_library_asset(root, std::path::Path::new(rel))?;
    let meta = std::fs::metadata(&resolved).map_err(|e| format!("sound unreadable: {e}"))?;
    if !meta.is_file() {
        return Err("sound is not a regular file".into());
    }
    if meta.len() > MAX_SOUND_BYTES {
        return Err(format!("sound larger than {MAX_SOUND_BYTES} bytes"));
    }

    // Read once, within the cap as it is read: what is checked below is
    // what is decoded.
    let bytes = crate::util::read_capped(&resolved, MAX_SOUND_BYTES)
        .map_err(|e| format!("sound unreadable: {e}"))?;
    flac_metadata_checked(&bytes)?;
    id3_frames_checked(&bytes)?;
    ogg_headers_checked(&bytes)?;
    mp4_tables_checked(&bytes)?;
    wav_info_checked(&bytes)?;
    // The decoders panic on some files rather than return an error: an
    // MP3 whose one frame is a Xing header made rodio size a buffer from
    // zero channels, a divide by zero on the UI thread (BUG-002). Isolated,
    // such a file fails to load like any other broken sound.
    let (channels, sample_rate, samples) = crate::crash::isolate("the sound decoder", || {
        // As `try_from(File)` builds it: its length and seekable — without
        // them the MP4 (AAC) reader does not take it.
        let len = bytes.len() as u64;
        let decoder = rodio::Decoder::builder()
            .with_data(std::io::Cursor::new(bytes))
            .with_byte_len(len)
            .with_seekable(true)
            .build()
            .map_err(|e| format!("cannot decode: {e}"))?;
        let channels = decoder.channels();
        let sample_rate = decoder.sample_rate();
        // `take` one past the cap so an oversized sound is *detected*
        // without ever being fully decoded. Collecting first and measuring
        // afterwards is what let a 23 KB FLAC allocate 38 MB, and the same
        // trick on a file at the 4 MB limit would have gone far further. It
        // also caps what `collect` can pre-allocate from the size hint.
        let samples: Vec<f32> = decoder.take(MAX_SOUND_SAMPLES + 1).collect();
        Ok::<_, String>((channels, sample_rate, samples))
    })??;

    if samples.is_empty() {
        return Err("sound decoded to no audio".into());
    }
    if sample_rate.get() < MIN_SAMPLE_RATE {
        return Err(format!(
            "sound sampled at {} Hz, below the {MIN_SAMPLE_RATE} Hz accepted",
            sample_rate.get()
        ));
    }
    if samples.len() > MAX_SOUND_SAMPLES {
        // Refused rather than truncated: a sound that stops halfway is a
        // confusing artefact, and the caller reports a failure to the user
        // once and then stops retrying it.
        return Err(format!(
            "sound decodes to more than {} MiB of audio",
            MAX_DECODED_SOUND_BYTES / (1024 * 1024)
        ));
    }
    Ok(Cached {
        samples,
        channels,
        sample_rate,
    })
}

// The panning maths is only compiled with the feature, so its tests are
// too. CI runs both configurations, so this stays covered.
#[cfg(all(test, feature = "audio"))]
mod pulse_tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::Arc;

    #[test]
    fn a_pulse_is_silent_and_counts_what_is_taken() {
        let taken = Arc::new(AtomicU64::new(0));
        let mut pulse = Pulse {
            taken: Arc::clone(&taken),
            channels: rodio::ChannelCount::new(2).unwrap(),
            sample_rate: rodio::SampleRate::new(48_000).unwrap(),
            n: 0,
        };
        for _ in 0..Pulse::EVERY * 3 {
            assert_eq!(pulse.next(), Some(0.0), "silence, and never done");
        }
        assert_eq!(taken.load(Ordering::Relaxed), 3);
    }

    #[test]
    fn a_stream_is_dead_once_its_count_stands_still() {
        let t0 = Instant::now();
        let mut live = Liveness::new(t0);
        // Moving: never stalled, however long it runs.
        for k in 1..10u64 {
            assert!(!live.stalled(k, t0 + STALLED_AFTER * k as u32));
        }
        // Standing still: not at once, but past STALLED_AFTER.
        let last = t0 + STALLED_AFTER * 9;
        assert!(!live.stalled(9, last + STALLED_AFTER / 2));
        assert!(live.stalled(9, last + STALLED_AFTER));
    }
}

#[cfg(all(test, feature = "audio"))]
mod pan_tests {
    use super::*;

    #[test]
    fn a_centred_character_is_heard_equally() {
        let (l, r) = pan_gains(960.0, 0.0, 1920.0);
        assert!((l - r).abs() < 1e-5, "centre was not balanced: {l} vs {r}");
    }

    #[test]
    fn the_left_edge_favours_the_left_ear() {
        let (l, r) = pan_gains(0.0, 0.0, 1920.0);
        assert!(l > r, "left edge did not favour the left: {l} vs {r}");
    }

    #[test]
    fn the_right_edge_favours_the_right_ear() {
        let (l, r) = pan_gains(1920.0, 0.0, 1920.0);
        assert!(r > l, "right edge did not favour the right: {l} vs {r}");
    }

    /// A sound must never disappear completely from one side — that reads
    /// as a glitch rather than as position.
    #[test]
    fn neither_ear_is_ever_silent() {
        for x in [-500.0, 0.0, 960.0, 1920.0, 5000.0] {
            let (l, r) = pan_gains(x, 0.0, 1920.0);
            assert!(l > 0.1 && r > 0.1, "channel dropped out at x={x}: {l}, {r}");
        }
    }

    /// Equal-power: a linear pan would dip in the middle, making a mascot
    /// quieter halfway across the desktop than at either end.
    #[test]
    fn perceived_loudness_stays_even_across_the_desktop() {
        let power = |x: f32| {
            let (l, r) = pan_gains(x, 0.0, 1920.0);
            l * l + r * r
        };
        let centre = power(960.0);
        for x in [0.0, 480.0, 1440.0, 1920.0] {
            let ratio = power(x) / centre;
            assert!(
                (0.8..=1.25).contains(&ratio),
                "loudness swung to {ratio:.2}x at x={x}"
            );
        }
    }

    #[test]
    fn positions_outside_the_desktop_are_clamped() {
        assert_eq!(pan_gains(-1000.0, 0.0, 1920.0), pan_gains(0.0, 0.0, 1920.0));
        assert_eq!(
            pan_gains(9999.0, 0.0, 1920.0),
            pan_gains(1920.0, 0.0, 1920.0)
        );
    }

    /// A single-monitor setup reporting a zero-width desktop must not
    /// divide by zero.
    #[test]
    fn a_zero_width_desktop_centres_instead_of_dividing() {
        let (l, r) = pan_gains(100.0, 100.0, 100.0);
        assert!(l.is_finite() && r.is_finite());
        assert!((l - r).abs() < 1e-5);
    }

    /// Energy per output channel of a mono tone played through a stereo
    /// mixer at the given gains — the path `play` takes, minus the device.
    fn mixed_energy(rate: u32, left: f32, right: f32) -> (f32, f32) {
        mixed_energy_at(rate, left, right, 1.0)
    }

    /// As [`mixed_energy`], the host's gain at `gain`.
    fn mixed_energy_at(rate: u32, left: f32, right: f32, gain: f32) -> (f32, f32) {
        use rodio::Source;
        let samples: Vec<f32> = (0..rate / 10)
            .map(|i| (i as f32 * 440.0 * std::f32::consts::TAU / rate as f32).sin() * 0.5)
            .collect();
        let sound = std::sync::Arc::new(Cached {
            samples,
            channels: rodio::ChannelCount::new(1).unwrap(),
            sample_rate: rodio::SampleRate::new(rate).unwrap(),
        });
        let (mixer, out) = rodio::mixer::mixer(
            rodio::ChannelCount::new(2).unwrap(),
            rodio::SampleRate::new(44_100).unwrap(),
        );
        let gain = std::sync::Arc::new(std::sync::atomic::AtomicU32::new(gain.to_bits()));
        let live = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        mixer.add(panned(SharedSamples::new(sound, gain, live), left, right));
        assert_eq!(out.channels().get(), 2);
        let (mut l, mut r) = (0.0, 0.0);
        let frames: Vec<f32> = out.take(44_100).collect();
        for [left, right] in frames.as_chunks::<2>().0 {
            l += left * left;
            r += right * right;
        }
        (l, r)
    }

    /// A voice counts from the moment it is made until the mixer lets it
    /// go, and the mixer lets it go once it has played out — so the cap
    /// on voices playing at once frees up by itself (SEC-006). A mixer of
    /// rodio's own, with no device behind it.
    #[test]
    fn a_voice_counts_until_the_mixer_drops_it() {
        use std::sync::atomic::Ordering::Relaxed;
        let sound = std::sync::Arc::new(Cached {
            samples: vec![0.25; 4_410],
            channels: rodio::ChannelCount::new(1).unwrap(),
            sample_rate: rodio::SampleRate::new(44_100).unwrap(),
        });
        let (mixer, out) = rodio::mixer::mixer(
            rodio::ChannelCount::new(2).unwrap(),
            rodio::SampleRate::new(44_100).unwrap(),
        );
        let gain = std::sync::Arc::new(std::sync::atomic::AtomicU32::new(1.0f32.to_bits()));
        let live = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        for _ in 0..3 {
            let voice = SharedSamples::new(
                std::sync::Arc::clone(&sound),
                std::sync::Arc::clone(&gain),
                std::sync::Arc::clone(&live),
            );
            mixer.add(panned(voice, 1.0, 1.0));
        }
        assert_eq!(live.load(Relaxed), 3);
        let mut out = out;
        // A tenth of a second of sound, twice over, as stereo frames.
        for _ in 0..4 * 4_410 {
            let _ = out.next();
        }
        assert_eq!(live.load(Relaxed), 0, "finished voices are still counted");
        drop(SharedSamples::new(
            sound,
            gain,
            std::sync::Arc::clone(&live),
        ));
        assert_eq!(
            live.load(Relaxed),
            0,
            "a voice dropped unplayed is still counted"
        );
    }

    #[test]
    fn the_volume_scales_what_reaches_the_mixer() {
        let (l, r) = mixed_energy_at(44_100, 1.0, 1.0, 1.0);
        let (lh, rh) = mixed_energy_at(44_100, 1.0, 1.0, 0.5);
        // Half the amplitude, a quarter of the energy.
        assert!((lh / l - 0.25).abs() < 0.01, "{}", lh / l);
        assert!((rh / r - 0.25).abs() < 0.01, "{}", rh / r);
        let (l0, r0) = mixed_energy_at(44_100, 1.0, 1.0, 0.0);
        assert!(l0 == 0.0 && r0 == 0.0, "muted is silent");
    }

    /// The gains have to survive rodio's mixer, not just `pan_gains`: the
    /// tests above never ran the chain `play` hands them to, and a mono
    /// sound through a stereo mixer at a different rate is exactly where a
    /// channel-count or resampling slip would centre every sound.
    #[test]
    fn a_panned_sound_is_louder_on_its_side_after_mixing() {
        for rate in [22_050, 44_100, 48_000] {
            let (l, r) = mixed_energy(rate, 1.0, 0.15);
            assert!(
                l > 10.0 * r,
                "{rate} Hz: left {l} was not louder than right {r}"
            );
            let (l, r) = mixed_energy(rate, 0.15, 1.0);
            assert!(
                r > 10.0 * l,
                "{rate} Hz: right {r} was not louder than left {l}"
            );
        }
    }
}

#[cfg(test)]
mod host_tests {
    use super::*;

    /// A host touches no device until a sound plays: an app that never
    /// makes a sound never holds a stream — and neither do these tests,
    /// which would otherwise open the sound card of whoever runs them.
    #[test]
    fn the_gain_follows_the_square_of_the_volume() {
        assert_eq!(gain_for(1.0), 1.0);
        assert_eq!(gain_for(0.5), 0.25);
        assert_eq!(gain_for(0.0), 0.0);
        assert_eq!(gain_for(2.0), 1.0, "held to full");
        assert_eq!(gain_for(-1.0), 0.0);
        assert_eq!(gain_for(f32::NAN), 1.0, "a broken value plays as it comes");
    }

    /// Muted or at no volume, nothing new plays — checked without playing,
    /// so a failing test cannot sound on the machine running it.
    #[test]
    fn muted_or_at_no_volume_the_host_is_silent() {
        let mut host = AudioHost::new();
        assert!(!host.silent);
        host.set_level(0.8, true, false);
        assert!(host.silent && muted(), "muted");
        // Quiet for the night, but not muted: the tray and the palette
        // still offer a mute, not an unmute that would do nothing.
        host.set_level(0.8, false, true);
        assert!(host.silent && !muted(), "at bedtime");
        host.set_level(0.0, false, false);
        assert!(host.silent && !muted(), "at no volume");
        host.set_level(0.5, false, false);
        assert!(!host.silent);
        #[cfg(feature = "audio")]
        assert_eq!(
            f32::from_bits(host.gain.load(std::sync::atomic::Ordering::Relaxed)),
            0.25
        );
        assert!(!host.is_open(), "and no device was touched");
    }

    #[test]
    fn a_new_host_opens_no_device() {
        let host = AudioHost::new();
        assert!(!host.is_open());
    }

    /// Every format we claim to accept must actually decode.
    ///
    /// MP4 matters most: it means a script can play the audio track of a
    /// video the user already dropped in as a sprite, with no demuxing
    /// code of our own — symphonia handles both container and codec.
    /// Enabled by rodio's `mp4` feature (isomp4 + aac), which is easy to
    /// drop by accident when trimming features, hence a test rather than
    /// a note.
    #[cfg(feature = "audio")]
    #[test]
    fn every_advertised_sound_format_decodes() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/audio");
        for name in ["tone.wav", "tone.ogg", "tone.mp4"] {
            let sound =
                load_sound(&root, name).unwrap_or_else(|e| panic!("{name} did not decode: {e}"));
            assert!(!sound.samples.is_empty(), "{name} decoded to silence");
            assert!(
                sound.samples.iter().all(|s| s.is_finite()),
                "{name} produced non-finite samples"
            );
        }
    }

    /// A small file can decode to an enormous buffer, so the file-size
    /// cap bounds nothing that matters.
    ///
    /// The fixture is 43 KB of FLAC that decodes to about 50 MB of `f32`
    /// — a ratio near 1200:1, and silence compresses better still. The
    /// old loader ran the decode to completion and measured afterwards,
    /// so this allocated all 50 MB before anything could object; a file
    /// at the 4 MB limit would have gone orders of magnitude further.
    /// Reported against 1.1.0.
    #[cfg(feature = "audio")]
    #[test]
    fn a_small_file_that_decodes_huge_is_refused() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/audio");
        let on_disk = std::fs::metadata(root.join("long_silence.flac"))
            .expect("fixture present")
            .len();
        assert!(
            on_disk < MAX_SOUND_BYTES,
            "fixture must pass the file-size check to exercise the decode cap"
        );

        let err = match load_sound(&root, "long_silence.flac") {
            Err(e) => e,
            Ok(sound) => panic!(
                "a {} MiB decode was accepted",
                sound.bytes() / (1024 * 1024)
            ),
        };
        assert!(
            err.contains("MiB of audio"),
            "wrong refusal for an oversized decode: {err}"
        );
    }

    // One sound always fitting the cache budget is what stops the
    // eviction path from clearing everything and still overshooting —
    // which is what it used to do, inserting the oversized sound anyway
    // and leaving `cached_bytes` above the cap for good. That is pinned
    // by the `const _: () = assert!(…)` next to the constants, which
    // fails the build rather than a test run, so there is deliberately no
    // runtime test for it here.

    /// The containment helper guards sounds exactly as it guards scripts
    /// and sprites — worth pinning, since this is a separate loader.
    #[cfg(feature = "audio")]
    #[test]
    fn a_sound_cannot_be_loaded_from_outside_the_library() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/audio");
        assert!(load_sound(&root, "../../Cargo.toml").is_err());
        assert!(load_sound(&root, "/etc/passwd").is_err());
    }

    /// An MP3 whose one frame is a Xing header and no audio: symphonia
    /// hits the end before decoding a frame, and rodio sized its first
    /// buffer from a spec of zero channels — a divide by zero on the UI
    /// thread, from 417 bytes, before any device was touched (BUG-002).
    /// It fails to load, once, like any broken sound.
    #[cfg(feature = "audio")]
    #[test]
    fn a_sound_the_decoder_panics_on_fails_to_load() {
        let root = std::env::temp_dir().join(format!("anima_xing_{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let mut mp3 = vec![0u8; 417];
        mp3[..4].copy_from_slice(&[0xFF, 0xFB, 0x90, 0xC0]);
        mp3[21..25].copy_from_slice(b"Xing");
        std::fs::write(root.join("xing_only.mp3"), &mp3).unwrap();
        let result = load_sound(&root, "xing_only.mp3");
        let _ = std::fs::remove_dir_all(&root);
        assert!(result.is_err(), "a sound with no audio loaded");
    }

    /// 169 bytes named `.wav` that symphonia's AAC (ADTS) reader takes
    /// for its own and panics on, at `adts.rs:303` — found by the
    /// `audio_decode` fuzz target (TEST-001). Isolated, it fails to load
    /// like any broken sound, with nothing out of the ordinary otherwise.
    #[cfg(feature = "audio")]
    #[test]
    fn a_sound_the_aac_reader_panics_on_fails_to_load() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/audio");
        let err = match load_sound(&root, "adts-panic.wav") {
            Ok(_) => panic!("loaded"),
            Err(e) => e,
        };
        assert!(err.contains("failed on it"), "{err}");
    }

    /// A FLAC picture block that says its media type is 3 GB long, in an
    /// 837-byte file: symphonia allocates what it says before reading —
    /// past what a small machine has, or any with strict overcommit, and an
    /// allocation that fails ends the process, isolated or not. Found by the
    /// `audio_decode` fuzz target (TEST-001). Refused before decoding; a
    /// real FLAC still loads.
    #[cfg(feature = "audio")]
    #[test]
    fn a_flac_whose_metadata_says_more_than_it_holds_is_refused() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/audio");
        let err = match load_sound(&root, "flac-picture-3gb.wav") {
            Ok(_) => panic!("loaded"),
            Err(e) => e,
        };
        assert!(err.contains("metadata"), "{err}");
        // The checks alone, on a well-formed block chain and a bad one.
        let block = |kind: u8, last: bool, body: &[u8]| {
            let mut b = vec![kind | if last { 0x80 } else { 0 }];
            b.extend_from_slice(&(body.len() as u32).to_be_bytes()[1..]);
            b.extend_from_slice(body);
            b
        };
        let mut picture = Vec::new();
        for field in [3u32, 9] {
            picture.extend_from_slice(&field.to_be_bytes());
        }
        picture.extend_from_slice(b"image/png");
        picture.extend_from_slice(&0u32.to_be_bytes()); // description
        picture.extend_from_slice(&[0; 16]); // width, height, depth, colours
        picture.extend_from_slice(&2u32.to_be_bytes());
        picture.extend_from_slice(&[1, 2]);
        let mut good = b"fLaC".to_vec();
        good.extend(block(0, false, &[0; 34]));
        good.extend(block(6, true, &picture));
        assert!(flac_metadata_checked(&good).is_ok());
        let mut lying = picture.clone();
        lying[4..8].copy_from_slice(&3_000_000_000u32.to_be_bytes());
        let mut bad = b"junk before it".to_vec();
        bad.extend_from_slice(b"fLaC");
        bad.extend(block(6, true, &lying));
        assert!(flac_metadata_checked(&bad).is_err());
    }

    /// An ID3v2.3 frame that says it is 4 GiB long, in an 82-byte MP3, and
    /// a Vorbis or an Opus comment that says the same, in Ogg files of a
    /// few KB: symphonia allocates what each says before it reads it, as
    /// with the FLAC picture above. Refused before decoding; a real Ogg
    /// still loads.
    #[cfg(feature = "audio")]
    #[test]
    fn tags_that_say_more_than_they_hold_are_refused() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/audio");
        for (file, what) in [
            ("id3-frame-4g.mp3", "ID3"),
            ("vorbis-comment-4g.ogg", "Ogg comment"),
            ("opus-comment-4g.ogg", "Ogg comment"),
            // The comment's own length honest, the cover in it not.
            ("vorbis-picture-4g.ogg", "Ogg comment"),
        ] {
            let err = match load_sound(&root, file) {
                Ok(_) => panic!("{file} loaded"),
                Err(e) => e,
            };
            assert!(
                err.contains(what) && err.contains("more than it holds"),
                "{file}: {err}"
            );
        }
        assert!(load_sound(&root, "tone.ogg").is_ok());
    }

    /// An M4A of 1607 bytes whose chunk table says it has 4 294 967 295
    /// entries: symphonia reserved 64 GiB for them before reading one,
    /// which failed and ended the process here, with no limit set
    /// ("memory allocation of 68719476720 bytes failed"). Named `.mp4`, as
    /// the probe goes by what a file holds. Refused before decoding; the
    /// real one still loads (`every_advertised_sound_format_decodes`).
    #[cfg(feature = "audio")]
    #[test]
    fn an_mp4_whose_tables_say_more_than_the_file_holds_is_refused() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/audio");
        let err = match load_sound(&root, "mp4-chunk-table-4g.mp4") {
            Ok(_) => panic!("loaded"),
            Err(e) => e,
        };
        assert!(err.contains("MP4 says more than the file holds"), "{err}");
        assert!(load_sound(&root, "tone.mp4").is_ok());
    }

    /// The MP4 check alone, on boxes made here: each count or size
    /// symphonia allocates by, refused past the end of the file and only
    /// there, wherever symphonia reads it.
    #[cfg(feature = "audio")]
    #[test]
    fn mp4_counts_and_sizes_are_held_to_the_file() {
        let boxed = |kind: &[u8; 4], body: &[u8]| {
            [
                &(body.len() as u32 + 8).to_be_bytes(),
                kind.as_slice(),
                body,
            ]
            .concat()
        };
        // A full box: version and flags, then `rest`.
        let full = |kind: &[u8; 4], flags: u32, rest: &[u8]| {
            boxed(kind, &[&flags.to_be_bytes(), rest].concat())
        };
        let counted = |kind: &[u8; 4], count: u32, entries: &[u8]| {
            full(kind, 0, &[&count.to_be_bytes(), entries].concat())
        };
        let ftyp = boxed(b"ftyp", b"M4A \0\0\0\0");
        let tables = |stbl: &[Vec<u8>]| {
            let stbl = boxed(b"stbl", &stbl.concat());
            let trak = boxed(b"trak", &boxed(b"mdia", &boxed(b"minf", &stbl)));
            [ftyp.clone(), boxed(b"moov", &trak)].concat()
        };
        let ok = |file: &[u8]| mp4_tables_checked(file).is_ok();
        // Refused, and why.
        let why = |file: &[u8]| mp4_tables_checked(file).unwrap_err();
        let stsz = |size: u32, entries: &[u32]| {
            let list: Vec<u8> = entries.iter().flat_map(|e| e.to_be_bytes()).collect();
            let fields = [
                &size.to_be_bytes(),
                &(entries.len() as u32).to_be_bytes(),
                list.as_slice(),
            ];
            full(b"stsz", 0, &fields.concat())
        };
        let honest = [
            counted(b"stts", 1, &[0, 0, 0, 2, 0, 0, 4, 0]),
            counted(b"stsc", 1, &[0, 0, 0, 1, 0, 0, 0, 2, 0, 0, 0, 1]),
            stsz(0, &[10, 20]),
            counted(b"stco", 1, &[0, 0, 0, 0]),
        ];
        assert!(ok(&tables(&honest)));
        for (kind, entry) in [(b"stts", 8), (b"stsc", 12), (b"stco", 4), (b"co64", 8)] {
            let err = why(&tables(&[counted(kind, u32::MAX, &vec![0; entry])]));
            assert!(err.contains("a sample table"), "{kind:?}: {err}");
        }
        // Entries past the box, still in the file, are read and fit.
        let past = [counted(b"stco", 3, &[0; 4]), boxed(b"free", &[0; 8])];
        assert!(ok(&tables(&past)));
        assert!(why(&tables(&[stsz(u32::MAX, &[])])).contains("a sample's size"));
        assert!(why(&tables(&[stsz(0, &[10, u32::MAX])])).contains("a sample's size"));
        // Not an MP4 without `ftyp`; one after other bytes is read there.
        let lying = tables(&[counted(b"stsc", u32::MAX, &[0; 12])]);
        assert!(ok(&lying[ftyp.len()..]));
        assert!(why(&[b"junk before it".as_slice(), &lying].concat()).contains("a sample table"));

        // Read whole: a handler's name, an iTunes item's `data`.
        let huge = |kind: &[u8; 4]| {
            let mut b = boxed(kind, &[0; 32]);
            b[..4].copy_from_slice(&1u32.to_be_bytes());
            [
                b[..8].to_vec(),
                (1u64 << 40).to_be_bytes().to_vec(),
                b[8..].to_vec(),
            ]
            .concat()
        };
        let in_moov = |inner: Vec<u8>| [ftyp.clone(), boxed(b"moov", &inner)].concat();
        assert!(ok(&in_moov(boxed(b"hdlr", &[0; 32]))));
        assert!(why(&in_moov(huge(b"hdlr"))).contains("a box read whole"));
        let item = |data: Vec<u8>| {
            boxed(
                b"udta",
                &full(b"meta", 0, &boxed(b"ilst", &boxed(b"\xA9nam", &data))),
            )
        };
        assert!(ok(&in_moov(item(boxed(b"data", &[0; 12])))));
        assert!(why(&in_moov(item(huge(b"data")))).contains("a box read whole"));
        // A `data` box outside an item is not read whole.
        assert!(ok(&in_moov(boxed(b"udta", &huge(b"data")))));

        // Fragments: the default size in `trex` and `tfhd`, `trun`'s sizes.
        let trex = full(
            b"trex",
            0,
            &[&[0; 12], u32::MAX.to_be_bytes().as_slice(), &[0; 4]].concat(),
        );
        assert!(why(&in_moov(boxed(b"mvex", &trex))).contains("a sample's size"));
        let fragment =
            |traf: Vec<u8>| [ftyp.clone(), boxed(b"moof", &boxed(b"traf", &traf))].concat();
        let tfhd = full(
            b"tfhd",
            0x10 | 0x08,
            &[&[0; 8], u32::MAX.to_be_bytes().as_slice()].concat(),
        );
        assert!(why(&fragment(tfhd)).contains("a sample's size"));
        let sizes = |count: u32, list: &[u32]| {
            let list: Vec<u8> = list.iter().flat_map(|e| e.to_be_bytes()).collect();
            full(
                b"trun",
                0x200,
                &[&count.to_be_bytes(), list.as_slice()].concat(),
            )
        };
        assert!(ok(&fragment(sizes(2, &[10, 20]))));
        assert!(why(&fragment(sizes(2, &[10, u32::MAX]))).contains("a sample's size"));
        // A count past the sizes there fails the read: nothing allocated.
        assert!(ok(&fragment(sizes(u32::MAX, &[10]))));
        assert!(ok(&fragment(full(b"trun", 0, &u32::MAX.to_be_bytes()))));

        // A file of a hundred thousand boxes is no sound.
        let many = [ftyp.clone(), boxed(b"free", &[]).repeat(100_000)].concat();
        assert!(why(&many).contains("too many boxes"));
    }

    /// A WAV of 4480 bytes whose RIFF header and INFO list say nearly
    /// 4 GiB, and whose title says 0xFFFFFF00 bytes: symphonia reserved
    /// that much before reading it. Refused before decoding; the real one
    /// still loads.
    #[cfg(feature = "audio")]
    #[test]
    fn a_wav_whose_info_list_says_more_than_the_file_holds_is_refused() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/audio");
        let err = match load_sound(&root, "wav-info-4g.wav") {
            Ok(_) => panic!("loaded"),
            Err(e) => e,
        };
        assert!(
            err.contains("WAV INFO list says more than the file holds"),
            "{err}"
        );
        assert!(load_sound(&root, "tone.wav").is_ok());

        // The check alone, on chunks made here.
        let chunk = |tag: &[u8; 4], len: u32, body: &[u8]| {
            let pad: &[u8] = if body.len() % 2 == 1 { &[0] } else { &[] };
            [tag.as_slice(), &len.to_le_bytes(), body, pad].concat()
        };
        let honest = |tag: &[u8; 4], body: &[u8]| chunk(tag, body.len() as u32, body);
        let wave = |riff_len: Option<u32>, chunks: &[Vec<u8>]| {
            let body = [b"WAVE".as_slice(), &chunks.concat()].concat();
            let len = riff_len.unwrap_or(body.len() as u32);
            [b"RIFF".as_slice(), &len.to_le_bytes(), &body].concat()
        };
        let fmt = honest(
            b"fmt ",
            &[1, 0, 1, 0, 0x44, 0xAC, 0, 0, 0x88, 0x58, 1, 0, 2, 0, 16, 0],
        );
        let data = honest(b"data", &[0; 8]);
        let info = |entry: Vec<u8>| honest(b"LIST", &[b"INFO".as_slice(), &entry].concat());
        let ok = |file: &[u8]| wav_info_checked(file).is_ok();
        let title = honest(b"INAM", b"tone\0");
        assert!(ok(&wave(
            None,
            &[fmt.clone(), info(title.clone()), data.clone()]
        )));
        // The entry's length fits its list only because the list and the
        // RIFF header say so too.
        let lying_entry = chunk(b"INAM", 0xFFFF_FF00, b"tone\0\0");
        let lying_list = chunk(
            b"LIST",
            0xFFFF_FF10,
            &[b"INFO".as_slice(), &lying_entry].concat(),
        );
        let lying = wave(
            Some(0xFFFF_FFF0),
            &[fmt.clone(), lying_list.clone(), data.clone()],
        );
        assert!(!ok(&lying));
        assert!(!ok(&[b"junk before it".as_slice(), &lying].concat()));
        // Held to an honest list, symphonia fails it before it allocates.
        assert!(ok(&wave(
            None,
            &[fmt.clone(), info(lying_entry.clone()), data.clone()]
        )));
        // Another kind of list is skipped; after `data` nothing is read;
        // without `WAVE` it is not a WAV.
        let other = chunk(
            b"LIST",
            0xFFFF_FF10,
            &[b"adtl".as_slice(), &lying_entry].concat(),
        );
        assert!(ok(&wave(Some(0xFFFF_FFF0), &[fmt.clone(), other])));
        assert!(ok(&wave(
            Some(0xFFFF_FFF0),
            &[fmt.clone(), data.clone(), lying_list.clone()]
        )));
        let mut not_wave = lying.clone();
        not_wave[8..12].copy_from_slice(b"AVI ");
        assert!(ok(&not_wave));
        // A WAV streamed by ffmpeg: its RIFF and data lengths 0xFFFFFFFF.
        let streamed = wave(
            Some(u32::MAX),
            &[fmt, info(title), chunk(b"data", u32::MAX, &[0; 8])],
        );
        assert!(ok(&streamed));
    }

    /// The ID3 and Ogg checks alone: what symphonia reads is walked as it
    /// walks it, and only a length past what follows it is refused.
    #[cfg(feature = "audio")]
    #[test]
    fn tag_lengths_are_checked_as_symphonia_reads_them() {
        // ID3v2: a tag holding `body`, its header saying `major`, `flags`.
        let tag = |major: u8, flags: u8, body: &[u8]| {
            let n = body.len() as u32;
            let size = [n >> 21, n >> 14, n >> 7, n].map(|part| (part & 0x7F) as u8);
            [b"ID3".as_slice(), &[major, 0, flags], &size, body].concat()
        };
        let frame = |id: &[u8], size: &[u8], data: &[u8]| {
            let flags: &[u8] = if id.len() == 4 { &[0, 0] } else { &[] };
            [id, size, flags, data].concat()
        };
        let exact = frame(b"TIT2", &5u32.to_be_bytes(), b"\0abcd");
        let over = frame(b"TIT2", &6u32.to_be_bytes(), b"\0abcd");
        let honest = [
            exact.clone(),
            frame(b"TPE1", &3u32.to_be_bytes(), b"\0xy"),
            vec![0; 20],
        ];
        assert!(id3_frames_checked(&tag(3, 0, &honest.concat())).is_ok());
        assert!(id3_frames_checked(&tag(3, 0, &exact)).is_ok());
        assert!(id3_frames_checked(&tag(3, 0, &over)).is_err());
        // Wherever the probe would find it.
        let late = [b"bytes before it".as_slice(), &tag(3, 0, &over)].concat();
        assert!(id3_frames_checked(&late).is_err());
        // v2.4 sizes are syncsafe: 0x7F7F7F7F is 256 MiB.
        let v24 = frame(b"TIT2", &[0x7F; 4], b"\0abcd");
        assert!(id3_frames_checked(&tag(4, 0, &exact)).is_ok());
        assert!(id3_frames_checked(&tag(4, 0, &v24)).is_err());
        // v2.2: three-letter ids, 24-bit sizes, no flags.
        assert!(id3_frames_checked(&tag(2, 0, &frame(b"TT2", &[0, 0, 3], b"\0ab"))).is_ok());
        assert!(id3_frames_checked(&tag(2, 0, &frame(b"TT2", &[0xFF; 3], b"\0ab"))).is_err());
        // Past an extended header: v2.3's of six bytes, v2.4's with a CRC.
        let ext23 = [[0, 0, 0, 6, 0, 0, 0, 0, 0, 0].as_slice(), &over].concat();
        assert!(id3_frames_checked(&tag(3, 0x40, &ext23)).is_err());
        let ext24 = [[0, 0, 0, 12, 1, 0x20, 5, 0, 0, 0, 0, 0].as_slice(), &v24].concat();
        assert!(id3_frames_checked(&tag(4, 0x40, &ext24)).is_err());
        // Unsynchronised before v2.4: four bytes as stored, three as read.
        let unsync = frame(b"TIT2", &4u32.to_be_bytes(), &[0, 0xFF, 0, b'a']);
        assert!(id3_frames_checked(&tag(3, 0, &unsync)).is_ok());
        assert!(id3_frames_checked(&tag(3, 0x80, &unsync)).is_err());
        // Padding, a header cut short, three letters and no tag: nothing.
        assert!(id3_frames_checked(&tag(3, 0, &[0; 30])).is_ok());
        assert!(id3_frames_checked(b"ID3\x03\x00\x00\x00\x00\x01").is_ok());
        assert!(id3_frames_checked(b"an ID3 in the middle").is_ok());

        // Ogg: a page of segments `lacing` holding `body`, checksum right.
        let page = |serial: u32, continued: bool, lacing: &[u8], body: &[u8]| {
            let mut header = b"OggS\0".to_vec();
            header.push(u8::from(continued));
            header.extend_from_slice(&[0; 8]); // granule position
            header.extend_from_slice(&serial.to_le_bytes());
            header.extend_from_slice(&[0; 8]); // sequence, checksum
            header.push(lacing.len() as u8);
            header.extend_from_slice(lacing);
            let crc = ogg_crc(&header, body);
            header[22..26].copy_from_slice(&crc.to_le_bytes());
            [header, body.to_vec()].concat()
        };
        let one = |serial: u32, packet: &[u8]| page(serial, false, &[packet.len() as u8], packet);
        let comments = |vendor: usize, len: u32, held: usize| {
            let mut c = b"\x03vorbis".to_vec();
            c.extend_from_slice(&(vendor as u32).to_le_bytes());
            c.extend(std::iter::repeat_n(b'v', vendor));
            c.extend_from_slice(&1u32.to_le_bytes());
            c.extend_from_slice(&len.to_le_bytes());
            c.extend(std::iter::repeat_n(b'x', held));
            c
        };
        assert!(ogg_headers_checked(&one(1, &comments(3, 10, 10))).is_ok());
        let lying = comments(3, 0xFFFF_FFF0, 10);
        assert!(ogg_headers_checked(&one(1, &lying)).is_err());
        // A page whose checksum is wrong is not read, by symphonia either.
        let mut broken = one(1, &lying);
        broken[22] ^= 1;
        assert!(ogg_headers_checked(&broken).is_ok());
        // Fewer comments than counted fails a read that allocated nothing.
        let mut short = comments(3, 2, 2);
        short[14..18].copy_from_slice(&1000u32.to_le_bytes());
        assert!(ogg_headers_checked(&one(1, &short)).is_ok());
        // Opus's comment header is read the same way.
        let opus = [b"OpusTags".as_slice(), &lying[7..]].concat();
        assert!(ogg_headers_checked(&one(2, &opus)).is_err());
        // Over two pages, the length on the second, another stream's page
        // in between: put back together as symphonia does.
        let split = comments(300, 0xFFFF_FFF0, 2);
        let (head, tail) = split.split_at(255);
        let second = page(7, true, &[tail.len() as u8], tail);
        let pages = [
            page(7, false, &[255], head),
            one(8, &comments(3, 1, 1)),
            second.clone(),
        ];
        assert!(ogg_headers_checked(&pages.concat()).is_err());
        // The second alone continues nothing: dropped, as symphonia drops it.
        assert!(ogg_headers_checked(&second).is_ok());
        // Ogg FLAC: after its first packet, a picture block that lies.
        let first = b"\x7FFLAC\x01\x00\x00\x01fLaC".as_slice();
        let picture = [
            [0x86, 0, 0, 0].as_slice(),
            &[0; 4],
            &0xFFFF_FFF0u32.to_be_bytes(),
        ]
        .concat();
        assert!(ogg_headers_checked(&[one(3, first), one(3, &picture)].concat()).is_err());
        // The same packet in a stream that is not FLAC is no picture.
        let vorbis = one(4, &comments(3, 1, 1));
        assert!(ogg_headers_checked(&[vorbis, one(4, &picture)].concat()).is_ok());

        // A cover in a comment, base64: its media type 4 GiB long, then
        // one that holds what it says.
        const LYING: &str = "AAAAA/////BpbWFnZS9wbmc=";
        const HONEST: &str = "AAAAAwAAAAlpbWFnZS9wbmcAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAIBAg==";
        let with = |comment: &str| {
            let mut c = b"\x03vorbis".to_vec();
            c.extend_from_slice(&0u32.to_le_bytes());
            c.extend_from_slice(&1u32.to_le_bytes());
            c.extend_from_slice(&(comment.len() as u32).to_le_bytes());
            c.extend_from_slice(comment.as_bytes());
            one(5, &c)
        };
        for key in [
            "METADATA_BLOCK_PICTURE",
            "metadata_block_picture",
            "METADATA_BLOC\u{212A}_PICTURE",
        ] {
            assert!(
                ogg_headers_checked(&with(&format!("{key}={LYING}"))).is_err(),
                "{key}"
            );
        }
        assert!(ogg_headers_checked(&with(&format!("METADATA_BLOCK_PICTURE={HONEST}"))).is_ok());
        // Not base64, or another key: no picture is read.
        assert!(ogg_headers_checked(&with(&format!("METADATA_BLOCK_PICTURE=!{LYING}"))).is_ok());
        assert!(ogg_headers_checked(&with(&format!("COVER={LYING}"))).is_ok());
        assert_eq!(base64_decoded("TWFu").as_deref(), Some(b"Man".as_slice()));
        assert_eq!(base64_decoded("TWE=").as_deref(), Some(b"Ma".as_slice()));
        assert_eq!(base64_decoded("TQ").as_deref(), Some(b"M".as_slice()));
        assert_eq!(base64_decoded("TWFuT"), None);
        // In a native FLAC's comment block too.
        let comment = format!("METADATA_BLOCK_PICTURE={LYING}");
        let mut block = 0u32.to_le_bytes().to_vec();
        block.extend_from_slice(&1u32.to_le_bytes());
        block.extend_from_slice(&(comment.len() as u32).to_le_bytes());
        block.extend_from_slice(comment.as_bytes());
        let mut flac = b"fLaC".to_vec();
        flac.push(0x84);
        flac.extend_from_slice(&(block.len() as u32).to_be_bytes()[1..]);
        flac.extend_from_slice(&block);
        assert!(flac_metadata_checked(&flac).is_err());
    }

    /// A script naming a new missing sound each call: every failure
    /// was attempted, logged, kept and reported, none counting against
    /// the tick's budget — 50 in one tick, without end over a run
    /// (SEC-006). No device is opened: nothing here loads.
    #[cfg(feature = "audio")]
    #[test]
    fn failures_count_against_the_tick_and_are_kept_within_bounds() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/audio");
        let mut host = AudioHost::new();
        host.begin_tick();
        for i in 0..50 {
            host.play(&root, &format!("missing_{i}.wav"), "e", 0.0, 0.0, 1.0, 1.0);
        }
        let first = host.take_new_failures().len();
        assert!(
            first <= MAX_ATTEMPTS_PER_TICK,
            "{first} failures in one tick"
        );
        for tick in 0..400 {
            host.begin_tick();
            for i in 0..MAX_ATTEMPTS_PER_TICK {
                host.play(
                    &root,
                    &format!("gone_{tick}_{i}.wav"),
                    "e",
                    0.0,
                    0.0,
                    1.0,
                    1.0,
                );
            }
        }
        let kept = host.failed.len() + host.broken.len();
        assert!(kept <= MAX_FAILED, "{kept} failures kept");
        assert!(!host.is_open());
    }

    /// Cooldowns that have run out are forgotten at the next tick, not
    /// kept for every name a script ever made up (SEC-006).
    #[cfg(feature = "audio")]
    #[test]
    fn spent_cooldowns_are_forgotten() {
        let mut host = AudioHost::new();
        let now = Instant::now();
        let long_ago = now.checked_sub(RETRIGGER_COOLDOWN * 4).unwrap_or(now);
        for i in 0..1000 {
            host.last_played
                .insert((format!("e{i}"), format!("/lib/s{i}.wav").into()), long_ago);
        }
        host.last_played
            .insert(("e".into(), "/lib/now.wav".into()), now);
        host.begin_tick();
        if long_ago < now {
            assert_eq!(
                host.last_played.len(),
                1,
                "only the running cooldown is kept"
            );
        }
    }

    /// `a.mp3` and `./a.mp3` are one file: the cache, the cooldown and
    /// the failures are keyed by the file, so an alias neither decodes
    /// again nor gets past a cooldown (SEC-006).
    #[cfg(feature = "audio")]
    #[test]
    fn spellings_of_one_sound_are_one_sound() {
        let root = std::env::temp_dir().join(format!("anima_alias_{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        // Not a sound at all, so it fails to decode and no device opens.
        std::fs::write(root.join("bad.mp3"), b"not an mp3").unwrap();
        let mut host = AudioHost::new();
        for rel in ["bad.mp3", "./bad.mp3", ".//bad.mp3"] {
            host.begin_tick();
            host.play(&root, rel, "e", 0.0, 0.0, 1.0, 1.0);
        }
        // Many more spellings than are remembered, over many ticks: still
        // one file, and what is remembered stays bounded.
        for tick in 0..64 {
            host.begin_tick();
            for i in 0..MAX_ATTEMPTS_PER_TICK {
                let rel = format!(
                    "{}bad.mp3",
                    "./".repeat(tick * MAX_ATTEMPTS_PER_TICK + i + 1)
                );
                host.play(&root, &rel, "e", 0.0, 0.0, 1.0, 1.0);
            }
        }
        let reported = host.take_new_failures().len();
        let _ = std::fs::remove_dir_all(&root);
        assert_eq!(
            reported, 1,
            "one file, reported as many times as it was spelt"
        );
        assert!(
            host.aliases.len() <= MAX_ALIASES,
            "{} spellings kept",
            host.aliases.len()
        );
        assert_eq!(host.broken.len(), 1);
        assert!(!host.is_open());
    }

    /// A sound sampled slower than any real one plays for an age from a
    /// small buffer, holding a voice all that while: refused (SEC-006).
    #[cfg(feature = "audio")]
    #[test]
    fn a_sound_sampled_too_slowly_is_refused() {
        fn wav(rate: u32, frames: u32) -> Vec<u8> {
            let data = frames * 2;
            let mut w = Vec::new();
            w.extend_from_slice(b"RIFF");
            w.extend_from_slice(&(36 + data).to_le_bytes());
            w.extend_from_slice(b"WAVEfmt ");
            w.extend_from_slice(&16u32.to_le_bytes());
            w.extend_from_slice(&1u16.to_le_bytes()); // PCM
            w.extend_from_slice(&1u16.to_le_bytes()); // mono
            w.extend_from_slice(&rate.to_le_bytes());
            w.extend_from_slice(&(rate * 2).to_le_bytes());
            w.extend_from_slice(&2u16.to_le_bytes());
            w.extend_from_slice(&16u16.to_le_bytes());
            w.extend_from_slice(b"data");
            w.extend_from_slice(&data.to_le_bytes());
            for i in 0..frames {
                w.extend_from_slice(&((i % 64) as i16 * 256).to_le_bytes());
            }
            w
        }
        let root = std::env::temp_dir().join(format!("anima_slow_{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("slow.wav"), wav(MIN_SAMPLE_RATE / 2, 400)).unwrap();
        std::fs::write(root.join("ok.wav"), wav(MIN_SAMPLE_RATE, 400)).unwrap();
        let slow = load_sound(&root, "slow.wav");
        let ok = load_sound(&root, "ok.wav");
        let _ = std::fs::remove_dir_all(&root);
        match slow {
            Err(e) => assert!(e.contains("Hz"), "wrong refusal: {e}"),
            Ok(_) => panic!("a {} Hz sound loaded", MIN_SAMPLE_RATE / 2),
        }
        assert!(
            ok.is_ok(),
            "a sound at the slowest rate accepted was refused: {:?}",
            ok.err()
        );
    }

    #[test]
    fn playing_without_a_device_or_path_is_a_no_op() {
        let mut host = AudioHost::new();
        host.begin_tick();
        host.play(
            std::path::Path::new("/nonexistent"),
            "",
            "e1",
            0.0,
            0.0,
            1920.0,
            1.0,
        );
        assert!(host.take_new_failures().is_empty());
        assert!(!host.is_open(), "an empty path must not open the device");
    }
}
