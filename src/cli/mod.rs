mod report;
mod summary;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use std::path::{Path, PathBuf};

#[derive(Parser)]
#[command(
    name = "gitviz",
    version,
    about = "See your git history like never before"
)]
pub struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Show a terminal summary of repository statistics
    Summary {
        /// Path or URL to the git repository (defaults to current directory)
        #[arg(default_value = ".")]
        path: String,

        /// Start date (YYYY-MM-DD)
        #[arg(long)]
        since: Option<String>,

        /// End date (YYYY-MM-DD)
        #[arg(long)]
        until: Option<String>,
    },
    /// Generate an HTML dashboard report
    Report {
        /// Path or URL to the git repository (defaults to current directory)
        #[arg(default_value = ".")]
        path: String,

        /// Open the report in the default browser
        #[arg(long)]
        open: bool,

        /// Output file path
        #[arg(short, long, default_value = "gitviz-report.html")]
        output: PathBuf,

        /// Start date (YYYY-MM-DD)
        #[arg(long)]
        since: Option<String>,

        /// End date (YYYY-MM-DD)
        #[arg(long)]
        until: Option<String>,
    },
    /// Export analysis data as JSON
    Export {
        /// Path or URL to the git repository (defaults to current directory)
        #[arg(default_value = ".")]
        path: String,

        /// Output file path
        #[arg(short, long, default_value = "gitviz-data.json")]
        output: PathBuf,

        /// Start date (YYYY-MM-DD)
        #[arg(long)]
        since: Option<String>,

        /// End date (YYYY-MM-DD)
        #[arg(long)]
        until: Option<String>,
    },
}

fn resolve_repo_path(input: &str) -> Result<(PathBuf, Option<tempfile::TempDir>)> {
    if input.starts_with("http://")
        || input.starts_with("https://")
        || input.starts_with("git@")
        || input.starts_with("git://")
    {
        let tmp = tempfile::tempdir().context("failed to create temp directory")?;
        eprintln!("Cloning {}...", input);
        git2::Repository::clone(input, tmp.path())
            .with_context(|| format!("failed to clone {}", input))?;
        Ok((tmp.path().to_path_buf(), Some(tmp)))
    } else {
        Ok((Path::new(input).to_path_buf(), None))
    }
}

impl Cli {
    pub fn run(&self) -> Result<()> {
        match &self.command {
            Commands::Summary { path, since, until } => {
                let (repo_path, _tmp) = resolve_repo_path(path)?;
                summary::run(&repo_path, since.as_deref(), until.as_deref())
            }
            Commands::Report {
                path,
                open,
                output,
                since,
                until,
            } => {
                let (repo_path, _tmp) = resolve_repo_path(path)?;
                report::run(
                    &repo_path,
                    *open,
                    output,
                    since.as_deref(),
                    until.as_deref(),
                )
            }
            Commands::Export {
                path,
                output,
                since,
                until,
            } => {
                let (repo_path, _tmp) = resolve_repo_path(path)?;
                let repo = crate::git::Repo::open(&repo_path)?;
                let result = crate::analyze::run(&repo, since.as_deref(), until.as_deref())?;
                crate::report::json::generate(&result, output)?;
                println!("JSON data written to: {}", output.display());
                Ok(())
            }
        }
    }
}
