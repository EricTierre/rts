//! `rts test [path]` — discover and run `.test.ts` / `.spec.ts` files.
//!
//! Each test file is compiled and executed via Cranelift JIT with the full
//! module graph resolved (supports `import { describe, test } from "rts:test"`).
//! The Rust-side test runner in `namespaces::test::runner` tracks pass/fail
//! counts and prints ANSI output; this command resets state between files,
//! auto-prints per-file summaries, and exits non-zero if any tests failed.

use std::path::{Path, PathBuf};

use anyhow::Result;

use crate::compile_options::CompileOptions;
use crate::namespaces::test::runner;

/// Outcome of running one test file in a subprocess.
#[derive(Debug)]
enum Outcome {
    Pass { tests: usize },
    Fail { passed: usize, failed: usize, stderr: String },
    Crash { code: String, stderr: String },
    Timeout,
    SpawnErr(String),
}

#[derive(Debug)]
struct FileResult {
    label: String,
    outcome: Outcome,
}

pub fn command(path: Option<String>) -> Result<()> {
    let root = match path {
        Some(ref p) => PathBuf::from(p),
        None => std::env::current_dir()?,
    };

    let files = if root.is_file() {
        vec![root.clone()]
    } else {
        discover_test_files(&root)
    };

    if files.is_empty() {
        eprintln!("no test files found in {}", root.display());
        return Ok(());
    }

    // Single-file: run in-process (also used by parent when spawning child).
    if files.len() == 1 {
        return run_single_in_process(&files[0], &root);
    }

    // Multi-file: parallel subprocesses, one per worker thread.
    // Each completed file prints a status line immediately (print_mutex guards
    // stderr so lines don't interleave). Full details for failures are
    // buffered and printed at the end.
    let exe = std::env::current_exe()
        .map_err(|e| anyhow::anyhow!("failed to locate rts executable: {e}"))?;
    let backtrace_val = std::env::var("RUST_BACKTRACE").unwrap_or_else(|_| "1".to_string());

    let total_count = files.len();
    let results: Vec<FileResult> = {
        use std::sync::atomic::{AtomicUsize, Ordering};
        use std::sync::{Arc, Mutex};

        let queue = Arc::new(Mutex::new(files.iter().enumerate()));
        let parallelism = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(4);
        let results_store: Arc<Mutex<Vec<(usize, FileResult)>>> =
            Arc::new(Mutex::new(Vec::with_capacity(files.len())));
        let done_count = Arc::new(AtomicUsize::new(0));
        let print_mutex = Arc::new(Mutex::new(()));

        std::thread::scope(|s| {
            for _ in 0..parallelism {
                let queue = Arc::clone(&queue);
                let results_store = Arc::clone(&results_store);
                let done_count = Arc::clone(&done_count);
                let print_mutex = Arc::clone(&print_mutex);
                let exe = &exe;
                let backtrace_val = &backtrace_val;
                let root = &root;
                s.spawn(move || loop {
                    let (idx, file) = {
                        let mut q = queue.lock().unwrap();
                        match q.next() {
                            Some((i, f)) => (i, f),
                            None => break,
                        }
                    };
                    let label = relative_label(file, root);
                    let result = run_child_with_timeout(exe, file, backtrace_val, &label);
                    let n = done_count.fetch_add(1, Ordering::Relaxed) + 1;

                    // Print one status line per completed file — mutex ensures
                    // no interleaving between threads.
                    {
                        let _guard = print_mutex.lock().unwrap();
                        let prefix = format!("\x1b[2m[{n}/{total_count}]\x1b[0m");
                        match &result.outcome {
                            Outcome::Pass { tests } =>
                                eprintln!("{prefix} {} {} \x1b[2m({tests} test{})\x1b[0m",
                                    green("✓"), label,
                                    if *tests == 1 { "" } else { "s" }),
                            Outcome::Fail { failed, passed, .. } =>
                                eprintln!("{prefix} {} {} \x1b[2m({passed} passed, {failed} failed)\x1b[0m",
                                    red("✗"), label),
                            Outcome::Crash { code, .. } =>
                                eprintln!("{prefix} {} {} \x1b[2m(crash {code})\x1b[0m",
                                    red("✗"), label),
                            Outcome::Timeout =>
                                eprintln!("{prefix} \x1b[33m⏱\x1b[0m {} \x1b[2m(timeout)\x1b[0m",
                                    label),
                            Outcome::SpawnErr(e) =>
                                eprintln!("{prefix} {} {} \x1b[2m(spawn: {e})\x1b[0m",
                                    red("✗"), label),
                        }
                    }

                    results_store.lock().unwrap().push((idx, result));
                });
            }
        });

        let mut v = Arc::try_unwrap(results_store).unwrap().into_inner().unwrap();
        v.sort_unstable_by_key(|(i, _)| *i);
        v.into_iter().map(|(_, r)| r).collect()
    };

    // Print full details only for failures.
    let mut any_detail = false;
    for result in &results {
        let details = match &result.outcome {
            Outcome::Fail { stderr, .. } | Outcome::Crash { stderr, .. } => Some(stderr.as_str()),
            _ => None,
        };
        if let Some(stderr) = details {
            if !any_detail {
                eprintln!("\n\x1b[2m{}\x1b[0m", "─".repeat(40));
                eprintln!("\x1b[1mFAILURES\x1b[0m");
                any_detail = true;
            }
            eprintln!("\n\x1b[2m{}\x1b[0m", result.label);
            emit_child_output(stderr);
        }
    }

    // Grand summary.
    let mut pass_files = 0usize;
    let mut fail_files = 0usize;
    let mut timeout_files = 0usize;
    let mut grand_passed = 0usize;
    let mut grand_failed = 0usize;
    for result in &results {
        match &result.outcome {
            Outcome::Pass { tests } => { pass_files += 1; grand_passed += tests; }
            Outcome::Fail { passed, failed, .. } => {
                fail_files += 1;
                grand_passed += passed;
                grand_failed += failed;
            }
            Outcome::Crash { .. } | Outcome::SpawnErr(_) => { fail_files += 1; grand_failed += 1; }
            Outcome::Timeout => { timeout_files += 1; fail_files += 1; }
        }
    }

    let sep = format!("\x1b[2m{}\x1b[0m", "─".repeat(40));
    eprintln!("\n{sep}");
    let timeout_part = if timeout_files > 0 {
        format!(", {} timeout", yellow(&timeout_files.to_string()))
    } else {
        String::new()
    };
    eprintln!(" Files  {} passed, {} failed{timeout_part}, {} total",
        grand_passed_label(fail_files == 0, pass_files),
        failed_label(fail_files),
        pass_files + fail_files + timeout_files,
    );
    let total_tests = grand_passed + grand_failed;
    eprintln!(" Tests  {} passed, {} failed, {} total",
        grand_passed_label(grand_failed == 0, grand_passed),
        failed_label(grand_failed),
        total_tests,
    );
    eprintln!();

    if fail_files > 0 {
        std::process::exit(1);
    }
    Ok(())
}

