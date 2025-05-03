use clap::Parser;

mod cli;
mod generate;
mod genreqs;
mod util;

fn main() -> anyhow::Result<()> {
    cli::dispatch_cmd(cli::Cli::parse())
}
