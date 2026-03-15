use anyhow::{Context, Result};
use git2::Repository;
use std::path::Path;

pub struct Repo {
    pub inner: Repository,
    pub name: String,
}

impl Repo {
    pub fn open(path: &Path) -> Result<Self> {
        let repo = Repository::discover(path)
            .with_context(|| format!("No git repository found at {}", path.display()))?;

        let name = repo
            .workdir()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("unknown")
            .to_string();

        Ok(Self { inner: repo, name })
    }
}
