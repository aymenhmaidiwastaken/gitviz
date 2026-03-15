use anyhow::Result;
use chrono::{DateTime, TimeZone, Utc};
use git2::Repository;
use serde::Serialize;

#[derive(Debug, Serialize, Clone)]
pub struct BranchInfo {
    pub name: String,
    pub is_remote: bool,
    pub last_commit_date: String,
    pub commit_count: usize,
    pub is_merged: bool,
}

pub fn analyze(repo: &Repository) -> Result<Vec<BranchInfo>> {
    let mut branches_info = Vec::new();

    let head_oid = repo.head().ok().and_then(|h| h.target());

    let branches = repo.branches(None)?;

    for branch_result in branches {
        let (branch, branch_type) = branch_result?;
        let name = branch.name()?.unwrap_or("unknown").to_string();
        let is_remote = branch_type == git2::BranchType::Remote;

        // Skip HEAD references
        if name.contains("HEAD") {
            continue;
        }

        let reference = branch.into_reference();
        let oid = match reference.target() {
            Some(oid) => oid,
            None => continue,
        };

        let commit = match repo.find_commit(oid) {
            Ok(c) => c,
            Err(_) => continue,
        };

        let time = commit.time();
        let timestamp: DateTime<Utc> = Utc
            .timestamp_opt(time.seconds(), 0)
            .single()
            .unwrap_or_default();
        let last_commit_date = timestamp.format("%Y-%m-%d").to_string();

        // Count commits on this branch (approximate: walk from tip)
        let mut commit_count = 0;
        let mut revwalk = repo.revwalk()?;
        revwalk.push(oid)?;
        revwalk.set_sorting(git2::Sort::TIME)?;
        for _ in revwalk {
            commit_count += 1;
            if commit_count > 10000 {
                break; // cap for performance
            }
        }

        // Check if branch is merged into HEAD
        let is_merged = head_oid
            .map(|head| {
                repo.merge_base(head, oid)
                    .map(|base| base == oid)
                    .unwrap_or(false)
            })
            .unwrap_or(false);

        branches_info.push(BranchInfo {
            name,
            is_remote,
            last_commit_date,
            commit_count,
            is_merged,
        });
    }

    branches_info.sort_by(|a, b| b.last_commit_date.cmp(&a.last_commit_date));
    Ok(branches_info)
}
