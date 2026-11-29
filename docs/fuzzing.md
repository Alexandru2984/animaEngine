# Fuzzing

animaEngine ships a small `cargo-fuzz` harness covering the parsers
that sit closest to untrusted input:

| Target | Surface | Origin of input |
|---|---|---|
| `keychord_parse` | `KeyChord::FromStr` | `[keybindings.map]` entries in user-edited `config.toml` |
| `uri_list_parse` | `wayland::data_device::parse_uri_list` | `text/uri-list` payloads from file-manager drags |
| `asset_type_detect` | `animation::loader::detect_asset_type` | dropped or library file paths |
| `cache_deserialize` | `animation::cache::deserialize_frames` | `~/.cache/animaengine/textures/*.bin` — our own binary format, corruptible by a crash mid-write or a tampered cache |
| `avcc_nalu_walk` | `animation::video_loader::avcc_to_annex_b` | one MP4 sample's length-prefixed NALU bytes (hand-written length/offset walk) |
| `shimeji_xml` | `shimeji::fuzz_parse_actions` | `actions.xml` inside downloaded third-party mascot packs |
| `scene_file_read` | `scene_file::fuzz_read` | `.animascene`, `.animachar` and `.animabackup` files (1.5): the strict zip reader, entry names, the manifests (`scene.toml`, `backup.toml`) parsed and tidied, the thumbnails decoded |
| `thumbnail_decode` | `scene_thumb::decode` | a scene's thumbnail PNG, inside a shared or restored file |
| `small_parsers` | `speech::fuzz_small_parsers` | 1.5's hand-written text parsers fed from `config.toml`: bubble colours, `HH:MM` times, `MM-DD` dates and when a reminder is due, sound names, own hours, `{placeholders}` |
| `config_round_trip` | `config::fuzz_config_round_trip` | `config.toml` itself, as a newer version or a hand edit leaves it: whatever reads, written and read again, must read and write the same — what is set aside and the keys this build does not know included (1.5) |
| `scene_save_over` | `scenes::fuzz_scene_save_over` | a named scene's file saved over itself (1.5): whatever reads must read the same after, leave the same out, keep every key a scene does not read as it was, and not change when saved again |
| `content_sniff` | `animation::loader::fuzz_content_sniff` | a dropped or library file's bytes under a name that may lie (1.5): the type known by its first bytes, the drop's checks, the dimension check, the decode and how its failure is said — not the frame cache. The first byte picks the name |
| `video_decode` | `animation::video_loader::load_video` | an MP4 as a drop or the library opens it: the `mp4` demuxer behind `mp4_guard`, the sample walk, the Annex-B rewrite and the H.264 decoder, under the size and frame caps. The decoder is C++, not instrumented by the sanitizer: what it finds is panics, hangs and runaway allocation. Run with `-timeout` |
| `rhai_script` | `scripting::ScriptHost` | a character's behavior script: compiled under the app's limits, then run a few steps with its inputs and params. Run with `-timeout` |
| `audio_decode` | `audio::fuzz_load_sound` (`--cfg fuzzing` only) | a library sound: the decoders behind `rodio` (WAV, Vorbis, FLAC, MP3, AAC) under the size, length and rate caps. A decoder's panic the app isolates (`crash::isolate`) is a failed load here too. The first byte picks the name |
| `scene_import` | `scene_file::import`, `scene_file::backup::read` | a shared scene, character or backup all the way in, the pictures unpacked into a folder of their own and checked as drops — never `put_in_place`, which writes the user's scenes and settings |
| `folder_drop` | `animation::loader::fuzz_folder_drop` | a dropped folder (1.5), built from the input: PNG frames, broken ones, named pipes, links to `/dev/zero`, out and back, folders named like pictures, thousands of empty frames — checked, typed, measured and decoded as a sequence. A pipe or link that is opened hangs a run: run with `-timeout` |

The invariant for every target is "**never panic**, return a typed
error or sensible default on adversarial input." `config_round_trip`
and `scene_save_over` ask more: a second round of writing and reading
changes nothing. The picture decoders
themselves (PNG / GIF / WebP) aren't fuzzed on their own because they
delegate to `image` upstream, which has its own fuzz suite — but the
**hand-written** parsers around them (our
cache codec, the NALU length-prefix walk, the Shimeji XML reader) are
exactly the bespoke code that warrants fuzzing, added in W.4 (0.9).
The readers of the files 1.5 opens and its small parsers followed; the
first run of `small_parsers` found an overflow in `HH:MM` parsing
(`"122412244:1"`, kept as a seed).

