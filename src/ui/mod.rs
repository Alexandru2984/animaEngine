//! egui-based immediate-mode UI integrated with the wgpu sprite pipeline.
//!
//! `EguiRenderer` is the bridge between winit events, the egui context, and
//! the wgpu renderer. App constructs it once in `resumed()`, forwards window
//! events through `handle_event` before running its own input logic, and
//! invokes `render` after `WgpuRenderer::render` so the UI sits on top of
//! sprites.
//!
//! UI itself is defined in `panels` and friends — `EguiRenderer` does not
//! know what's being painted, only how to paint it.

pub mod accessible;
pub mod banner;
pub mod collapse;
pub mod effects;
mod egui_renderer;
pub mod focus;
pub mod icons;
pub mod keyboard;
pub mod motion;
pub mod onboarding;
pub mod panels;
pub mod perf_overlay;
pub mod speech;
pub mod states;
pub mod surface_egui;
pub mod theme;
pub mod toasts;
pub mod whats_new;

pub use banner::Warning;
pub use collapse::CollapseState;
pub use egui_renderer::EguiRenderer;
pub use keyboard::Action;
pub use onboarding::OnboardingProgress;
pub use theme::{Palette, Theme};
pub use toasts::ToastQueue;
