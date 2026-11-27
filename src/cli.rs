// Interface exposed to the user via the command line.
use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "forge",
    version,
    about = "A simple C++ project scaffolding and CMake build tool"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    // Create a new C++ project.
    New {
        /// Name of the project
        name: String,

        /// Skip generating tests
        #[arg(long, default_value_t = false)]
        no_tests: bool,

        /// Build the project after creation
        #[arg(long, default_value_t = false)]
        build: bool,

        /// C++ standard to use (e.g., c++11, c++14, c++17, c++20)
        #[arg(long, default_value_t = 20)]
        standard: u16,
    },

    /// Build a CMake project
    Build {
        /// Project directory
        #[arg(default_value = ".")]
        path: PathBuf,

        /// Build using the Release configuration
        #[arg(long)]
        release: bool,
    },

    /// Remove generated build files
    Clean {
        /// Project directory
        #[arg(default_value = ".")]
        path: PathBuf,
    },
}
