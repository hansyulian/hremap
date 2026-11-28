use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;
use tokio::sync::watch;

use super::types::WindowInfo;

async fn xprop(args: &[&str]) -> anyhow::Result<String> {
    let output = Command::new("xprop").args(args).output().await?;
    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

// extracts the window id from `_NET_ACTIVE_WINDOW(WINDOW): window id # 0x200000`
// `0x0` (nothing focused) is returned as-is; lines that are not an id give None
fn parse_window_id(line: &str) -> Option<String> {
    let id = line.rsplit('#').next()?.trim();
    id.starts_with("0x").then(|| id.to_string())
}

// returns every double-quoted string in the value part of an xprop line
fn quoted_values(line: &str) -> Vec<String> {
    let value = line.split_once('=').map(|(_, v)| v).unwrap_or("");
    value
        .split('"')
        .skip(1)
        .step_by(2)
        .map(|s| s.replace("\\\"", "\"").replace("\\\\", "\\"))
        .collect()
}

async fn read_window_info(id: &str) -> anyhow::Result<WindowInfo> {
    let out = xprop(&["-id", id, "WM_CLASS", "_NET_WM_NAME", "WM_NAME", "_NET_WM_PID"]).await?;

    let mut wm_class = String::new();
    let mut net_title = String::new();
    let mut legacy_title = String::new();
    let mut pid = 0u32;

    for line in out.lines() {
        if line.starts_with("WM_CLASS") {
            // WM_CLASS is "instance", "class"
            wm_class = quoted_values(line).pop().unwrap_or_default();
        } else if line.starts_with("_NET_WM_NAME") {
            net_title = quoted_values(line).pop().unwrap_or_default();
        } else if line.starts_with("WM_NAME") {
            legacy_title = quoted_values(line).pop().unwrap_or_default();
        } else if line.starts_with("_NET_WM_PID") {
            pid = line
                .rsplit('=')
                .next()
                .and_then(|v| v.trim().parse().ok())
                .unwrap_or(0);
        }
    }

    let title = if net_title.is_empty() { legacy_title } else { net_title };
    Ok(WindowInfo { title, wm_class, pid })
}

async fn publish(tx: &watch::Sender<Option<WindowInfo>>, line: &str) {
    let Some(id) = parse_window_id(line) else {
        return;
    };
    if id == "0x0" {
        tracing::debug!("X11 no active window");
        tx.send(None).ok();
        return;
    }
    match read_window_info(&id).await {
        Ok(info) => {
            tracing::debug!(
                "X11 window activated: class=\"{}\" title=\"{}\" pid={}",
                info.wm_class,
                info.title,
                info.pid
            );
            tx.send(Some(info)).ok();
        }
        // the window may already be gone by the time we query it
        Err(e) => tracing::debug!("Could not read window {}: {}", id, e),
    }
}

pub async fn watch(tx: watch::Sender<Option<WindowInfo>>) -> anyhow::Result<()> {
    // get current window immediately on startup
    if let Ok(out) = xprop(&["-root", "_NET_ACTIVE_WINDOW"]).await {
        publish(&tx, &out).await;
    }

    let mut child = Command::new("xprop")
        .args(["-spy", "-root", "_NET_ACTIVE_WINDOW"])
        .stdout(std::process::Stdio::piped())
        .kill_on_drop(true)
        .spawn()?;

    let stdout = child.stdout.take().unwrap();
    let mut lines = BufReader::new(stdout).lines();

    tracing::debug!("X11 watcher listening for focus changes...");

    while let Some(line) = lines.next_line().await? {
        publish(&tx, &line).await;
    }

    anyhow::bail!("xprop exited unexpectedly");
}
