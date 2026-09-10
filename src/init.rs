use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const DEFAULT_CONFIG: &str = r#"# FileWarden configuration
#
# Retention is based on each file's last-modified time.
#
# `fw check` reports files that have exceeded their retention period.
# `fw enforce --dry-run` previews what would be moved to Trash.
# `fw enforce` moves violating files to the macOS Trash.
#
# Paths beginning with `~` refer to your home directory.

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

/// Returns the default FileWarden configuration path.
///
/// ~/.config/filewarden/config.toml
pub fn config_path() -> io::Result<PathBuf> {
    let home = dirs::home_dir().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::NotFound,
            "could not determine the current user's home directory",
        )
    })?;

    Ok(home.join(".config").join("filewarden").join("config.toml"))
}

/// Initialise the default configuration.
///
/// By default, refuses to overwrite an existing configuration.
/// Pass `force = true` to replace it.
pub fn init_config(force: bool) -> io::Result<PathBuf> {
    let path = config_path()?;
    init_config_at(&path, force)?;
    Ok(path)
}

/// Initialise a configuration at an explicit path.
///
/// This function is separated from `init_config` so that it can be tested
/// without modifying the user's real home directory.
pub fn init_config_at(path: &Path, force: bool) -> io::Result<()> {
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

        init_config_at(&path, false).unwrap();

        assert!(path.exists());

        let contents = fs::read_to_string(&path).unwrap();
        assert_eq!(contents, DEFAULT_CONFIG);
    }

    #[test]
    fn refuses_to_overwrite_existing_config() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("config.toml");

        fs::write(&path, "existing config").unwrap();

        let result = init_config_at(&path, false);

        assert!(result.is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "existing config");
    }

    #[test]
    fn force_overwrites_existing_config() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("config.toml");

        fs::write(&path, "existing config").unwrap();

        init_config_at(&path, true).unwrap();

        assert_eq!(fs::read_to_string(&path).unwrap(), DEFAULT_CONFIG);
    }

    #[test]
    fn generated_config_is_valid_toml() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("config.toml");

        init_config_at(&path, false).unwrap();

        let contents = fs::read_to_string(&path).unwrap();

        contents.parse::<toml::Table>().unwrap();
    }
}
