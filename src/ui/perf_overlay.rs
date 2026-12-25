//! Floating perf-overlay window (D.6).
//!
//! Reads the [`PerfSampler`] and paints
//! the live frame-time + per-category breakdown. Top-right anchored,
//! always on top of the rest of the egui UI. Hidden by default;
//! toggled via `Action::TogglePerfOverlay` (`Ctrl+Shift+\`` default).
//!
//! Numbers shown:
//!
//! - **FPS** — derived from the 60-frame rolling average of total
//!   frame time.
//! - **Frame avg / p95** — average and 95th-percentile total frame
//!   time over the last 60 frames, in milliseconds.
//! - **Per category** — 60-frame rolling average for each of the
//!   five [`Category`] buckets.
//! - **RSS** — resident-set size in MB, when available (Linux only,
//!   read from `/proc/self/status`).
//! - **GPU block** (W.3) — VRAM estimate (decoded asset bytes + GPU
//!   texture-cache bytes), live texture count + uploads last frame,
//!   and entity draw calls last frame. The same memory the soak
//!   harness regresses, shown live. GPU *pass time* via
//!   `TIMESTAMP_QUERY` is feature-detected at renderer init (logged)
//!   but the timed readback is deferred — it needs GPU hardware that
//!   exposes the feature to validate against (llvmpipe, our CI
//!   adapter, does not).
//!
//! Snapshot export and RAM tracking live in [`crate::perf`] helpers;
//! the overlay only triggers them. A snapshot writes one chrome-
//! tracing JSON file at `~/.cache/animaengine/perf-<unix_ts>.json`.

use crate::perf::{Category, PerfSampler};
use std::time::Duration;

/// Snapshot-export request emitted by the overlay. The caller (App)
/// handles the actual IO so the overlay function stays pure-UI.
pub struct ExportRequest;

/// GPU-side numbers for the HUD (W.3). Assembled by the render loop
/// from the renderer; the HUD becomes the soak harness's visual twin
/// for the memory side.
#[derive(Clone, Copy, Default)]
pub struct GpuStats {
    /// Decoded asset bytes held in CPU frame buffers
    /// (`Scene::total_decoded_bytes`).
    pub decoded_bytes: usize,
    /// Estimated GPU texture-cache bytes (RGBA8).
    pub texture_bytes: u64,
    /// Live entity textures.
    pub texture_count: usize,
    /// Texture uploads (create / update / recreate) in the previous
    /// frame — non-zero means the cache is churning.
    pub uploads_last_frame: u32,
    /// Entity draw calls in the previous frame.
    pub draws_last_frame: u32,
}

/// Render the perf overlay. Returns `Some(ExportRequest)` when the
/// user clicks the export button this frame.
/// "Export" in the perf overlay, on either backend: the snapshot written
/// (`perf::export_snapshot`) and a toast saying where — the full path, as
/// the user asked for the file — or why not. The log redacts the path, so
/// journald does not carry a home directory.
pub fn export(sampler: &PerfSampler, toasts: &mut crate::ui::ToastQueue) {
    match crate::perf::export_snapshot(sampler) {
        Ok(path) => {
            tracing::info!(
                "Perf snapshot written: {}",
                crate::drop_validate::redact_path(&path)
            );
            tracing::debug!("Perf snapshot full path: {}", path.display());
            let mut args = fluent::FluentArgs::new();
            args.set("path", path.display().to_string());
            toasts.success(crate::i18n::t_args("toast-perf-snapshot", &args));
        }
        Err(e) => {
            tracing::error!("Perf snapshot failed: {e}");
            let mut args = fluent::FluentArgs::new();
            args.set("error", e.to_string());
            toasts.error(crate::i18n::t_args("toast-perf-snapshot-failed", &args));
        }
    }
}

