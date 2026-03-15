use anyhow::Result;
use std::path::Path;

use crate::analyze;
use crate::git::Repo;
use crate::report::html;

pub fn run(
    path: &Path,
    open: bool,
    output: &Path,
    since: Option<&str>,
    until: Option<&str>,
) -> Result<()> {
    let repo = Repo::open(path)?;
    let result = analyze::run(&repo, since, until)?;

    html::generate(&result, output)?;
    println!("Report written to: {}", output.display());

    if open {
        opener::open(output)?;
    }

    Ok(())
}
