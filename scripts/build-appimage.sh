#!/usr/bin/env bash
# Build a self-contained anima-engine.AppImage.
#
# Usage:
#   scripts/build-appimage.sh
#
# Outputs:
#   build/animaEngine-<version>-x86_64.AppImage
#
# What it does:
#   1. cargo build --release --locked
#   2. Stages the binary + .desktop + icon + metainfo into build/AppDir
#      (re-uses `make install DESTDIR=...` so the layout matches every
#      other packaging path).
#   3. Downloads linuxdeploy once into build/tools/.
#   4. Runs linuxdeploy to bundle library dependencies and pack the
#      AppImage.
#
# Glibc note: the resulting AppImage works on any distro whose glibc is
# at least as old as the one on the build machine. For broad reach build
# on Ubuntu 22.04 (glibc 2.35) or older.

set -euo pipefail

# Resolve repo root regardless of where the script is invoked from.
REPO="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$REPO"
# shellcheck source=scripts/reproducible-env.sh
source scripts/reproducible-env.sh

VERSION="$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)"
ARCH="x86_64"
BUILD_DIR="$REPO/build"
APPDIR="$BUILD_DIR/AppDir"
TOOLS_DIR="$BUILD_DIR/tools"
OUTPUT="$BUILD_DIR/animaEngine-${VERSION}-${ARCH}.AppImage"

# Pinned to a *versioned* linuxdeploy release, not the rolling `continuous`
# tag. `continuous` is republished whenever upstream rebuilds — its asset
# moved on 2026-09-01 — which broke the v1.1.0 release build with a hash
# mismatch. The content pin was doing its job; the problem was pinning a
# source that is allowed to move underneath it. A versioned tag's assets are
# immutable, so tag + hash together are a real guarantee and the release
# pipeline no longer depends on someone else's rebuild schedule.
#
# Bump deliberately: pick a newer tag from
# https://github.com/linuxdeploy/linuxdeploy/releases, download it, review
# the change, then replace both values below.
LINUXDEPLOY_TAG="1-alpha-20251107-1"
LINUXDEPLOY="$TOOLS_DIR/linuxdeploy-${ARCH}.AppImage"
LINUXDEPLOY_URL="https://github.com/linuxdeploy/linuxdeploy/releases/download/${LINUXDEPLOY_TAG}/linuxdeploy-${ARCH}.AppImage"
LINUXDEPLOY_SHA256="c20cd71e3a4e3b80c3483cef793cda3f4e990aca14014d23c544ca3ce1270b4d"

log() { printf '\033[1;34m==>\033[0m %s\n' "$*"; }
die() { printf '\033[1;31merror:\033[0m %s\n' "$*" >&2; exit 1; }

# ── 1) Release build ─────────────────────────────────────────────────
# `cargo auditable` embeds the full dependency list in an ELF section
# (readable with `cargo audit bin` / rexray) — when the tool is
# installed, every shipped binary carries its own SBOM. Without it the
# build is byte-for-byte the classic one. A repeated invocation with
# identical flags is a cargo cache hit, so build-deb.sh and this script
# can both call it cheaply.
log "Building release binary…"
if command -v cargo-auditable >/dev/null 2>&1; then
    cargo auditable build --release --locked
else
    log "cargo-auditable not installed — building without embedded SBOM"
    cargo build --release --locked
fi

if [[ ! -x target/release/anima_engine ]]; then
    die "release binary missing at target/release/anima_engine"
fi

# ── 2) Stage AppDir via the existing Makefile rules ───────────────────
log "Staging AppDir at $APPDIR…"
rm -rf "$APPDIR"
make install DESTDIR="$APPDIR" PREFIX=/usr >/dev/null

# linuxdeploy also expects top-level .desktop + icon as siblings of
# AppRun. We symlink them rather than copy so a single source of truth
# remains under usr/share/.
# 0.3.2 renamed the .desktop file to match the AppStream <id>
# (GNOME Shell 47+ icon-resolution requirement). The symlink target
# follows the new filename; linuxdeploy then uses it as the canonical
# AppImage .desktop entry.
ln -sf usr/share/applications/eu.animaengine.Anima.desktop "$APPDIR/eu.animaengine.Anima.desktop"
ln -sf usr/share/icons/hicolor/scalable/apps/anima-engine.svg "$APPDIR/anima-engine.svg"

