//! Deletes (address, key)-binding(s), and/or a key(s).

mod cli;
mod delete;

use clap::Parser;
use hagrid_database::KeyDatabase;

const ERROR_EXIT_CODE: i32 = 2;

fn main() {
    let Ok(_) = run().map_err(cli::print_errors) else {
        std::process::exit(ERROR_EXIT_CODE);
    };
}

fn run() -> anyhow::Result<()> {
    let cli = &cli::Cli::parse();
    let db = &KeyDatabase::new_file(cli.base.canonicalize()?)?;

    cli::dispatch_cmd(cli, db)
}
