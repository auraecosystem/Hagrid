use crate::{config, delete, import};
use clap::{Parser, Subcommand, ValueEnum};
use hagrid_database::Query;
use std::path::PathBuf;

#[derive(Parser)]
#[command(version, about, long_about = None)]
pub(crate) struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Delete (address, key)-binding(s), and/or a key(s).
    Delete {
        #[arg(long)]
        /// Also delete all bindings.
        all_bindings: bool,

        #[arg(long)]
        /// Also delete all bindings and the key.
        all: bool,

        /// Base directory.
        base: PathBuf,

        /// E-Mail address, Fingerprint, or KeyID of the TPK to delete.
        /// If a Fingerprint or KeyID is given, --all is implied.
        query: Query,
    },
    /// Import keys into Hagrid
    Import {
        #[arg(short = 'c', long = "config", default_value = "Rocket.toml")]
        /// Sets a custom config file
        file: PathBuf,

        #[arg(value_enum, value_name = "ENVIRONMENT", default_value_t = DeploymentEnvironment::Production)]
        env: DeploymentEnvironment,

        #[arg(required = true, last = true)]
        keyring_files: Vec<PathBuf>,
    },
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
pub(crate) enum DeploymentEnvironment {
    #[value(alias = "prod")]
    Production,
    #[value(alias = "stage")]
    Staging,
    #[value(alias = "dev")]
    Development,
}

pub(crate) fn dispatch_cmd(cli: Cli) -> anyhow::Result<()> {
    match cli.command {
        Command::Delete {
            base,
            query,
            all_bindings,
            all,
        } => delete::run(base, &query, all_bindings, all),
        Command::Import {
            file,
            env,
            keyring_files,
        } => import::run(&config::load(file, env)?, keyring_files),
    }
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
