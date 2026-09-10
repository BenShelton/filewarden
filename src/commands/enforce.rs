use std::{path::PathBuf, time::SystemTime};

use anyhow::{Context, Result};

use crate::{
    config::Config,
    engine::scan_all,
    notify, output,
    trash_backend::{SystemTrash, TrashBackend},
};

pub struct EnforceArgs {
    pub config_path: PathBuf,
    pub dry_run: bool,
    pub json: bool,
    pub notify: bool,
}

pub fn run(args: EnforceArgs) -> Result<()> {
    let config = Config::load(&args.config_path)?;
    let policies = config.policies()?;
    let violations = scan_all(&policies, SystemTime::now())?;
    if args.json {
        output::print_json(&violations)?;
    } else {
        output::print_human(&policies, &violations);
    }

    if args.dry_run {
        if args.notify && !violations.is_empty() {
            notify::notify(
                "filewarden dry run",
                &format!("{} file(s) would be moved to Trash", violations.len()),
            )?;
        }
        return Ok(());
    }

    let backend = SystemTrash;
    let mut trashed = 0usize;
    for violation in &violations {
        backend
            .trash(&violation.path)
            .with_context(|| format!("enforcement stopped after trashing {trashed} file(s)"))?;
        trashed += 1;
    }

    if !args.json {
        println!("Moved {trashed} file(s) to Trash.");
    }
    if args.notify && trashed > 0 {
        notify::notify(
            "filewarden policy",
            &format!("Moved {trashed} file(s) to Trash"),
        )?;
    }
    Ok(())
}
