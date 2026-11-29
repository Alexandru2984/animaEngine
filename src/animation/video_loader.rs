//! MP4 / H.264 video loader.
//!
//! Decodes the video track of an MP4 file to a `Vec<Frame>`, ignoring any
//! audio track. The output mirrors what GIF / WebP loaders produce: each
//! frame carries its own `delay_ms` derived from the source frame rate.
//!
//! Pipeline:
//! 1. `mp4::Mp4Reader` walks the container, locates the H.264 video track.
//! 2. For each sample we emit length-prefixed NALUs to `openh264::Decoder`,
//!    after re-formatting the AVCC headers into Annex-B start codes.
//! 3. Decoded YUV420 frames are converted to packed RGBA8.
//!
//! ## Limits
//! - **H.264 only.** WebM/VP9 and HEVC are explicitly unsupported.
//! - **Pre-decoded into memory.** Bounded by `constants::MAX_VIDEO_FRAMES`
//!   (≈20 s at 30 fps) so a misclick on a feature film doesn't OOM the app.
//! - **Audio dropped.** We don't even look at audio tracks.

use super::frame::Frame;
use crate::constants::{
    MAX_ASSET_FILE_BYTES, MAX_DECODED_ASSET_BYTES, MAX_IMAGE_DIM, MAX_VIDEO_FRAMES,
    MAX_VIDEO_SAMPLES,
};
use crate::error::{AnimaError, Result};
use mp4::Mp4Reader;
use openh264::decoder::Decoder;
use openh264::formats::YUVSource;
use std::fs::File;
use std::io::{BufReader, Read, Seek};
use std::path::Path;

/// Annex-B start code used by openh264 between NALUs.
const ANNEX_B_START: &[u8] = &[0, 0, 0, 1];