Committed seed inputs live under `fuzz/seeds/<target>/` — **every**
target carries a handful: valid examples plus adversarial variants
(truncated cache headers, a NALU whose length overruns the buffer,
malformed / empty `actions.xml`, CRLF and comment-laden uri-lists,
extension-less paths, modified key chords). The corpus proper
(`fuzz/corpus/`) is gitignored and seeded from these, so a run starts
from real structure instead of random bytes.

## Running

`cargo-fuzz` requires a nightly toolchain.

```bash
rustup toolchain install nightly
cargo install cargo-fuzz --locked
cargo +nightly fuzz run keychord_parse        # ^C when you've had enough
cargo +nightly fuzz run uri_list_parse
cargo +nightly fuzz run asset_type_detect
cargo +nightly fuzz run scene_file_read
cargo +nightly fuzz run config_round_trip
```

Corpora live under `fuzz/corpus/<target>/`; libfuzzer seeds itself
from anything it finds there and writes back useful inputs as it
makes progress. Crash reproducers land in `fuzz/artifacts/<target>/`.

### Long runs

Before 1.5 every target ran for half an hour or more, five at a time,
from its seeds (2026-10): no crash, leak, timeout or out-of-memory in
any. Runs per target: `keychord_parse` 1.1 billion, `asset_type_detect`
754 million, `avcc_nalu_walk` 594 million, `cache_deserialize` 578
million, `uri_list_parse` 245 million, `small_parsers` 169 million,
`shimeji_xml` 67 million, `scene_file_read` 50 million,
`thumbnail_decode` 36 million, `config_round_trip` 4.4 million (it
writes the config out and reads it back, each run). After a scene file
began to keep what it cannot read (`SetAside::of_scene`), the two
readers it touches ran again on that code: `scene_file_read` 117
million runs in half an hour, its coverage up from 4381 to 4493 edges,
`config_round_trip` 6.8 million — nothing found. A `slow-unit` left by
the first run was the machine's suspend counted against one input: it
runs in 10 ms. `scene_save_over`, added then, found within its first
half hour that a scene saved over its file rewrote a list it does not
read: two `[[windows]]` with one `id` had the second's keys written into
the first. Fixed (`SetAside::note_unknown_in_lists`), it ran another
half hour: 12 million runs, nothing. `content_sniff` and `folder_drop`
came with the round that read every file kind and folder a drop takes
(2026-10). Within its first minute `content_sniff` found a 55-byte GIF,
cut short, that the frame loop read for good — `image`'s GIF frames
answer every next frame with the same error, and the loop went on past
errors, logging each: a drop froze the app and filled its log. Fixed
(the frames stop at the first that fails), its next quarter hour found
an 8×8 GIF whose frame claimed 46003×46003, 8.4 GB asked for at once —
the GIF and WebP decoders had no `Limits`. Both fixed, both inputs kept
as seeds, it ran another quarter hour: 5.8 million runs, nothing.
`folder_drop` — pipes, links to `/dev/zero` and out of the folder,
thousands of empty frames — ran a quarter hour: 122 thousand runs,
nothing. Then every target again, half an hour each from its seeds, six
at a time, with one set of decode limits for every picture
(`loader::decode_limits`), 2026-10-19: no crash, leak, timeout or
out-of-memory in any. Runs: `keychord_parse` 1.03 billion,
`avcc_nalu_walk` 571 million, `uri_list_parse` 509 million,
`cache_deserialize` 506 million, `small_parsers` 337 million,
`asset_type_detect` 252 million, `shimeji_xml` 181 million,
`scene_file_read` 103 million, `thumbnail_decode` 58 million,
`content_sniff` 9.2 million, `scene_save_over` 9.1 million,
`config_round_trip` 5.1 million, `folder_drop` 144 thousand.

