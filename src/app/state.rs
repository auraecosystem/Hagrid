use std::path::PathBuf;

pub struct ApplicationState {
    /// Assets directory, mounted to /assets, served by hagrid or nginx
    pub assets_dir: PathBuf,

    /// XXX
    pub base_uri: String,
    pub base_uri_onion: String,
}
