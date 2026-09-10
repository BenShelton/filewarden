use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

use filewarden::{
    commands::{self, check::CheckArgs, enforce::EnforceArgs, init::InitArgs},
    config::default_config_path,
};

#[derive(Debug, Parser)]
#[command(
    name = "filewarden",
    version,
    about = "Enforce per-folder file retention policies safely"
)]
struct Cli {
    /// Path to TOML configuration file.
    #[arg(short, long, global = true)]
    config: Option<PathBuf>,

    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Report files that violate retention policy without changing anything.
    Check {
        /// Output machine-readable JSON.
        #[arg(long)]
        json: bool,

        /// Send a macOS notification when violations are found.
        #[arg(long)]
        notify: bool,
    },

    /// Move violating files to the operating system Trash.
    Enforce {
        /// Show what would be trashed, but make no changes.
        #[arg(long)]
        dry_run: bool,

        /// Output machine-readable JSON before enforcement.
        #[arg(long)]
        json: bool,

        /// Send a macOS notification with the result.
        #[arg(long)]
        notify: bool,
    },

    /// Create the default configuration.
    Init {
        /// Overwrite any existing configuration with the default template.
        #[arg(long)]
        force: bool,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let config_path = match cli.config {
        Some(path) => path,
        None => default_config_path()?,
    };

    match cli.command {
        Command::Init { force } => commands::init::run(InitArgs { config_path, force }),
        Command::Check { json, notify } => commands::check::run(CheckArgs {
            config_path,
            json,
            notify,
        }),
        Command::Enforce {
            dry_run,
            json,
            notify,
        } => commands::enforce::run(EnforceArgs {
            config_path,
            dry_run,
            json,
            notify,
        }),
    }
}
