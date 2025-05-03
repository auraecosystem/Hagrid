mod cli;
mod config;
mod import;

fn main() -> anyhow::Result<()> {
    let matches = &cli::app().get_matches();
    let config = config::load(matches);

    cli::dispatch_cmd(matches, &config)
}
