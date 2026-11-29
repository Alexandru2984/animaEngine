//! `KeyChord` — a (modifier mask, key) pair — plus its serialisation
//! and parsing. Extracted in J.2.
//!
//! The chord format is intentionally TOML-friendly so users can
//! hand-edit `config.toml`. Format: `Ctrl+Shift+A`, with modifiers
//! in canonical order (Ctrl, Shift, Alt, Super) and the key segment
//! parsed by `KeyCode::FromStr`.
//!
//! Modifier aliases accepted on parse: `Control`, `Option`, `Cmd`,
//! `Meta`, `Win` — but `canonical_str` always emits the canonical
//! form so a load → save round-trip stabilises the file.

use super::keys::{KeyCode, ModifierMask};
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::fmt;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct KeyChord {
    pub mods: ModifierMask,
    pub key: KeyCode,
}

impl KeyChord {
    pub const fn new(mods: ModifierMask, key: KeyCode) -> Self {
        Self { mods, key }
    }

    /// Build a chord from egui's per-event input, returning `None`
    /// when the key isn't in our supported set (function keys, etc.).
    /// Used by the rebinding UI to capture the chord the user pressed,
    /// and by the native Wayland loop, which reads egui's event list
    /// directly rather than going through winit.
    pub fn from_egui(key: egui::Key, mods: egui::Modifiers) -> Option<Self> {
        Self::from_egui_event(key, None, mods)
    }

    /// Build a chord from an egui key event, **including its physical key**.
    ///
    /// This is the entry point both the rebinder and the native Wayland
    /// loop should use: `KeyCode::resolve` takes the number row from the
    /// physical position and everything else from the label when it has
    /// one, so the same press records and dispatches as the same chord on
    /// every layout and on both backends. Without the physical key it
    /// degrades to the label alone, which is right on a US layout and
    /// leaves AZERTY's number row unbindable.
    pub fn from_egui_event(
        key: egui::Key,
        physical: Option<egui::Key>,
        mods: egui::Modifiers,
    ) -> Option<Self> {
        Self::from_egui_parts(key, physical, mods, super::keys::super_held())
    }

    /// [`Self::from_egui_event`] with whether Super is held given. egui
    /// carries Super only on macOS (`mac_cmd`): elsewhere a press of
    /// Super+Alt+A arrives as Alt+A, and the global shortcuts are on Super
    /// from 1.5 — so the backends say when it is held
    /// (`keys::set_super_held`), and it is added here.
    pub fn from_egui_parts(
        key: egui::Key,
        physical: Option<egui::Key>,
        mods: egui::Modifiers,
        super_held: bool,
    ) -> Option<Self> {
        // Only `mac_cmd` means Super. `command` does NOT: off macOS egui
        // defines it as an alias for `ctrl`, so treating it as Super
        // turned every Ctrl chord into Ctrl+Super — which matches nothing
        // in the table and cannot be typed. Two things broke on that:
        // Ctrl+M (cycle monitor) and Ctrl+Shift+A (edit mode) were dead on
        // the native Wayland backend, and the Keybindings tab recorded
        // Ctrl+Super+X for any Ctrl chord the user rebound, on *both*
        // backends, persisting a chord that could never fire again (R26).
        // On macOS `mac_cmd` is set for the real Cmd key, so Super still
        // round-trips there.
        let sup = mods.mac_cmd || (!cfg!(target_os = "macos") && super_held);
        let mask = ModifierMask::from_state(mods.ctrl, mods.shift, mods.alt, sup);
        let code = KeyCode::resolve(
            KeyCode::from_egui(key),
            physical.and_then(KeyCode::from_egui),
        )?;
        Some(Self::new(mask, code))
    }

    /// Render the chord in canonical TOML form (`Ctrl+Shift+A`).
    ///
    /// Always the English modifier names, whatever the UI language: this is
    /// the on-disk format, and the stability policy pins it.
    pub fn canonical_str(&self) -> String {
        // `.as_str()` rather than `&…`: `smartstring` (pulled in by `rhai`)
        // legally adds `impl Add<SmartString<_>> for String`, which gives
        // `String`'s `Add` a second candidate. Deref coercion from `&String`
        // to `&str` only fires when there is exactly one, so `s + &string`
        // stops inferring crate-wide. Being explicit is immune to it.
        self.modifier_prefix(&ModifierNames::CANONICAL) + self.key.canonical_str().as_str()
    }

    /// The `Super+Ctrl+Shift+Alt+` prefix both renderings share. Order is
    /// fixed so a chord always round-trips to the same string — parsing
    /// accepts any order, but serialising must not vary.
    fn modifier_prefix(&self, names: &ModifierNames) -> String {
        let mut s = String::new();
        // Super first, as GNOME (Super+Alt), KDE (Meta+Alt) and Windows
        // (Win+Alt) all write it; the rest as they always were.
        for (held, name) in [
            (self.mods.sup(), &names.sup),
            (self.mods.ctrl(), &names.ctrl),
            (self.mods.shift(), &names.shift),
            (self.mods.alt(), &names.alt),
        ] {
            if held {
                s.push_str(name);
                s.push('+');
            }
        }
        s
    }

