use super::{CommitSize, DailyCommits};
use crate::git::CommitInfo;
use chrono::{Datelike, Timelike};
use std::collections::BTreeMap;

pub fn time_distributions(commits: &[CommitInfo]) -> ([u32; 24], [u32; 7]) {
    let mut hours = [0u32; 24];
    let mut days = [0u32; 7];

    for commit in commits {
        let hour = commit.timestamp.hour() as usize;
        hours[hour] += 1;

        let day = commit.timestamp.weekday().num_days_from_monday() as usize;
        days[day] += 1;
    }

    (hours, days)
}

pub fn daily_commits(commits: &[CommitInfo]) -> Vec<DailyCommits> {
    let mut map: BTreeMap<String, (usize, usize, usize)> = BTreeMap::new();

    for commit in commits {
        let date = commit.timestamp.format("%Y-%m-%d").to_string();
        let entry = map.entry(date).or_insert((0, 0, 0));
        entry.0 += 1;
        entry.1 += commit.lines_added();
        entry.2 += commit.lines_removed();
    }

    map.into_iter()
        .map(|(date, (count, added, removed))| DailyCommits {
            date,
            count,
            lines_added: added,
            lines_removed: removed,
        })
        .collect()
}

pub fn commit_sizes(commits: &[CommitInfo]) -> Vec<CommitSize> {
    commits
        .iter()
        .map(|c| CommitSize {
            timestamp: c.timestamp.to_rfc3339(),
            lines_changed: c.lines_added() + c.lines_removed(),
        })
        .collect()
}
