mod actions;
mod config;
mod io;
mod types;
mod watcher;

use tokio::sync::{mpsc::channel, watch};

use crate::{
    config::{load_raw_config_from_file, parse_runtime_config_from_raw_config},
    types::{RawConfig, RuntimeMacroStep},
    watcher::detect_desktop_environment,
};

#[tokio::main(flavor = "current_thread")]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt().with_timer(tracing_subscriber::fmt::time::LocalTime::rfc_3339()).init();
    tracing::info!("hremap starting...");

    let (window_tx, window_rx) = watch::channel(None);
    let (macro_sender, mut macro_receiver) = channel::<RuntimeMacroStep>(32);

    tracing::debug!("channel initialized");

    let config_path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "config.yaml".to_string());

    tracing::info!("Loading config from: {}", config_path);

    let raw_config: RawConfig = load_raw_config_from_file(&config_path)?;
    let runtime_config = parse_runtime_config_from_raw_config(&raw_config, &macro_sender)?;

    tracing::info!("Config loaded:",);
    tracing::info!("Layer index:");
    for (key, value) in &runtime_config.layer_name_to_index_map {
        println!("    {}: {}", key, value);
    }
    tracing::info!("wm_class search to layer index:");
    for wm_class in &runtime_config.wm_class_searches {
        println!("    {}: {}", wm_class.search, wm_class.layer_index);
    }
    tracing::info!("title search to layer index:");
    for title in &runtime_config.title_searches {
        println!("    {}: {}", title.search, title.layer_index);
    }

    let de = detect_desktop_environment();
    tracing::info!("Detected desktop environment: {}", de);

    tokio::select! {
        result = io::run(window_rx, runtime_config, &mut macro_receiver) => {
            if let Err(e) = result {
                tracing::error!("Input error: {}", e);
            }
        }
        result = async move {
            match de {
                "kde" => watcher::kde::watch(window_tx).await,
                "gnome" => watcher::gnome::watch(window_tx).await,
                _ => Err(anyhow::anyhow!("Unsupported DE: {}", de)),
            }
        } => {
            if let Err(e) = result {
                tracing::error!("Watcher error: {}", e);
            }
        }
        _ = tokio::signal::ctrl_c() => {
            tracing::info!("Ctrl+C received, ungrabbing devices...");
        }
    }

    tracing::debug!("Devices ungrabbed, exiting cleanly.");
    Ok(())
}
