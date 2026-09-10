use std::{path::PathBuf, time::SystemTime};

use anyhow::Result;

use crate::{config::Config, engine::scan_all, notify, output};

pub struct CheckArgs {
    pub config_path: PathBuf,
    pub json: bool,
    pub notify: bool,
}

pub fn run(args: CheckArgs) -> Result<()> {
    let config = Config::load(&args.config_path)?;
    let policies = config.policies()?;
    let violations = scan_all(&policies, SystemTime::now())?;
    if args.json {
        output::print_json(&violations)?;
    } else {
        output::print_human(&policies, &violations);
    }

    if args.notify && !violations.is_empty() {
        notify::notify(
            "filewarden policy",
            &format!("{} file(s) violate retention policy", violations.len()),
        )?;
    }

    Ok(())
}
