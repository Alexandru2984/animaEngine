//! Internationalisation backed by Project Fluent.
//!
//! `init()` populates one [`FluentBundle`] per supported locale from
//! the `locales/*.ftl` files baked into the binary via `include_str!`.
//! Lookup goes through [`t`], which falls back to English when the
//! active locale doesn't carry the key — there's no "missing string"
//! state visible to the user.
//!
//! Switching locales is constant-time: [`set_locale`] swaps an
//! `Arc<FluentBundle>` behind an `RwLock`; no FTL reparse, no atlas
//! invalidation. The UI re-renders on the next frame and picks up the
//! new strings naturally.
//!
//! ## Why Fluent
//!
//! - Plural rules built in: a count is said as its number needs —
//!   `{ $n -> [one] … [few] … *[many] … }` in Polish, `[0]` for none
//! - Message references (e.g. `welcome = Hi { $user }. -> { app-name }`)
//!   make the strings stay coherent when a localizer iterates
//! - The runtime overhead vs raw HashMap lookups is negligible at our
//!   scale (a few hundred lookups per frame)
//!
//! ## Adding a key
//!
//! 1. Edit `locales/en.ftl` — English is the source of truth.
//! 2. Drop the same key into every other locale with the best
//!    translation you have. Missing keys are not an error — Fluent
//!    falls back to English silently, but the test
//!    `every_locale_covers_every_en_key` will fail in CI to remind
//!    you to translate.
//!
//! ## Adding a locale
//!
//! 1. Drop a new `xx.ftl` (or `xx-YY.ftl`) in `locales/`.
//! 2. Append the code to [`SUPPORTED`].
//! 3. Append an `include_str!` arm in `load_source`.

use std::sync::{Arc, OnceLock, RwLock};

use fluent::{concurrent::FluentBundle, FluentArgs, FluentResource};
use unic_langid::LanguageIdentifier;

/// Tuple `(code, display_name_in_that_language)` for each locale we
/// ship strings for. The UI picker reads `display_name` so users see
/// their own language in their own script.
pub const SUPPORTED: &[(&str, &str)] = &[
    ("en", "English"),
    ("ro", "Română"),
    ("es", "Español"),
    ("de", "Deutsch"),
    ("fr", "Français"),
    ("it", "Italiano"),
    ("pt-BR", "Português (BR)"),
    ("pl", "Polski"),
    ("nl", "Nederlands"),
    ("ja", "日本語"),
];

/// Fallback locale code. Every key must exist here; missing entries in
/// other locales transparently bubble up to this bundle.
pub const FALLBACK: &str = "en";

struct State {
    /// Currently-active locale code (from [`SUPPORTED`]).
    active: String,
    /// Bundle for the active locale.
    active_bundle: Arc<FluentBundle<FluentResource>>,
    /// Bundle for the fallback locale (`en`). Kept hot so [`t`] can
    /// chase missing keys without an allocation per lookup.
    fallback_bundle: Arc<FluentBundle<FluentResource>>,
}

static STATE: OnceLock<RwLock<State>> = OnceLock::new();

/// Initialize the i18n subsystem. Picks the initial locale from
/// `requested`, falling back to whatever `LANG` / `LC_ALL` envs name,
/// and ultimately to English if nothing matches. Idempotent — calling
/// twice is a no-op (the second locale wins anyway via
/// [`set_locale`]).
pub fn init(requested: Option<&str>) {
    let initial = resolve(requested);

    let fallback_bundle = Arc::new(build_bundle(FALLBACK));
    let active_bundle = if initial == FALLBACK {
        fallback_bundle.clone()
    } else {
        Arc::new(build_bundle(&initial))
    };

    let _ = STATE.set(RwLock::new(State {
        active: initial,
        active_bundle,
        fallback_bundle,
    }));
}

/// Whether [`init`] has run: before it, [`t`] gives only markers.
pub fn ready() -> bool {
    STATE.get().is_some()
}

/// Lookup a key with no arguments. Returns the key itself, wrapped in
/// `?` markers, if even the fallback bundle doesn't carry it — so a
/// typo shows up loud in the UI rather than silently rendering an
/// empty label.
pub fn t(key: &str) -> String {
    t_with(key, None)
}

/// Lookup with positional arguments. Same fallback semantics as [`t`].
pub fn t_args(key: &str, args: &FluentArgs<'_>) -> String {
    t_with(key, Some(args))
}

/// Something to tell the user: a message in the `.ftl` files and its
/// arguments, said in their language where it is shown ([`Msg::said`])
/// and in English where it is logged (`Display`) — a log is read by
/// whoever helps, whatever their language. A system's or a library's
/// own words, which no `.ftl` holds, travel as they are ([`Msg::text`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Msg {
    /// A message id, and its arguments by name.
    Said {
        id: &'static str,
        args: Vec<(&'static str, String)>,
    },
    /// Words as they are.
    Text(String),
}

impl Msg {
    /// The message `id`, with no arguments yet.
    pub fn new(id: &'static str) -> Self {
        Self::Said {
            id,
            args: Vec::new(),
        }
    }