pub fn show(
    ctx: &egui::Context,
    sampler: &PerfSampler,
    rss_kib: Option<u64>,
    gpu: GpuStats,
) -> Option<ExportRequest> {
    let mut export_clicked = false;
    egui::Window::new("Perf")
        .anchor(egui::Align2::RIGHT_TOP, egui::vec2(-12.0, 12.0))
        .resizable(false)
        .collapsible(true)
        .default_open(true)
        .show(ctx, |ui| {
            // ── Frame-time block ─────────────────────────────────────
            let avg = sampler.recent_avg_total(60);
            let p95 = sampler.recent_p95_total(60);
            let fps = avg.and_then(|a| {
                let secs = a.as_secs_f64();
                (secs > 0.0).then_some(1.0 / secs)
            });
            ui.label(
                egui::RichText::new(match fps {
                    Some(f) => format!("FPS  {f:>6.1}"),
                    None => "FPS    —".into(),
                })
                .text_style(egui::TextStyle::Monospace)
                .strong(),
            );
            ui.label(
                egui::RichText::new(format!("avg  {:>6.2} ms", avg.map(ms).unwrap_or(0.0),))
                    .text_style(egui::TextStyle::Monospace),
            );
            ui.label(
                egui::RichText::new(format!("p95  {:>6.2} ms", p95.map(ms).unwrap_or(0.0),))
                    .text_style(egui::TextStyle::Monospace),
            );
            ui.separator();

            // ── Per-category block ───────────────────────────────────
            for &cat in Category::ALL {
                let v = sampler.recent_avg_category(cat, 60);
                ui.label(
                    egui::RichText::new(format!(
                        "{:<13} {:>6.2} ms",
                        cat.label(),
                        v.map(ms).unwrap_or(0.0),
                    ))
                    .text_style(egui::TextStyle::Monospace),
                );
            }
            ui.separator();

            // ── RAM ──────────────────────────────────────────────────
            ui.label(
                egui::RichText::new(match rss_kib {
                    Some(kib) => {
                        let mib = kib as f64 / 1024.0;
                        format!("RSS  {mib:>6.1} MiB")
                    }
                    None => "RSS    —".into(),
                })
                .text_style(egui::TextStyle::Monospace),
            );
            ui.separator();

            // ── GPU / memory block (W.3) — the soak's visual twin ────
            let vram_mib =
                (gpu.decoded_bytes as u64 + gpu.texture_bytes) as f64 / (1024.0 * 1024.0);
            ui.label(
                egui::RichText::new(format!("VRAM {vram_mib:>6.1} MiB"))
                    .text_style(egui::TextStyle::Monospace),
            )
            .on_hover_text(
                "Estimate: decoded asset bytes + GPU texture cache (RGBA8). \
                Same memory the soak harness regresses.",
            );
            ui.label(
                egui::RichText::new(format!(
                    "tex   {:>4}  {:>3} up/f",
                    gpu.texture_count, gpu.uploads_last_frame
                ))
                .text_style(egui::TextStyle::Monospace),
            )
            .on_hover_text("Live entity textures and uploads (create/update) last frame.");
            ui.label(
                egui::RichText::new(format!("draws {:>4}/f", gpu.draws_last_frame))
                    .text_style(egui::TextStyle::Monospace),
            )
            .on_hover_text("Entity draw calls last frame (one per visible quad).");
            ui.separator();

            // ── Sparkline-ish histogram (last 120 frame totals) ──────
            sparkline(ui, sampler);
            ui.separator();

            // ── Actions ──────────────────────────────────────────────
            ui.horizontal(|ui| {
                if ui
                    .button("Export snapshot")
                    .on_hover_text(format!(
                        "Writes the ring buffer to {}/perf-<ts>.json in chrome-tracing \
                         format. Open in chrome://tracing or perfetto.",
                        crate::perf::snapshot_dir().display()
                    ))
                    .clicked()
                {
                    export_clicked = true;
                }
                ui.label(
                    egui::RichText::new(format!("{} frames", sampler.history_len()))
                        .color(crate::ui::theme::secondary(ui))
                        .small(),
                );
            });
        });
    export_clicked.then_some(ExportRequest)
}

fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}

/// Mini bar histogram of the last 120 frame totals. Tall bars
/// indicate stutters. Width and height are deliberately small so the
/// overlay stays compact.
fn sparkline(ui: &mut egui::Ui, sampler: &PerfSampler) {
    const N: usize = 120;
    const W: f32 = 180.0;
    const H: f32 = 28.0;
    let (rect, _) = ui.allocate_exact_size(egui::vec2(W, H), egui::Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, 2.0, ui.visuals().extreme_bg_color);
    let samples: Vec<Duration> = sampler.history().rev().take(N).map(|s| s.total).collect();
    if samples.is_empty() {
        return;
    }
    // Scale: peg the bar height to the worst frame in the window;
    // skylines move dynamically. A horizontal line at 16.7 ms (60 fps
    // target) gives the eye a stable anchor.
    let max = samples
        .iter()
        .copied()
        .max()
        .unwrap_or(Duration::from_millis(16));
    let max_ms = ms(max).max(16.7);
    let bar_w = W / samples.len() as f32;
    let bar_color = ui.visuals().text_color();
    for (i, s) in samples.iter().rev().enumerate() {
        let h = (ms(*s) / max_ms) as f32 * H;
        let x = rect.left() + i as f32 * bar_w;
        let bar = egui::Rect::from_min_max(
            egui::pos2(x, rect.bottom() - h),
            egui::pos2(x + bar_w.max(1.0), rect.bottom()),
        );
        painter.rect_filled(bar, 0.0, bar_color);
    }
    // 16.7 ms reference line.
    let target_y = rect.bottom() - (16.7 / max_ms) as f32 * H;
    painter.line_segment(
        [
            egui::pos2(rect.left(), target_y),
            egui::pos2(rect.right(), target_y),
        ],
        egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(220, 180, 60)),
    );
}
