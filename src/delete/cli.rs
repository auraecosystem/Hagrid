use structopt::StructOpt;
use std::path::PathBuf;
use hagrid_database::KeyDatabase;

#[derive(Debug, StructOpt)]
#[structopt(
    name = "hagrid-delete",
    about = "Deletes (address, key)-binding(s), and/or a key(s)."
)]
pub(crate)  struct Opt {
    /// Base directory.
    #[structopt(parse(from_os_str))]
    pub(crate) base: PathBuf,

    /// E-Mail address, Fingerprint, or KeyID of the TPK to delete.
    /// If a Fingerprint or KeyID is given, --all is implied.
    pub(crate) query: String,

    /// Also delete all bindings.
    #[structopt(long = "all-bindings")]
    pub(crate) all_bindings: bool,

    /// Also delete all bindings and the key.
    #[structopt(long = "all")]
    pub(crate) all: bool,
}

pub(crate) fn dispatch_cmd(opts: &Opt, db: &KeyDatabase) -> anyhow::Result<()> {
    crate::delete::delete(&db, &opts.query.parse()?, opts.all_bindings, opts.all)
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