    /// With the argument `name` set to `value`.
    #[must_use]
    pub fn arg(mut self, name: &'static str, value: impl ToString) -> Self {
        if let Self::Said { args, .. } = &mut self {
            args.push((name, value.to_string()));
        }
        self
    }

    /// Words as they are, said the same in every language.
    pub fn text(words: impl Into<String>) -> Self {
        Self::Text(words.into())
    }

    /// In the user's language.
    pub fn said(&self) -> String {
        match self {
            Self::Said { id, args } => t_args(id, &fluent_args(args)),
            Self::Text(words) => words.clone(),
        }
    }
}

fn fluent_args<'a>(args: &'a [(&'static str, String)]) -> FluentArgs<'a> {
    let mut out = FluentArgs::new();
    for (name, value) in args {
        out.set(*name, value.as_str());
    }
    out
}

impl std::fmt::Display for Msg {
    /// In English, for the log.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Said { id, args } => {
                static ENGLISH: OnceLock<FluentBundle<FluentResource>> = OnceLock::new();
                let english = ENGLISH.get_or_init(|| build_bundle(FALLBACK));
                match format_in(english, id, Some(&fluent_args(args))) {
                    Some(words) => f.write_str(&words),
                    None => write!(f, "?{id}?"),
                }
            }
            Self::Text(words) => f.write_str(words),
        }
    }
}

impl std::error::Error for Msg {}

impl From<String> for Msg {
    fn from(words: String) -> Self {
        Self::Text(words)
    }
}

impl From<&str> for Msg {
    fn from(words: &str) -> Self {
        Self::Text(words.to_string())
    }
}

fn t_with(key: &str, args: Option<&FluentArgs<'_>>) -> String {
    let Some(state) = STATE.get() else {
        // Subsystem not initialised — return the raw key so we still
        // render something and the bug is obvious.
        return format!("?{key}?");
    };
    // Recover from a poisoned lock instead of panicking. `t` runs on
    // every frame from every panel, so a panic here would take the
    // render thread down. The locked data is just three Arcs; the
    // bundles themselves are immutable once built and a poisoned
    // reader holds valid bundle Arcs — safe to read through.
    let guard = state
        .read()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(formatted) = format_in(&guard.active_bundle, key, args) {
        return formatted;
    }
    if let Some(formatted) = format_in(&guard.fallback_bundle, key, args) {
        return formatted;
    }
    format!("?{key}?")
}

fn format_in(
    bundle: &FluentBundle<FluentResource>,
    key: &str,
    args: Option<&FluentArgs<'_>>,
) -> Option<String> {
    let message = bundle.get_message(key)?;
    let pattern = message.value()?;
    let mut errors = Vec::new();
    let rendered = bundle.format_pattern(pattern, args, &mut errors);
    // Fluent inserts invisible directional isolates around interpolated
    // values; strip them so the strings copy cleanly when the user
    // pastes them into a bug report.
    Some(strip_isolates(&rendered))
}

fn strip_isolates(s: &str) -> String {
    s.chars()
        .filter(|c| !matches!(*c, '\u{2068}' | '\u{2069}'))
        .collect()
}

/// The locale `requested` names — the config's `locale` — or else the
/// one `LANG` / `LC_ALL` name, or else English.
fn resolve(requested: Option<&str>) -> String {
    // Reject an explicit `requested` code that isn't supported, but log
    // it — a config tampered with (or a typo'd CLI flag) shouldn't
    // silently fall back. The env-var path is intentionally quieter
    // because `LANG=fr_FR.UTF-8` on a non-French build is normal user
    // behaviour, not an anomaly.
    if let Some(code) = requested {
        if !code_is_supported(code) {
            tracing::warn!(
                "Requested locale {:?} is not in the SUPPORTED list; falling back",
                code,
            );
        }
    }
    requested
        .map(|s| s.to_string())
        .or_else(detect_from_env)
        .filter(|code| code_is_supported(code))
        .unwrap_or_else(|| FALLBACK.to_string())
}

/// Switch to the locale the config asks for now, resolved as at start
/// ([`init`]): a reload of `config.toml` — edited by hand, or replaced by
/// a restored backup — with another `locale`, or none.
pub fn apply(requested: Option<&str>) {
    set_locale(&resolve(requested));
}

/// Switch to a different locale. Silently no-ops if `code` is not in
/// [`SUPPORTED`] — the UI picker only emits valid codes so this is a
/// defensive fallback for direct callers.
pub fn set_locale(code: &str) {
    if !code_is_supported(code) {
        tracing::warn!(
            "set_locale ignored unsupported code {:?}; active locale unchanged",
            code,
        );
        return;
    }
    let Some(state) = STATE.get() else { return };
    // Recover from a poisoned lock — symmetric with `t()` above.
    // Bundles are rebuildable so even a previously-poisoned writer
    // can't have left the inner state inconsistent.
    let mut guard = state
        .write()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if guard.active == code {
        return;
    }
    guard.active = code.to_string();
    guard.active_bundle = if code == FALLBACK {
        guard.fallback_bundle.clone()
    } else {
        Arc::new(build_bundle(code))
    };
}

