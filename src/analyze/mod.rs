mod authors;
pub mod branches;
mod churn;
mod collaboration;
mod languages;
mod messages;
mod ownership;
mod patterns;
mod risk;

use anyhow::Result;
use chrono::{DateTime, NaiveDate, Utc};
use std::collections::{HashMap, HashSet};
// rayon used via rayon::join below
use serde::Serialize;

use crate::git::filter::FileFilter;
use crate::git::{walk_commits, Repo};

pub use branches::BranchInfo;
pub use collaboration::CollaborationEdge;
pub use messages::{ConventionalCommitStats, WordFrequency};
pub use ownership::{DirectoryOwnership, FileOwnership};
pub use risk::FileRisk;

#[derive(Debug, Serialize)]
pub struct AnalysisResult {
    pub repo_name: String,
    pub period: String,
    pub total_commits: usize,
    pub total_authors: usize,
    pub total_files: usize,
    pub top_authors: Vec<AuthorStats>,
    pub hotspots: Vec<FileHotspot>,
    pub languages: Vec<LanguageStats>,
    pub hour_distribution: [u32; 24],
    pub day_distribution: [u32; 7],
    pub daily_commits: Vec<DailyCommits>,
    pub commit_sizes: Vec<CommitSize>,
    pub file_ownership: Vec<FileOwnership>,
    pub directory_ownership: Vec<DirectoryOwnership>,
    pub collaboration: Vec<CollaborationEdge>,
    pub word_frequencies: Vec<WordFrequency>,
    pub conventional_commits: Vec<ConventionalCommitStats>,
    pub branches: Vec<BranchInfo>,
    pub file_risks: Vec<FileRisk>,
}

#[derive(Debug, Serialize, Clone)]
pub struct AuthorStats {
    pub name: String,
    pub email: String,
    pub commits: usize,
    pub lines_added: usize,
    pub lines_removed: usize,
    pub files_touched: usize,
    pub first_commit: DateTime<Utc>,
    pub last_commit: DateTime<Utc>,
}

#[derive(Debug, Serialize, Clone)]
pub struct FileHotspot {
    pub path: String,
    pub changes: usize,
    pub authors: usize,
    pub lines_added: usize,
    pub lines_removed: usize,
}

#[derive(Debug, Serialize, Clone)]
pub struct LanguageStats {
    pub name: String,
    pub files: usize,
    pub percentage: f64,
}

#[derive(Debug, Serialize, Clone)]
pub struct DailyCommits {
    pub date: String,
    pub count: usize,
    pub lines_added: usize,
    pub lines_removed: usize,
}

#[derive(Debug, Serialize, Clone)]
pub struct CommitSize {
    pub timestamp: String,
    pub lines_changed: usize,
}

fn parse_date(s: &str) -> Result<DateTime<Utc>> {
    let date = NaiveDate::parse_from_str(s, "%Y-%m-%d")
        .map_err(|_| anyhow::anyhow!("Invalid date format '{}'. Expected YYYY-MM-DD", s))?;
    date.and_hms_opt(0, 0, 0)
        .map(|dt| dt.and_utc())
        .ok_or_else(|| anyhow::anyhow!("Invalid date '{}'", s))
}

pub fn run(repo: &Repo, since: Option<&str>, until: Option<&str>) -> Result<AnalysisResult> {
    let since_dt = since.map(parse_date).transpose()?;
    let until_dt = until.map(parse_date).transpose()?;

    let filter = FileFilter::default();
    let progress = indicatif::ProgressBar::new_spinner();
    let commits = walk_commits(&repo.inner, since_dt, until_dt, &filter, &progress)?;

    if commits.is_empty() {
        anyhow::bail!("No commits found in the specified range");
    }

    let period = {
        let first = commits
            .last()
            .map(|c| c.timestamp.format("%b %Y").to_string())
            .unwrap_or_default();
        let last = commits
            .first()
            .map(|c| c.timestamp.format("%b %Y").to_string())
            .unwrap_or_default();
        if first == last {
            first
        } else {
            format!("{first} – {last}")
        }
    };

    // Build file last-changed map for risk scoring
    let mut file_last_changed: HashMap<String, i64> = HashMap::new();
    for commit in &commits {
        let epoch = commit.timestamp.timestamp();
        for file in &commit.files {
            file_last_changed
                .entry(file.path.clone())
                .and_modify(|e| {
                    if epoch > *e {
                        *e = epoch;
                    }
                })
                .or_insert(epoch);
        }
    }

    // Run independent analyses in parallel using rayon
    let (top_authors, hotspots, languages, time_dist, daily, sizes, file_own, collab, words, conv) =
        rayon::join(
            || rayon::join(|| authors::analyze(&commits), || churn::analyze(&commits)),
            || {
                rayon::join(
                    || {
                        rayon::join(
                            || languages::analyze(&commits),
                            || patterns::time_distributions(&commits),
                        )
                    },
                    || {
                        rayon::join(
                            || {
                                rayon::join(
                                    || patterns::daily_commits(&commits),
                                    || patterns::commit_sizes(&commits),
                                )
                            },
                            || {
                                rayon::join(
                                    || {
                                        rayon::join(
                                            || ownership::analyze_files(&commits),
                                            || collaboration::analyze(&commits),
                                        )
                                    },
                                    || {
                                        rayon::join(
                                            || messages::word_frequencies(&commits),
                                            || messages::conventional_commits(&commits),
                                        )
                                    },
                                )
                            },
                        )
                    },
                )
            },
        )
        .into_flat();

    let (hour_distribution, day_distribution) = time_dist;
    let directory_ownership = ownership::analyze_directories(&file_own);
    let branch_info = branches::analyze(&repo.inner).unwrap_or_default();

    // Risk scoring
    let now_epoch = Utc::now().timestamp();
    let file_risks = risk::score_files(&hotspots, &file_last_changed, now_epoch);

    let total_authors = top_authors.len();
    let total_files: HashSet<&str> = commits.iter().flat_map(|c| c.file_paths()).collect();

    Ok(AnalysisResult {
        repo_name: repo.name.clone(),
        period,
        total_commits: commits.len(),
        total_authors,
        total_files: total_files.len(),
        top_authors,
        hotspots,
        languages,
        hour_distribution,
        day_distribution,
        daily_commits: daily,
        commit_sizes: sizes,
        file_ownership: file_own,
        directory_ownership,
        collaboration: collab,
        word_frequencies: words,
        conventional_commits: conv,
        branches: branch_info,
        file_risks,
    })
}

/// Helper trait to flatten nested rayon join tuples.
trait FlattenJoins {
    type Output;
    fn into_flat(self) -> Self::Output;
}

impl<A, B, C, D, E, F, G, H, I, J> FlattenJoins for ((A, B), ((C, D), ((E, F), ((G, H), (I, J))))) {
    type Output = (A, B, C, D, E, F, G, H, I, J);
    fn into_flat(self) -> Self::Output {
        let ((a, b), ((c, d), ((e, f), ((g, h), (i, j))))) = self;
        (a, b, c, d, e, f, g, h, i, j)
    }
}