    /// Render for the UI: arrow glyphs, short key names, and the modifiers
    /// under `names` — [`ModifierNames::localized`] for the current
    /// language, which says `Strg+K` in German (R39). The names are a
    /// parameter so a caller rendering a whole table looks them up once.
    pub fn display_str(&self, names: &ModifierNames) -> String {
        // See `canonical_str` for why this is `.as_str()`.
        self.modifier_prefix(names) + self.key.display_with(names.keys.as_ref()).as_str()
    }
}

/// What the named keys are called on the current language's keyboards —
/// Space, Del, Backspace in English; Leertaste, Entf, Rücktaste in German
/// — from the `key-*` messages. They used to be English in every
/// language, beside modifiers that were translated: `Strg+Del`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyLabels {
    pub escape: Cow<'static, str>,
    pub space: Cow<'static, str>,
    pub tab: Cow<'static, str>,
    pub enter: Cow<'static, str>,
    pub backspace: Cow<'static, str>,
    pub delete: Cow<'static, str>,
    pub home: Cow<'static, str>,
    pub end: Cow<'static, str>,
    pub page_up: Cow<'static, str>,
    pub page_down: Cow<'static, str>,
}

impl KeyLabels {
    /// The current UI language's labels.
    pub fn localized() -> Self {
        Self::from(|key| crate::i18n::t(key).into())
    }

    /// The labels `name` gives for each `key-*` message.
    pub fn from(name: impl Fn(&str) -> Cow<'static, str>) -> Self {
        Self {
            escape: name("key-escape"),
            space: name("key-space"),
            tab: name("key-tab"),
            enter: name("key-enter"),
            backspace: name("key-backspace"),
            delete: name("key-delete"),
            home: name("key-home"),
            end: name("key-end"),
            page_up: name("key-page-up"),
            page_down: name("key-page-down"),
        }
    }
}

/// What each modifier is called: in the config file (always English), or
/// on the keyboard of the current UI language — and, for display there,
/// the named keys too (`keys`; `None` keeps the short English forms).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModifierNames {
    pub ctrl: Cow<'static, str>,
    pub shift: Cow<'static, str>,
    pub alt: Cow<'static, str>,
    pub sup: Cow<'static, str>,
    pub keys: Option<KeyLabels>,
}

impl ModifierNames {
    /// The names `canonical_str` writes and `FromStr` expects.
    pub const CANONICAL: Self = Self {
        ctrl: Cow::Borrowed("Ctrl"),
        shift: Cow::Borrowed("Shift"),
        alt: Cow::Borrowed("Alt"),
        sup: Cow::Borrowed("Super"),
        keys: None,
    };

    /// The current UI language's names, from the `key-mod-*` messages.
    pub fn localized() -> Self {
        Self {
            ctrl: crate::i18n::t("key-mod-ctrl").into(),
            shift: crate::i18n::t("key-mod-shift").into(),
            alt: crate::i18n::t("key-mod-alt").into(),
            // What its keyboards and help call it there.
            sup: if cfg!(windows) {
                "Win".into()
            } else {
                crate::i18n::t("key-mod-super").into()
            },
            keys: Some(KeyLabels::localized()),
        }
    }
}

impl fmt::Display for KeyChord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.canonical_str())
    }
}

#[derive(Debug, Clone, thiserror::Error)]
pub enum ChordParseError {
    #[error("empty chord")]
    Empty,
    #[error("empty key segment in chord")]
    EmptyKey,
    #[error("unknown modifier `{0}`")]
    UnknownModifier(String),
    #[error("unknown key `{0}`")]
    UnknownKey(String),
}

impl FromStr for KeyChord {
    type Err = ChordParseError;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        if s.is_empty() {
            return Err(ChordParseError::Empty);
        }
        // Walk modifier prefixes from the front, stopping at the first
        // segment that isn't a known modifier. The remainder is the
        // key. This handles `+` as a bound key (e.g. `Ctrl+Shift++` →
        // {ctrl+shift, '+'}) without naive `split('+')` ambiguity.
        let mut mods = ModifierMask::NONE;
        let mut rest = s;
        while let Some(plus_idx) = rest.find('+') {
            let prefix = &rest[..plus_idx];
            let bit = match prefix {
                // `Strg` is what a German keyboard prints and what the UI
                // shows in German, so a hand-edited config may well say it.
                // Accepted, never written.
                "Ctrl" | "Control" | "Strg" => ModifierMask::CTRL,
                "Shift" => ModifierMask::SHIFT,
                "Alt" | "Option" => ModifierMask::ALT,
                "Super" | "Cmd" | "Meta" | "Win" => ModifierMask::SUPER,
                _ => break,
            };
            mods |= bit;
            rest = &rest[plus_idx + 1..];
        }
        let key = KeyCode::from_str(rest).map_err(|e| {
            // `Ctrl+Hyper+A`: what stopped the walk is a modifier this
            // build does not know, not a key `Hyper+A`. The variant was
            // never made, and the error named the wrong thing (DEAD-001).
            match rest.split_once('+') {
                Some((first, _)) if !first.is_empty() => {
                    ChordParseError::UnknownModifier(first.to_string())
                }
                _ => e,
            }
        })?;
        Ok(Self { mods, key })
    }
}

impl Serialize for KeyChord {
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.canonical_str())
    }
}

impl<'de> Deserialize<'de> for KeyChord {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        s.parse().map_err(serde::de::Error::custom)
    }
}
