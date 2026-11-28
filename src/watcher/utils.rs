use std::env;

use futures_util::future::BoxFuture;
use tokio::sync::watch;

use super::types::WindowInfo;
use super::{gnome, kde, x11};

pub type WindowSender = watch::Sender<Option<WindowInfo>>;

/// A window watcher backend: runs until the watcher fails or is dropped.
pub type WatchFn = fn(WindowSender) -> BoxFuture<'static, anyhow::Result<()>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DesktopEnvironment {
    Kde,
    Gnome,
    X11,
    Unknown,
}

impl std::fmt::Display for DesktopEnvironment {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Kde => "kde",
            Self::Gnome => "gnome",
            Self::X11 => "x11",
            Self::Unknown => "unknown",
        })
    }
}

pub struct Watcher {
    pub name: DesktopEnvironment,
    pub watch: WatchFn,
}

fn unsupported(_tx: WindowSender) -> BoxFuture<'static, anyhow::Result<()>> {
    Box::pin(async {
        anyhow::bail!(
            "Unsupported desktop environment (XDG_CURRENT_DESKTOP={})",
            env::var("XDG_CURRENT_DESKTOP").unwrap_or_default()
        )
    })
}

/// Picks the watcher backend for the current desktop once, at startup.
pub fn detect_watcher() -> Watcher {
    let xdg = env::var("XDG_CURRENT_DESKTOP")
        .unwrap_or_default()
        .to_lowercase();
    let session = env::var("DESKTOP_SESSION")
        .unwrap_or_default()
        .to_lowercase();
    let session_type = env::var("XDG_SESSION_TYPE")
        .unwrap_or_default()
        .to_lowercase();

    if xdg.contains("kde") || xdg.contains("plasma") || session.contains("plasma") {
        Watcher {
            name: DesktopEnvironment::Kde,
            watch: |tx| Box::pin(kde::watch(tx)),
        }
    } else if xdg.contains("gnome") || session.contains("gnome") {
        Watcher {
            name: DesktopEnvironment::Gnome,
            watch: |tx| Box::pin(gnome::watch(tx)),
        }
    } else if session_type == "x11" {
        // any other X11 desktop (XFCE, Cinnamon, MATE, i3, ...)
        Watcher {
            name: DesktopEnvironment::X11,
            watch: |tx| Box::pin(x11::watch(tx)),
        }
    } else {
        Watcher {
            name: DesktopEnvironment::Unknown,
            watch: unsupported,
        }
    }
}
