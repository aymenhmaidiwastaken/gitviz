use std::collections::HashSet;

/// Decides which files to exclude from analysis.
pub struct FileFilter {
    ignore_dirs: HashSet<&'static str>,
    ignore_files: HashSet<&'static str>,
    ignore_exts: HashSet<&'static str>,
}

impl Default for FileFilter {
    fn default() -> Self {
        Self {
            ignore_dirs: [
                "node_modules",
                "vendor",
                ".git",
                ".svn",
                ".hg",
                "dist",
                "build",
                "target",
                "__pycache__",
                ".next",
                ".nuxt",
                ".output",
                "coverage",
                ".cache",
                "bower_components",
                "venv",
                ".venv",
                "env",
                ".tox",
                ".eggs",
                "site-packages",
                "Pods",
                ".gradle",
                ".idea",
                ".vscode",
                "bin",
                "obj",
                "out",
                "cmake-build-debug",
                "cmake-build-release",
                ".terraform",
            ]
            .into_iter()
            .collect(),

            ignore_files: [
                "package-lock.json",
                "yarn.lock",
                "pnpm-lock.yaml",
                "Cargo.lock",
                "Gemfile.lock",
                "poetry.lock",
                "Pipfile.lock",
                "composer.lock",
                "go.sum",
                "flake.lock",
                "pubspec.lock",
                "Podfile.lock",
                "shrinkwrap.yaml",
                ".DS_Store",
                "Thumbs.db",
                ".gitattributes",
            ]
            .into_iter()
            .collect(),

            ignore_exts: [
                "min.js",
                "min.css",
                "map",
                "lock",
                "patch",
                "pbxproj",
                "xcworkspacedata",
                "xcscheme",
            ]
            .into_iter()
            .collect(),
        }
    }
}

impl FileFilter {
    pub fn should_include(&self, path: &str) -> bool {
        // Check ignored directories
        for component in path.split('/') {
            if self.ignore_dirs.contains(component) {
                return false;
            }
        }

        // Check ignored file names
        let filename = path.rsplit('/').next().unwrap_or(path);
        if self.ignore_files.contains(filename) {
            return false;
        }

        // Check double extensions like .min.js
        if let Some(dot) = filename.rfind('.') {
            let ext = &filename[dot + 1..];
            if self.ignore_exts.contains(ext) {
                return false;
            }
            // Check compound extensions
            let before_ext = &filename[..dot];
            if let Some(dot2) = before_ext.rfind('.') {
                let compound = &filename[dot2 + 1..];
                if self.ignore_exts.contains(compound) {
                    return false;
                }
            }
        }

        // Skip binary / generated files by extension
        let is_binary = matches!(
            path.rsplit('.').next().unwrap_or(""),
            "png"
                | "jpg"
                | "jpeg"
                | "gif"
                | "ico"
                | "svg"
                | "bmp"
                | "webp"
                | "avif"
                | "woff"
                | "woff2"
                | "ttf"
                | "otf"
                | "eot"
                | "pdf"
                | "doc"
                | "docx"
                | "xls"
                | "xlsx"
                | "ppt"
                | "pptx"
                | "zip"
                | "tar"
                | "gz"
                | "bz2"
                | "7z"
                | "rar"
                | "exe"
                | "dll"
                | "so"
                | "dylib"
                | "o"
                | "a"
                | "lib"
                | "mp3"
                | "mp4"
                | "avi"
                | "mov"
                | "wav"
                | "flac"
                | "wasm"
                | "pyc"
                | "pyo"
                | "class"
                | "sqlite"
                | "db"
        );
        if is_binary {
            return false;
        }

        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn includes_source_files() {
        let f = FileFilter::default();
        assert!(f.should_include("src/main.rs"));
        assert!(f.should_include("app/index.tsx"));
        assert!(f.should_include("lib/utils.py"));
        assert!(f.should_include("cmd/server/main.go"));
    }

    #[test]
    fn excludes_node_modules() {
        let f = FileFilter::default();
        assert!(!f.should_include("node_modules/express/index.js"));
        assert!(!f.should_include("frontend/node_modules/react/index.js"));
    }

    #[test]
    fn excludes_lock_files() {
        let f = FileFilter::default();
        assert!(!f.should_include("package-lock.json"));
        assert!(!f.should_include("yarn.lock"));
        assert!(!f.should_include("Cargo.lock"));
        assert!(!f.should_include("go.sum"));
    }

    #[test]
    fn excludes_binary_files() {
        let f = FileFilter::default();
        assert!(!f.should_include("assets/logo.png"));
        assert!(!f.should_include("fonts/Inter.woff2"));
        assert!(!f.should_include("build/app.exe"));
        assert!(!f.should_include("data/db.sqlite"));
    }

    #[test]
    fn excludes_minified_files() {
        let f = FileFilter::default();
        assert!(!f.should_include("dist/bundle.min.js"));
        assert!(!f.should_include("public/styles.min.css"));
    }

    #[test]
    fn excludes_build_dirs() {
        let f = FileFilter::default();
        assert!(!f.should_include("target/debug/gitviz"));
        assert!(!f.should_include("dist/index.js"));
        assert!(!f.should_include("build/output.js"));
        assert!(!f.should_include("vendor/lib/thing.rb"));
    }

    #[test]
    fn includes_config_and_docs() {
        let f = FileFilter::default();
        assert!(f.should_include("README.md"));
        assert!(f.should_include("Cargo.toml"));
        assert!(f.should_include(".github/workflows/ci.yml"));
    }
}
