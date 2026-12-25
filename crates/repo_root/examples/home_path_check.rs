//! Fail when a line added since a base commit holds the home folder of an account.
//!
//! Usage: home_path_check BASE | --self-test
//!
//! A build or test log writes absolute paths. Record them with /home/worker in place of the home folder. Only the names
//! of `ALLOWED` pass, so a new account fails without being named here.
//!
//! A path that follows a letter, a digit, a dot, a hyphen, an underscore, # or ] belongs to a URL or a longer path and is
//! not read, except after a compiler flag of one letter (-I, -L). A page address that begins at a home route looks like a
//! home folder and fails. Files that git compares as binary are counted and not read.
//!
//! Exit: 0 clean; 1 a path was found; 2 the comparison could not be read. The file uses the standard library alone, so
//! the pull-request job compiles it with rustc in seconds.

use std::process::{Command, ExitCode};

/// The neutral account, placeholders, the accounts of hosted runners and containers, and the folders that published
/// third-party material cites.
const ALLOWED: [&str; 17] = [
    "worker",
    "user",
    "username",
    "USER",
    "name",
    "NAME",
    "you",
    "example",
    "runner",
    "runneradmin",
    "vscode",
    "Shared",
    "Public",
    "Default",
    "baez",
    "sorce",
    "conda",
];

struct Report {
    findings: Vec<String>,
    binary_files: usize,
}

fn is_separator(byte: u8) -> bool {
    matches!(byte, b'/' | b'\\')
}

fn is_name_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'.' | b'-') || byte >= 0x80
}

/// The end of a run of separators that starts at `at`, or None when no separator stands there.
fn separators(line: &[u8], at: usize) -> Option<usize> {
    let length = line[at..]
        .iter()
        .take_while(|byte| is_separator(**byte))
        .count();
    (length > 0).then_some(at + length)
}

/// The start of the account name when a home folder begins at `at`.
fn name_start(line: &[u8], at: usize) -> Option<usize> {
    let folder = separators(line, at)?;
    let rest = &line[folder..];
    let backslashes = line[at..folder].iter().all(|byte| *byte == b'\\');
    let length = if rest.starts_with(b"home") {
        4
    } else if rest.starts_with(b"Users")
        || (backslashes && rest.len() > 5 && rest[..5].eq_ignore_ascii_case(b"users"))
    {
        5
    } else {
        return None;
    };
    let name = separators(line, folder + length)?;
    let first = *line.get(name)?;
    (is_name_byte(first) && !matches!(first, b'.' | b'-')).then_some(name)
}

/// Whether the text before a path marks it as part of a URL or of a longer path.
fn continues(before: &[u8]) -> bool {
    let Some(previous) = before.last() else {
        return false;
    };
    let flag = before.len() >= 2
        && previous.is_ascii_alphabetic()
        && before[before.len() - 2] == b'-'
        && (before.len() == 2 || !is_name_byte(before[before.len() - 3]));
    !flag
        && (previous.is_ascii_alphanumeric()
            || matches!(previous, b'.' | b'_' | b'-' | b'#' | b']'))
}

/// The home folders of accounts in one line that `ALLOWED` does not name.
fn home_folders(line: &[u8]) -> Vec<String> {
    let mut found = Vec::new();
    let mut at = 0;
    while at < line.len() {
        let Some(name) = name_start(line, at) else {
            at = separators(line, at).unwrap_or(at + 1);
            continue;
        };
        let end = name
            + line[name..]
                .iter()
                .take_while(|byte| is_name_byte(**byte))
                .count();
        let account = String::from_utf8_lossy(&line[name..end]);
        // A sentence ends after the name; a dot or hyphen before a separator belongs to the name.
        let inside = line.get(end).is_some_and(|byte| is_separator(*byte));
        let account = if inside {
            &*account
        } else {
            account.trim_end_matches(['.', '-'])
        };
        if !continues(&line[..at]) && !ALLOWED.contains(&account) {
            found.push(String::from_utf8_lossy(&line[at..end]).into_owned());
        }
        at = end;
    }
    found
}

/// Read a unified diff without context lines.
fn scan(diff: &[u8]) -> Report {
    let mut report = Report {
        findings: Vec::new(),
        binary_files: 0,
    };
    let (mut file, mut number, mut header) = (String::new(), 0_usize, false);
    for line in diff.split(|byte| *byte == b'\n') {
        if line.starts_with(b"diff --git ") {
            header = true;
        } else if line.starts_with(b"@@ ") {
            header = false;
            let text = String::from_utf8_lossy(line);
            let start = text.split(' ').find_map(|field| field.strip_prefix('+'));
            number = start
                .and_then(|field| field.split(',').next())
                .and_then(|field| field.parse().ok())
                .unwrap_or(0);
        } else if header {
            if let Some(path) = line.strip_prefix(b"+++ b/") {
                file = String::from_utf8_lossy(path)
                    .trim_end_matches('\t')
                    .to_owned();
            } else if let Some(path) = line.strip_prefix(b"+++ ") {
                file = String::from_utf8_lossy(path).into_owned();
            } else if line.starts_with(b"Binary files ") {
                report.binary_files += 1;
            }
        } else if let Some(added) = line.strip_prefix(b"+") {
            report.findings.extend(
                home_folders(added)
                    .iter()
                    .map(|path| format!("{file}:{number}: {path}")),
            );
            number += 1;
        }
    }
    report
}

