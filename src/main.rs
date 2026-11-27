mod cli;
mod cmake;
mod project;

use anyhow::Result;
use clap::Parser;

fn main() -> Result<()> {
    let cli = cli::Cli::parse();

    match cli.command {
        cli::Commands::New {
            name,
            no_tests,
            build,
            standard,
        } => {
            project::create(&name, !no_tests, standard)?;

            if build {
                cmake::build(&std::path::PathBuf::from(&name), false)?;
            }
        }

        cli::Commands::Build { path, release } => {
            cmake::build(&path, release)?;
        }

        cli::Commands::Clean { path } => {
            cmake::clean(&path)?;
        }
    }

    Ok(())
}
