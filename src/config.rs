use config::Config;
use serde::{Deserialize, Serialize};

use anyhow::Error;

#[derive(Debug, Serialize, Deserialize)]
pub struct RiseConfig {
    pub log_level: String,
    pub port: String,
}

impl Default for RiseConfig {
    fn default() -> Self {
        Self {
            log_level: "INFO".to_string(),
            port: "9999".to_string(),
        }
    }
}

pub fn load_config() -> Result<RiseConfig, Error> {
    let cfg_loader: Config = Config::builder()
        .add_source(config::File::with_name(".env"))
        .add_source(config::Environment::with_prefix("RISE"))
        .build()
        .unwrap();
    let cfg = cfg_loader.try_deserialize().expect("Failed to read config");
    Ok(cfg)
}
