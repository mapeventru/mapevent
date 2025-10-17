use arc_swap::ArcSwap;
use axum::response::IntoResponse;
use hyper::StatusCode;
use log::{info, warn};
use serde::Deserialize;
use std::collections::hash_map::DefaultHasher;
use std::fmt::Debug;
use std::hash::{Hash, Hasher};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use tokio::fs;
use tracing_subscriber::fmt::format::{Format, Pretty};
use tracing_subscriber::fmt::Layer;
use tracing_subscriber::layer::Layered;
use tracing_subscriber::reload;
use tracing_subscriber::EnvFilter;
use tracing_subscriber::Registry;

type LogHandle =
    reload::Handle<EnvFilter, Layered<Layer<Registry, Pretty, Format<Pretty>>, Registry>>;

#[derive(Deserialize, Clone, Debug)]
pub struct AppConfig {
    pub max_search_radius: f64,
    pub max_page_size: usize,
    pub min_user_post_score: u32,
    pub log_level: String,
}

impl AppConfig {
    pub fn get_hash(&self) -> u64 {
        let mut hasher = DefaultHasher::new();
        self.max_search_radius.to_bits().hash(&mut hasher);
        self.max_page_size.to_be().hash(&mut hasher);
        self.min_user_post_score.to_be().hash(&mut hasher);
        self.log_level.hash(&mut hasher);
        hasher.finish()
    }
}

pub async fn load_config(path: &PathBuf) -> anyhow::Result<AppConfig> {
    let config_str = fs::read_to_string(path).await?;
    Ok(serde_json::from_str(&config_str)?)
}

pub async fn watch_config(
    config: Arc<ArcSwap<AppConfig>>,
    handler: &LogHandle,
    path: PathBuf,
) -> anyhow::Result<()> {
    loop {
        match load_config(&path).await {
            Ok(new_config) => {
                let current_hash = config.load().get_hash();
                let new_hash = new_config.get_hash();

                if new_hash != current_hash {
                    config.store(Arc::new(new_config));
                    set_log_level(handler, config.load().log_level.to_owned()).await;
                    info!("Config reloaded");
                }
            }
            Err(e) => {
                warn!("Failed to reload config: {}", e);
            }
        }
        tokio::time::sleep(Duration::from_secs(30)).await;
    }
}

pub async fn set_log_level(handler: &LogHandle, level: String) -> impl IntoResponse {
    let new_filter = match level.to_lowercase().as_str() {
        "error" => EnvFilter::new("error"),
        "warn" => EnvFilter::new("warn"),
        "info" => EnvFilter::new("info"),
        "debug" => EnvFilter::new("debug"),
        "trace" => EnvFilter::new("trace"),
        _ => return (StatusCode::BAD_REQUEST, "Invalid log level").into_response(),
    };

    if let Err(e) = handler.reload(new_filter) {
        tracing::error!("Failed to reload log level: {}", e);
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to change log level",
        )
            .into_response();
    }

    (StatusCode::OK, format!("Log level changed to {}", level)).into_response()
}
