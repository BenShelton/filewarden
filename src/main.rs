use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use filewarden::{
    config::{default_config_path, Config},
    engine::scan_all,
    init, notify, output,
    trash_backend::{SystemTrash, TrashBackend},
};
use std::{path::PathBuf, process::ExitCode, time::SystemTime};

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

fn main() -> ExitCode {
    match run() {
        Ok(code) => ExitCode::from(code),
        Err(err) => {
            eprintln!("error: {err:#}");
            ExitCode::from(1)
        }
    }
}

fn run() -> Result<u8> {
    let cli = Cli::parse();
    let config_path = match cli.config {
        Some(path) => path,
        None => default_config_path()?,
    };

    match cli.command {
        Command::Init { force } => match init::init_config(force) {
            Ok(path) => {
                println!("Created {}", path.display());
                Ok(0)
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                eprintln!("{error}");
                Ok(1)
            }
            Err(error) => {
                eprintln!("Failed to initialise FileWarden: {error}");
                Ok(1)
            }
        },
        Command::Check {
            json,
            notify: should_notify,
        } => {
            let config = Config::load(&config_path)?;
            let policies = config.policies()?;
            let violations = scan_all(&policies, SystemTime::now())?;
            if json {
                output::print_json(&violations)?;
            } else {
                output::print_human(&policies, &violations);
            }

            if should_notify && !violations.is_empty() {
                notify::notify(
                    "filewarden policy",
                    &format!("{} file(s) violate retention policy", violations.len()),
                )?;
            }

            Ok(if violations.is_empty() { 0 } else { 2 })
        }
        Command::Enforce {
            dry_run,
            json,
            notify: should_notify,
        } => {
            let config = Config::load(&config_path)?;
            let policies = config.policies()?;
            let violations = scan_all(&policies, SystemTime::now())?;
            if json {
                output::print_json(&violations)?;
            } else {
                output::print_human(&policies, &violations);
            }

            if dry_run {
                if should_notify && !violations.is_empty() {
                    notify::notify(
                        "filewarden dry run",
                        &format!("{} file(s) would be moved to Trash", violations.len()),
                    )?;
                }
                return Ok(0);
            }

            let backend = SystemTrash;
            let mut trashed = 0usize;
            for violation in &violations {
                backend.trash(&violation.path).with_context(|| {
                    format!("enforcement stopped after trashing {trashed} file(s)")
                })?;
                trashed += 1;
            }

            if !json {
                println!("Moved {trashed} file(s) to Trash.");
            }
            if should_notify && trashed > 0 {
                notify::notify(
                    "filewarden policy",
                    &format!("Moved {trashed} file(s) to Trash"),
                )?;
            }
            Ok(0)
        }
    }
}
