//! Deletes (address, key)-binding(s), and/or a key(s).

mod cli;
mod delete;

use structopt::StructOpt;
use hagrid_database::KeyDatabase;

const ERROR_EXIT_CODE: i32 = 2;

fn main() {
    let Ok(_) = run().map_err(cli::print_errors) else {
        std::process::exit(ERROR_EXIT_CODE);
    };
}

fn run() -> anyhow::Result<()> {
    let opt = &cli::Opt::from_args();
    let db = &KeyDatabase::new_file(opt.base.canonicalize()?)?;

    cli::dispatch_cmd(opt, db)
}
