use super::AuthorStats;
use crate::git::CommitInfo;
use std::collections::HashMap;

pub fn analyze(commits: &[CommitInfo]) -> Vec<AuthorStats> {
    let mut map: HashMap<String, AuthorStats> = HashMap::new();

    for commit in commits {
        let key = commit.author_email.to_lowercase();
        let entry = map.entry(key).or_insert_with(|| AuthorStats {
            name: commit.author_name.clone(),
            email: commit.author_email.clone(),
            commits: 0,
            lines_added: 0,
            lines_removed: 0,
            files_touched: 0,
            first_commit: commit.timestamp,
            last_commit: commit.timestamp,
        });

        entry.commits += 1;
        entry.lines_added += commit.lines_added();
        entry.lines_removed += commit.lines_removed();
        entry.files_touched += commit.files.len();

        if commit.timestamp < entry.first_commit {
            entry.first_commit = commit.timestamp;
        }
        if commit.timestamp > entry.last_commit {
            entry.last_commit = commit.timestamp;
        }
    }

    let mut authors: Vec<AuthorStats> = map.into_values().collect();
    authors.sort_by(|a, b| b.commits.cmp(&a.commits));
    authors
}