fn run_single_in_process(file: &Path, root: &Path) -> Result<()> {
    let label = relative_label(file, root);
    eprintln!("\n{}", dim(&label));

    runner::reset_runner();
    crate::namespaces::gc::error::__RTS_FN_RT_ERROR_CLEAR();
    crate::namespaces::gc::stack::reset_stack_depth();

    let options = CompileOptions::default();
    let run_result = crate::pipeline::run_jit_with_imports(file, options);

    runner::__RTS_FN_NS_TEST_CORE_PRINT_SUMMARY();

    let file_failed = runner::runner_failed();

    if run_result.is_err() || file_failed > 0 {
        if let Err(ref e) = run_result {
            let use_color = crate::diagnostics::reporter::stderr_supports_color();
            let engine = crate::diagnostics::reporter::global_engine();
            let msg = if engine.has_errors() {
                engine.render_all(use_color)
            } else {
                crate::diagnostics::reporter::format_anyhow_error(e, use_color)
            };
            for line in msg.lines() {
                eprintln!("  {line}");
            }
        }
        std::process::exit(1);
    }
    Ok(())
}

/// Kills a process by PID. Best-effort; errors are silently ignored.
fn kill_by_pid(pid: u32) {
    #[cfg(unix)]
    {
        // SAFETY: kill(2) with SIGKILL is always safe.
        unsafe { libc::kill(pid as i32, libc::SIGKILL); }
    }
    #[cfg(windows)]
    {
        let _ = std::process::Command::new("taskkill")
            .args(["/F", "/PID", &pid.to_string()])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
    }
    #[cfg(not(any(unix, windows)))]
    { let _ = pid; }
}

/// Runs one `rts test <file>` subprocess with a hard timeout.
///
/// On timeout: kill by PID, drop the waiter JoinHandle (detaches the thread —
/// it exits on its own once the OS cleans up the killed process). This avoids
/// deadlock from joining a thread that blocks in wait_with_output forever.
fn run_child_with_timeout(
    exe: &Path,
    file: &Path,
    backtrace_val: &str,
    label: &str,
) -> FileResult {
    const TIMEOUT_SECS: u64 = 30;

    let child = match std::process::Command::new(exe)
        .arg("test")
        .arg(file)
        .env("RUST_BACKTRACE", backtrace_val)
        .env("RTS_TEST_TRACE_STAGES", "1")
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
    {
        Ok(c) => c,
        Err(e) => {
            return FileResult {
                label: label.to_string(),
                outcome: Outcome::SpawnErr(e.to_string()),
            };
        }
    };

    let pid = child.id();
    let (tx, rx) = std::sync::mpsc::channel();
    // waiter thread: blocks in wait_with_output, sends result on channel.
    let waiter = std::thread::spawn(move || {
        let _ = tx.send(child.wait_with_output());
    });

    match rx.recv_timeout(std::time::Duration::from_secs(TIMEOUT_SECS)) {
        Ok(Ok(o)) => {
            let _ = waiter.join();
            classify(label, &o)
        }
        Ok(Err(e)) => {
            let _ = waiter.join();
            FileResult { label: label.to_string(), outcome: Outcome::SpawnErr(format!("wait: {e}")) }
        }
        Err(_timeout) => {
            kill_by_pid(pid);
            // Drop waiter without joining — it will exit once the killed
            // process's pipes close. Joining here would block if kill failed.
            drop(waiter);
            FileResult { label: label.to_string(), outcome: Outcome::Timeout }
        }
    }
}

