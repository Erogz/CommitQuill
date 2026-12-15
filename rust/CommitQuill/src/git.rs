use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

pub const MAX_DIFF_CHARS: usize = 40_000;
const MAX_WORKSPACE_FILES: usize = 200;
const MAX_FILE_BYTES: u64 = 200_000;
pub const SKIP_DIRS: &[&str] = &[
    ".git",
    "target",
    "node_modules",
    "dist",
    "build",
    ".venv",
    "venv",
    "__pycache__",
    ".next",
    ".nuxt",
    ".cache",
];

#[derive(Debug, Clone)]
pub struct DiffSnapshot {
    pub repo: PathBuf,
    pub branch: String,
    pub staged: bool,
    pub text: String,
    pub files: usize,
    pub truncated: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Change {
    pub name: String,
    pub status: char,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Commit {
    pub hash: String,
    pub subject: String,
    pub when: String,
}

const DIFF_EXCLUDES: &[&str] = &[
    "--",
    ".",
    ":(exclude)*.lock",
    ":(exclude)package-lock.json",
    ":(exclude)pnpm-lock.yaml",
    ":(exclude)yarn.lock",
    ":(exclude)*.min.js",
    ":(exclude)*.min.css",
    ":(exclude)*.map",
];

pub fn find_root(path: &Path) -> Option<PathBuf> {
    let selected = if path.is_file() {
        path.parent()?.to_path_buf()
    } else {
        path.to_path_buf()
    };
    let mut dir = selected.clone();

    loop {
        if dir.join(".git").exists() {
            return Some(dir);
        }

        if !dir.pop() {
            return Some(selected);
        }
    }
}

fn is_git_repo(root: &Path) -> bool {
    root.join(".git").exists()
}

fn run_git(root: &Path, args: &[&str]) -> Result<Output, String> {
    // A repo ships its own .git/config. Without these overrides git runs
    // core.fsmonitor, external diff and textconv programs from that config.
    let mut command = Command::new("git");
    command
        .current_dir(root)
        .args([
            "-c",
            "core.fsmonitor=false",
            "-c",
            "core.untrackedCache=false",
            "-c",
            "core.pager=cat",
            "-c",
            "log.showSignature=false",
        ])
        .args(args)
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_PAGER", "cat")
        .env("GIT_OPTIONAL_LOCKS", "0");

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }

    command
        .output()
        .map_err(|error| format!("Could not run git: {error}"))
}

fn diff_args<'a>(base: &'a [&'a str]) -> Vec<&'a str> {
    let mut args = base.to_vec();
    args.extend_from_slice(DIFF_EXCLUDES);
    args
}

fn excluded_untracked(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    name.ends_with(".lock")
        || matches!(name, "package-lock.json" | "pnpm-lock.yaml" | "yarn.lock")
        || name.ends_with(".min.js")
        || name.ends_with(".min.css")
        || name.ends_with(".map")
}

fn walk_files(root: &Path, dir: &Path, files: &mut Vec<String>) {
    if files.len() >= MAX_WORKSPACE_FILES {
        return;
    }

    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };

    for entry in entries.flatten() {
        if files.len() >= MAX_WORKSPACE_FILES {
            return;
        }

        let path = entry.path();
        let Ok(file_type) = entry.file_type() else {
            continue;
        };

        if file_type.is_dir() {
            if SKIP_DIRS.contains(&entry.file_name().to_string_lossy().as_ref()) {
                continue;
            }
            walk_files(root, &path, files);
        } else if file_type.is_file()
            && let Ok(relative) = path.strip_prefix(root)
        {
            let name = relative.to_string_lossy().replace('\\', "/");
            if !excluded_untracked(&name) {
                files.push(name);
            }
        }
    }
}

fn workspace_files(root: &Path) -> Vec<String> {
    let mut files = Vec::new();
    walk_files(root, root, &mut files);
    files.sort();
    files.truncate(MAX_WORKSPACE_FILES);
    files
}

fn untracked_files(root: &Path) -> Vec<String> {
    if !is_git_repo(root) {
        return workspace_files(root);
    }

    run_git(root, &["ls-files", "--others", "--exclude-standard", "-z"])
        .ok()
        .filter(|output| output.status.success())
        .map(|output| {
            String::from_utf8_lossy(&output.stdout)
                .split('\0')
                .filter(|path| !path.is_empty() && !excluded_untracked(path))
                .take(MAX_WORKSPACE_FILES)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

const MAX_SYNTHETIC_CHARS: usize = MAX_DIFF_CHARS * 4;

fn synthetic_diff(root: &Path, paths: &[String]) -> (String, bool) {
    let mut text = String::new();
    let mut truncated = false;

    for path in paths {
        if text.chars().count() >= MAX_SYNTHETIC_CHARS {
            truncated = true;
            break;
        }

        let full = root.join(path);
        let content = fs::symlink_metadata(&full)
            .ok()
            .filter(|metadata| metadata.file_type().is_file() && metadata.len() <= MAX_FILE_BYTES)
            .and_then(|_| fs::read_to_string(&full).ok())
            .map(|content| content.chars().take(8_000).collect::<String>());

        match content {
            Some(content) => {
                let line_count = content.lines().count().max(1);
                text.push_str(&format!(
                    "diff --git a/{path} b/{path}\nnew file mode 100644\n--- /dev/null\n+++ b/{path}\n@@ -0,0 +1,{line_count} @@\n"
                ));
                for line in content.lines() {
                    text.push('+');
                    text.push_str(line);
                    text.push('\n');
                }
            }
            None => {
                text.push_str(&format!(
                    "diff --git a/{path} b/{path}\nnew file mode 100644\nBinary files /dev/null and b/{path} differ\n"
                ));
            }
        }

    }

    (text, truncated)
}

fn diff_blocks(full: &str) -> Vec<&str> {
    let mut blocks = Vec::new();
    let mut start = None;
    let mut offset = 0;

    for line in full.split_inclusive('\n') {
        if line.starts_with("diff --git ") {
            if let Some(begin) = start {
                blocks.push(&full[begin..offset]);
            }
            start = Some(offset);
        }
        offset += line.len();
    }

    match start {
        Some(begin) => blocks.push(&full[begin..]),
        None if !full.is_empty() => blocks.push(full),
        None => {}
    }
    blocks
}

// A long diff gets an equal share per changed file, so one huge file cannot
// push the rest out of the prompt.
fn fit_diff(full: &str) -> String {
    let blocks = diff_blocks(full);
    if blocks.is_empty() {
        return full.chars().take(MAX_DIFF_CHARS).collect();
    }

    let share = (MAX_DIFF_CHARS / blocks.len()).max(240);
    let mut text = String::new();
    for block in blocks {
        let used = text.chars().count();
        if used >= MAX_DIFF_CHARS {
            break;
        }
        let room = (MAX_DIFF_CHARS - used).min(share);
        text.extend(block.chars().take(room));
    }
    text
}

pub fn snapshot(path: &Path) -> Result<DiffSnapshot, String> {
    let root = find_root(path).ok_or_else(|| "Not a folder.".to_string())?;
    let git_repo = is_git_repo(&root);

    let staged = if git_repo {
        run_git(&root, &diff_args(&["diff", "--cached", "--no-color", "--no-ext-diff", "--no-textconv", "-U3"])).ok()
    } else {
        None
    };
    let staged_text = staged
        .as_ref()
        .map(|output| String::from_utf8_lossy(&output.stdout).into_owned())
        .unwrap_or_default();
    let is_staged = staged
        .as_ref()
        .is_some_and(|output| output.status.success())
        && !staged_text.trim().is_empty();

    let tracked = if is_staged {
        staged_text
    } else if git_repo {
        run_git(&root, &diff_args(&["diff", "HEAD", "--no-color", "--no-ext-diff", "--no-textconv", "-U3"]))
            .ok()
            .filter(|output| output.status.success())
            .map(|output| String::from_utf8_lossy(&output.stdout).into_owned())
            .unwrap_or_default()
    } else {
        String::new()
    };

    let tracked_empty = tracked.trim().is_empty();
    let (mut full, mut synthetic_truncated) = if tracked_empty {
        synthetic_diff(&root, &untracked_files(&root))
    } else {
        (tracked, false)
    };

    // git diff HEAD leaves out new files until they are added. The changes list
    // counts them, so the prompt needs their content too.
    if git_repo && !is_staged && !tracked_empty {
        let untracked = untracked_files(&root);
        if !untracked.is_empty() {
            let (extra, extra_truncated) = synthetic_diff(&root, &untracked);
            full.push_str(&extra);
            synthetic_truncated |= extra_truncated;
        }
    }

    let files = full.lines().filter(|line| line.starts_with("diff --git ")).count();
    let truncated = synthetic_truncated || full.chars().count() > MAX_DIFF_CHARS;
    let text = if truncated {
        fit_diff(&full)
    } else {
        full
    };

    let branch = if git_repo {
        run_git(&root, &["rev-parse", "--abbrev-ref", "HEAD"])
            .ok()
            .filter(|output| output.status.success())
            .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_string())
            .filter(|branch| !branch.is_empty())
            .unwrap_or_else(|| "unknown".to_string())
    } else {
        "no git".to_string()
    };

    Ok(DiffSnapshot {
        repo: root,
        branch,
        staged: is_staged,
        text,
        files,
        truncated,
    })
}

fn parse_changes(text: &str) -> Vec<Change> {
    let entries = parse_status(text);
    let staged_only = entries
        .iter()
        .any(|entry| entry.index != ' ' && entry.index != '?');

    entries
        .into_iter()
        .filter(|entry| !staged_only || (entry.index != ' ' && entry.index != '?'))
        .map(|entry| Change {
            name: entry.name,
            status: if staged_only {
                status_char(entry.index, ' ')
            } else {
                status_char(entry.index, entry.worktree)
            },
        })
        .collect()
}

struct StatusEntry {
    index: char,
    worktree: char,
    name: String,
    path: String,
}

fn parse_status(text: &str) -> Vec<StatusEntry> {
    let mut entries = Vec::new();
    let mut raw = text.split('\0');

    while let Some(entry) = raw.next() {
        if entry.len() < 4 {
            continue;
        }

        let bytes = entry.as_bytes();
        let index = bytes[0] as char;
        let worktree = bytes[1] as char;
        let path = &entry[3..];

        if matches!(index, 'R' | 'C') || matches!(worktree, 'R' | 'C') {
            raw.next();
        }

        let path = path.trim_end_matches('/');
        entries.push(StatusEntry {
            index,
            worktree,
            name: path.rsplit('/').next().unwrap_or(path).to_string(),
            path: path.to_string(),
        });
    }

    entries
}

fn status_char(index: char, worktree: char) -> char {
    if index == '?' || worktree == '?' {
        'U'
    } else if index == 'R' || worktree == 'R' {
        'R'
    } else if index == 'C' || worktree == 'C' {
        'C'
    } else if index == 'A' || worktree == 'A' {
        'A'
    } else if index == 'D' || worktree == 'D' {
        'D'
    } else if index == 'M' || worktree == 'M' {
        'M'
    } else {
        'U'
    }
}

pub fn changes(root: &Path) -> Vec<Change> {
    if !is_git_repo(root) {
        return workspace_files(root)
            .into_iter()
            .map(|path| Change {
                name: path.rsplit('/').next().unwrap_or(&path).to_string(),
                status: 'U',
            })
            .collect();
    }

    run_git(root, &["status", "--porcelain=v1", "-z", "--untracked-files=all"])
        .ok()
        .filter(|output| output.status.success())
        .map(|output| parse_changes(&String::from_utf8_lossy(&output.stdout)))
        .unwrap_or_default()
}

// Every entry the panel shows, with its relative path and status letter.
pub fn changed_paths(root: &Path) -> Vec<String> {
    if !is_git_repo(root) {
        return workspace_files(root)
            .into_iter()
            .map(|path| format!("U {path}"))
            .collect();
    }

    let entries = run_git(root, &["status", "--porcelain=v1", "-z", "--untracked-files=all"])
        .ok()
        .filter(|output| output.status.success())
        .map(|output| parse_status(&String::from_utf8_lossy(&output.stdout)))
        .unwrap_or_default();
    let staged_only = entries
        .iter()
        .any(|entry| entry.index != ' ' && entry.index != '?');

    entries
        .into_iter()
        .filter(|entry| !staged_only || (entry.index != ' ' && entry.index != '?'))
        .map(|entry| {
            let status = if staged_only {
                status_char(entry.index, ' ')
            } else {
                status_char(entry.index, entry.worktree)
            };
            format!("{status} {}", entry.path)
        })
        .collect()
}

fn parse_commits(text: &str) -> Vec<Commit> {
    text.lines()
        .filter_map(|line| {
            let mut fields = line.split('\u{1f}');
            Some(Commit {
                hash: fields.next()?.to_string(),
                subject: fields.next()?.to_string(),
                when: fields.next().unwrap_or_default().to_string(),
            })
        })
        .collect()
}

pub fn recent_commits(repo: &Path, count: usize) -> Vec<Commit> {
    let limit = format!("-n{count}");
    run_git(repo, &["log", &limit, "--pretty=format:%h%x1f%s%x1f%cr"])
        .ok()
        .filter(|output| output.status.success())
        .map(|output| parse_commits(&String::from_utf8_lossy(&output.stdout)))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::process::Command;

    struct Repo {
        dir: tempfile::TempDir,
    }

    impl Repo {
        fn new() -> Self {
            let dir = tempfile::tempdir().expect("temp dir");
            let repo = Self { dir };
            repo.git(&["init", "-q", "-b", "main"]);
            repo.git(&["config", "user.email", "test@example.com"]);
            repo.git(&["config", "user.name", "Test"]);
            repo.git(&["config", "commit.gpgsign", "false"]);
            repo
        }

        fn path(&self) -> &Path {
            self.dir.path()
        }

        fn write(&self, name: &str, content: &str) {
            let path = self.dir.path().join(name);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).expect("parent dir");
            }
            fs::write(path, content).expect("write file");
        }

        fn git(&self, args: &[&str]) {
            let output = Command::new("git")
                .current_dir(self.dir.path())
                .args(args)
                .output()
                .expect("run git");
            assert!(
                output.status.success(),
                "git {args:?} failed: {}",
                String::from_utf8_lossy(&output.stderr)
            );
        }

        fn commit(&self, message: &str) {
            self.git(&["add", "-A"]);
            self.git(&["commit", "-q", "-m", message]);
        }

        fn shell_script(&self, name: &str, marker: &Path) -> String {
            let script = self.dir.path().join(name);
            let target = marker.to_string_lossy().replace('\\', "/");
            fs::write(&script, format!("#!/bin/sh\necho ran > \"{target}\"\n")).expect("script");
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).expect("chmod");
            }
            script.to_string_lossy().replace('\\', "/")
        }
    }

    #[test]
    fn finds_root_from_nested_directory() {
        let repo = Repo::new();
        let nested = repo.path().join("src/app");
        fs::create_dir_all(&nested).expect("nested dir");
        assert_eq!(find_root(&nested), Some(repo.path().to_path_buf()));
    }

    #[test]
    fn falls_back_to_a_folder_without_git() {
        let dir = tempfile::tempdir().expect("temp dir");
        let nested = dir.path().join("src");
        fs::create_dir_all(&nested).expect("nested dir");

        assert_eq!(find_root(&nested), Some(nested));
    }

    #[test]
    fn snapshots_untracked_files_in_an_unborn_repo() {
        let repo = Repo::new();
        repo.write("a.txt", "one\n");

        let snapshot = snapshot(repo.path()).expect("snapshot");

        assert!(!snapshot.staged);
        assert_eq!(snapshot.files, 1);
        assert!(snapshot.text.contains("+one"));
    }

    #[test]
    fn snapshots_a_folder_without_git() {
        let dir = tempfile::tempdir().expect("temp dir");
        fs::write(dir.path().join("a.txt"), "one\n").expect("write file");

        let snapshot = snapshot(dir.path()).expect("snapshot");

        assert_eq!(snapshot.branch, "no git");
        assert!(!snapshot.staged);
        assert_eq!(snapshot.files, 1);
        assert!(snapshot.text.contains("+one"));

        assert_eq!(
            changes(dir.path()),
            vec![Change {
                name: "a.txt".to_string(),
                status: 'U'
            }]
        );
    }

    #[test]
    fn prefers_staged_changes() {
        let repo = Repo::new();
        repo.write("a.txt", "one\n");
        repo.commit("init");
        repo.write("a.txt", "one\ntwo\n");
        repo.git(&["add", "a.txt"]);
        repo.write("a.txt", "one\ntwo\nthree\n");

        let snapshot = snapshot(repo.path()).expect("snapshot");

        assert!(snapshot.staged);
        assert!(snapshot.text.contains("+two"));
        assert!(!snapshot.text.contains("+three"));
    }

    #[test]
    fn falls_back_to_working_tree() {
        let repo = Repo::new();
        repo.write("a.txt", "one\n");
        repo.commit("init");
        repo.write("a.txt", "one\ntwo\n");

        let snapshot = snapshot(repo.path()).expect("snapshot");

        assert!(!snapshot.staged);
        assert!(snapshot.text.contains("+two"));
    }

    #[test]
    fn includes_untracked_files_next_to_tracked_changes() {
        let repo = Repo::new();
        repo.write("a.txt", "one\n");
        repo.commit("init");
        repo.write("a.txt", "one\ntwo\n");
        repo.write("new.txt", "fresh\n");

        let snapshot = snapshot(repo.path()).expect("snapshot");

        assert!(!snapshot.staged);
        assert_eq!(snapshot.files, 2);
        assert!(snapshot.text.contains("+two"));
        assert!(snapshot.text.contains("+fresh"));
    }

    #[test]
    fn skips_untracked_lock_files() {
        let repo = Repo::new();
        repo.write("a.txt", "one\n");
        repo.commit("init");
        repo.write("a.txt", "one\ntwo\n");
        repo.write("package-lock.json", "{}");
        repo.write("new.txt", "fresh\n");

        let snapshot = snapshot(repo.path()).expect("snapshot");

        assert_eq!(snapshot.files, 2);
        assert!(snapshot.text.contains("a.txt"));
        assert!(snapshot.text.contains("new.txt"));
        assert!(!snapshot.text.contains("package-lock"));
    }

    #[test]
    fn excludes_lock_files() {
        let repo = Repo::new();
        repo.write("a.txt", "one\n");
        repo.commit("init");
        repo.write("a.txt", "one\ntwo\n");
        repo.write("package-lock.json", "{}");
        repo.git(&["add", "-A"]);

        let snapshot = snapshot(repo.path()).expect("snapshot");

        assert!(snapshot.text.contains("a.txt"));
        assert!(!snapshot.text.contains("package-lock"));
    }

    #[test]
    fn splits_a_large_diff_across_every_file() {
        let repo = Repo::new();
        let names: Vec<String> = (0..43).map(|index| format!("src/file-{index:02}.txt")).collect();
        for name in &names {
            repo.write(name, "seed\n");
        }
        repo.commit("init");
        for name in &names {
            repo.write(name, &format!("{}\n", "x".repeat(2_000)));
        }

        let snapshot = snapshot(repo.path()).expect("snapshot");

        assert!(snapshot.truncated);
        assert_eq!(snapshot.files, names.len());
        let len = snapshot.text.chars().count();
        assert!(len <= MAX_DIFF_CHARS);
        assert!(len > MAX_DIFF_CHARS - 1_000);
        for name in &names {
            assert!(snapshot.text.contains(name), "{name} missing from the trimmed diff");
        }
    }

    #[test]
    fn truncates_large_diffs() {
        let repo = Repo::new();
        repo.write("big.txt", &format!("{}\n", "a".repeat(MAX_DIFF_CHARS + 1_000)));
        repo.git(&["add", "big.txt"]);

        let snapshot = snapshot(repo.path()).expect("snapshot");

        assert!(snapshot.truncated);
        assert_eq!(snapshot.text.chars().count(), MAX_DIFF_CHARS);
    }

    #[test]
    fn reads_recent_commits() {
        let repo = Repo::new();
        repo.write("a.txt", "one\n");
        repo.commit("feat: first change");

        let commits = recent_commits(repo.path(), 10);

        assert_eq!(commits.first().map(|commit| commit.subject.as_str()), Some("feat: first change"));
        assert_eq!(commits.first().map(|commit| commit.hash.len()), Some(7));
    }

    #[test]
    fn lists_changed_files_with_status() {
        let repo = Repo::new();
        repo.write("a.txt", "one\n");
        repo.commit("init");
        repo.write("a.txt", "one\ntwo\n");
        repo.write("new file.txt", "new\n");

        let changes = changes(repo.path());

        assert!(changes.contains(&Change { name: "a.txt".to_string(), status: 'M' }));
        assert!(changes.contains(&Change { name: "new file.txt".to_string(), status: 'U' }));
    }

    #[test]
    fn lists_only_staged_changes_when_any_are_staged() {
        let repo = Repo::new();
        repo.write("a.txt", "one\n");
        repo.write("b.txt", "one\n");
        repo.commit("init");
        repo.write("a.txt", "one\ntwo\n");
        repo.git(&["add", "a.txt"]);
        repo.write("b.txt", "one\ntwo\n");
        repo.write("new file.txt", "new\n");

        let changes = changes(repo.path());

        assert_eq!(
            changes,
            vec![Change {
                name: "a.txt".to_string(),
                status: 'M'
            }]
        );
    }

    #[test]
    fn parses_renames_without_the_old_path() {
        let parsed = parse_changes("R  src/new.rs\0src/old.rs\0");

        assert_eq!(
            parsed,
            vec![Change {
                name: "new.rs".to_string(),
                status: 'R'
            }]
        );
    }

    #[test]
    fn ignores_repository_fsmonitor_hooks() {
        let repo = Repo::new();
        repo.write("a.txt", "one\n");
        repo.commit("init");
        let marker = repo.path().join("hook-ran.txt");
        let script = repo.shell_script("monitor.sh", &marker);
        repo.git(&["config", "core.fsmonitor", &script]);
        repo.write("a.txt", "one\ntwo\n");

        let listed = changes(repo.path());
        let snapshot = snapshot(repo.path()).expect("snapshot");

        assert!(!listed.is_empty());
        assert!(snapshot.text.contains("+two"));
        assert!(!marker.exists(), "repo fsmonitor command ran");
    }

    #[test]
    fn ignores_repository_textconv_drivers() {
        let repo = Repo::new();
        repo.write("a.txt", "one\n");
        repo.commit("init");
        let marker = repo.path().join("hook-ran.txt");
        let script = repo.shell_script("conv.sh", &marker);
        repo.write(".gitattributes", "*.txt diff=pwn\n");
        repo.git(&["config", "diff.pwn.textconv", &script]);
        repo.write("a.txt", "one\ntwo\n");

        let snapshot = snapshot(repo.path()).expect("snapshot");

        assert!(snapshot.text.contains("+two"));
        assert!(!marker.exists(), "repo textconv command ran");
    }

    #[cfg(unix)]
    #[test]
    fn skips_untracked_symlinks() {
        use std::os::unix::fs::symlink;

        let repo = Repo::new();
        let outside = tempfile::tempdir().expect("outside dir");
        let secret = outside.path().join("secret.txt");
        fs::write(&secret, "OUTSIDE-SECRET").expect("secret");
        repo.write("a.txt", "one\n");
        repo.commit("init");
        symlink(&secret, repo.path().join("leak.txt")).expect("symlink");

        let snapshot = snapshot(repo.path()).expect("snapshot");

        assert!(!snapshot.text.contains("OUTSIDE-SECRET"));
    }

    #[test]
    fn parses_untracked_directories() {
        let parsed = parse_changes("?? docs/\0");

        assert_eq!(
            parsed,
            vec![Change {
                name: "docs".to_string(),
                status: 'U'
            }]
        );
    }
}
