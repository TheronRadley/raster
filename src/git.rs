//! Lightweight, non-destructive Git information: branch, changed-file status,
//! and per-file diff line indicators. All commands are read-only and bounded.

use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::util::short_path;

/// A path Git treats as an empty config / hook location on this platform.
/// `/dev/null` is not a valid Win32 path; `NUL` is the Windows null device.
#[cfg(unix)]
const GIT_EMPTY_PATH: &str = "/dev/null";
#[cfg(windows)]
const GIT_EMPTY_PATH: &str = "NUL";
#[cfg(not(any(unix, windows)))]
const GIT_EMPTY_PATH: &str = "raster-empty-git-config";

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash, Debug)]
pub enum GitFileStatus {
    Modified,
    Added,
    Deleted,
    Untracked,
    Renamed,
    Conflicted,
    Unknown,
}

impl GitFileStatus {
    pub fn indicator(self) -> &'static str {
        match self {
            Self::Modified => "M",
            Self::Added => "A",
            Self::Deleted => "D",
            Self::Untracked => "?",
            Self::Renamed => "R",
            Self::Conflicted => "!",
            Self::Unknown => "~",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GitSnapshot {
    pub branch: String,
    pub changed: Vec<(String, GitFileStatus)>,
    pub diff_lines: HashMap<String, Vec<usize>>,
    pub error: Option<String>,
}

pub struct GitStatus {
    pub root: PathBuf,
    pub snapshot: GitSnapshot,
    pub generation: u64,
    rx: Option<Receiver<(u64, GitSnapshot)>>,
    cancel: Option<Arc<AtomicBool>>,
}

impl GitStatus {
    pub fn new(root: PathBuf) -> Self {
        Self {
            root,
            snapshot: GitSnapshot::default(),
            generation: 0,
            rx: None,
            cancel: None,
        }
    }

    pub fn start_refresh(&mut self) {
        self.cancel();
        self.generation = self.generation.wrapping_add(1);
        let generation = self.generation;
        let cancel = Arc::new(AtomicBool::new(false));
        let (tx, rx) = mpsc::sync_channel(1);
        let root = self.root.clone();
        let cancel_thread = Arc::clone(&cancel);
        std::thread::Builder::new()
            .name("raster-git".into())
            .spawn(move || {
                let snapshot = if cancel_thread.load(Ordering::Relaxed) {
                    GitSnapshot::default()
                } else {
                    refresh_cancellable(&root, Some(&cancel_thread))
                };
                let _ = tx.send((generation, snapshot));
            })
            .ok();
        self.cancel = Some(cancel);
        self.rx = Some(rx);
    }

    pub fn cancel(&mut self) {
        if let Some(cancel) = &self.cancel {
            cancel.store(true, Ordering::Relaxed);
        }
    }

    pub fn poll(&mut self) -> bool {
        let mut updated = false;
        if let Some(rx) = &self.rx {
            while let Ok((generation, snapshot)) = rx.try_recv() {
                if generation == self.generation {
                    self.snapshot = snapshot;
                    updated = true;
                }
            }
        }
        updated
    }

    pub fn indicator(&self, path: &Path) -> &'static str {
        let rel = short_path(path, &self.root);
        self.snapshot
            .changed
            .iter()
            .find(|(p, _)| p == &rel)
            .map(|(_, status)| status.indicator())
            .unwrap_or("")
    }

    pub fn diff_lines(&self, path: &Path) -> &[usize] {
        let rel = short_path(path, &self.root);
        self.snapshot
            .diff_lines
            .get(&rel)
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }
}

pub fn refresh_sync(root: &Path) -> GitSnapshot {
    refresh_cancellable(root, None)
}

fn refresh_cancellable(root: &Path, cancel: Option<&AtomicBool>) -> GitSnapshot {
    match run_git(
        root,
        &[
            "status",
            "--porcelain=v1",
            "-z",
            "-b",
            "--untracked-files=normal",
        ],
        cancel,
    ) {
        Ok(status) => {
            let mut snapshot = parse_status(&status);
            match run_git(
                root,
                &[
                    "diff",
                    "--raw",
                    "-z",
                    "--patch",
                    "--no-ext-diff",
                    "--no-textconv",
                    "--no-renames",
                    "--diff-filter=AMDT",
                    "--unified=0",
                    "--no-color",
                    "--",
                ],
                cancel,
            ) {
                Ok(diff) => match parse_batched_diff(&diff) {
                    Ok(lines) => snapshot.diff_lines = lines,
                    Err(e) => snapshot.error = Some(e),
                },
                Err(e) => snapshot.error = Some(e),
            }
            snapshot
        }
        Err(e) => GitSnapshot {
            error: Some(e),
            ..GitSnapshot::default()
        },
    }
}

const MAX_GIT_OUTPUT: usize = 8 * 1024 * 1024;

fn run_git(root: &Path, args: &[&str], cancel: Option<&AtomicBool>) -> Result<String, String> {
    if cancel.is_some_and(|c| c.load(Ordering::Relaxed)) {
        return Err("git canceled".into());
    }
    let hooks_disabled = format!("core.hooksPath={GIT_EMPTY_PATH}");
    let mut command = Command::new("git");
    command
        .current_dir(root)
        .args([
            "-c",
            "core.fsmonitor=false",
            "-c",
            hooks_disabled.as_str(),
            "--no-optional-locks",
        ])
        .args(args)
        .env("GIT_EXTERNAL_DIFF", "")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", GIT_EMPTY_PATH)
        .env("GIT_OPTIONAL_LOCKS", "0")
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let mut child = command.spawn().map_err(|e| format!("git: {e}"))?;
    let stdout = child.stdout.take().ok_or("git stdout unavailable")?;
    let (tx, rx) = mpsc::sync_channel(1);
    std::thread::spawn(move || {
        let mut out = Vec::new();
        let result = stdout
            .take((MAX_GIT_OUTPUT + 1) as u64)
            .read_to_end(&mut out)
            .map(|_| out);
        let _ = tx.send(result);
    });
    let deadline = Instant::now() + Duration::from_secs(2);
    let mut output = None;
    let mut status = None;
    loop {
        if output.is_none() {
            output = rx.try_recv().ok();
        }
        if output
            .as_ref()
            .is_some_and(|r| r.as_ref().is_ok_and(|b| b.len() > MAX_GIT_OUTPUT))
        {
            let _ = child.kill();
            let _ = child.wait();
            return Err("git output exceeded 8 MiB".into());
        }
        if status.is_none() {
            match child.try_wait() {
                Ok(value) => status = value,
                Err(e) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(e.to_string());
                }
            }
        }
        if let (Some(result), Some(exit)) = (&output, status) {
            if !exit.success() {
                return Err(format!("git exited with {exit}"));
            }
            let bytes = result.as_ref().map_err(|e| e.to_string())?;
            return String::from_utf8(bytes.clone())
                .map_err(|e| format!("git output is not UTF-8: {e}"));
        }
        if cancel.is_some_and(|c| c.load(Ordering::Relaxed)) || Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            return Err(if cancel.is_some_and(|c| c.load(Ordering::Relaxed)) {
                "git canceled"
            } else {
                "git timed out"
            }
            .into());
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn parse_status(text: &str) -> GitSnapshot {
    let mut snapshot = GitSnapshot::default();
    let mut records = text.split('\0');
    while let Some(line) = records.next() {
        if let Some(branch) = line.strip_prefix("## ") {
            snapshot.branch = branch
                .split("...")
                .next()
                .unwrap_or(branch)
                .trim()
                .to_string();
            continue;
        }
        if line.len() < 4 {
            continue;
        }
        let bytes = line.as_bytes();
        let x = bytes[0] as char;
        let y = bytes[1] as char;
        let path = line[3..].to_string();
        // With -z Git emits destination first and a second record for the source.
        if matches!(x, 'R' | 'C') || matches!(y, 'R' | 'C') {
            let _ = records.next();
        }
        let status = match (x, y) {
            ('?', '?') => GitFileStatus::Untracked,
            ('U', _) | (_, 'U') | ('A', 'A') | ('D', 'D') => GitFileStatus::Conflicted,
            ('R', _) | (_, 'R') => GitFileStatus::Renamed,
            ('A', _) | (_, 'A') => GitFileStatus::Added,
            ('D', _) | (_, 'D') => GitFileStatus::Deleted,
            ('M', _) | (_, 'M') => GitFileStatus::Modified,
            _ => GitFileStatus::Unknown,
        };
        snapshot.changed.push((path, status));
    }
    snapshot.changed.sort();
    snapshot
}

// Git emits all raw NUL-delimited path records before patch sections, in the
// same order. --no-renames ensures one path per record. Avoid parsing quoted
// patch headers: filenames may contain whitespace, newlines, or quotes.
fn parse_batched_diff(text: &str) -> Result<HashMap<String, Vec<usize>>, String> {
    if text.is_empty() {
        return Ok(HashMap::new());
    }
    let (raw, patch) = text
        .split_once("\0\0")
        .ok_or("malformed Git diff records")?;
    let mut records = raw.split('\0');
    let mut paths = Vec::new();
    while let Some(header) = records.next() {
        if !header.starts_with(':') {
            return Err("malformed Git diff header".into());
        }
        let path = records.next().ok_or("missing Git diff path")?;
        paths.push(path);
    }
    let mut sections = Vec::new();
    let mut start = None;
    for (offset, line) in patch.split_inclusive('\n').scan(0usize, |offset, line| {
        let current = *offset;
        *offset += line.len();
        Some((current, line))
    }) {
        if line.starts_with("diff --git ") {
            if let Some(first) = start.replace(offset) {
                sections.push(&patch[first..offset]);
            }
        }
    }
    if let Some(first) = start {
        sections.push(&patch[first..]);
    }
    if paths.len() != sections.len() {
        return Err("Git diff path/patch count mismatch".into());
    }
    let mut out = HashMap::new();
    let mut total = 0usize;
    for (path, section) in paths.into_iter().zip(sections) {
        let lines = parse_diff_lines(section);
        total = total.saturating_add(lines.len());
        if total > 1_000_000 {
            return Err("Git diff has too many changed lines".into());
        }
        if !lines.is_empty() {
            out.insert(path.to_string(), lines);
        }
    }
    Ok(out)
}

fn parse_diff_lines(text: &str) -> Vec<usize> {
    let mut out = Vec::new();
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("@@ ") {
            if let Some(plus) = rest.split_whitespace().find(|p| p.starts_with('+')) {
                let range = plus
                    .trim_start_matches('+')
                    .split(',')
                    .next()
                    .unwrap_or("0");
                if let Ok(start) = range.parse::<usize>() {
                    let count = plus
                        .trim_start_matches('+')
                        .split(',')
                        .nth(1)
                        .and_then(|s| s.parse::<usize>().ok())
                        .unwrap_or(1);
                    let remaining = 100_000usize.saturating_sub(out.len());
                    for n in 0..count.max(1).min(remaining) {
                        if let Some(line) = start.checked_add(n) {
                            out.push(line);
                        }
                    }
                }
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::unique_suffix;
    use std::fs;

    struct TestRepo(PathBuf);
    impl TestRepo {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!("raster-git-{}", unique_suffix()));
            fs::create_dir_all(&path).unwrap();
            let run = |args: &[&str]| {
                let status = Command::new("git")
                    .current_dir(&path)
                    .args(args)
                    .env("GIT_CONFIG_NOSYSTEM", "1")
                    .env("GIT_CONFIG_GLOBAL", GIT_EMPTY_PATH)
                    .env("GIT_AUTHOR_NAME", "Test")
                    .env("GIT_AUTHOR_EMAIL", "test@example.invalid")
                    .env("GIT_COMMITTER_NAME", "Test")
                    .env("GIT_COMMITTER_EMAIL", "test@example.invalid")
                    .status()
                    .unwrap();
                assert!(status.success(), "git {args:?} failed");
            };
            run(&["init", "-q"]);
            fs::write(path.join("a.rs"), "one\ntwo\nthree\n").unwrap();
            run(&["add", "a.rs"]);
            run(&["commit", "-q", "-m", "init"]);
            fs::write(path.join("a.rs"), "one\nTWO\nthree\n").unwrap();
            fs::write(path.join("b.rs"), "new\n").unwrap();
            Self(path)
        }
    }
    impl Drop for TestRepo {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn git_refresh_honors_cancellation_and_bounds_hunk_expansion() {
        let canceled = AtomicBool::new(true);
        let dir = TestRepo::new();
        assert!(refresh_cancellable(&dir.0, Some(&canceled)).error.is_some());
        let lines = parse_diff_lines("@@ -1 +1,999999999 @@\n");
        assert_eq!(lines.len(), 100_000);
        assert!(parse_diff_lines("@@ -1 +18446744073709551615,2 @@\n").len() <= 2);
    }

    #[test]
    fn parses_status_and_hunk_headers() {
        assert_eq!(
            parse_status("## main...origin/main\0 M a.rs\0?? b.rs\0").branch,
            "main"
        );
        assert_eq!(
            parse_status("## main\0?? b.rs\0").changed[0].1,
            GitFileStatus::Untracked
        );
        assert_eq!(parse_diff_lines("@@ -2 +2 @@\n-TWO\n+TWO\n"), vec![2]);
    }

    #[test]
    fn nul_status_preserves_special_names_and_rename_records() {
        let snapshot =
            parse_status("## main\0R  new -> \"name\"\nfile\0old name\0?? space name\0 M café\0");
        assert!(snapshot
            .changed
            .contains(&("new -> \"name\"\nfile".into(), GitFileStatus::Renamed)));
        assert!(snapshot
            .changed
            .contains(&("space name".into(), GitFileStatus::Untracked)));
        assert!(snapshot
            .changed
            .contains(&("café".into(), GitFileStatus::Modified)));
        assert_eq!(snapshot.changed.len(), 3);
    }

    #[cfg(unix)]
    #[test]
    fn batched_diff_maps_special_filenames_to_their_lines() {
        let repo = TestRepo::new();
        let names = ["space name", "quote\"name", "line\nbreak", "café"];
        for name in names {
            fs::write(repo.0.join(name), "one\ntwo\n").unwrap();
        }
        let git = |args: &[&str]| {
            let status = Command::new("git")
                .current_dir(&repo.0)
                .args(args)
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .env("GIT_CONFIG_GLOBAL", GIT_EMPTY_PATH)
                .env("GIT_AUTHOR_NAME", "Test")
                .env("GIT_AUTHOR_EMAIL", "test@example.invalid")
                .env("GIT_COMMITTER_NAME", "Test")
                .env("GIT_COMMITTER_EMAIL", "test@example.invalid")
                .status()
                .unwrap();
            assert!(status.success());
        };
        git(&["add", "--", "."]);
        git(&["commit", "-q", "-m", "names"]);
        for name in names {
            fs::write(repo.0.join(name), "one\nchanged\n").unwrap();
        }
        let result = refresh_sync(&repo.0);
        assert!(result.error.is_none(), "{:?}", result.error);
        for name in names {
            assert_eq!(result.diff_lines.get(name), Some(&vec![2]), "{name:?}");
        }
    }

    #[test]
    fn batched_diff_rejects_invalid_or_mismatched_records() {
        assert!(parse_batched_diff(":100644 100644 a b M\0name\0\0").is_err());
        assert!(parse_batched_diff("invalid\0name\0\0diff --git a/name b/name\n").is_err());
        assert!(parse_batched_diff("").unwrap().is_empty());
    }

    #[test]
    fn reads_branch_changed_files_and_diff() {
        let repo = TestRepo::new();
        let snapshot = refresh_sync(&repo.0);
        assert!(!snapshot.branch.is_empty(), "error: {:?}", snapshot.error);
        assert!(snapshot
            .changed
            .iter()
            .any(|(p, s)| p == "a.rs" && *s == GitFileStatus::Modified));
        assert!(snapshot
            .changed
            .iter()
            .any(|(p, s)| p == "b.rs" && *s == GitFileStatus::Untracked));
        assert!(snapshot
            .diff_lines
            .get("a.rs")
            .map(|v| v.contains(&2))
            .unwrap_or(false));
    }
}
