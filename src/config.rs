use anyhow::{bail, Context, Result};
use serde::Deserialize;
use std::{
    fs,
    path::{Path, PathBuf},
    time::Duration,
};

#[derive(Debug, Deserialize)]
pub struct Config {
    #[serde(default = "default_version")]
    pub version: u32,
    pub policies: Vec<PolicyConfig>,
}

fn default_version() -> u32 {
    1
}

#[derive(Debug, Clone, Deserialize)]
pub struct PolicyConfig {
    pub name: Option<String>,
    pub path: String,
    pub retain: String,
    #[serde(default = "default_true")]
    pub recursive: bool,
    #[serde(default = "default_excludes")]
    pub exclude: Vec<String>,
    #[serde(default)]
    pub follow_symlinks: bool,
}

fn default_true() -> bool {
    true
}

fn default_excludes() -> Vec<String> {
    vec![".DS_Store".to_string(), ".git/**".to_string()]
}

#[derive(Debug, Clone)]
pub struct Policy {
    pub name: String,
    pub path: PathBuf,
    pub retain: Duration,
    pub recursive: bool,
    pub exclude: Vec<String>,
    pub follow_symlinks: bool,
}

impl Config {
    pub fn load(path: &Path) -> Result<Self> {
        let raw = fs::read_to_string(path)
            .with_context(|| format!("failed to read config {}", path.display()))?;
        let cfg: Config = toml::from_str(&raw)
            .with_context(|| format!("failed to parse TOML config {}", path.display()))?;
        cfg.validate()?;
        Ok(cfg)
    }

    fn validate(&self) -> Result<()> {
        if self.version != 1 {
            bail!("unsupported config version {} (expected 1)", self.version);
        }
        if self.policies.is_empty() {
            bail!("config must contain at least one [[policies]] entry");
        }
        for (i, p) in self.policies.iter().enumerate() {
            if p.path.trim().is_empty() {
                bail!("policy {} has an empty path", i + 1);
            }
            let d = humantime::parse_duration(&p.retain).with_context(|| {
                format!(
                    "policy {} has invalid retain duration {:?}",
                    i + 1,
                    p.retain
                )
            })?;
            if d.is_zero() {
                bail!("policy {} retain duration must be greater than zero", i + 1);
            }
        }
        Ok(())
    }

    pub fn policies(&self) -> Result<Vec<Policy>> {
        self.policies
            .iter()
            .map(|p| {
                let retain = humantime::parse_duration(&p.retain)?;
                let path = expand_home(&p.path)?;
                let name = p.name.clone().unwrap_or_else(|| {
                    path.file_name()
                        .and_then(|s| s.to_str())
                        .filter(|s| !s.is_empty())
                        .unwrap_or("policy")
                        .to_string()
                });
                Ok(Policy {
                    name,
                    path,
                    retain,
                    recursive: p.recursive,
                    exclude: p.exclude.clone(),
                    follow_symlinks: p.follow_symlinks,
                })
            })
            .collect()
    }
}

pub fn default_config_path() -> Result<PathBuf> {
    let home = dirs::home_dir().context("could not determine the current user's home directory")?;
    Ok(home.join(".config").join("filewarden").join("config.toml"))
}

fn expand_home(raw: &str) -> Result<PathBuf> {
    if raw == "~" {
        return dirs::home_dir().context("could not determine home directory");
    }
    if let Some(rest) = raw.strip_prefix("~/") {
        return Ok(dirs::home_dir()
            .context("could not determine home directory")?
            .join(rest));
    }
    Ok(PathBuf::from(raw))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_zero_duration() {
        let cfg: Config = toml::from_str(
            r#"
            version = 1
            [[policies]]
            path = "/tmp/x"
            retain = "0s"
        "#,
        )
        .unwrap();
        assert!(cfg.validate().is_err());
    }

    #[test]
    fn defaults_excludes_when_omitted() {
        let cfg: Config = toml::from_str(
            r#"
            [[policies]]
            path = "/tmp/x"
            retain = "1d"
        "#,
        )
        .unwrap();

        assert_eq!(cfg.policies[0].exclude, vec![".DS_Store", ".git/**"]);
    }

    #[test]
    fn allows_empty_exclude_list() {
        let cfg: Config = toml::from_str(
            r#"
            [[policies]]
            path = "/tmp/x"
            retain = "1d"
            exclude = []
        "#,
        )
        .unwrap();

        assert!(cfg.policies[0].exclude.is_empty());
    }
}