/// Currently-active locale code from [`SUPPORTED`].
pub fn current_locale() -> String {
    STATE
        .get()
        .map(|s| {
            s.read()
                .map(|g| g.active.clone())
                .unwrap_or_else(|_| FALLBACK.to_string())
        })
        .unwrap_or_else(|| FALLBACK.to_string())
}

fn code_is_supported(code: &str) -> bool {
    SUPPORTED.iter().any(|(c, _)| *c == code)
}

/// Best-effort scan of locale environment variables. Strips the
/// `.UTF-8` suffix and rewrites `pt_BR` → `pt-BR` so the codes line up
/// with [`SUPPORTED`].
fn detect_from_env() -> Option<String> {
    for var in &["LANG", "LC_ALL", "LC_MESSAGES"] {
        if let Ok(raw) = std::env::var(var) {
            if let Some(code) = normalise_env_locale(&raw) {
                return Some(code);
            }
        }
    }
    None
}

fn normalise_env_locale(raw: &str) -> Option<String> {
    let head = raw.split('.').next().unwrap_or("");
    let normalised = head.replace('_', "-");
    if normalised.is_empty() || normalised.eq_ignore_ascii_case("c") {
        return None;
    }
    // Match exactly first (handles `pt-BR`); then by language prefix
    // (`fr-FR` -> `fr`) so the user can avoid a perfect match.
    if code_is_supported(&normalised) {
        return Some(normalised);
    }
    let lang_only = normalised
        .split('-')
        .next()
        .unwrap_or(&normalised)
        .to_string();
    if code_is_supported(&lang_only) {
        return Some(lang_only);
    }
    None
}

// ─── bundle construction ──────────────────────────────────────────────

fn build_bundle(code: &str) -> FluentBundle<FluentResource> {
    let langid: LanguageIdentifier = code.parse().unwrap_or_else(|_| FALLBACK.parse().unwrap());
    let source = load_source(code);
    let resource = FluentResource::try_new(source.to_string())
        .expect("locale FTL file has a syntax error — caught by every_locale_parses");
    let mut bundle = FluentBundle::new_concurrent(vec![langid]);
    // Disable Unicode bidi isolation by configuration too. We already
    // strip the codepoints, but turning it off here prevents the parser
    // from emitting them in the first place — small perf win.
    bundle.set_use_isolating(false);
    bundle
        .add_resource(resource)
        .expect("locale FTL file has duplicate keys — caught by every_locale_parses");
    bundle
}

fn load_source(code: &str) -> &'static str {
    match code {
        "en" => include_str!("locales/en.ftl"),
        "ro" => include_str!("locales/ro.ftl"),
        "es" => include_str!("locales/es.ftl"),
        "de" => include_str!("locales/de.ftl"),
        "fr" => include_str!("locales/fr.ftl"),
        "it" => include_str!("locales/it.ftl"),
        "pt-BR" => include_str!("locales/pt-BR.ftl"),
        "pl" => include_str!("locales/pl.ftl"),
        "nl" => include_str!("locales/nl.ftl"),
        "ja" => include_str!("locales/ja.ftl"),
        _ => include_str!("locales/en.ftl"),
    }
}

#[cfg(test)]
mod tests {

