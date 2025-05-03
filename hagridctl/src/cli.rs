use std::path::PathBuf;
use std::str::FromStr;
use clap::{App, Arg, ArgMatches, SubCommand};
use crate::{import, config::HagridConfig};

pub(crate) fn app<'a, 'b>() -> App<'a, 'b> {
    App::new("Hagrid Control")
        .version("0.1")
        .about("Control hagrid database externally")
        .arg(
            Arg::with_name("config")
                .short("c")
                .long("config")
                .value_name("FILE")
                .help("Sets a custom config file")
                .takes_value(true),
        )
        .arg(
            Arg::with_name("env")
                .short("e")
                .long("env")
                .value_name("ENVIRONMENT")
                .takes_value(true)
                .default_value("prod")
                .possible_values(&["dev", "stage", "prod"]),
        )
        .subcommand(
            SubCommand::with_name("import")
                .about("Import keys into Hagrid")
                .arg(
                    Arg::with_name("keyring files")
                        .required(true)
                        .multiple(true),
                ),
        )
}

pub(crate) fn dispatch_cmd(matches: &ArgMatches<'_>, config: &HagridConfig) -> anyhow::Result<()> {
    if let Some(matches) = matches.subcommand_matches("import") {
        let keyrings: Vec<PathBuf> = matches
            .values_of_lossy("keyring files")
            .unwrap()
            .iter()
            .map(|arg| PathBuf::from_str(arg).unwrap())
            .collect();
        import::do_import(&config, keyrings)
    } else {
        println!("{}", matches.usage());

        Ok(())
    }
}
