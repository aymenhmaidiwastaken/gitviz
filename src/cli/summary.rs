use anyhow::Result;
use colored::Colorize;
use comfy_table::{presets::UTF8_FULL, ContentArrangement, Table};
use std::path::Path;

use crate::analyze::{self, AnalysisResult};
use crate::git::Repo;

pub fn run(path: &Path, since: Option<&str>, until: Option<&str>) -> Result<()> {
    let repo = Repo::open(path)?;
    let result = analyze::run(&repo, since, until)?;
    print_summary(&result);
    Ok(())
}

fn print_summary(result: &AnalysisResult) {
    println!();
    println!(
        "{}  Repository: {}",
        "📊".bold(),
        result.repo_name.bold().cyan()
    );
    println!(
        "   Period: {}  Commits: {}  Authors: {}  Files: {}",
        result.period.dimmed(),
        format_num(result.total_commits).yellow(),
        format_num(result.total_authors).yellow(),
        format_num(result.total_files).yellow(),
    );
    println!();

    // Top Contributors
    println!("{}", "👥 Top Contributors".bold());
    let mut table = Table::new();
    table
        .load_preset(UTF8_FULL)
        .set_content_arrangement(ContentArrangement::Dynamic)
        .set_header(vec!["Author", "Commits", "Added", "Removed"]);

    for author in result.top_authors.iter().take(10) {
        table.add_row(vec![
            author.name.clone(),
            format_num(author.commits),
            format!("+{}", format_num(author.lines_added)),
            format!("-{}", format_num(author.lines_removed)),
        ]);
    }
    println!("{table}");
    println!();

    // Risk Scores
    let critical_risks: Vec<_> = result
        .file_risks
        .iter()
        .filter(|r| r.risk_level == "critical" || r.risk_level == "high")
        .take(10)
        .collect();
    if !critical_risks.is_empty() {
        println!("{}", "⚠️  High Risk Files".bold().red());
        for risk in &critical_risks {
            let bar_len = (risk.risk_score * 20.0).round() as usize;
            let bar = "█".repeat(bar_len);
            let level_color = match risk.risk_level.as_str() {
                "critical" => bar.red().to_string(),
                "high" => bar.yellow().to_string(),
                _ => bar.dimmed().to_string(),
            };
            let reasons = risk.reasons.join(", ");
            println!(
                "   {} {:.0}% {}  {}",
                level_color,
                risk.risk_score * 100.0,
                risk.path.bold(),
                reasons.dimmed(),
            );
        }
        println!();
    }

    // Hotspots
    println!("{}", "🔥 Hotspots (most churned files)".bold());
    for (i, hotspot) in result.hotspots.iter().take(10).enumerate() {
        println!(
            "   {}. {}  (changed {} times by {} authors, +{}/-{})",
            i + 1,
            hotspot.path.bold(),
            hotspot.changes.to_string().yellow(),
            hotspot.authors.to_string().yellow(),
            format_num(hotspot.lines_added).green(),
            format_num(hotspot.lines_removed).red(),
        );
    }
    println!();

    // Languages
    println!("{}", "📝 Languages".bold());
    let parts: Vec<String> = result
        .languages
        .iter()
        .take(6)
        .map(|l| format!("{}: {:.0}%", l.name, l.percentage))
        .collect();
    println!("   {}", parts.join(" │ "));
    println!();

    // Commit patterns
    println!("{}", "⏰ Commit Patterns".bold());
    print_hour_heatmap(&result.hour_distribution);
    println!();
    print_day_distribution(&result.day_distribution);
    println!();

    // Conventional commits
    if !(result.conventional_commits.is_empty()
        || result.conventional_commits.len() == 1
            && result.conventional_commits[0].commit_type == "other")
    {
        println!("{}", "📦 Commit Types".bold());
        let parts: Vec<String> = result
            .conventional_commits
            .iter()
            .take(6)
            .map(|c| format!("{}: {} ({:.0}%)", c.commit_type, c.count, c.percentage))
            .collect();
        println!("   {}", parts.join(" │ "));
        println!();
    }

    // Branches
    if !result.branches.is_empty() {
        println!("{}", "🌿 Branches".bold());
        for branch in result.branches.iter().take(8) {
            let merged = if branch.is_merged {
                " ✓ merged".green().to_string()
            } else {
                " ✗ active".red().to_string()
            };
            let remote = if branch.is_remote { " (remote)" } else { "" };
            println!(
                "   {} {}{}  ({} commits, last: {}){}",
                "•".dimmed(),
                branch.name.bold(),
                remote.dimmed(),
                format_num(branch.commit_count).yellow(),
                branch.last_commit_date.dimmed(),
                merged,
            );
        }
        println!();
    }

    // Collaboration
    if !result.collaboration.is_empty() {
        println!("{}", "🤝 Top Collaborations".bold());
        for collab in result.collaboration.iter().take(5) {
            println!(
                "   {} ↔ {}  ({} shared files)",
                collab.author_a.bold(),
                collab.author_b.bold(),
                collab.shared_files.to_string().yellow(),
            );
        }
        println!();
    }

    // Top words
    if !result.word_frequencies.is_empty() {
        println!("{}", "💬 Top Commit Words".bold());
        let words: Vec<String> = result
            .word_frequencies
            .iter()
            .take(15)
            .map(|w| format!("{}({})", w.word, w.count))
            .collect();
        println!("   {}", words.join("  "));
        println!();
    }
}

fn print_hour_heatmap(hours: &[u32; 24]) {
    let max = *hours.iter().max().unwrap_or(&1).max(&1);
    let blocks = ['░', '▒', '▓', '█'];

    print!("   ");
    for &count in hours.iter() {
        let level = (count as f64 / max as f64 * 3.0).round() as usize;
        let block = blocks[level.min(3)];
        if count == 0 {
            print!("{}", " ".dimmed());
        } else {
            print!("{}", format!("{block}").green());
        }
    }
    println!();
    print!("   ");
    for h in 0..24 {
        if h % 6 == 0 {
            print!("{}", format!("{h:>1}").dimmed());
        } else {
            print!(" ");
        }
    }
    println!("h");
}

fn print_day_distribution(days: &[u32; 7]) {
    let day_names = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
    let max = *days.iter().max().unwrap_or(&1).max(&1);

    for (i, name) in day_names.iter().enumerate() {
        let bar_len = (days[i] as f64 / max as f64 * 30.0).round() as usize;
        let bar = "█".repeat(bar_len);
        println!(
            "   {} {} {}",
            name.dimmed(),
            bar.green(),
            days[i].to_string().dimmed()
        );
    }
}

fn format_num(n: usize) -> String {
    if n >= 1_000_000 {
        format!("{:.1}M", n as f64 / 1_000_000.0)
    } else if n >= 1_000 {
        format!("{:.1}k", n as f64 / 1_000.0)
    } else {
        n.to_string()
    }
}