/// Classifies a subprocess Output into an Outcome.
fn classify(label: &str, o: &std::process::Output) -> FileResult {
    let stderr = String::from_utf8_lossy(&o.stderr).into_owned();
    let stdout = String::from_utf8_lossy(&o.stdout).into_owned();
    let (passed, failed) = parse_summary_counts(&stderr);

    let outcome = if o.status.success() && failed == 0 {
        Outcome::Pass { tests: passed }
    } else if failed > 0 || (passed > 0 && !o.status.success()) {
        Outcome::Fail { passed, failed, stderr }
    } else {
        // No test counts parsed — treat as crash.
        let code = o.status.code()
            .map(|c| c.to_string())
            .unwrap_or_else(|| "signal".to_string());
        let mut detail = stderr;
        if !stdout.trim().is_empty() {
            detail.push_str("\n  --- stdout ---\n");
            detail.push_str(&stdout);
        }
        Outcome::Crash { code, stderr: detail }
    };

    FileResult { label: label.to_string(), outcome }
}

/// Re-emits child stderr, skipping the first two lines (blank + label header).
/// Child always starts with `\n<dim_label>` from run_single_in_process;
/// parent already printed the header.
fn emit_child_output(stderr: &str) {
    let mut lines = stderr.lines();
    lines.next(); // blank
    lines.next(); // label
    for l in lines {
        eprintln!("{l}");
    }
}

/// Extrai contadores de "X test(s) passed" / "Y test(s) failed" do output.
fn parse_summary_counts(text: &str) -> (usize, usize) {
    let mut passed = 0usize;
    let mut failed = 0usize;
    for line in text.lines() {
        let plain = strip_ansi(line);
        if let Some(n) = find_count_with_suffix(&plain, "passed") { passed = n; }
        if let Some(n) = find_count_with_suffix(&plain, "failed") { failed = n; }
    }
    (passed, failed)
}

fn find_count_with_suffix(line: &str, suffix: &str) -> Option<usize> {
    let needle_pl = format!(" tests {suffix}");
    let needle_sg = format!(" test {suffix}");
    let (pos, key_len) = if let Some(p) = line.find(&needle_pl) {
        (p, needle_pl.len())
    } else if let Some(p) = line.find(&needle_sg) {
        (p, needle_sg.len())
    } else {
        return None;
    };
    let end = pos + key_len;
    if end != line.len() && !line.as_bytes()[end].is_ascii_whitespace() {
        return None;
    }
    let prefix = &line[..pos];
    let last_token = prefix.rsplit_terminator(|c: char| !c.is_ascii_digit()).next()?;
    last_token.parse::<usize>().ok()
}

fn strip_ansi(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == 0x1b && bytes.get(i + 1) == Some(&b'[') {
            i += 2;
            while i < bytes.len() && !(bytes[i] as char).is_alphabetic() { i += 1; }
            if i < bytes.len() { i += 1; }
        } else {
            out.push(bytes[i] as char);
            i += 1;
        }
    }
    out
}

fn discover_test_files(root: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    walk_dir(root, &mut files);
    files.sort();
    files
}

fn walk_dir(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    let mut entries: Vec<_> = entries.flatten().collect();
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let path = entry.path();
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        if path.is_dir() {
            if name_str == "node_modules" || name_str.starts_with('.') { continue; }
            walk_dir(&path, out);
        } else if name_str.ends_with(".test.ts") || name_str.ends_with(".spec.ts") {
            out.push(path);
        }
    }
}

fn relative_label(file: &Path, root: &Path) -> String {
    if root.is_file() { return file.display().to_string(); }
    file.strip_prefix(root)
        .map(|p| p.display().to_string())
        .unwrap_or_else(|_| file.display().to_string())
}

fn dim(s: &str) -> String { format!("\x1b[2m{s}\x1b[0m") }
fn green(s: &str) -> String { format!("\x1b[32m{s}\x1b[0m") }
fn red(s: &str) -> String { format!("\x1b[31m{s}\x1b[0m") }
fn yellow(s: &str) -> String { format!("\x1b[33m{s}\x1b[0m") }

fn grand_passed_label(all_ok: bool, n: usize) -> String {
    if all_ok { green(&n.to_string()) } else { n.to_string() }
}
fn failed_label(n: usize) -> String {
    if n > 0 { red(&n.to_string()) } else { n.to_string() }
}
