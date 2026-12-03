use anyhow::bail;
use anyhow::Result;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub struct InitArgs {
    pub config_path: PathBuf,
    pub force: bool,
}

pub fn run(args: InitArgs) -> Result<()> {
    match init_config(&args.config_path, args.force) {
        Ok(_) => {
            println!("Created {}", args.config_path.display());
            Ok(())
        }
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => bail!(error),
        Err(error) => bail!("Failed to initialise FileWarden: {error}"),
    }
}

const DEFAULT_CONFIG: &str = r#"# FileWarden configuration
#
# Retention is based on each file's last-modified time.
#
# `fw check` reports files that have exceeded their retention period.
# `fw enforce --dry-run` previews what would be moved to Trash.
# `fw enforce` moves violating files to the macOS Trash.
#
# Paths beginning with `~` refer to your home directory.
# If `exclude` is omitted a default exclude list is used. Use `exclude = []` to disable exclusions.

version = 1

# Example:
#
# [[policies]]
# name = "Downloads"
# path = "~/Downloads"
# retain = "30d"
# recursive = true
#
# Add your own policies below.

"#;

/// Initialise a configuration at an explicit path.
///
/// By default, refuses to overwrite an existing configuration.
/// Pass `force = true` to replace it.
fn init_config(path: &Path, force: bool) -> io::Result<()> {
    if path.exists() && !force {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            format!(
                "configuration already exists at {}\n\
                 use `fw init --force` to overwrite it",
                path.display()
            ),
        ));
    }

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    fs::write(path, DEFAULT_CONFIG)?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn creates_config_and_parent_directories() {
        let dir = tempdir().unwrap();
        let path = dir
            .path()
            .join("nested")
            .join("filewarden")
            .join("config.toml");

        init_config(&path, false).unwrap();

        assert!(path.exists());

        let contents = fs::read_to_string(&path).unwrap();
        assert_eq!(contents, DEFAULT_CONFIG);
    }

    #[test]
    fn refuses_to_overwrite_existing_config() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("config.toml");

        fs::write(&path, "existing config").unwrap();

        let result = init_config(&path, false);

        assert!(result.is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "existing config");
    }

    #[test]
    fn force_overwrites_existing_config() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("config.toml");

        fs::write(&path, "existing config").unwrap();

        init_config(&path, true).unwrap();

        assert_eq!(fs::read_to_string(&path).unwrap(), DEFAULT_CONFIG);
    }

    #[test]
    fn generated_config_is_valid_toml() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("config.toml");

        init_config(&path, false).unwrap();

        let contents = fs::read_to_string(&path).unwrap();

        contents.parse::<toml::Table>().unwrap();
    }
}
