use std::{fs::read_to_string, sync::LazyLock};

use ahash::{HashMap, RandomState};
use anyhow::Context;
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct EndpointConfig {
    pub path: String,
    pub urls: Vec<String>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct Config {
    pub endpoints: HashMap<String, EndpointConfig>,
}

pub fn load_configuration() -> anyhow::Result<Config> {
    let json5 = read_to_string("./config.json5.example");
    let json = read_to_string("./config.json");
    let docker = read_to_string("/etc/randimg/config.json");
    let docker5 = read_to_string("/etc/randimg/config.json5");
    let config_str = match (json5, json, docker, docker5) {
        (Ok(h), _, _, _) => h,
        (_, Ok(j), _, _) => j,
        (_, _, Ok(d), _) => d,
        (_, _, _, Ok(d5)) => d5,
        _ => return Err(anyhow::anyhow!("No configuration file found")),
    };

    let config: Config =
        json5::from_str(&config_str).with_context(|| "Found config file could not be parsed")?;
    Ok(config)
}

pub static CONFIG: LazyLock<Config> = LazyLock::new(|| load_configuration().unwrap());
pub static PATH_ENDPOINT_INDEX: LazyLock<HashMap<String, String>> = LazyLock::new(|| {
    let mut index =
        HashMap::with_capacity_and_hasher(CONFIG.endpoints.len(), RandomState::default());
    for (name, endpoint) in CONFIG.endpoints.iter() {
        index.insert(endpoint.path.to_string(), name.to_string());
    }
    index
});
