<div align="center">

# GitViz

### See your git history like never before

A fast Rust CLI that analyzes any git repository and generates stunning visual reports —<br>contribution heatmaps, code ownership, risk analysis, collaboration graphs, and more.

No server. No signup. No cost.

[Installation](#installation) · [Usage](#usage) · [Dashboard](#html-dashboard) · [Risk Scoring](#risk-scoring)

---

<img src="assets/demo.gif" alt="GitViz terminal demo" width="700">

</div>

<br>

## Installation

```bash
cargo install gitviz
```

Or build from source:

```bash
git clone https://github.com/aymenhmaidiwastaken/gitviz.git
cd gitviz
cargo install --path .
```

## Usage

```bash
gitviz summary                    # colorful terminal summary
gitviz report --open              # interactive HTML dashboard
gitviz report --open --since 2024-01-01  # filter by date range
gitviz report https://github.com/user/repo --open  # analyze remote repos
gitviz export -o data.json        # export raw data as JSON
```

---

## HTML Dashboard

A **single self-contained HTML file** with interactive charts powered by Chart.js and D3.js. No external dependencies — just open it in any browser.

<div align="center">
<img src="assets/dashboard-overview.png" alt="Dashboard — Overview with stats and contribution heatmap" width="700">
<br><br>
<img src="assets/dashboard-risk.png" alt="Dashboard — Risk analysis with severity scoring" width="700">
<br><br>
<img src="assets/dashboard-authors.png" alt="Dashboard — Author statistics and activity" width="700">
</div>

<br>

**12 interactive sections** — all in one file:

| Section | What it shows |
|---------|--------------|
| **Contribution Heatmap** | GitHub-style calendar of commit activity |
| **Activity Timeline** | Commits and lines changed over time |
| **Code Ownership Treemap** | D3.js treemap colored by primary author |
| **Risk Analysis** | Files scored by churn × authors × recency × size |
| **Hotspot Scatter Plot** | File change frequency vs contributor count |
| **Language Breakdown** | Donut chart with rollup for minor languages |
| **Commit Patterns** | Hour-of-day and day-of-week distribution |
| **Collaboration Graph** | Force-directed graph of shared file ownership |
| **Word Cloud** | Most common commit message words |
| **Conventional Commits** | feat / fix / refactor / chore breakdown |
| **Branch Analysis** | Active vs merged, commit counts, last activity |
| **Author Search** | Real-time filtering across the contributor table |

---

## Risk Scoring

Each file gets a composite risk score (0–100%) based on four weighted factors:

| Factor | Weight | What it measures |
|--------|--------|-----------------|
| **Churn** | 35% | How often the file changes |
| **Author sprawl** | 25% | How many different people touch it |
| **Size** | 20% | Total lines added + removed |
| **Recency** | 20% | How recently it was modified |

> Files above **70%** → `critical` · above **50%** → `high`<br>
> These are your top candidates for refactoring, tests, or review attention.

---

## Smart Filtering

GitViz automatically excludes noise so your analysis reflects **actual code churn**:

- Dependency dirs — `node_modules/`, `vendor/`, `dist/`, `target/`
- Lock files — `package-lock.json`, `yarn.lock`, `Cargo.lock`, `go.sum`
- Binaries — images, fonts, archives, executables
- Minified — `*.min.js`, `*.min.css`

---

## vs Commercial Tools

| | GitViz | GitPrime / LinearB | GitHub Insights |
|---|---|---|---|
| **Price** | Free | $20+/dev/month | Free (limited) |
| **Self-hosted** | Yes | No | No |
| **Risk scoring** | Yes | Yes | No |
| **Code ownership** | Yes | Yes | CODEOWNERS only |
| **Single-file report** | Yes | No | No |
| **Works offline** | Yes | No | No |
| **Remote repos** | Yes | Yes | N/A |
| **Collaboration graph** | Yes | No | No |

---

## Performance

- Parallel analysis with [rayon](https://github.com/rayon-rs/rayon)
- Per-file line-level diff stats
- Smart filtering eliminates noise before analysis
- Progress bar with ETA for large repos

## Development

```bash
cargo build            # build
cargo test             # run tests
cargo fmt              # format
cargo clippy           # lint
cargo install --path .  # install locally
```

## License

[MIT](LICENSE)