/// Load an MP4 video and return its decoded RGBA frames.
pub fn load_video(path: &Path) -> Result<Vec<Frame>> {
    let file = File::open(path)?;
    let size = file.metadata()?.len();
    // Checked here too, not only on a drop: the library, the file chooser
    // and a paste reach this without one. It also keeps every sum of
    // sample sizes below 2³², the width `mp4` adds them in.
    if size > MAX_ASSET_FILE_BYTES {
        return Err(AnimaError::VideoDecode(format!(
            "file is {size} bytes, over the {MAX_ASSET_FILE_BYTES}-byte limit"
        )));
    }
    let mut reader = BufReader::new(file);
    // The boxes `mp4` will walk, walked first (`mp4_guard`).
    super::mp4_guard::check_box_tree(&mut reader, size)?;
    let mut mp4 = Mp4Reader::read_header(reader, size)
        .map_err(|e| AnimaError::VideoDecode(format!("MP4 header: {e}")))?;

    // Find the first video track. We don't care which subtype it is — the
    // decoder will reject anything that isn't H.264.
    let (track_id, track) = mp4
        .tracks()
        .iter()
        .find(|(_, t)| matches!(t.media_type(), Ok(mp4::MediaType::H264)))
        .ok_or_else(|| AnimaError::VideoDecode("no H.264 video track found".into()))?;
    let track_id = *track_id;

    // The samples that can be read without the crate overflowing,
    // panicking on a missing time or allocating past the file — checked
    // before `sample_count()`, which sums fragments with `expect`.
    let sample_limit = super::mp4_guard::checked_samples(track, size, MAX_VIDEO_SAMPLES)?;
    let sample_count = track.sample_count();
    let timescale = track.timescale();
    if sample_count == 0 {
        return Err(AnimaError::VideoDecode(
            "video track has zero samples".into(),
        ));
    }
    if timescale == 0 {
        return Err(AnimaError::VideoDecode(
            "video track has zero timescale".into(),
        ));
    }

    // `mp4` 0.14 does arithmetic on numbers it takes straight from the
    // container without checking any of them, so a crafted file panics
    // *inside the crate* rather than returning an error — and an asset
    // load runs on the UI thread, so that is the whole app going down on
    // a file the user merely dropped. Every operand is a public field, so
    // they are checked here rather than wrapping the call in
    // `catch_unwind`, which would also swallow genuine bugs of ours.
    //
    // Four sites, all reachable from `read_sample`:
    //
    //   track.rs:314  stsc.entries.len() - 1        → empty stsc
    //   track.rs:322  stco.entries[chunk_id - 1]    → first_chunk = 0
    //   track.rs:456  … / entry.samples_per_chunk   → zero per chunk
    //   track.rs:522  sample_count() / trafs.len()  → more frags than samples
    //
    // Two of them only panic in debug: release wraps instead, turning the
    // index into `usize::MAX`, which happens to land on a clean `None`.
    // That is luck, not a guarantee, so they are refused either way.
    //
    // Found by a report against 1.1.0 and reproduced with a 2.3 KB MP4
    // whose single stsc entry declared `samples_per_chunk = 0`:
    // "attempt to divide by zero" from `read_sample`, on the first sample.
    let stsc = &track.trak.mdia.minf.stbl.stsc.entries;
    if stsc.is_empty() {
        return Err(AnimaError::VideoDecode(
            "video track has an empty stsc box".into(),
        ));
    }
    if stsc.iter().any(|e| e.samples_per_chunk == 0) {
        return Err(AnimaError::VideoDecode(
            "video track has an stsc entry with zero samples per chunk".into(),
        ));
    }
    // Chunk numbering is 1-based in the spec; the crate subtracts one to
    // index, so a zero here underflows.
    if stsc.iter().any(|e| e.first_chunk == 0) {
        return Err(AnimaError::VideoDecode(
            "video track has an stsc entry with a zero first chunk".into(),
        ));
    }
    // `is_sync_sample` computes `sample_count() / trafs.len()` and then
    // takes `sample_id %` that, so a fragmented track with more fragments
    // than samples divides — and then modulos — by zero.
    if !track.trafs.is_empty() && (sample_count as usize) < track.trafs.len() {
        return Err(AnimaError::VideoDecode(
            "video track has more fragments than samples".into(),
        ));
    }

    // Average fps lets us fill in `delay_ms` when the source has variable
    // sample durations. We still prefer per-sample timing when available.
    let total_duration = track.duration().as_secs_f64().max(1e-6);
    let avg_fps = sample_count as f64 / total_duration;
    let avg_delay_ms = (1000.0 / avg_fps).round() as u32;

    // openh264 wants Annex-B (`00 00 00 01` start codes). MP4 stores NALUs
    // length-prefixed (4-byte big-endian). The SPS/PPS live in the avcC box
    // and must be fed before the first IDR.
    let mut decoder =
        Decoder::new().map_err(|e| AnimaError::VideoDecode(format!("openh264 init: {e}")))?;

    // Kept separate from the per-sample buffer: the loop below clears
    // that buffer every iteration, which used to wipe the primer before
    // the decoder ever saw it — avcC-only files (no in-band SPS/PPS,
    // i.e. most of them) decoded zero frames. Caught by
    // `decode_round_trip_through_real_decoder`.
    let mut primer = Vec::new();
    push_sps_pps_from_avcc(&mp4, track_id, &mut primer)?;
    // Prefix width the samples are actually encoded with — read once,
    // not assumed.
    let nal_len_size = nal_length_size(&mp4, track_id);

    let mut annex_b = Vec::with_capacity(64 * 1024);

    let mut frames: Vec<Frame> = Vec::new();
    let mut total_bytes: usize = 0;

    // Bound the *attempts*, not just the frames kept: a file with millions
    // of (mostly non-decodable) samples would otherwise feed the in-process
    // C decoder millions of times. Real clips finish well under this.
    if sample_count > sample_limit {
        tracing::warn!(
            "Video has {sample_count} samples; only attempting the first {sample_limit}"
        );
    }
    for sample_id in 1..=sample_limit {
        if frames.len() >= MAX_VIDEO_FRAMES {
            // Redact at warn!, full path at debug! — matches the M4/G.1
            // log-redaction convention used by the other loaders.
            tracing::warn!(
                "Video {} truncated at {} frames (cap = {})",
                crate::drop_validate::redact_path(path),
                frames.len(),
                MAX_VIDEO_FRAMES
            );
            tracing::debug!("Truncated video full path: {}", path.display());
            break;
        }

        let Some(sample) = mp4
            .read_sample(track_id, sample_id)
            .map_err(|e| AnimaError::VideoDecode(format!("sample {sample_id}: {e}")))?
        else {
            continue;
        };

        annex_b.clear();
        if sample_id == 1 {
            annex_b.extend_from_slice(&primer);
        }
        avcc_to_annex_b(&sample.bytes, nal_len_size, &mut annex_b);

        match decoder.decode(&annex_b) {
            Ok(Some(yuv)) => {
                let (w, h) = yuv.dimensions();
                // Never a 0×0 frame: it would reach the GPU as an empty
                // texture.
                if w == 0 || h == 0 {
                    return Err(AnimaError::VideoDecode(format!(
                        "sample {sample_id} decoded to a {w}×{h} frame"
                    )));
                }
                // Sanity-check what openh264 just handed us. A pathological
                // stream could claim huge dimensions; refuse before alloc.
                if w as u32 > MAX_IMAGE_DIM || h as u32 > MAX_IMAGE_DIM {
                    return Err(AnimaError::ImageTooLarge {
                        width: w as u32,
                        height: h as u32,
                        max: MAX_IMAGE_DIM,
                    });
                }
                let frame_bytes = w
                    .checked_mul(h)
                    .and_then(|n| n.checked_mul(4))
                    .ok_or_else(|| AnimaError::VideoDecode("frame size overflow".into()))?;
                if total_bytes.saturating_add(frame_bytes) > MAX_DECODED_ASSET_BYTES {
                    tracing::warn!(
                        "Video {} truncated at MAX_DECODED_ASSET_BYTES = {} MB ({} frames kept)",
                        crate::drop_validate::redact_path(path),
                        MAX_DECODED_ASSET_BYTES / (1024 * 1024),
                        frames.len()
                    );
                    tracing::debug!("Truncated video full path: {}", path.display());
                    break;
                }
                total_bytes += frame_bytes;

                let mut rgba = vec![0u8; frame_bytes];
                yuv_to_rgba(&yuv, &mut rgba);
                frames.push(Frame::with_delay(rgba, w as u32, h as u32, avg_delay_ms));
            }
            Ok(None) => {}
            Err(e) => {
                tracing::warn!("openh264 decode error on sample {sample_id}: {e}");
            }
        }
    }

    if frames.is_empty() {
        return Err(AnimaError::EmptyAsset(path.to_path_buf()));
    }

    tracing::info!(
        "Loaded video {}: {} frames, {}×{}, ~{:.1} fps",
        crate::drop_validate::redact_path(path),
        frames.len(),
        frames[0].width,
        frames[0].height,
        avg_fps
    );
    tracing::debug!("Loaded video full path: {}", path.display());
    Ok(frames)
}

