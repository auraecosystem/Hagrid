//! Deletes (address, key)-binding(s), and/or a key(s).

mod cli;
mod delete;

use structopt::StructOpt;
use hagrid_database::KeyDatabase;

fn main() {
    if let Err(e) = real_main() {
        eprint!("{}", e);
        let mut cause = e.source();
        while let Some(c) = cause {
            eprint!(":\n  {}", c);
            cause = c.source();
        }
        eprintln!();
        ::std::process::exit(2);
    }
}

fn real_main() -> anyhow::Result<()> {
    let opt = &cli::Opt::from_args();
    let db = &KeyDatabase::new_file(opt.base.canonicalize()?)?;

    cli::dispatch_cmd(opt, db)
}
