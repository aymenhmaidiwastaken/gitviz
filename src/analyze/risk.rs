use super::FileHotspot;
use serde::Serialize;

#[derive(Debug, Serialize, Clone)]
pub struct FileRisk {
    pub path: String,
    pub risk_score: f64,
    pub churn_score: f64,
    pub author_score: f64,
    pub size_score: f64,
    pub recency_score: f64,
    pub risk_level: String,
    pub reasons: Vec<String>,
}

pub fn score_files(
    hotspots: &[FileHotspot],
    file_last_changed: &std::collections::HashMap<String, i64>,
    now_epoch: i64,
) -> Vec<FileRisk> {
    if hotspots.is_empty() {
        return vec![];
    }

    let max_changes = hotspots.iter().map(|h| h.changes).max().unwrap_or(1).max(1) as f64;
    let max_authors = hotspots.iter().map(|h| h.authors).max().unwrap_or(1).max(1) as f64;
    let max_lines = hotspots
        .iter()
        .map(|h| h.lines_added + h.lines_removed)
        .max()
        .unwrap_or(1)
        .max(1) as f64;

    let mut risks: Vec<FileRisk> = hotspots
        .iter()
        .map(|h| {
            // Churn: how often is this file changed? (0-1)
            let churn_score = (h.changes as f64 / max_changes).min(1.0);

            // Author sprawl: many authors = knowledge diffusion risk (0-1)
            let author_score = if h.authors > 1 {
                ((h.authors as f64 - 1.0) / max_authors).min(1.0)
            } else {
                0.0
            };

            // Size: larger changes = more surface area for bugs (0-1)
            let total_lines = (h.lines_added + h.lines_removed) as f64;
            let size_score = (total_lines / max_lines).min(1.0);

            // Recency: recently changed files are still "hot" (0-1)
            let recency_score = file_last_changed
                .get(&h.path)
                .map(|&last| {
                    let days_ago = (now_epoch - last) as f64 / 86400.0;
                    if days_ago < 7.0 {
                        1.0
                    } else if days_ago < 30.0 {
                        0.7
                    } else if days_ago < 90.0 {
                        0.4
                    } else {
                        0.1
                    }
                })
                .unwrap_or(0.1);

            // Weighted composite score
            let risk_score =
                churn_score * 0.35 + author_score * 0.25 + size_score * 0.20 + recency_score * 0.20;

            let risk_level = if risk_score > 0.7 {
                "critical"
            } else if risk_score > 0.5 {
                "high"
            } else if risk_score > 0.3 {
                "medium"
            } else {
                "low"
            }
            .to_string();

            let mut reasons = Vec::new();
            if churn_score > 0.5 {
                reasons.push(format!("High churn ({} changes)", h.changes));
            }
            if h.authors > 3 {
                reasons.push(format!("{} different authors", h.authors));
            }
            if total_lines > max_lines * 0.5 {
                reasons.push(format!("{} lines changed", total_lines as usize));
            }
            if recency_score > 0.6 {
                reasons.push("Recently modified".to_string());
            }

            FileRisk {
                path: h.path.clone(),
                risk_score,
                churn_score,
                author_score,
                size_score,
                recency_score,
                risk_level,
                reasons,
            }
        })
        .collect();

    risks.sort_by(|a, b| b.risk_score.partial_cmp(&a.risk_score).unwrap());
    risks
}