/// Convert one length-prefixed AVCC bitstream (the MP4 sample format) into
/// Annex-B (start-code prefixed) for openh264.
///
/// `nal_length_size` is the prefix width in bytes, from the avcC box's
/// `lengthSizeMinusOne + 1` — legally 1, 2 or 4. This used to be hard-
/// coded to 4; a file using a narrower prefix (rare, but valid — every
/// mainstream encoder emits 4) read its lengths as garbage, failed the
/// bounds check below and lost every frame. Anything outside {1, 2, 4}
/// is not a legal avcC value, so it falls back to 4.
///
/// `pub` (hidden) for the W.4 fuzz target — the NALU walk is a hand-
/// written length-prefix parser over untrusted MP4 sample bytes.
#[doc(hidden)]
pub fn avcc_to_annex_b(input: &[u8], nal_length_size: u8, out: &mut Vec<u8>) {
    let size = match nal_length_size {
        1 | 2 | 4 => nal_length_size as usize,
        _ => 4,
    };
    let mut cursor = 0;
    while cursor + size <= input.len() {
        // Big-endian over `size` bytes. Accumulating avoids a separate
        // branch per width and can't overflow: size ≤ 4, so at most a
        // u32's worth lands in a usize.
        let mut nal_len: usize = 0;
        for b in &input[cursor..cursor + size] {
            nal_len = (nal_len << 8) | *b as usize;
        }
        cursor += size;
        if nal_len == 0 || cursor + nal_len > input.len() {
            // Malformed sample — bail; the decoder will skip this frame.
            break;
        }
        out.extend_from_slice(ANNEX_B_START);
        out.extend_from_slice(&input[cursor..cursor + nal_len]);
        cursor += nal_len;
    }
}

/// NALU length prefix width for `track_id`, from its avcC box.
///
/// Falls back to 4 when the box can't be read — the near-universal value,
/// and the one this walker assumed unconditionally before.
fn nal_length_size<R: Read + Seek>(mp4: &Mp4Reader<R>, track_id: u32) -> u8 {
    mp4.tracks()
        .get(&track_id)
        .and_then(|t| t.trak.mdia.minf.stbl.stsd.avc1.as_ref())
        .map(|avc1| avc1.avcc.length_size_minus_one + 1)
        .unwrap_or(4)
}

/// Extract SPS / PPS parameter sets from the `avcC` configuration box and
/// emit them as Annex-B so the decoder is primed before the first IDR.
fn push_sps_pps_from_avcc<R: Read + Seek>(
    mp4: &Mp4Reader<R>,
    track_id: u32,
    out: &mut Vec<u8>,
) -> Result<()> {
    let track = mp4
        .tracks()
        .get(&track_id)
        .ok_or_else(|| AnimaError::VideoDecode(format!("track {track_id} vanished")))?;

    let trak = &track.trak;
    let avc1 = trak
        .mdia
        .minf
        .stbl
        .stsd
        .avc1
        .as_ref()
        .ok_or_else(|| AnimaError::VideoDecode("no avc1 sample entry".into()))?;
    let avcc = &avc1.avcc;

    for sps in &avcc.sequence_parameter_sets {
        out.extend_from_slice(ANNEX_B_START);
        out.extend_from_slice(&sps.bytes);
    }
    for pps in &avcc.picture_parameter_sets {
        out.extend_from_slice(ANNEX_B_START);
        out.extend_from_slice(&pps.bytes);
    }
    Ok(())
}

