use crate::git::CommitInfo;
use serde::Serialize;
use std::collections::{HashMap, HashSet};

#[derive(Debug, Serialize, Clone)]
pub struct CollaborationEdge {
    pub author_a: String,
    pub author_b: String,
    pub shared_files: usize,
    pub weight: f64,
}

pub fn analyze(commits: &[CommitInfo]) -> Vec<CollaborationEdge> {
    // Build file -> set of authors (use indices to avoid cloning strings)
    let mut author_ids: HashMap<String, usize> = HashMap::new();
    let mut author_names: Vec<String> = Vec::new();
    let mut file_authors: HashMap<u64, HashSet<usize>> = HashMap::new();

    for commit in commits {
        let aid = {
            let name = &commit.author_name;
            let len = author_ids.len();
            *author_ids.entry(name.clone()).or_insert_with(|| {
                author_names.push(name.clone());
                len
            })
        };

        for file in &commit.files {
            let hash = fxhash(&file.path);
            file_authors.entry(hash).or_default().insert(aid);
        }
    }

    // Count shared files between author pairs
    let mut pair_count: HashMap<(usize, usize), usize> = HashMap::new();

    for authors in file_authors.values() {
        if authors.len() < 2 {
            continue;
        }
        let ids: Vec<usize> = authors.iter().copied().collect();
        for i in 0..ids.len() {
            for j in (i + 1)..ids.len() {
                let (a, b) = if ids[i] < ids[j] {
                    (ids[i], ids[j])
                } else {
                    (ids[j], ids[i])
                };
                *pair_count.entry((a, b)).or_insert(0) += 1;
            }
        }
    }

    let max_shared = pair_count.values().copied().max().unwrap_or(1).max(1);

    let mut edges: Vec<CollaborationEdge> = pair_count
        .into_iter()
        .map(|((a, b), count)| CollaborationEdge {
            author_a: author_names[a].clone(),
            author_b: author_names[b].clone(),
            shared_files: count,
            weight: count as f64 / max_shared as f64,
        })
        .collect();

    edges.sort_by(|a, b| b.shared_files.cmp(&a.shared_files));
    edges
}

/// Simple non-cryptographic hash for file paths (avoids storing full strings).
fn fxhash(s: &str) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for byte in s.bytes() {
        hash ^= byte as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}