The four targets added for the audit (2026-11) found three things in
their first minutes. `video_decode`: a 970-byte MP4 whose data reference
list sent `mp4` back over the same entry 117 million times — 38 s to
open, the overlay frozen; `mp4_guard` walks `dref`'s entries now.
`audio_decode`: a file symphonia's AAC reader panics on (already
isolated by the app: a failed load, kept as a test fixture), and an
837-byte FLAC whose picture block said its media type was 3 GB long,
which symphonia allocates before reading — `load_sound` checks FLAC
metadata now (`flac_metadata_checked`). After the fixes: `video_decode`
1.26 million runs and `audio_decode` 1.24 million, nothing;
`rhai_script` 140 thousand and `scene_import` 2.2 million in 90 s each,
nothing. symphonia allocates at file-given lengths elsewhere too, where
fuzzing seldom gets (an Ogg page carries a checksum). Made by hand and
replayed through `audio_decode`, each asked for 4 GiB: an 82-byte MP3
whose ID3v2.3 frame said so, Ogg Vorbis and Opus comments saying so, and
a cover in a Vorbis comment (`METADATA_BLOCK_PICTURE`) whose media type
did. `load_sound` checks those too now (`id3_frames_checked`,
`ogg_headers_checked`), walking tags and pages as symphonia does. Its MP4
reader reserves each sample table at the count it gives, unchecked: a
1607-byte M4A whose chunk table said four billion entries asked for
64 GiB and ended the process on a 30 GB machine, with no limit set;
`mp4_tables_checked` holds the tables, sample sizes and boxes read whole
to the file. A WAV's INFO entries are read at the length they give, held
only to their list and the RIFF header, whose lengths the file gives as
well: a 4480-byte WAV asked for 4 GiB (`wav_info_checked`). Others may
remain (an `esds` descriptor can still ask for up to 256 MiB); an
out-of-process decoder would close all of them.

Then every target for twenty minutes, six at a time, from its seeds and
corpus (2026-11-29): 2.43 billion runs in all, from `keychord_parse`'s
778 million to `folder_drop`'s 93 thousand. One find: `video_decode`,
after 19 minutes, a mutation of its `tiny.mp4` seed whose time table
says 4 294 967 295 samples. `mp4_guard::checked_samples` summed the
counts from 0 and found they fit; `mp4` sums them from 1, the first
sample's number, overflowed, and `read_sample` unwrapped the error — a
panic on the first sample, on the thread that loads the scene. The
guard counts from 1 now; the input is a seed. `audio_decode`, rebuilt
with the sound checks above and given tagged and lying seeds, then ran
15 minutes: 4.1 million runs, nothing. To repeat one:

```bash
cargo +nightly fuzz run scene_file_read -- -max_total_time=1800 -rss_limit_mb=2048
```

## CI integration

The fuzz package is not built by default `cargo test` or `cargo
build` runs — it lives in its own `fuzz/Cargo.toml`. Adding a CI job
that runs a short timeboxed fuzz batch on every push catches
regressions early without bloating the main build matrix:

The `fuzz` job in `.github/workflows/ci.yml` (nightly + cargo-fuzz)
fuzzes every target `cargo fuzz list` names — a new one without being
added to the workflow — each corpus seeded from `fuzz/seeds/`: 15 s a
target on every push and pull request, so a parser that panics is caught
the day it lands, and 60 s on the weekly canary and on demand
(**Run workflow**, `workflow_dispatch`). A panic or a sanitizer hit
fails the run, and the reproducer is uploaded as the `fuzz-artifacts`
artifact.

## Adding a new target

1. Pick a function that ingests bytes / strings / paths from outside
   the program (file, network, IPC).
2. Add a binary entry to `fuzz/Cargo.toml` matching the target name.
3. Create `fuzz/fuzz_targets/<name>.rs` with `#![no_main]` and
   `fuzz_target!` calling the function under test.
4. Document the invariant in this file's table at the top.

A target calls the app's public API where it can. An entry point of its
own (`fuzz_*`, `#[doc(hidden)]`) goes behind `#[cfg(fuzzing)]` —
cargo-fuzz sets it for every crate it builds — so it is not compiled
into the app (`#[cfg(any(test, fuzzing))]` when a unit test calls it
too). Every `fuzz_*` is gated so since the audit (DEAD-001).

Keep the harness tiny — call the function and discard the result.
Anything fancier (assertions, custom validation) belongs in the
function's own unit tests; fuzz targets exist solely to catch
panics, integer overflow, and pathological allocations.
