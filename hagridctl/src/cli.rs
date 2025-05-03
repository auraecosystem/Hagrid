use std::path::PathBuf;
use clap::{Parser, Subcommand, ValueEnum};
use crate::{import, config::HagridConfig};

#[derive(Parser)]
#[command(version, about, long_about = None)]
pub(crate) struct Cli {
    #[arg(short = 'c', long = "config", default_value = "Rocket.toml")]
    /// Sets a custom config file
    pub(crate) file: PathBuf,
    #[arg(value_enum, value_name = "ENVIRONMENT", default_value_t = DeploymentEnvironment::Production)]
    pub(crate) env: DeploymentEnvironment,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Import keys into Hagrid
    Import {
        #[arg(required = true)]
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

pub(crate) fn dispatch_cmd(cli: &Cli, config: &HagridConfig) -> anyhow::Result<()> {
    match &cli.command {
        Command::Import { keyring_files } => import::do_import(&config, keyring_files.to_owned())
    }
}
