use super::LanguageStats;
use crate::git::CommitInfo;
use std::collections::HashMap;

pub fn analyze(commits: &[CommitInfo]) -> Vec<LanguageStats> {
    let mut lang_lines: HashMap<String, usize> = HashMap::new();

    for commit in commits {
        for file in &commit.files {
            let lang = detect_language(&file.path);
            *lang_lines.entry(lang).or_insert(0) += file.added + file.removed;
        }
    }

    let total: usize = lang_lines.values().sum();
    if total == 0 {
        return vec![];
    }

    let mut langs: Vec<LanguageStats> = lang_lines
        .into_iter()
        .map(|(name, lines)| LanguageStats {
            name,
            files: lines,
            percentage: lines as f64 / total as f64 * 100.0,
        })
        .collect();

    langs.sort_by(|a, b| b.files.cmp(&a.files));
    langs
}

fn detect_language(path: &str) -> String {
    let filename = path.rsplit('/').next().unwrap_or(path);

    // Extensionless files
    let lang = match filename {
        "Dockerfile" | "dockerfile" => return "Docker".into(),
        "Makefile" | "makefile" | "GNUmakefile" => return "Makefile".into(),
        "Jenkinsfile" => return "Groovy".into(),
        "Vagrantfile" => return "Ruby".into(),
        "CMakeLists.txt" => return "CMake".into(),
        "Rakefile" | "Gemfile" => return "Ruby".into(),
        ".gitignore" | ".dockerignore" | ".editorconfig" => return "Config".into(),
        _ => "",
    };
    if !lang.is_empty() {
        return lang.into();
    }

    // Check compound extensions first
    if filename.ends_with(".test.ts") || filename.ends_with(".spec.ts") {
        return "TypeScript".into();
    }
    if filename.ends_with(".test.js") || filename.ends_with(".spec.js") {
        return "JavaScript".into();
    }
    if filename.ends_with(".d.ts") {
        return "TypeScript".into();
    }

    // Simple extension mapping
    let ext = match filename.rsplit('.').next() {
        Some(e) if e != filename => e,
        _ => return "Other".into(),
    };

    match ext.to_lowercase().as_str() {
        "rs" => "Rust",
        "js" | "mjs" | "cjs" => "JavaScript",
        "ts" | "mts" | "cts" => "TypeScript",
        "tsx" => "TSX",
        "jsx" => "JSX",
        "py" | "pyw" | "pyi" => "Python",
        "go" => "Go",
        "java" => "Java",
        "kt" | "kts" => "Kotlin",
        "rb" | "erb" => "Ruby",
        "c" => "C",
        "cpp" | "cc" | "cxx" | "c++" => "C++",
        "h" | "hpp" | "hh" | "hxx" => "C/C++ Header",
        "cs" => "C#",
        "swift" => "Swift",
        "php" => "PHP",
        "html" | "htm" => "HTML",
        "css" | "scss" | "sass" | "less" | "styl" => "CSS",
        "json" | "json5" | "jsonc" => "JSON",
        "yaml" | "yml" => "YAML",
        "toml" => "TOML",
        "xml" | "xsl" | "xslt" => "XML",
        "sql" => "SQL",
        "sh" | "bash" | "zsh" | "fish" => "Shell",
        "ps1" | "psm1" => "PowerShell",
        "md" | "mdx" | "markdown" => "Markdown",
        "vue" => "Vue",
        "svelte" => "Svelte",
        "dart" => "Dart",
        "r" | "rmd" => "R",
        "scala" | "sc" => "Scala",
        "ex" | "exs" | "heex" => "Elixir",
        "erl" | "hrl" => "Erlang",
        "zig" => "Zig",
        "lua" => "Lua",
        "nim" => "Nim",
        "hs" | "lhs" => "Haskell",
        "ml" | "mli" => "OCaml",
        "fs" | "fsx" | "fsi" => "F#",
        "clj" | "cljs" | "cljc" | "edn" => "Clojure",
        "tf" | "tfvars" => "Terraform",
        "proto" => "Protobuf",
        "graphql" | "gql" => "GraphQL",
        "sol" => "Solidity",
        "move" => "Move",
        "cairo" => "Cairo",
        "nix" => "Nix",
        "txt" | "text" | "log" => "Text",
        "csv" | "tsv" => "Data",
        "ini" | "cfg" | "conf" | "env" | "properties" => "Config",
        _ => ext,
    }
    .to_string()
}
