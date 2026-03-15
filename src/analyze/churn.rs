use super::FileHotspot;
use crate::git::CommitInfo;
use std::collections::{HashMap, HashSet};

pub fn analyze(commits: &[CommitInfo]) -> Vec<FileHotspot> {
    let mut file_data: HashMap<String, (usize, HashSet<String>, usize, usize)> = HashMap::new();

    for commit in commits {
        for file in &commit.files {
            let entry = file_data
                .entry(file.path.clone())
                .or_insert_with(|| (0, HashSet::new(), 0, 0));
            entry.0 += 1;
            entry.1.insert(commit.author_email.to_lowercase());
            entry.2 += file.added;
            entry.3 += file.removed;
        }
    }

    let mut hotspots: Vec<FileHotspot> = file_data
        .into_iter()
        .map(|(path, (changes, authors, added, removed))| FileHotspot {
            path,
            changes,
            authors: authors.len(),
            lines_added: added,
            lines_removed: removed,
        })
        .collect();

    hotspots.sort_by(|a, b| b.changes.cmp(&a.changes));
    hotspots
}
