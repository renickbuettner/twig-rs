use std::env;
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

mod site;

fn main() {
    if let Err(error) = run() {
        eprintln!("xtask: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let mut args = env::args().skip(1);
    match args.next().as_deref() {
        Some("check-file-size") => check_file_size(),
        Some("check-doc-links") => check_doc_links(args.map(PathBuf::from).collect()),
        Some("wasm-size-check") => wasm_size_check(),
        Some("site") => site::build(args),
        Some(command) => Err(format!("unknown subcommand: {command}")),
        None => {
            Err("expected check-file-size, check-doc-links, wasm-size-check, or site".to_owned())
        }
    }
}

fn check_file_size() -> Result<(), String> {
    let mut files = Vec::new();
    collect_rust_files(Path::new("crates"), &mut files)?;
    files.sort();

    let mut oversized = false;
    for path in files {
        let count = line_count(&path)?;
        if count > 500 {
            println!("{}: {count} lines (limit 500)", path.display());
            oversized = true;
        }
    }
    if oversized {
        return Err("Rust files exceed the 500-line limit".to_owned());
    }
    Ok(())
}

fn collect_rust_files(directory: &Path, files: &mut Vec<PathBuf>) -> Result<(), String> {
    let entries = fs::read_dir(directory)
        .map_err(|error| format!("cannot read {}: {error}", directory.display()))?;
    for entry in entries {
        let entry = entry.map_err(|error| error.to_string())?;
        let path = entry.path();
        let kind = entry
            .file_type()
            .map_err(|error| format!("cannot inspect {}: {error}", path.display()))?;
        if kind.is_dir() && entry.file_name() != "target" {
            collect_rust_files(&path, files)?;
        } else if kind.is_file() && path.extension().is_some_and(|extension| extension == "rs") {
            files.push(path);
        }
    }
    Ok(())
}

fn line_count(path: &Path) -> Result<usize, String> {
    let file = File::open(path).map_err(|error| error.to_string())?;
    BufReader::new(file).lines().try_fold(0, |count, line| {
        line.map(|_| count + 1).map_err(|error| error.to_string())
    })
}

fn check_doc_links(mut files: Vec<PathBuf>) -> Result<(), String> {
    if files.is_empty() {
        files = vec![
            PathBuf::from("README.md"),
            PathBuf::from("crates/twig/README.md"),
        ];
        let entries =
            fs::read_dir("docs").map_err(|error| format!("cannot read docs/: {error}"))?;
        let mut docs = entries
            .map(|entry| {
                entry
                    .map(|entry| entry.path())
                    .map_err(|error| error.to_string())
            })
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| format!("cannot read docs/ entry: {error}"))?;
        docs.retain(|path| path.is_file() && path.extension().is_some_and(|ext| ext == "md"));
        docs.sort();
        files.extend(docs);
    }

    let mut problems = 0;
    for file in files {
        problems += check_doc_file(&file)?;
    }
    if problems > 0 {
        Err(format!("found {problems} documentation problem(s)"))
    } else {
        println!("ok");
        Ok(())
    }
}

fn check_doc_file(file: &Path) -> Result<usize, String> {
    let contents = fs::read_to_string(file)
        .map_err(|error| format!("cannot read {}: {error}", file.display()))?;
    let mut problems = 0;
    let line_count = contents.lines().count();

    if line_count >= 500 {
        report_problem(file, 0, "has 500 or more lines");
        problems += 1;
    }
    let fences = contents
        .lines()
        .filter(|line| line.trim_start().starts_with("```"))
        .count();
    if fences % 2 != 0 {
        report_problem(file, 0, "has an unbalanced ``` fence");
        problems += 1;
    }

    for (index, line) in contents.lines().enumerate() {
        let mut remaining = line;
        while let Some(open) = remaining.find("](") {
            let target_start = open + 2;
            let after_open = &remaining[target_start..];
            let Some(close) = after_open.find(')') else {
                break;
            };
            let target = after_open[..close].trim();
            if !target.is_empty() {
                problems += check_link_target(file, index + 1, target)?;
            }
            remaining = &after_open[close + 1..];
        }
    }
    Ok(problems)
}

fn check_link_target(file: &Path, line: usize, target: &str) -> Result<usize, String> {
    let lower = target.to_ascii_lowercase();
    let external = ["http:", "https:", "mailto:"]
        .iter()
        .any(|scheme| lower.starts_with(scheme));
    if external || target.starts_with('#') {
        return Ok(0);
    }

    let (path_part, fragment) = match target.split_once('#') {
        Some(parts) => parts,
        None => (target, ""),
    };
    let target_path = match file.parent() {
        Some(parent) => parent.join(path_part),
        None => PathBuf::from(path_part),
    };
    if !target_path.exists() {
        report_problem(
            file,
            line,
            &format!("link target does not exist: {target_path:?}"),
        );
        return Ok(1);
    }
    if !fragment.is_empty() && path_part.ends_with(".md") {
        let contents = fs::read_to_string(&target_path)
            .map_err(|error| format!("cannot read {}: {error}", target_path.display()))?;
        let has_heading = contents
            .lines()
            .any(|heading| heading_slug(heading).as_deref() == Some(fragment));
        if !has_heading {
            report_problem(file, line, &format!("heading fragment not found: {target}"));
            return Ok(1);
        }
    }
    Ok(0)
}

fn heading_slug(line: &str) -> Option<String> {
    let title = line
        .strip_prefix('#')?
        .trim_start_matches('#')
        .strip_prefix(' ')?;
    let filtered = title
        .chars()
        .flat_map(char::to_lowercase)
        .filter(|character| {
            character.is_ascii_lowercase()
                || character.is_ascii_digit()
                || matches!(*character, '_' | ' ' | '-')
        })
        .collect::<String>();
    Some(filtered.trim().replace(' ', "-"))
}

fn report_problem(file: &Path, line: usize, message: &str) {
    if line == 0 {
        println!("{}: {message}", file.display());
    } else {
        println!("{}:{line}: {message}", file.display());
    }
}

fn wasm_size_check() -> Result<(), String> {
    let budget = fs::read_to_string("tools/wasm-size.budget")
        .map_err(|error| format!("cannot read tools/wasm-size.budget: {error}"))?;
    let mut failures = 0;
    for (index, line) in budget.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let fields = line.split_whitespace().collect::<Vec<_>>();
        if fields.len() != 2 {
            return Err(format!("invalid budget at line {}", index + 1));
        }
        let limit = fields[1]
            .parse::<u64>()
            .map_err(|error| format!("invalid limit at line {}: {error}", index + 1))?;
        let variant = fields[0];
        let artifact = PathBuf::from("packages/twig-wasm/dist")
            .join(variant)
            .join("twig_wasm_bg.wasm");
        match wasm_sizes(&artifact) {
            Ok((raw, compressed)) => {
                let status = if compressed <= limit { "ok" } else { "FAIL" };
                println!("{variant}: raw={raw} gzip={compressed} limit={limit} {status}");
                if compressed > limit {
                    failures += 1;
                }
            }
            Err(error) => {
                println!("{variant}: FAIL ({error})");
                failures += 1;
            }
        }
    }
    if failures > 0 {
        return Err(format!("{failures} wasm size check(s) failed"));
    }
    Ok(())
}

fn wasm_sizes(path: &Path) -> Result<(u64, u64), String> {
    let raw = fs::metadata(path)
        .map_err(|error| format!("missing or unreadable {}: {error}", path.display()))?
        .len();
    let mut child = Command::new("gzip")
        .args(["-9", "-c"])
        .arg(path)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| format!("cannot run gzip: {error}"))?;
    let mut stdout = child
        .stdout
        .take()
        .ok_or_else(|| "gzip stdout unavailable".to_owned())?;
    let compressed = io::copy(&mut stdout, &mut io::sink())
        .map_err(|error| format!("cannot read gzip output: {error}"))?;
    let status = child
        .wait()
        .map_err(|error| format!("cannot wait for gzip: {error}"))?;
    if !status.success() {
        return Err(format!("gzip exited with {status}"));
    }
    Ok((raw, compressed))
}
