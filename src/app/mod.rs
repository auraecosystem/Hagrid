pub mod config;

pub fn run() {
    crate::web::run().unwrap_or_else(|e| eprintln!("Hagrid Error: {e}"))
}