# ── 3) Fetch linuxdeploy on demand, content-pinned ───────────────────
# Verify the exact bytes against the committed SHA-256 — of a fresh
# download AND a cached copy. This tool runs with the workspace open and
# its output is checksummed + attested, so an unverified linuxdeploy would
# let a compromised `continuous` artifact certify a malicious AppImage. A
# mismatch aborts rather than trusts.
mkdir -p "$TOOLS_DIR"
verify_linuxdeploy() {
    printf '%s  %s\n' "$LINUXDEPLOY_SHA256" "$LINUXDEPLOY" | sha256sum -c --status
}
if [[ ! -x "$LINUXDEPLOY" ]] || ! verify_linuxdeploy; then
    log "Downloading linuxdeploy…"
    if ! curl -fL -o "$LINUXDEPLOY" "$LINUXDEPLOY_URL"; then
        die "Failed to fetch linuxdeploy. Re-run with network or place the
        AppImage manually at $LINUXDEPLOY."
    fi
    if ! verify_linuxdeploy; then
        die "linuxdeploy SHA-256 mismatch (expected $LINUXDEPLOY_SHA256).
        Upstream 'continuous' may have moved; verify the new artifact and
        update LINUXDEPLOY_SHA256 only if the change is trusted."
    fi
    chmod +x "$LINUXDEPLOY"
fi

# ── 4) Pack ───────────────────────────────────────────────────────────
log "Packing AppImage with linuxdeploy…"
# `--output appimage` triggers the embedded appimagetool step.
# `--executable` lists every binary linuxdeploy should walk for deps.
#
# libxkbcommon is NOT bundled — neither libxkbcommon.so.0, which the
# binary links, nor libxkbcommon-x11.so.0, which winit opens with dlopen()
# for X11 keyboard input.
#
# The base library compiles keymaps from the system's keyboard data in
# /usr/share/X11/xkb, and a copy from the build base falls behind that
# data: the 1.4 from Ubuntu 22.04 logged five errors about symbols it did
# not know (`dead_hamza`) on every start on a current system, and a
# native Wayland compositor hands over keymaps compiled by its own, newer
# libxkbcommon. The x11 library cannot be bundled on its own either: it
# fills the base library's internal structures directly, so the two must
# be the same version — a bundled 1.4 x11 library over a system 1.7 base
# library crashed on the first window.
#
# Every Linux desktop ships the base library (GTK, Qt, mutter, kwin and
# sway depend on it). The x11 one is nearly as universal, but a desktop
# without any Qt app may lack it; the app checks for it before starting
# the X11 path and says which package to install (src/main.rs).

OUTPUT_DIR="$BUILD_DIR" \
ARCH="$ARCH" \
VERSION="$VERSION" \
"$LINUXDEPLOY" \
    --appdir "$APPDIR" \
    --desktop-file "$APPDIR/eu.animaengine.Anima.desktop" \
    --icon-file "$APPDIR/anima-engine.svg" \
    --executable "$APPDIR/usr/bin/anima-engine" \
    --exclude-library 'libxkbcommon.so*' \
    --exclude-library 'libxkbcommon-x11.so*' \
    --output appimage

# Check the exclusion held rather than trust it.
if find "$APPDIR" -name 'libxkbcommon*.so*' | grep -q .; then
    # Where linuxdeploy writes it (OUTPUT_DIR), and the cwd it may use
    # instead: the one it bundled into was left in $BUILD_DIR.
    rm -f "$REPO"/animaEngine*"${ARCH}".AppImage "$BUILD_DIR"/animaEngine*"${ARCH}".AppImage
    die "libxkbcommon was bundled despite the exclusion: $(find "$APPDIR" -name 'libxkbcommon*.so*' | tr '\n' ' ')"
fi

# linuxdeploy writes animaEngine-<version>-x86_64.AppImage into the cwd
# unless OUTPUT_DIR is honored. Move it explicitly to be safe.
shopt -s nullglob
for f in "$REPO"/animaEngine*"${ARCH}".AppImage; do
    mv "$f" "$OUTPUT"
done
shopt -u nullglob

if [[ ! -f "$OUTPUT" ]]; then
    die "AppImage build finished but no output produced. Check linuxdeploy logs above."
fi

log "Built $OUTPUT"
ls -lh "$OUTPUT"
