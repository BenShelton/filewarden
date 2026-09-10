use crate::config::Policy;
use anyhow::{Context, Result};
use globset::{Glob, GlobSet, GlobSetBuilder};
use serde::Serialize;
use std::{
    fs,
    path::{Path, PathBuf},
    time::{Duration, SystemTime},
};
use walkdir::WalkDir;

#[derive(Debug, Clone, Serialize)]
pub struct Violation {
    pub policy: String,
    pub path: PathBuf,
    pub age_seconds: u64,
    pub retention_seconds: u64,
    pub modified_unix_seconds: u64,
}

pub fn scan_policy(policy: &Policy, now: SystemTime) -> Result<Vec<Violation>> {
    if !policy.path.exists() {
        anyhow::bail!("policy path does not exist: {}", policy.path.display());
    }
    if !policy.path.is_dir() {
        anyhow::bail!("policy path is not a directory: {}", policy.path.display());
    }

    let excludes = build_excludes(&policy.exclude)?;
    let max_depth = if policy.recursive { usize::MAX } else { 1 };
    let walker = WalkDir::new(&policy.path)
        .follow_links(policy.follow_symlinks)
        .min_depth(1)
        .max_depth(max_depth)
        .into_iter();

    let mut violations = Vec::new();

    for entry in walker {
        let entry =
            entry.with_context(|| format!("failed while walking {}", policy.path.display()))?;
        if !entry.file_type().is_file() {
            continue;
        }

        let path = entry.path();
        let relative = path.strip_prefix(&policy.path).unwrap_or(path);
        if excludes.is_match(relative) {
            continue;
        }

        let metadata = fs::metadata(path)
            .with_context(|| format!("failed to read metadata for {}", path.display()))?;
        let modified = metadata
            .modified()
            .with_context(|| format!("failed to read modification time for {}", path.display()))?;

        let age = now.duration_since(modified).unwrap_or(Duration::ZERO);
        if age > policy.retain {
            let modified_unix_seconds = modified
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap_or(Duration::ZERO)
                .as_secs();
            violations.push(Violation {
                policy: policy.name.clone(),
                path: path.to_path_buf(),
                age_seconds: age.as_secs(),
                retention_seconds: policy.retain.as_secs(),
                modified_unix_seconds,
            });
        }
    }

    violations.sort_by(|a, b| {
        b.age_seconds
            .cmp(&a.age_seconds)
            .then_with(|| a.path.cmp(&b.path))
    });
    Ok(violations)
}

pub fn scan_all(policies: &[Policy], now: SystemTime) -> Result<Vec<Violation>> {
    let mut out = Vec::new();
    for policy in policies {
        out.extend(scan_policy(policy, now)?);
    }
    Ok(out)
}

fn build_excludes(patterns: &[String]) -> Result<GlobSet> {
    let mut builder = GlobSetBuilder::new();
    for pattern in patterns {
        builder.add(
            Glob::new(pattern).with_context(|| format!("invalid exclude glob {:?}", pattern))?,
        );
    }
    builder.build().context("failed to build exclude matcher")
}

pub fn human_age(seconds: u64) -> String {
    humantime::format_duration(Duration::from_secs(seconds)).to_string()
}

pub fn relative_display(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .display()
        .to_string()
}
