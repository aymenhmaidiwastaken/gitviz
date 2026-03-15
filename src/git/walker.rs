use anyhow::Result;
use chrono::{DateTime, TimeZone, Utc};
use git2::{DiffOptions, Repository, Sort};
use indicatif::{ProgressBar, ProgressStyle};

use super::filter::FileFilter;

/// Lightweight commit data extracted during walk.
pub struct CommitInfo {
    pub author_name: String,
    pub author_email: String,
    pub timestamp: DateTime<Utc>,
    pub message: String,
    pub files: Vec<FileDiff>,
}

/// Per-file diff stats from a single commit.
pub struct FileDiff {
    pub path: String,
    pub added: usize,
    pub removed: usize,
}

impl CommitInfo {
    pub fn lines_added(&self) -> usize {
        self.files.iter().map(|f| f.added).sum()
    }
    pub fn lines_removed(&self) -> usize {
        self.files.iter().map(|f| f.removed).sum()
    }
    pub fn file_paths(&self) -> impl Iterator<Item = &str> {
        self.files.iter().map(|f| f.path.as_str())
    }
}

pub fn walk_commits(
    repo: &Repository,
    since: Option<DateTime<Utc>>,
    until: Option<DateTime<Utc>>,
    filter: &FileFilter,
    progress: &ProgressBar,
) -> Result<Vec<CommitInfo>> {
    let mut revwalk = repo.revwalk()?;
    revwalk.push_head()?;
    revwalk.set_sorting(Sort::TIME)?;

    // Pre-count for progress bar (cheap traversal)
    let total = {
        let mut rw = repo.revwalk()?;
        rw.push_head()?;
        rw.set_sorting(Sort::TIME)?;
        rw.count()
    };

    progress.set_length(total as u64);
    progress.set_style(
        ProgressStyle::with_template(
            "{spinner:.blue} [{bar:40.cyan/dim}] {pos}/{len} commits ({eta} remaining)",
        )
        .unwrap()
        .progress_chars("█▓▒░ "),
    );

    let mut commits = Vec::with_capacity(total.min(100_000));
    let mut diff_opts = DiffOptions::new();

    for oid in revwalk {
        let oid = oid?;
        let commit = repo.find_commit(oid)?;
        progress.inc(1);

        let time = commit.time();
        let timestamp = match Utc.timestamp_opt(time.seconds(), 0).single() {
            Some(ts) => ts,
            None => continue,
        };

        if let Some(s) = since {
            if timestamp < s {
                break;
            }
        }
        if let Some(u) = until {
            if timestamp > u {
                continue;
            }
        }

        let author = commit.author();
        let author_name = author.name().unwrap_or("Unknown").to_string();
        let author_email = author.email().unwrap_or("").to_string();
        let message = commit.summary().unwrap_or("").to_string();

        let files = diff_files(repo, &commit, &mut diff_opts, filter);

        commits.push(CommitInfo {
            author_name,
            author_email,
            timestamp,
            message,
            files,
        });
    }

    progress.finish_and_clear();
    Ok(commits)
}

fn diff_files(
    repo: &Repository,
    commit: &git2::Commit,
    opts: &mut DiffOptions,
    filter: &FileFilter,
) -> Vec<FileDiff> {
    let tree = match commit.tree() {
        Ok(t) => t,
        Err(_) => return vec![],
    };

    let parent_tree = commit.parent(0).ok().and_then(|p| p.tree().ok());

    let diff = match repo.diff_tree_to_tree(parent_tree.as_ref(), Some(&tree), Some(opts)) {
        Ok(d) => d,
        Err(_) => return vec![],
    };

    let mut files = Vec::new();

    // Iterate over each patch (one per file) to get per-file line counts
    for (delta_idx, delta) in diff.deltas().enumerate() {
        let path = match delta.new_file().path() {
            Some(p) => p.to_string_lossy().to_string(),
            None => continue,
        };

        if !filter.should_include(&path) {
            continue;
        }

        // Get per-file stats via patch
        let (added, removed) = match diff.get_delta(delta_idx) {
            Some(_) => {
                if let Ok(Some(patch)) = git2::Patch::from_diff(&diff, delta_idx) {
                    let (_, a, r) = patch.line_stats().unwrap_or((0, 0, 0));
                    (a, r)
                } else {
                    (0, 0)
                }
            }
            None => (0, 0),
        };

        files.push(FileDiff {
            path,
            added,
            removed,
        });
    }

    files
}