fn git(arguments: &[&str]) -> Result<Vec<u8>, String> {
    let output = Command::new("git")
        .args(arguments)
        .output()
        .map_err(|error| format!("git: {error}"))?;
    if output.status.success() {
        Ok(output.stdout)
    } else {
        Err(format!(
            "git {}: {}",
            arguments[0],
            String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}

fn added_since(base: &str) -> Result<Report, String> {
    let name = format!("{base}^{{commit}}");
    let commit = git(&["rev-parse", "--verify", "--end-of-options", &name])?;
    let commit = String::from_utf8_lossy(&commit).trim().to_owned();
    let options = [
        "-c",
        "core.quotePath=false",
        "diff",
        "--no-ext-diff",
        "--no-textconv",
        "--no-color",
        "--no-renames",
    ];
    let sides = [
        "--src-prefix=a/",
        "--dst-prefix=b/",
        "--unified=0",
        "--inter-hunk-context=0",
        "--no-relative",
        &commit,
        "HEAD",
        "--",
    ];
    git(&[&options[..], &sides[..]].concat()).map(|diff| scan(&diff))
}

/// Planted lines that must fail and lines that must pass. Folder and name stand apart, so this source passes the check
/// and the commit guards that look for such paths.
fn self_test() -> Result<(), String> {
    let (home, users, name) = ("/home", "/Users", "planted");
    let plant = |line: &str| {
        scan(format!("diff --git a/a log b/a log\n--- a/a log\t\n+++ b/a log\t\n@@ -0,0 +7,2 @@\n+x\n+{line}\n").as_bytes())
    };
    let bad = [
        format!("error at {home}/{name}/src/lib.rs"),
        format!("cwd={users}/{name}"),
        format!(r"C:\Users\{name}\x"),
        format!(r#""C:\\Users\\{name}\\x""#),
        format!(r"c:\users\{name}"),
        format!("{home}/worker/a {home}/{name}/b"),
        format!("{home}/worker:{home}/{name}"),
        format!("file://{home}/{name}/a"),
        format!("++ {home}/{name}"),
        format!("cc -I{home}/{name}/include"),
        format!("{home}/{name}."),
        format!("{home}/baez\u{e9}{name}"),
    ];
    for line in &bad {
        let findings = plant(line).findings;
        if findings.len() != 1
            || !findings[0].starts_with("a log:8: ")
            || !findings[0].trim_end_matches('.').ends_with(name)
        {
            return Err(format!("missed or misreported: {line}: {findings:?}"));
        }
    }
    let good = [
        format!("{home}/worker/src/lib.rs {home}/baez/x {home}/sorce/x {home}/conda/feedstock"),
        format!("{home}/$USER/x {home}/<name>/x"),
        format!("https://example.org{home}/{name} https://example.org/#{home}/{name}"),
        format!("/homeless/{name} tests/users/{name} /srv{home}/{name}"),
        format!("the home folder /var/home /home/ /home, as in {home}/worker."),
    ];
    for line in &good {
        let findings = plant(line).findings;
        if !findings.is_empty() {
            return Err(format!("refused: {line}: {findings:?}"));
        }
    }
    let removed = format!(
        "diff --git a/log b/log\n--- a/log\n+++ b/log\n@@ -3 +2,0 @@\n-{home}/{name}/old\n"
    );
    if !scan(removed.as_bytes()).findings.is_empty() {
        return Err("read a removed line".to_owned());
    }
    if plant(&format!("{home}/worker-/src")).findings.len() != 1 {
        return Err("took a longer name for an allowed one".to_owned());
    }
    let binary = b"diff --git a/x b/x\nBinary files a/x and b/x differ\n";
    if scan(binary).binary_files != 1 {
        return Err("lost a binary file".to_owned());
    }
    if added_since("--stat").is_ok() {
        return Err("took an option for a commit".to_owned());
    }
    Ok(())
}

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|text| text.to_string_lossy().into_owned())
        .collect();
    let [argument] = arguments.as_slice() else {
        eprintln!("usage: home_path_check BASE | --self-test");
        return ExitCode::from(2);
    };
    if argument == "--self-test" {
        return match self_test() {
            Ok(()) => {
                println!("home_path_check: self-test passed");
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("home_path_check: {error}");
                ExitCode::FAILURE
            }
        };
    }
    match added_since(argument) {
        Err(error) => {
            eprintln!("home_path_check: {error}");
            ExitCode::from(2)
        }
        Ok(report) => {
            if report.binary_files > 0 {
                eprintln!(
                    "home_path_check: {} binary file(s) not read",
                    report.binary_files
                );
            }
            if report.findings.is_empty() {
                println!("home_path_check: no home folder of an account in the added lines");
                return ExitCode::SUCCESS;
            }
            println!("{}", report.findings.join("\n"));
            eprintln!("home_path_check: write /home/worker in place of each home folder above");
            ExitCode::FAILURE
        }
    }
}
