use std::path::PathBuf;
use clap::Parser;
use hagrid_database::{KeyDatabase, Query};

#[derive(Parser)]
#[command(
    version,
    name = "hagrid-delete",
    about = "Deletes (address, key)-binding(s), and/or a key(s).",
    long_about = None,
)]
pub(crate) struct Cli {
    /// Base directory.
    pub(crate) base: PathBuf,

    /// E-Mail address, Fingerprint, or KeyID of the TPK to delete.
    /// If a Fingerprint or KeyID is given, --all is implied.
    pub(crate) query: Query,

    #[arg(long)]
    /// Also delete all bindings.
    pub(crate) all_bindings: bool,

    #[arg(long)]
    /// Also delete all bindings and the key.
    pub(crate) all: bool,
}

pub(crate) fn dispatch_cmd(cli: &Cli, db: &KeyDatabase) -> anyhow::Result<()> {
    crate::delete::delete(db, &cli.query, cli.all_bindings, cli.all)
}

pub(crate) fn print_errors(e: anyhow::Error) {
    eprint!("{}", e);
    let mut cause = e.source();
    while let Some(c) = cause {
        eprint!(":\n  {}", c);
        cause = c.source();
    }
    eprintln!();
}
