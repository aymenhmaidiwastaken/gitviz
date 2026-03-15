use std::path::PathBuf;
use std::process::Command;

fn gitviz_bin() -> PathBuf {
    let mut path = std::env::current_exe().unwrap();
    path.pop(); // remove test binary name
    path.pop(); // remove deps/
    path.push("gitviz");
    if cfg!(windows) {
        path.set_extension("exe");
    }
    path
}

#[test]
fn test_summary_on_self() {
    let output = Command::new(gitviz_bin())
        .args(["summary", "."])
        .output()
        .expect("failed to run gitviz");

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success(),
        "gitviz summary failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        stdout.contains("Repository:"),
        "Output should contain repository info"
    );
    assert!(
        stdout.contains("Top Contributors"),
        "Output should contain contributors"
    );
    assert!(
        stdout.contains("Hotspots"),
        "Output should contain hotspots"
    );
    assert!(
        stdout.contains("Languages"),
        "Output should contain languages"
    );
}

#[test]
fn test_report_generates_html() {
    let output_path = std::env::temp_dir().join("gitviz-test-report.html");
    let output = Command::new(gitviz_bin())
        .args(["report", ".", "-o", output_path.to_str().unwrap()])
        .output()
        .expect("failed to run gitviz");

    assert!(
        output.status.success(),
        "gitviz report failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output_path.exists(), "HTML report should be created");

    let html = std::fs::read_to_string(&output_path).unwrap();
    assert!(html.contains("<!DOCTYPE html>"), "Should be valid HTML");
    assert!(html.contains("GitViz"), "Should contain GitViz branding");
    assert!(html.contains("chart.js"), "Should include Chart.js");
    assert!(html.contains("const DATA"), "Should contain embedded data");
    assert!(html.contains("risk_score"), "Should contain risk data");

    std::fs::remove_file(&output_path).ok();
}

#[test]
fn test_export_generates_json() {
    let output_path = std::env::temp_dir().join("gitviz-test-export.json");
    let output = Command::new(gitviz_bin())
        .args(["export", ".", "-o", output_path.to_str().unwrap()])
        .output()
        .expect("failed to run gitviz");

    assert!(
        output.status.success(),
        "gitviz export failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output_path.exists(), "JSON export should be created");

    let json = std::fs::read_to_string(&output_path).unwrap();
    let data: serde_json::Value = serde_json::from_str(&json).expect("Should be valid JSON");
    assert!(data["repo_name"].is_string(), "Should have repo_name");
    assert!(
        data["total_commits"].is_number(),
        "Should have total_commits"
    );
    assert!(data["top_authors"].is_array(), "Should have top_authors");
    assert!(data["file_risks"].is_array(), "Should have file_risks");
    assert!(data["hotspots"].is_array(), "Should have hotspots");

    std::fs::remove_file(&output_path).ok();
}

#[test]
fn test_invalid_repo_path() {
    let output = Command::new(gitviz_bin())
        .args(["summary", "/nonexistent/path/to/repo"])
        .output()
        .expect("failed to run gitviz");

    assert!(!output.status.success(), "Should fail for invalid path");
}

#[test]
fn test_date_range_filtering() {
    let output = Command::new(gitviz_bin())
        .args([
            "summary",
            ".",
            "--since",
            "2020-01-01",
            "--until",
            "2020-12-31",
        ])
        .output()
        .expect("failed to run gitviz");

    // This should either succeed with no commits or fail gracefully
    let stderr = String::from_utf8_lossy(&output.stderr);
    if !output.status.success() {
        assert!(
            stderr.contains("No commits found"),
            "Should report no commits in range"
        );
    }
}

#[test]
fn test_help_flag() {
    let output = Command::new(gitviz_bin())
        .args(["--help"])
        .output()
        .expect("failed to run gitviz");

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success());
    assert!(stdout.contains("See your git history like never before"));
    assert!(stdout.contains("summary"));
    assert!(stdout.contains("report"));
    assert!(stdout.contains("export"));
}

#[test]
fn test_version_flag() {
    let output = Command::new(gitviz_bin())
        .args(["--version"])
        .output()
        .expect("failed to run gitviz");

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success());
    assert!(stdout.contains("gitviz"));
}

#[test]
fn test_invalid_date_format() {
    let output = Command::new(gitviz_bin())
        .args(["summary", ".", "--since", "not-a-date"])
        .output()
        .expect("failed to run gitviz");

    assert!(!output.status.success(), "Should fail for invalid date");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("Invalid date format"),
        "Should explain the error: {}",
        stderr
    );
}

#[test]
fn test_invalid_month_date() {
    let output = Command::new(gitviz_bin())
        .args(["summary", ".", "--since", "2025-13-01"])
        .output()
        .expect("failed to run gitviz");

    assert!(!output.status.success(), "Should fail for invalid month");
}