/// YUV420 → RGBA. BT.601 limited-range coefficients (the safe default for
/// SD/web video; HD content tagged BT.709 looks slightly desaturated but
/// not broken).
fn yuv_to_rgba(yuv: &impl YUVSource, out: &mut [u8]) {
    let (w, h) = yuv.dimensions();
    let (y_stride, u_stride, v_stride) = yuv.strides();
    let y_plane = yuv.y();
    let u_plane = yuv.u();
    let v_plane = yuv.v();

    for row in 0..h {
        for col in 0..w {
            let y = y_plane[row * y_stride + col] as f32;
            let u = u_plane[(row / 2) * u_stride + (col / 2)] as f32 - 128.0;
            let v = v_plane[(row / 2) * v_stride + (col / 2)] as f32 - 128.0;

            // BT.601 limited range.
            let r = (1.164 * (y - 16.0) + 1.596 * v).clamp(0.0, 255.0) as u8;
            let g = (1.164 * (y - 16.0) - 0.392 * u - 0.813 * v).clamp(0.0, 255.0) as u8;
            let b = (1.164 * (y - 16.0) + 2.017 * u).clamp(0.0, 255.0) as u8;

            let idx = (row * w + col) * 4;
            out[idx] = r;
            out[idx + 1] = g;
            out[idx + 2] = b;
            out[idx + 3] = 255;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_file_errors() {
        let err = load_video(Path::new("/nonexistent/no_such_file.mp4")).unwrap_err();
        assert!(
            matches!(err, AnimaError::Io(_)),
            "expected IO error, got {err:?}"
        );
    }

    #[test]
    fn avcc_to_annex_b_handles_two_nalus() {
        // Two minimal NALUs (length 2 + length 1) back-to-back.
        let input = [
            0, 0, 0, 2, 0xAA, 0xBB, // first NALU: 2 bytes payload
            0, 0, 0, 1, 0xCC, // second NALU: 1 byte payload
        ];
        let mut out = Vec::new();
        avcc_to_annex_b(&input, 4, &mut out);
        assert_eq!(
            out,
            vec![0, 0, 0, 1, 0xAA, 0xBB, 0, 0, 0, 1, 0xCC],
            "expected two annex-b-prefixed NALUs"
        );
    }

    #[test]
    fn avcc_to_annex_b_truncated_input_bails_safely() {
        // Length says 10 but only 2 bytes follow → must not panic.
        let input = [0, 0, 0, 10, 0xAA, 0xBB];
        let mut out = Vec::new();
        avcc_to_annex_b(&input, 4, &mut out);
        assert!(out.is_empty(), "truncated input should produce nothing");
    }

    #[test]
    fn avcc_to_annex_b_honours_narrow_length_prefixes() {
        // avcC legally allows 1- and 2-byte prefixes. Hard-coding 4 read
        // these as garbage lengths and dropped every frame.
        let one = [2u8, 0xAA, 0xBB, 1, 0xCC];
        let mut out = Vec::new();
        avcc_to_annex_b(&one, 1, &mut out);
        assert_eq!(out, vec![0, 0, 0, 1, 0xAA, 0xBB, 0, 0, 0, 1, 0xCC]);

        let two = [0u8, 2, 0xAA, 0xBB, 0, 1, 0xCC];
        out.clear();
        avcc_to_annex_b(&two, 2, &mut out);
        assert_eq!(out, vec![0, 0, 0, 1, 0xAA, 0xBB, 0, 0, 0, 1, 0xCC]);

        // The same bytes read as 4-byte prefixes are nonsense — this is
        // exactly the frame loss the old hard-coding caused.
        out.clear();
        avcc_to_annex_b(&two, 4, &mut out);
        assert!(out.is_empty());
    }

    #[test]
    fn avcc_to_annex_b_rejects_illegal_prefix_width() {
        // 3 is not a legal lengthSizeMinusOne+1; fall back to 4 rather
        // than trusting a corrupt container field.
        let input = [0, 0, 0, 2, 0xAA, 0xBB];
        let mut out = Vec::new();
        avcc_to_annex_b(&input, 3, &mut out);
        assert_eq!(out, vec![0, 0, 0, 1, 0xAA, 0xBB]);
    }

    /// Split an Annex-B stream into NALUs (3- and 4-byte start codes).
    fn split_annex_b(stream: &[u8]) -> Vec<&[u8]> {
        let mut payload_starts = Vec::new();
        let mut i = 0;
        while i < stream.len() {
            if stream[i..].starts_with(&[0, 0, 0, 1]) {
                payload_starts.push(i + 4);
                i += 4;
            } else if stream[i..].starts_with(&[0, 0, 1]) {
                payload_starts.push(i + 3);
                i += 3;
            } else {
                i += 1;
            }
        }
        let mut nalus = Vec::with_capacity(payload_starts.len());
        for (idx, &start) in payload_starts.iter().enumerate() {
            let end = payload_starts
                .get(idx + 1)
                .map(|&next| {
                    next - if stream[next - 4..].starts_with(&[0, 0, 0, 1]) {
                        4
                    } else {
                        3
                    }
                })
                .unwrap_or(stream.len());
            nalus.push(&stream[start..end]);
        }
        nalus
    }

    /// The one component nothing else exercises: the openh264 *decoder*
    /// FFI itself. The fixture is built programmatically (repo policy:
    /// no committed binaries) — solid-color frames through openh264's
    /// encoder, muxed into a real MP4 by mp4::Mp4Writer, then loaded
    /// back through the full `load_video` pipeline.
    const W: usize = 32;
    const H: usize = 32;

    /// Mux three solid-colour H.264 frames into a real MP4 at `path`.
    ///
    /// Shared by the round-trip test and the malformed-container test so
    /// both start from bytes a real muxer produced — a hand-rolled header
    /// would prove nothing about what the loader meets in the wild.
    fn build_three_frame_mp4(path: &std::path::Path) {
        use mp4::{
            AvcConfig, MediaConfig, Mp4Config, Mp4Sample, Mp4Writer, TrackConfig, TrackType,
        };
        use openh264::encoder::Encoder;
        use openh264::formats::YUVBuffer;

        // Limited-range BT.601 triples for pure red / green / blue —
        // the exact inverse of the constants in `yuv_to_rgba`.
        const YUV_COLORS: [(u8, u8, u8); 3] = [(81, 90, 240), (145, 54, 34), (41, 240, 110)];

        let mut encoder = Encoder::new().expect("openh264 encoder init");
        let mut sps: Option<Vec<u8>> = None;
        let mut pps: Option<Vec<u8>> = None;
        // (avcc_bytes, contains_idr) per encoded frame.
        let mut samples: Vec<(Vec<u8>, bool)> = Vec::new();

        for &(y, u, v) in &YUV_COLORS {
            let mut planes = vec![y; W * H];
            planes.extend(std::iter::repeat_n(u, W * H / 4));
            planes.extend(std::iter::repeat_n(v, W * H / 4));
            let bitstream = encoder
                .encode(&YUVBuffer::from_vec(planes, W, H))
                .expect("encode frame")
                .to_vec();

            let mut avcc = Vec::new();
            let mut is_sync = false;
            for nalu in split_annex_b(&bitstream) {
                match nalu.first().map(|b| b & 0x1F) {
                    Some(7) => sps = Some(nalu.to_vec()),
                    Some(8) => pps = Some(nalu.to_vec()),
                    other => {
                        if other == Some(5) {
                            is_sync = true;
                        }
                        avcc.extend_from_slice(&(nalu.len() as u32).to_be_bytes());
                        avcc.extend_from_slice(nalu);
                    }
                }
            }
            samples.push((avcc, is_sync));
        }

        let file = std::fs::File::create(path).unwrap();
        let mut writer = Mp4Writer::write_start(
            file,
            &Mp4Config {
                major_brand: "isom".parse().unwrap(),
                minor_version: 512,
                compatible_brands: vec!["isom".parse().unwrap(), "avc1".parse().unwrap()],
                timescale: 1000,
            },
        )
        .unwrap();
        writer
            .add_track(&TrackConfig {
                track_type: TrackType::Video,
                timescale: 1000,
                language: "und".into(),
                media_conf: MediaConfig::AvcConfig(AvcConfig {
                    width: W as u16,
                    height: H as u16,
                    seq_param_set: sps.expect("encoder emitted SPS"),
                    pic_param_set: pps.expect("encoder emitted PPS"),
                }),
            })
            .unwrap();
        for (i, (bytes, is_sync)) in samples.into_iter().enumerate() {
            writer
                .write_sample(
                    1,
                    &Mp4Sample {
                        start_time: i as u64 * 100,
                        duration: 100,
                        rendering_offset: 0,
                        is_sync,
                        bytes: mp4::Bytes::from(bytes),
                    },
                )
                .unwrap();
        }
        writer.write_end().unwrap();
    }

    /// A scratch directory that cleans up after itself, so a failing
    /// assertion doesn't leave temp files behind for the next run to
    /// trip over.
    fn scratch(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("anima_video_{tag}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// Round-trip: real encoder → real muxer → `load_video`, no committed
    /// binaries.
    #[test]
    fn decode_round_trip_through_real_decoder() {
        let dir = scratch("roundtrip");
        let path = dir.join("roundtrip.mp4");
        build_three_frame_mp4(&path);

        let frames = load_video(&path).expect("round-trip decode");
        let _ = std::fs::remove_dir_all(&dir);

        assert_eq!(frames.len(), 3, "three frames in, three frames out");
        // Solid-color H.264 at 4:2:0 decodes near-exactly; the dominant
        // channel must dominate by a wide margin at the center pixel.
        let expected_dominant = [0usize, 1, 2]; // R, G, B per frame
        for (frame, &dom) in frames.iter().zip(&expected_dominant) {
            assert_eq!((frame.width, frame.height), (W as u32, H as u32));
            let center = ((H / 2) * W + W / 2) * 4;
            let px = &frame.rgba[center..center + 4];
            assert!(px[dom] > 180, "dominant channel {dom} too weak: {px:?}");
            for ch in 0..3 {
                if ch != dom {
                    assert!(px[ch] < 80, "channel {ch} should be near zero: {px:?}");
                }
            }
            assert_eq!(px[3], 255, "alpha must be opaque");
        }
    }

    /// `mp4` 0.14 divides by `stsc.samples_per_chunk` without checking it,
    /// so a container claiming zero samples per chunk panicked inside the
    /// crate on the first `read_sample`. Asset loading runs on the UI
    /// thread, so that was the whole app going down on a dropped file.
    ///
    /// Built from a real muxed MP4 with the one field overwritten, rather
    /// than a synthetic header, so the rest of the container stays exactly
    /// as valid as it was — the loader has to reach the stsc check.
    /// Overwrite one 4-byte big-endian field of the first `stsc` entry.
    ///
    /// stsc layout: `[size:4]["stsc"][version+flags:4][entry_count:4]`
    /// then 12-byte entries of `(first_chunk, samples_per_chunk,
    /// sample_description_index)`.
    fn mp4_with_stsc_field(dir: &std::path::Path, field: usize, value: u32) -> std::path::PathBuf {
        let good = dir.join("good.mp4");
        build_three_frame_mp4(&good);
        let mut bytes = std::fs::read(&good).unwrap();
        let at = bytes
            .windows(4)
            .position(|w| w == b"stsc")
            .expect("muxer wrote an stsc box");
        let entry0 = at + 4 + 4 + 4; // past fourcc, version+flags, entry_count
        let off = entry0 + field * 4;
        bytes[off..off + 4].copy_from_slice(&value.to_be_bytes());
        let bad = dir.join(format!("bad{field}.mp4"));
        std::fs::write(&bad, &bytes).unwrap();
        bad
    }

    /// `mp4` 0.14 divides by `stsc.samples_per_chunk` without checking it,
    /// so a container claiming zero samples per chunk panicked inside the
    /// crate on the first `read_sample`. Asset loading runs on the UI
    /// thread, so that was the whole app going down on a dropped file.
    ///
    /// Built from a real muxed MP4 with one field overwritten, rather than
    /// a synthetic header, so the rest of the container stays exactly as
    /// valid as it was — the loader has to reach the stsc check.
    #[test]
    fn a_zero_samples_per_chunk_is_refused_not_a_panic() {
        let dir = scratch("stsc_spc");
        let bad = mp4_with_stsc_field(&dir, 1, 0);
        let err = load_video(&bad).expect_err("zero samples-per-chunk must be refused");
        let _ = std::fs::remove_dir_all(&dir);
        assert!(
            matches!(err, AnimaError::VideoDecode(ref m) if m.contains("samples per chunk")),
            "wrong error for a zero-samples-per-chunk stsc: {err}"
        );
    }

    /// Chunk numbers are 1-based and the crate subtracts one to index, so
    /// `first_chunk = 0` underflows. Debug builds panic outright; release
    /// wraps to `usize::MAX` and lands on a `None` by luck. Refused either
    /// way rather than relying on that.
    #[test]
    fn a_zero_first_chunk_is_refused_not_a_panic() {
        let dir = scratch("stsc_fc");
        let bad = mp4_with_stsc_field(&dir, 0, 0);
        let err = load_video(&bad).expect_err("zero first-chunk must be refused");
        let _ = std::fs::remove_dir_all(&dir);
        assert!(
            matches!(err, AnimaError::VideoDecode(ref m) if m.contains("first chunk")),
            "wrong error for a zero-first-chunk stsc: {err}"
        );
    }

    // ── Malformed containers (SEC-003) ────────────────────────────────
    //
    // Each of these, as found against 1.5.2, hung the UI thread, panicked
    // inside `mp4` 0.14 or had it allocate whatever a header asked for.
    // Every one must come back as a plain error, quickly.

    /// `load_video(path)` on a worker thread, given `secs` to answer: a
    /// regression back to a hang fails the test instead of the run.
    fn load_within(path: &std::path::Path, secs: u64) -> std::thread::Result<Result<Vec<Frame>>> {
        let path = path.to_path_buf();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let r = std::panic::catch_unwind(|| load_video(&path));
            let _ = tx.send(r);
        });
        rx.recv_timeout(std::time::Duration::from_secs(secs))
            .expect("load_video hung on a malformed container")
    }

    fn be32(n: u32) -> [u8; 4] {
        n.to_be_bytes()
    }

    /// One box: its 32-bit size, its type, its payload.
    fn mp4_box(kind: &[u8; 4], payload: &[u8]) -> Vec<u8> {
        let mut b = be32(8 + payload.len() as u32).to_vec();
        b.extend_from_slice(kind);
        b.extend_from_slice(payload);
        b
    }

    /// A real muxed clip with `edit` applied to its bytes.
    fn edited_mp4(
        dir: &std::path::Path,
        name: &str,
        edit: impl FnOnce(&mut Vec<u8>),
    ) -> std::path::PathBuf {
        let good = dir.join("good.mp4");
        if !good.exists() {
            build_three_frame_mp4(&good);
        }
        let mut bytes = std::fs::read(&good).unwrap();
        edit(&mut bytes);
        let bad = dir.join(name);
        std::fs::write(&bad, &bytes).unwrap();
        bad
    }

    fn find(bytes: &[u8], kind: &[u8; 4]) -> usize {
        bytes
            .windows(4)
            .position(|w| w == kind)
            .unwrap_or_else(|| panic!("no {} box", String::from_utf8_lossy(kind)))
    }

    /// `child` added at the end of `moov`, its size raised to match. The
    /// muxer writes `moov` last, after `mdat`, so no chunk offset moves.
    fn into_moov(bytes: &mut Vec<u8>, child: &[u8]) {
        let at = find(bytes, b"moov") - 4;
        let size = u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap());
        let end = at + size as usize;
        assert_eq!(end, bytes.len(), "moov is the last box");
        bytes.extend_from_slice(child);
        bytes[at..at + 4].copy_from_slice(&be32(size + child.len() as u32));
    }

    /// A movie fragment for track 1 whose `trun` has `trun_payload` after
    /// its version and flags.
    fn moof(trun_flags: u32, trun_payload: &[u8]) -> Vec<u8> {
        let mfhd = mp4_box(b"mfhd", &[0, 0, 0, 0, 0, 0, 0, 1]);
        let tfhd = mp4_box(b"tfhd", &[0, 0, 0, 0, 0, 0, 0, 1]);
        let mut trun_body = be32(trun_flags).to_vec();
        trun_body.extend_from_slice(trun_payload);
        let trun = mp4_box(b"trun", &trun_body);
        let traf = mp4_box(b"traf", &[tfhd, trun].concat());
        mp4_box(b"moof", &[mfhd, traf].concat())
    }

    fn assert_refused(r: std::thread::Result<Result<Vec<Frame>>>, what: &str) {
        match r {
            Ok(Err(AnimaError::VideoDecode(_))) => {}
            Ok(Err(e)) => panic!("{what}: refused, but as {e}"),
            Ok(Ok(frames)) => panic!("{what}: loaded {} frames", frames.len()),
            Err(_) => panic!("{what}: panicked instead of an error"),
        }
    }

    /// 32 bytes: `ftyp`, then a `moov` whose one child says its size is
    /// zero. `mp4` 0.14 stops at a zero-sized box at the top level only;
    /// inside a container it skipped zero bytes, read the same header
    /// again, and spun at 100% CPU forever.
    #[test]
    fn a_zero_sized_box_inside_a_container_is_refused_not_a_hang() {
        let dir = scratch("zero_box");
        let mut bytes = mp4_box(b"ftyp", b"isom\0\0\0\0");
        bytes.extend(mp4_box(b"moov", &[0, 0, 0, 0, b'f', b'r', b'e', b'e']));
        assert_eq!(bytes.len(), 32);
        let path = dir.join("zero.mp4");
        std::fs::write(&path, &bytes).unwrap();
        assert_refused(load_within(&path, 20), "zero-sized child box");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// `read_sample` unwraps the sample's time from `stts`; a table that
    /// covers no sample made it panic on the first one.
    #[test]
    fn a_time_table_covering_no_sample_is_refused_not_a_panic() {
        let dir = scratch("stts_empty");
        let bad = edited_mp4(&dir, "stts.mp4", |b| {
            let at = find(b, b"stts");
            let entry0 = at + 4 + 4 + 4; // fourcc, version+flags, entry_count
            b[entry0..entry0 + 4].copy_from_slice(&be32(0));
        });
        assert_refused(load_within(&bad, 20), "stts covering nothing");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A time table whose first entry says 4 294 967 295 samples: the
    /// guard summed the counts from 0 and found that it fits, `mp4` 0.14
    /// sums them from 1 — the first sample's number — and overflowed
    /// into the `unwrap` in `read_sample`, a panic on the first sample.
    /// Found by the `video_decode` fuzz target in a 20-minute run.
    #[test]
    fn a_time_table_of_u32_max_samples_is_refused_not_a_panic() {
        let dir = scratch("stts_max");
        let bad = edited_mp4(&dir, "stts_max.mp4", |b| {
            let at = find(b, b"stts");
            let entry0 = at + 4 + 4 + 4; // fourcc, version+flags, entry_count
            b[entry0..entry0 + 4].copy_from_slice(&be32(u32::MAX));
        });
        assert_refused(load_within(&bad, 20), "stts of u32::MAX samples");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// More track fragments than samples: `mp4` 0.14 takes a fragmented
    /// sample for a sync sample by `id % (samples / fragments)`, a
    /// division by zero from the second sample on.
    #[test]
    fn more_fragments_than_samples_is_refused_not_a_panic() {
        let dir = scratch("traf_many");
        let bad = edited_mp4(&dir, "trafs.mp4", |b| {
            let mut trex = be32(0).to_vec(); // version + flags
            trex.extend(be32(1)); // track_id
            trex.extend(be32(1)); // default_sample_description_index
            trex.extend(be32(1)); // default_sample_duration
            trex.extend(be32(0)); // default_sample_size
            trex.extend(be32(0)); // default_sample_flags
            into_moov(b, &mp4_box(b"mvex", &mp4_box(b"trex", &trex)));
            // Two samples of ten bytes, then two fragments of none.
            let mut run = be32(2).to_vec();
            run.extend(be32(10));
            run.extend(be32(10));
            b.extend(moof(0x0000_0200, &run));
            b.extend(moof(0, &be32(0)));
            b.extend(moof(0, &be32(0)));
        });
        match load_within(&bad, 20) {
            Ok(Err(AnimaError::VideoDecode(m))) => {
                assert!(m.contains("more fragments than samples"), "refused as {m}")
            }
            other => panic!("more fragments than samples: {other:?}"),
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A time table covering fewer samples than the clip has: the samples
    /// it covers still play, where the rest used to panic.
    #[test]
    fn a_time_table_covering_some_samples_plays_those() {
        let dir = scratch("stts_short");
        let bad = edited_mp4(&dir, "stts1.mp4", |b| {
            let at = find(b, b"stts");
            let entry0 = at + 4 + 4 + 4;
            b[entry0..entry0 + 4].copy_from_slice(&be32(1));
        });
        let frames = load_within(&bad, 30)
            .expect("no panic")
            .expect("the covered sample plays");
        assert_eq!(frames.len(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A constant sample size larger than the whole file: `read_sample`
    /// allocated it before reading (up to 4 GiB from a 682-byte file).
    /// The size here is 1 MiB, so a regression costs a megabyte, not RAM.
    #[test]
    fn a_sample_larger_than_the_file_is_refused_before_any_allocation() {
        let dir = scratch("stsz_big");
        let bad = edited_mp4(&dir, "stsz.mp4", |b| {
            let at = find(b, b"stsz");
            let sample_size = at + 4 + 4; // fourcc, version+flags
            b[sample_size..sample_size + 4].copy_from_slice(&be32(1 << 20));
        });
        match load_within(&bad, 20) {
            Ok(Err(AnimaError::VideoDecode(m))) => {
                assert!(m.contains("more than the file"), "refused late: {m}")
            }
            other => panic!("sample bigger than the file: {other:?}"),
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Two fragments whose `trun` sample counts overflow a u32 together:
    /// `track.sample_count()` sums them with `expect` and panicked.
    #[test]
    fn fragment_sample_counts_that_overflow_are_refused_not_a_panic() {
        let dir = scratch("trun_sum");
        let bad = edited_mp4(&dir, "trun.mp4", |b| {
            let count = be32(0x8000_0001);
            b.extend(moof(0, &count));
            b.extend(moof(0, &count));
        });
        assert_refused(load_within(&bad, 20), "overflowing trun sum");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A fragmented track's sample time is `(sample - 1) × duration` in
    /// u32, unchecked: a default duration past 2³¹ overflowed on the third
    /// sample.
    #[test]
    fn a_fragment_duration_that_overflows_is_refused_not_a_panic() {
        let dir = scratch("trex_dur");
        let bad = edited_mp4(&dir, "trex.mp4", |b| {
            let mut trex = be32(0).to_vec(); // version + flags
            trex.extend(be32(1)); // track_id
            trex.extend(be32(1)); // default_sample_description_index
            trex.extend(be32(0x8000_0001)); // default_sample_duration
            trex.extend(be32(0)); // default_sample_size
            trex.extend(be32(0)); // default_sample_flags
            into_moov(b, &mp4_box(b"mvex", &mp4_box(b"trex", &trex)));
            // Three samples of ten bytes each.
            let mut run = be32(3).to_vec();
            for _ in 0..3 {
                run.extend(be32(10));
            }
            b.extend(moof(0x0000_0200, &run));
        });
        assert_refused(load_within(&bad, 20), "overflowing fragment time");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