    /// A chord spelled out in prose has to be a real default binding,
    /// written exactly the way the app displays it in that language.
    ///
    /// Five strings name chords in words — the coach marks, the palette
    /// footer, the what's-new panel — and each is duplicated across ten
    /// locales. Change a default binding and forty-odd sentences quietly
    /// start lying, in languages nobody on the project reads. Nothing
    /// links the prose to `Action::default_chords()` except this.
    ///
    /// It also pins the spelling. German once had "Strg+K" and "Ctrl+K"
    /// in one file, so one shortcut wore two names one panel apart (R39).
    /// The display is localised now, so the prose must use the locale's
    /// own modifier names: German `Ctrl+K` fails here just as a stale
    /// binding does.
    #[test]
    fn chords_named_in_prose_match_the_displayed_default_bindings() {
        use crate::keybindings::{Action, KeyBindings, ModifierNames};

        let bindings = KeyBindings::default();
        let english = build_bundle(FALLBACK);

        let mut problems: Vec<String> = Vec::new();
        for (locale, _) in SUPPORTED {
            let bundle = build_bundle(locale);
            let name = |key: &str| -> std::borrow::Cow<'static, str> {
                format_in(&bundle, key, None)
                    .or_else(|| format_in(&english, key, None))
                    .expect("key-mod-* exists in en")
                    .into()
            };
            let names = ModifierNames {
                ctrl: name("key-mod-ctrl"),
                shift: name("key-mod-shift"),
                alt: name("key-mod-alt"),
                sup: name("key-mod-super"),
                keys: Some(crate::keybindings::KeyLabels::from(name)),
            };
            let displayed: HashSet<String> = Action::ALL
                .iter()
                .flat_map(|a| bindings.chords_for(*a))
                .map(|c| c.display_str(&names))
                .collect();

            // Chord-shaped runs, anchored on a modifier name — the locale's
            // own or the English one, so a locale that slipped back into
            // English is caught too. Bare words would sweep up ordinary prose.
            let prefixes = [
                format!("{}+", names.ctrl),
                format!("{}+", names.shift),
                "Ctrl+".to_string(),
                "Shift+".to_string(),
            ];
            let text = load_source(locale);
            for token in text.split(|c: char| c.is_whitespace() || c == '(' || c == ')') {
                let token = token.trim_end_matches([',', '.', '·', '。', '、', '؟', '?', '!']);
                if !prefixes.iter().any(|p| token.starts_with(p.as_str())) {
                    continue;
                }
                // "Ctrl+A/C/V" is egui's own editing set, not one of ours.
                if token.contains('/') {
                    continue;
                }
                if !displayed.contains(token) {
                    problems.push(format!(
                        "{locale}: `{token}` is not how this locale displays any default binding"
                    ));
                }
            }
        }
        assert!(problems.is_empty(), "{problems:#?}");
    }

    /// The onboarding tip's whole job is "here are the five tabs, go find
    /// them", so it has to name them the way the tabs are actually
    /// labelled — in every locale, not just English.
    ///
    /// Five names were wrong across four languages: German told you to
    /// open "Tastenkürzel" and "Inspector" while the tabs read
    /// "Kurzbefehle" and "Inspektor", Italian said "Inspector" for
    /// "Ispettore", Japanese said キー割り当て for ショートカット, and Dutch
    /// said "Uiterlijk" for "Weergave" (R38). Nothing catches this by
    /// reading one file: it is a cross-reference between two strings that
    /// are translated independently.
    #[test]
    fn the_onboarding_tip_names_the_tabs_as_they_are_labelled() {
        const TAB_KEYS: &[&str] = &[
            "settings-tab-inspector",
            "settings-tab-scene",
            "settings-tab-library",
            "settings-tab-appearance",
            "settings-tab-keybindings",
        ];
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/i18n/locales");
        let mut problems: Vec<String> = Vec::new();

        for entry in std::fs::read_dir(&root).expect("locales dir").flatten() {
            let path = entry.path();
            if path.extension().is_some_and(|e| e != "ftl") {
                continue;
            }
            let locale = path.file_stem().unwrap().to_string_lossy().into_owned();
            let text = std::fs::read_to_string(&path).expect("locale is readable");
            let value = |key: &str| -> Option<String> {
                text.lines()
                    .find_map(|l| l.strip_prefix(&format!("{key} = ")))
                    .map(|v| v.trim().to_string())
            };
            let Some(tip) = value("onboarding-tabs") else {
                problems.push(format!("{locale}: no onboarding-tabs"));
                continue;
            };
            for key in TAB_KEYS {
                match value(key) {
                    Some(label) if tip.contains(&label) => {}
                    Some(label) => problems.push(format!(
                        "{locale}: the tip does not mention the {key} tab, labelled {label:?}"
                    )),
                    None => problems.push(format!("{locale}: no {key}")),
                }
            }
        }
        assert!(problems.is_empty(), "{problems:#?}");
    }

    /// A message that declares `{ $var }` must never be rendered through
    /// plain `t()` — Fluent has no value to substitute and prints the
    /// placeholder, so the user sees a literal `{$path}` on screen.
    ///
    /// Two of these shipped: the Library tab's "create one at …" empty
    /// state (R32) and the Inspector's script-path hint (R34), plus two
    /// Shimeji toasts that only appear on a failure path, which is
    /// exactly where nobody looks. Reading the sources from a test is
    /// unusual, but this class is invisible to the compiler — the key is
    /// a string, and `t` and `t_args` differ only in whether an argument
    /// was passed.
    #[test]
    fn placeholder_messages_are_never_rendered_without_arguments() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let ftl = std::fs::read_to_string(root.join("src/i18n/locales/en.ftl"))
            .expect("en.ftl is the reference locale");

        // `key = value`, plus Fluent's indented continuation lines.
        let mut with_placeholders: Vec<String> = Vec::new();
        let mut current: Option<(String, String)> = None;
        let flush = |cur: &mut Option<(String, String)>, out: &mut Vec<String>| {
            if let Some((k, v)) = cur.take() {
                if v.contains("{ $") || v.contains("{$") {
                    out.push(k);
                }
            }
        };
        for line in ftl.lines() {
            if line.starts_with(char::is_whitespace) {
                if let Some((_, v)) = current.as_mut() {
                    v.push_str(line);
                }
                continue;
            }
            flush(&mut current, &mut with_placeholders);
            if let Some((k, v)) = line.split_once(" = ") {
                if !k.starts_with('#') && !k.is_empty() {
                    current = Some((k.to_string(), v.to_string()));
                }
            }
        }
        flush(&mut current, &mut with_placeholders);
        assert!(
            !with_placeholders.is_empty(),
            "parsed no placeholder messages — the .ftl format must have changed"
        );

        let mut sources = String::new();
        let mut stack = vec![root.join("src")];
        while let Some(dir) = stack.pop() {
            for entry in std::fs::read_dir(&dir)
                .expect("readable source dir")
                .flatten()
            {
                let path = entry.path();
                if path.is_dir() {
                    stack.push(path);
                } else if path.extension().is_some_and(|e| e == "rs") {
                    sources.push_str(&std::fs::read_to_string(&path).unwrap_or_default());
                }
            }
        }

        // `t_args("k")` cannot match: the byte before `("` is `s`, not `t`.
        let offenders: Vec<&String> = with_placeholders
            .iter()
            .filter(|k| sources.contains(&format!("t(\"{k}\")")))
            .collect();
        assert!(
            offenders.is_empty(),
            "these carry a placeholder but are rendered with plain t(): {offenders:?}"
        );
    }
    use super::*;
    use std::collections::HashSet;

    /// Every shipped locale must parse and accept all keys without
    /// errors. A `try_new` failure here means a translator typo'd a
    /// brace or a quoted string.
    #[test]
    fn every_locale_parses() {
        for (code, _) in SUPPORTED {
            let source = load_source(code);
            FluentResource::try_new(source.to_string())
                .unwrap_or_else(|_| panic!("locale {code} has FTL syntax errors"));
        }
    }

    /// English is the canonical key set. Every other locale must
    /// translate the same keys so a missing translation can't go
    /// unnoticed.
    #[test]
    fn every_locale_covers_every_en_key() {
        let en_keys: HashSet<String> = collect_keys("en");
        for (code, _) in SUPPORTED {
            if *code == "en" {
                continue;
            }
            let keys = collect_keys(code);
            let missing: Vec<_> = en_keys.difference(&keys).collect();
            assert!(
                missing.is_empty(),
                "locale {code} is missing keys: {missing:?}",
            );
        }
    }

    fn collect_keys(code: &str) -> HashSet<String> {
        let source = load_source(code);
        let mut out = HashSet::new();
        for line in source.lines() {
            let trimmed = line.trim_start();
            if trimmed.starts_with('#') || trimmed.is_empty() {
                continue;
            }
            // Top-level FTL message lines start with the key followed by
            // optional whitespace and `=`. Continuations are indented.
            if line.starts_with(char::is_whitespace) {
                continue;
            }
            if let Some(eq) = line.find('=') {
                let key = line[..eq].trim();
                if !key.is_empty() && !key.contains(' ') {
                    out.insert(key.to_string());
                }
            }
        }
        out
    }

    /// Concatenate every `.rs` file under `src/` so a test can ask whether
    /// a string literal appears anywhere in the crate.
    fn all_rust_source() -> String {
        fn walk(dir: &std::path::Path, out: &mut String) {
            let Ok(entries) = std::fs::read_dir(dir) else {
                return;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    walk(&path, out);
                } else if path.extension().is_some_and(|e| e == "rs") {
                    if let Ok(text) = std::fs::read_to_string(&path) {
                        out.push_str(&text);
                        out.push('\n');
                    }
                }
            }
        }
        let mut out = String::new();
        walk(
            &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
            &mut out,
        );
        out
    }

    /// Every English key must actually be *used*. `every_locale_covers_
    /// every_en_key` proves translations exist; nothing proved the app
    /// asks for them.
    ///
    /// It shipped translated-but-unreferenced keys in all ten locales
    /// while the UI drew hardcoded English instead: the whole behaviour
    /// picker (`behavior-idle`, `-walk`, `-follow`, `-wander`, `-bounce`)
    /// and the Appearance theme row (`appearance-theme-label`). Every
    /// locale looked complete and the screen was still in English.
    ///
    /// Keys are only ever named by string literal — `Action::i18n_key`
    /// and friends return `&'static str` out of a match — so scanning the
    /// sources for the quoted key is sufficient.
    #[test]
    fn every_en_key_is_referenced_in_the_source() {
        let source = all_rust_source();
        let mut unused: Vec<String> = collect_keys("en")
            .into_iter()
            .filter(|key| !source.contains(&format!("\"{key}\"")))
            .collect();
        unused.sort();
        assert!(
            unused.is_empty(),
            "these en.ftl keys are translated in every locale but never \
             referenced — the UI is probably drawing hardcoded English \
             instead: {unused:?}",
        );
    }

    /// Every message the code names exists, in English at least: a key
    /// mistyped in `t("…")` or `Msg::new("…")` shows the user `?key?`.
    /// Only literal keys are checked — test code aside, where a missing
    /// key can be the point.
    #[test]
    fn every_key_the_source_names_exists() {
        let keys: std::collections::BTreeSet<String> = collect_keys("en").into_iter().collect();
        let mut missing = Vec::new();
        fn scan(
            dir: &std::path::Path,
            keys: &std::collections::BTreeSet<String>,
            missing: &mut Vec<String>,
        ) {
            for entry in std::fs::read_dir(dir).expect("src is readable").flatten() {
                let path = entry.path();
                if path.is_dir() {
                    scan(&path, keys, missing);
                    continue;
                }
                if path.extension().is_none_or(|e| e != "rs") {
                    continue;
                }
                let text = std::fs::read_to_string(&path).expect("source is readable");
                let body = text.split("\n#[cfg(test)]").next().unwrap_or("");
                for call in ["t(\"", "t_args(\"", "Msg::new(\"", "i18n_key: \""] {
                    for (at, _) in body.match_indices(call) {
                        // `t(` only as a call of its own, not `set(`, `get(`…
                        if call == "t(\"" || call == "t_args(\"" {
                            let before = body[..at].chars().next_back();
                            if before.is_some_and(|c| c.is_alphanumeric() || c == '_') {
                                continue;
                            }
                        }
                        let rest = &body[at + call.len()..];
                        let Some(end) = rest.find('"') else { continue };
                        let key = &rest[..end];
                        let looks_like_a_key = !key.is_empty()
                            && key
                                .chars()
                                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
                        if looks_like_a_key && !keys.contains(key) {
                            let line = body[..at].lines().count();
                            missing.push(format!("{}:{line}: {key}", path.display()));
                        }
                    }
                }
            }
        }
        scan(
            &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
            &keys,
            &mut missing,
        );
        assert!(
            missing.is_empty(),
            "keys named but not in en.ftl: {missing:#?}"
        );
    }

    /// Each language addresses the user one way throughout.
    ///
    /// German mixed "Ziehen Sie ein PNG …" in the tour with "Klicke eine
    /// Entität an" one panel away; Dutch had "uw" in older strings and "je"
    /// in newer ones; Spanish switched between "haz clic" and "haga clic".
    /// Strings were translated at different times, some by machine, and
    /// nothing compared them. Now German and Dutch keep the formal
    /// register their older strings use, and Spanish the informal one its
    /// majority and current software use; a new string that slips fails
    /// here.
    ///
    /// Only unambiguous words are listed — pronouns, and Spanish formal
    /// imperatives. Informal German imperatives like "Klicke" are too
    /// close to other words to match reliably; the pronouns catch most
    /// slips. French, Italian, Portuguese, Polish and Romanian were
    /// already consistent.
    #[test]
    fn each_language_keeps_one_register() {
        const WRONG_REGISTER: &[(&str, &[&str])] = &[
            (
                "de",
                &[
                    "du", "dich", "dir", "dein", "deine", "deinen", "deiner", "deinem", "deines",
                ],
            ),
            ("nl", &["je", "jij", "jou", "jouw"]),
            (
                "es",
                &[
                    "usted",
                    "ustedes",
                    "haga",
                    "pulse",
                    "suelte",
                    "arrastre",
                    "seleccione",
                    "pegue",
                    "reintente",
                    "vea",
                    "elija",
                ],
            ),
        ];
        let mut hits = Vec::new();
        for (code, words) in WRONG_REGISTER {
            for (n, line) in load_source(code).lines().enumerate() {
                if line.trim_start().starts_with('#') {
                    continue;
                }
                let lower = line.to_lowercase();
                // `_` joins, so an identifier like ANIMA_ASSETS_DIR stays
                // one word instead of yielding a "dir".
                let found = lower
                    .split(|c: char| !(c.is_alphabetic() || c == '_'))
                    .any(|w| words.contains(&w));
                if found {
                    hits.push(format!("{code}.ftl:{}: {line}", n + 1));
                }
            }
        }
        assert!(hits.is_empty(), "{hits:#?}");
    }

    /// Each language says each thing one way. A pass over 1.5's strings
    /// found the engine's word "entity" in eleven English messages beside
    /// "character" in fifty, the same in every language — and translations
    /// saying "entity" where the English did not; Romanian "overlay" six
    /// times and "suprapunere" five; French, Spanish, Italian and
    /// Portuguese a native word for the overlay twice beside "overlay"
    /// nine times; the tray called two things in French, Italian and
    /// Dutch. Each language now keeps the word most of its messages use
    /// (French its standard "zone de notification"); a new message that
    /// drifts fails here, and says which word to use.
    ///
    /// Matched in each message's text, never its id, case aside: by word
    /// beginnings in Latin scripts, as text in Japanese or a phrase.
    #[test]
    fn each_language_keeps_its_words() {
        const DRIFT: &[(&str, &[(&str, &str)])] = &[
            ("en", &[("entity", "character"), ("entities", "characters")]),
            (
                "ro",
                &[
                    ("entitate", "personaj"),
                    ("entităț", "personaje"),
                    ("overlay", "suprapunere"),
                ],
            ),
            ("de", &[("entität", "Figur")]),
            (
                "fr",
                &[
                    ("entité", "personnage"),
                    ("superposition", "overlay"),
                    ("barre système", "zone de notification"),
                ],
            ),
            (
                "es",
                &[("entidad", "personaje"), ("superposición", "overlay")],
            ),
            (
                "it",
                &[
                    ("entità", "personaggio"),
                    ("sovrapposizion", "overlay"),
                    ("tray", "area di notifica"),
                    ("vassoio", "area di notifica"),
                ],
            ),
            (
                "pt-BR",
                &[("entidade", "personagem"), ("sobreposição", "overlay")],
            ),
            (
                "nl",
                &[
                    ("entiteit", "figuur"),
                    ("personage", "figuur"),
                    ("tray", "systeemvak"),
                ],
            ),
            ("pl", &[("element", "postać")]),
            ("ja", &[("エンティティ", "キャラクター")]),
        ];
        let mut hits = Vec::new();
        for (code, drift) in DRIFT {
            for (n, line) in load_source(code).lines().enumerate() {
                if line.trim_start().starts_with('#') {
                    continue;
                }
                // The text only: an id like `action-hide-overlay` is not
                // a word the user reads.
                let text = line
                    .split_once(" = ")
                    .map_or(line, |(_, v)| v)
                    .to_lowercase();
                let words: Vec<&str> = text.split(|c: char| !c.is_alphabetic()).collect();
                for (avoid, instead) in *drift {
                    let latin_word = avoid
                        .chars()
                        .all(|c| c.is_alphabetic() && c.len_utf8() <= 2);
                    let found = if latin_word {
                        words.iter().any(|w| w.starts_with(avoid))
                    } else {
                        text.contains(avoid)
                    };
                    if found {
                        hits.push(format!(
                            "{code}.ftl:{}: {avoid:?} — say {instead:?}: {line}",
                            n + 1
                        ));
                    }
                }
            }
        }
        assert!(hits.is_empty(), "{hits:#?}");
    }

    /// No toast may be built from untranslated text.
    ///
    /// Toasts are the one UI surface assembled in plain Rust rather than a
    /// panel, which is how four of them stayed English in every language:
    /// "Loaded preset" on winit and the three hot-reload messages on both
    /// backends — the Wayland copy even carried a comment saying adding
    /// keys to one backend only would make things worse. A toast now takes
    /// a `t(…)` / `t_args(…)` result; a string literal or a `format!` in
    /// its place fails here.
    ///
    /// Test modules are skipped: they queue raw strings on purpose.
    #[test]
    fn no_toast_is_built_from_untranslated_text() {
        fn scan(dir: &std::path::Path, hits: &mut Vec<String>) {
            for entry in std::fs::read_dir(dir).expect("src is readable").flatten() {
                let path = entry.path();
                if path.is_dir() {
                    scan(&path, hits);
                    continue;
                }
                if path.extension().is_none_or(|e| e != "rs") {
                    continue;
                }
                let text = std::fs::read_to_string(&path).expect("source is readable");
                let body = text.split("\n#[cfg(test)]").next().unwrap_or("");
                for method in [".info(", ".success(", ".warn(", ".error("] {
                    for (at, _) in body.match_indices(method) {
                        let arg = body[at + method.len()..].trim_start();
                        if arg.starts_with('"') || arg.starts_with("format!(") {
                            let line = body[..at].lines().count();
                            hits.push(format!("{}:{line}", path.display()));
                        }
                    }
                }
            }
        }
        let mut hits = Vec::new();
        scan(
            &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
            &mut hits,
        );
        assert!(hits.is_empty(), "toasts with untranslated text: {hits:#?}");
    }

    /// Map each message key to the multiset of `$variable` references in
    /// its value (continuation lines included). Used to prove every
    /// locale interpolates exactly the arguments English does.
    fn collect_message_vars(code: &str) -> std::collections::BTreeMap<String, Vec<String>> {
        let source = load_source(code);
        let mut out: std::collections::BTreeMap<String, Vec<String>> =
            std::collections::BTreeMap::new();
        let mut cur: Option<String> = None;
        let push_vars = |bucket: &mut Vec<String>, text: &str| {
            // Fluent placeable variable refs look like `{ $name }`; the
            // identifier is `$` + an FTL identifier (alnum / - / _).
            let bytes = text.as_bytes();
            let mut i = 0;
            while i < bytes.len() {
                if bytes[i] == b'$' {
                    let start = i + 1;
                    let mut j = start;
                    while j < bytes.len()
                        && (bytes[j].is_ascii_alphanumeric()
                            || bytes[j] == b'_'
                            || bytes[j] == b'-')
                    {
                        j += 1;
                    }
                    if j > start {
                        bucket.push(text[start..j].to_string());
                    }
                    i = j;
                } else {
                    i += 1;
                }
            }
        };
        for line in source.lines() {
            let trimmed = line.trim_start();
            if trimmed.starts_with('#') || trimmed.is_empty() {
                continue;
            }
            if line.starts_with(char::is_whitespace) {
                // continuation of the current message
                if let Some(k) = &cur {
                    push_vars(out.get_mut(k).unwrap(), line);
                }
                continue;
            }
            if let Some(eq) = line.find('=') {
                let key = line[..eq].trim();
                if !key.is_empty() && !key.contains(' ') {
                    let bucket = out.entry(key.to_string()).or_default();
                    push_vars(bucket, &line[eq + 1..]);
                    cur = Some(key.to_string());
                    continue;
                }
            }
            cur = None;
        }
        // Which arguments, not how often: a message said one way for one
        // and another for many (`{ $n -> … }`) names `n` in each variant,
        // and Polish has three variants where English has two.
        for v in out.values_mut() {
            v.sort();
            v.dedup();
        }
        out
    }

    /// A locale that drops or renames a `{ $var }` would silently render
    /// a broken string (or the literal variable name) at runtime. Every
    /// locale must reference exactly the same arguments per key as
    /// English does.
    #[test]
    fn every_locale_matches_en_placeholder_args() {
        let en = collect_message_vars("en");
        for (code, _) in SUPPORTED {
            if *code == "en" {
                continue;
            }
            let loc = collect_message_vars(code);
            for (key, en_vars) in &en {
                if en_vars.is_empty() {
                    continue;
                }
                let loc_vars = loc.get(key).cloned().unwrap_or_default();
                assert_eq!(
                    *en_vars, loc_vars,
                    "locale {code} key `{key}` interpolates {loc_vars:?} but en uses {en_vars:?}",
                );
            }
        }
    }

    #[test]
    fn normalise_strips_charset_suffix() {
        assert_eq!(normalise_env_locale("en_US.UTF-8"), Some("en".to_string()));
        assert_eq!(normalise_env_locale("ro_RO.UTF-8"), Some("ro".to_string()));
        assert_eq!(
            normalise_env_locale("pt_BR.UTF-8"),
            Some("pt-BR".to_string()),
        );
    }

    #[test]
    fn normalise_drops_c_locale() {
        assert!(normalise_env_locale("C").is_none());
        assert!(normalise_env_locale("c.UTF-8").is_none());
        assert!(normalise_env_locale("").is_none());
    }

    #[test]
    fn normalise_falls_back_to_language_only() {
        // We don't ship en-GB explicitly, so it should fall back to en.
        assert_eq!(normalise_env_locale("en_GB"), Some("en".to_string()));
        // ko isn't supported at all → None.
        assert!(normalise_env_locale("ko_KR").is_none());
    }

    /// Smoke test the full lookup pipeline. Initialising twice in
    /// tests is fine because [`init`] is a no-op once `STATE` is set,
    /// but we route through `set_locale` to switch.
    /// A count is said as the language says that number: "1 asset" in
    /// English, "2 postacie" but "5 postaci" in Polish, "20 de personaje"
    /// in Romanian, and nothing about pins when there were none. Until
    /// 1.5 each language had one plural for every number past one —
    /// "Ațipește 60 minute" in the Romanian tray, "1 assets indexed".
    #[test]
    fn a_count_takes_the_form_its_number_needs() {
        fn say(code: &str, key: &str, var: &str, n: i64) -> String {
            let bundle = build_bundle(code);
            let message = bundle.get_message(key).expect(key);
            let mut args = FluentArgs::new();
            args.set(var, n);
            args.set("name", "HDMI-1");
            let mut errors = Vec::new();
            let said = bundle.format_pattern(message.value().expect(key), Some(&args), &mut errors);
            assert!(errors.is_empty(), "{code} {key}: {errors:?}");
            said.into_owned()
        }
        assert_eq!(say("en", "library-count", "n", 1), "1 asset indexed");
        assert_eq!(say("en", "library-count", "n", 7), "7 assets indexed");
        assert_eq!(
            say("en", "monitor-unplugged-toast", "n", 0),
            "Monitor HDMI-1 disconnected."
        );
        assert_eq!(say("pl", "entity-count-plural", "n", 3), "3 postacie");
        assert_eq!(say("pl", "entity-count-plural", "n", 5), "5 postaci");
        assert_eq!(say("pl", "entity-count-plural", "n", 22), "22 postacie");
        assert_eq!(
            say("pl", "palette-snooze-minutes", "minutes", 15),
            "Drzemka na 15 minut"
        );
        assert_eq!(say("ro", "entity-count-plural", "n", 19), "19 personaje");
        assert_eq!(say("ro", "entity-count-plural", "n", 20), "20 de personaje");
        assert_eq!(
            say("ro", "palette-snooze-minutes", "minutes", 15),
            "Ațipește 15 minute"
        );
        assert_eq!(
            say("ro", "palette-snooze-minutes", "minutes", 60),
            "Ațipește 60 de minute"
        );
        assert!(say("ro", "error-too-many-characters", "max", 64)
            .starts_with("Pot fi cel mult 64 de personaje pe ecran"));
        assert_eq!(
            say("ja", "shimeji-imported-toast", "n", 0),
            "HDMI-1 をインポートしました"
        );
        // Every language says the counted messages for every number.
        for (code, _) in SUPPORTED {
            for n in [0, 1, 2, 5, 12, 21, 22, 60, 101] {
                for (key, var) in [
                    ("entity-count-plural", "n"),
                    ("library-count", "n"),
                    ("monitor-unplugged-toast", "n"),
                    ("shimeji-imported-toast", "n"),
                    ("palette-snooze-minutes", "minutes"),
                ] {
                    let said = say(code, key, var, n);
                    assert!(!said.contains('{'), "{code} {key} {n}: {said}");
                }
            }
        }
    }

    #[test]
    fn t_round_trips_through_english() {
        init(Some("en"));
        // app-name is the first key in every locale.
        assert_eq!(t("app-name"), "animaEngine");
    }

    #[test]
    fn t_falls_back_when_key_missing_in_active_locale() {
        init(Some("en"));
        set_locale("ro");
        // app-name lives in ro too; if a future translator drops it,
        // the lookup still resolves via the fallback bundle.
        let value = t("app-name");
        assert!(!value.starts_with('?'), "got fallback marker: {value}");
    }

    #[test]
    fn t_returns_marker_for_unknown_key() {
        init(Some("en"));
        let v = t("definitely-not-a-real-key");
        assert!(v.starts_with('?') && v.ends_with('?'));
    }
}
