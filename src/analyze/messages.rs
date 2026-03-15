use crate::git::CommitInfo;
use serde::Serialize;
use std::collections::HashMap;

#[derive(Debug, Serialize, Clone)]
pub struct WordFrequency {
    pub word: String,
    pub count: usize,
}

#[derive(Debug, Serialize, Clone)]
pub struct ConventionalCommitStats {
    pub commit_type: String,
    pub count: usize,
    pub percentage: f64,
}

const STOP_WORDS: &[&str] = &[
    "the", "a", "an", "and", "or", "but", "in", "on", "at", "to", "for", "of", "with", "by",
    "from", "is", "it", "that", "this", "was", "are", "be", "has", "had", "have", "not", "no",
    "do", "does", "did", "will", "would", "could", "should", "may", "might", "can", "shall",
    "into", "if", "then", "else", "when", "up", "out", "as", "so", "than", "too", "very", "just",
    "about", "also", "more", "some", "any", "all", "each", "every", "both", "few", "most", "other",
    "new", "old", "been", "being", "were", "which", "who", "whom", "what", "where", "how", "after",
    "before", "during", "between", "through", "above", "below",
];

pub fn word_frequencies(commits: &[CommitInfo]) -> Vec<WordFrequency> {
    let stop: std::collections::HashSet<&str> = STOP_WORDS.iter().copied().collect();
    let mut counts: HashMap<String, usize> = HashMap::new();

    for commit in commits {
        for word in commit.message.split_whitespace() {
            let clean: String = word
                .chars()
                .filter(|c| c.is_alphanumeric())
                .collect::<String>()
                .to_lowercase();

            if clean.len() >= 3 && !stop.contains(clean.as_str()) {
                *counts.entry(clean).or_insert(0) += 1;
            }
        }
    }

    let mut words: Vec<WordFrequency> = counts
        .into_iter()
        .map(|(word, count)| WordFrequency { word, count })
        .collect();

    words.sort_by(|a, b| b.count.cmp(&a.count));
    words.truncate(100);
    words
}

pub fn conventional_commits(commits: &[CommitInfo]) -> Vec<ConventionalCommitStats> {
    let mut type_counts: HashMap<String, usize> = HashMap::new();
    let mut total = 0;

    for commit in commits {
        let msg = &commit.message;
        let commit_type = if let Some(idx) = msg.find(':') {
            let prefix = &msg[..idx];
            // Strip scope like feat(scope)
            let base = if let Some(paren) = prefix.find('(') {
                &prefix[..paren]
            } else {
                prefix
            };
            let base = base.trim().to_lowercase();
            match base.as_str() {
                "feat" | "feature" => "feat",
                "fix" | "bugfix" | "hotfix" => "fix",
                "docs" | "doc" => "docs",
                "style" => "style",
                "refactor" => "refactor",
                "perf" | "performance" => "perf",
                "test" | "tests" => "test",
                "build" => "build",
                "ci" => "ci",
                "chore" => "chore",
                "revert" => "revert",
                _ => "other",
            }
        } else if msg.to_lowercase().starts_with("merge") {
            "merge"
        } else {
            "other"
        };

        *type_counts.entry(commit_type.to_string()).or_insert(0) += 1;
        total += 1;
    }

    let mut stats: Vec<ConventionalCommitStats> = type_counts
        .into_iter()
        .map(|(commit_type, count)| ConventionalCommitStats {
            commit_type,
            count,
            percentage: if total > 0 {
                count as f64 / total as f64 * 100.0
            } else {
                0.0
            },
        })
        .collect();

    stats.sort_by(|a, b| b.count.cmp(&a.count));
    stats
}
