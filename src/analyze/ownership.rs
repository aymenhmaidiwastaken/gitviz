use crate::git::CommitInfo;
use serde::Serialize;
use std::collections::HashMap;

#[derive(Debug, Serialize, Clone)]
pub struct FileOwnership {
    pub path: String,
    pub primary_author: String,
    pub primary_author_pct: f64,
    pub total_authors: usize,
    pub total_changes: usize,
}

#[derive(Debug, Serialize, Clone)]
pub struct DirectoryOwnership {
    pub path: String,
    pub primary_author: String,
    pub primary_author_pct: f64,
    pub files: usize,
    pub size: usize,
}

pub fn analyze_files(commits: &[CommitInfo]) -> Vec<FileOwnership> {
    let mut file_authors: HashMap<String, HashMap<String, usize>> = HashMap::new();

    for commit in commits {
        for file in &commit.files {
            let weight = (file.added + file.removed).max(1);
            file_authors
                .entry(file.path.clone())
                .or_default()
                .entry(commit.author_name.clone())
                .and_modify(|c| *c += weight)
                .or_insert(weight);
        }
    }

    let mut ownership: Vec<FileOwnership> = file_authors
        .into_iter()
        .map(|(path, authors)| {
            let total: usize = authors.values().sum();
            let (primary, primary_count) = authors
                .iter()
                .max_by_key(|(_, c)| *c)
                .map(|(name, count)| (name.clone(), *count))
                .unwrap_or_else(|| ("Unknown".into(), 0));

            FileOwnership {
                path,
                primary_author: primary,
                primary_author_pct: if total > 0 {
                    primary_count as f64 / total as f64 * 100.0
                } else {
                    0.0
                },
                total_authors: authors.len(),
                total_changes: total,
            }
        })
        .collect();

    ownership.sort_by(|a, b| b.total_changes.cmp(&a.total_changes));
    ownership
}

pub fn analyze_directories(files: &[FileOwnership]) -> Vec<DirectoryOwnership> {
    let mut dir_authors: HashMap<String, HashMap<String, usize>> = HashMap::new();
    let mut dir_files: HashMap<String, usize> = HashMap::new();
    let mut dir_size: HashMap<String, usize> = HashMap::new();

    for file in files {
        let dir = file
            .path
            .rfind('/')
            .map(|i| &file.path[..i])
            .unwrap_or("(root)")
            .to_string();

        *dir_files.entry(dir.clone()).or_insert(0) += 1;
        *dir_size.entry(dir.clone()).or_insert(0) += file.total_changes;
        dir_authors
            .entry(dir)
            .or_default()
            .entry(file.primary_author.clone())
            .and_modify(|c| *c += file.total_changes)
            .or_insert(file.total_changes);
    }

    let mut dirs: Vec<DirectoryOwnership> = dir_authors
        .into_iter()
        .map(|(path, authors)| {
            let total: usize = authors.values().sum();
            let (primary, primary_count) = authors
                .iter()
                .max_by_key(|(_, c)| *c)
                .map(|(name, count)| (name.clone(), *count))
                .unwrap_or_else(|| ("Unknown".into(), 0));

            DirectoryOwnership {
                files: *dir_files.get(&path).unwrap_or(&0),
                size: *dir_size.get(&path).unwrap_or(&0),
                path,
                primary_author: primary,
                primary_author_pct: if total > 0 {
                    primary_count as f64 / total as f64 * 100.0
                } else {
                    0.0
                },
            }
        })
        .collect();

    dirs.sort_by(|a, b| b.size.cmp(&a.size));
    dirs
}
