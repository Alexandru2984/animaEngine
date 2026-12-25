//! Whether the desktop asks for less motion — what `prefers-reduced-motion`
//! is to a web page (WCAG 2.3.3). Read when the app starts and followed
//! while it runs; Reduce motion in Appearance is the app's own switch, and
//! either one is enough ([`reduced`]).
//!
//! - Linux and the BSDs: the Settings portal, `org.freedesktop.appearance`
//!   `reduced-motion` (1 = less motion), and GNOME's `enable-animations`
//!   where a portal has no such key; changes come as `SettingChanged`.
//!   Without a portal (a bare session, the test rig's private bus) the
//!   desktop asks for nothing.
//! - Windows: `SPI_GETCLIENTAREAANIMATION` (Settings → Accessibility →
//!   Visual effects → Animation effects), looked at every few seconds.
use std::sync::atomic::{AtomicBool, Ordering};

static DESKTOP_ASKS: AtomicBool = AtomicBool::new(false);

/// Reduced motion now: asked for in Appearance, or by the desktop.
pub fn reduced(global: &crate::config::GlobalConfig) -> bool {
    global.reduced_motion || desktop_asks()
}

/// Whether the desktop asks for less motion, as last heard.
pub fn desktop_asks() -> bool {
    DESKTOP_ASKS.load(Ordering::Relaxed)
}

fn set_desktop_asks(asks: bool) {
    if DESKTOP_ASKS.swap(asks, Ordering::Relaxed) != asks {
        tracing::info!(
            "The desktop {} less motion",
            if asks {
                "asks for"
            } else {
                "no longer asks for"
            }
        );
    }
}

/// Start following the desktop's preference, on a thread of its own.
/// Once a process; the first answer comes within a moment of the start,
/// and the frames read it as they are drawn.
pub fn watch() {
    static STARTED: std::sync::Once = std::sync::Once::new();
    STARTED.call_once(|| {
        let spawned = std::thread::Builder::new()
            .name("anima-motion-pref".into())
            .spawn(follow);
        if let Err(e) = spawned {
            tracing::debug!("Desktop motion preference not followed: {e}");
        }
    });
}

/// Of a Settings portal value, whether it says less motion: `None` for a
/// setting that says nothing about it. Values may come wrapped in variants
/// (`Read` wraps them twice).
#[cfg(unix)]
fn says_less_motion(namespace: &str, key: &str, value: &zbus::zvariant::Value<'_>) -> Option<bool> {
    use zbus::zvariant::Value;
    let mut value = value;
    while let Value::Value(inner) = value {
        value = inner;
    }
    match (namespace, key, value) {
        ("org.freedesktop.appearance", "reduced-motion", Value::U32(n)) => Some(*n == 1),
        ("org.gnome.desktop.interface", "enable-animations", Value::Bool(on)) => Some(!on),
        _ => None,
    }
}

#[cfg(unix)]
fn follow() {
    use futures_lite::StreamExt;
    let followed = async_io::block_on(async {
        let conn = zbus::Connection::session().await?;
        let proxy = zbus::Proxy::new(
            &conn,
            "org.freedesktop.portal.Desktop",
            "/org/freedesktop/portal/desktop",
            "org.freedesktop.portal.Settings",
        )
        .await?;
        // Listen first, then read: a change in between is not lost.
        let mut changes = proxy.receive_signal("SettingChanged").await?;
        let mut has_standard_key = false;
        for (namespace, key) in [
            ("org.freedesktop.appearance", "reduced-motion"),
            ("org.gnome.desktop.interface", "enable-animations"),
        ] {
            let reply = proxy.call_method("Read", &(namespace, key)).await;
            let Ok(reply) = reply else { continue };
            let Ok(value) = reply.body().deserialize::<zbus::zvariant::OwnedValue>() else {
                continue;
            };
            if let Some(asks) = says_less_motion(namespace, key, &value) {
                set_desktop_asks(asks);
                has_standard_key |= namespace == "org.freedesktop.appearance";
                // The standard key, where there is one, says it all.
                if has_standard_key {
                    break;
                }
            }
        }
        while let Some(message) = changes.next().await {
            let Ok((namespace, key, value)) =
                message
                    .body()
                    .deserialize::<(String, String, zbus::zvariant::OwnedValue)>()
            else {
                continue;
            };
            let gnome_only = namespace == "org.gnome.desktop.interface";
            if has_standard_key && gnome_only {
                continue;
            }
            if let Some(asks) = says_less_motion(&namespace, &key, &value) {
                set_desktop_asks(asks);
            }
        }
        Ok::<(), zbus::Error>(())
    });
    if let Err(e) = followed {
        tracing::debug!("No desktop motion preference (Settings portal): {e}");
    }
}

#[cfg(windows)]
fn follow() {
    use windows_sys::Win32::Foundation::BOOL;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SystemParametersInfoW, SPI_GETCLIENTAREAANIMATION,
    };
    loop {
        let mut animations: BOOL = 1;
        // SAFETY: SPI_GETCLIENTAREAANIMATION writes one BOOL through the
        // pointer, which points at `animations` for the call's length.
        let ok = unsafe {
            SystemParametersInfoW(
                SPI_GETCLIENTAREAANIMATION,
                0,
                (&mut animations as *mut BOOL).cast(),
                0,
            )
        };
        if ok != 0 {
            set_desktop_asks(animations == 0);
        }
        std::thread::sleep(std::time::Duration::from_secs(5));
    }
}

#[cfg(not(any(unix, windows)))]
fn follow() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn the_portal_values_are_read_as_the_desktops_say_them() {
        use zbus::zvariant::Value;
        let appearance = "org.freedesktop.appearance";
        let gnome = "org.gnome.desktop.interface";
        assert_eq!(
            says_less_motion(appearance, "reduced-motion", &Value::U32(1)),
            Some(true)
        );
        assert_eq!(
            says_less_motion(appearance, "reduced-motion", &Value::U32(0)),
            Some(false)
        );
        assert_eq!(
            says_less_motion(gnome, "enable-animations", &Value::Bool(false)),
            Some(true)
        );
        assert_eq!(
            says_less_motion(gnome, "enable-animations", &Value::Bool(true)),
            Some(false)
        );
        // `Read` wraps the value twice.
        let wrapped = Value::Value(Box::new(Value::Value(Box::new(Value::U32(1)))));
        assert_eq!(
            says_less_motion(appearance, "reduced-motion", &wrapped),
            Some(true)
        );
        // Other settings, and a key of the wrong type, say nothing.
        assert_eq!(
            says_less_motion(appearance, "color-scheme", &Value::U32(1)),
            None
        );
        assert_eq!(
            says_less_motion(appearance, "reduced-motion", &Value::Bool(true)),
            None
        );
    }

    #[test]
    fn either_the_app_or_the_desktop_is_enough() {
        let mut global = crate::config::GlobalConfig::default();
        set_desktop_asks(false);
        assert!(!reduced(&global));
        global.reduced_motion = true;
        assert!(reduced(&global));
        global.reduced_motion = false;
        set_desktop_asks(true);
        assert!(reduced(&global));
        set_desktop_asks(false);
    }
}
