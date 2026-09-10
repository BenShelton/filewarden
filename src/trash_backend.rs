use anyhow::{Context, Result};
use std::path::Path;

pub trait TrashBackend {
    fn trash(&self, path: &Path) -> Result<()>;
}

pub struct SystemTrash;

impl TrashBackend for SystemTrash {
    fn trash(&self, path: &Path) -> Result<()> {
        trash::delete(path).with_context(|| format!("failed to move {} to Trash", path.display()))
    }
}
