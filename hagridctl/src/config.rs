use std::fs;
use std::path::PathBuf;
use clap::ArgMatches;
use serde_derive::Deserialize;

#[derive(Deserialize)]
struct HagridConfigs {
    debug: HagridConfig,
    staging: HagridConfig,
    release: HagridConfig,
}

// this is not an exact match - Rocket config has more complicated semantics
// than a plain toml file.
// see also https://github.com/SergioBenitez/Rocket/issues/228
#[derive(Deserialize, Clone)]
pub(crate) struct HagridConfig {
    _template_dir: Option<PathBuf>,
    pub(crate) keys_internal_dir: Option<PathBuf>,
    _keys_external_dir: Option<PathBuf>,
    _assets_dir: Option<PathBuf>,
    _token_dir: Option<PathBuf>,
    _tmp_dir: Option<PathBuf>,
    _maintenance_file: Option<PathBuf>,
}

pub(crate) fn load(matches: &ArgMatches<'_>) -> HagridConfig {
    let config_file = matches.value_of("config").unwrap_or("Rocket.toml");
    let config_data = fs::read_to_string(config_file).unwrap();
    let configs: HagridConfigs = toml::from_str(&config_data).unwrap();

    match matches.value_of("env").unwrap() {
        "dev" => configs.debug,
        "stage" => configs.staging,
        "prod" => configs.release,
        _ => configs.debug,
    }
}
