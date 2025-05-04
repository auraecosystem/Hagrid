use clap::Parser;

mod cli;
mod config;
mod delete;
mod import;

const ERROR_EXIT_CODE: i32 = 2;

fn main() {
    let Ok(_) = run().map_err(cli::print_errors) else {
        std::process::exit(ERROR_EXIT_CODE);
    };
}

fn run() -> anyhow::Result<()> {
    let cli = &cli::Cli::parse();

    cli::dispatch_cmd(cli, &config::load(cli)?)
}
