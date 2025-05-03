use clap::Parser;

mod cli;
mod config;
mod import;

fn main() -> anyhow::Result<()> {
    let cli = &cli::Cli::parse();

    cli::dispatch_cmd(cli, &config::load(cli)?)
}
