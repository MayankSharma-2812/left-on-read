use crate::Files;
use std::{
    io::{BufRead, BufReader, Read, Write},
    process::{Command, Stdio},
};
fn git(args: &[&str]) -> Result<Vec<u8>, String> {
    let out = Command::new("git")
        .args(args)
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).into_owned());
    }
    Ok(out.stdout)
}
fn relevant(path: &str) -> bool {
    if path == ".leftonreadignore" {
        return true;
    }
    let lower = path.to_lowercase();
    let Some((name, ext)) = lower.rsplit_once('.') else {
        return false;
    };
    matches!(ext, "ts" | "tsx" | "js" | "jsx" | "py" | "mjs" | "cjs")
        && !name.split('/').any(|part| {
            matches!(
                part,
                "test"
                    | "tests"
                    | "__tests__"
                    | "fixtures"
                    | "__fixtures__"
                    | "mocks"
                    | "__mocks__"
                    | "generated"
                    | "vendor"
                    | "vendored"
                    | "node_modules"
                    | "dist"
                    | "build"
                    | "coverage"
                    | ".next"
                    | ".venv"
                    | "venv"
                    | "target"
                    | "out"
                    | "third_party"
            ) || part.starts_with("test_")
        })
        && ![
            ".test",
            ".spec",
            ".mock",
            ".generated",
            ".min",
            "_test",
            ".d",
        ]
        .iter()
        .any(|s| name.ends_with(s))
}
pub fn load(revision: &str) -> Result<Files, String> {
    let hash = git(&[
        "rev-parse",
        "--verify",
        "--end-of-options",
        &format!("{revision}^{{commit}}"),
    ])?;
    let listing = git(&["ls-tree", "-rz", String::from_utf8_lossy(&hash).trim()])?;
    let mut entries = Vec::new();
    for row in listing.split(|b| *b == 0).filter(|r| !r.is_empty()) {
        let (meta, path) = std::str::from_utf8(row)
            .map_err(|_| "Non-UTF8 path")?
            .split_once('\t')
            .ok_or("Invalid tree")?;
        if meta.starts_with("100") && relevant(path) {
            entries.push((
                meta.split_whitespace().last().ok_or("Missing object")?,
                path,
            ))
        }
    }
    if entries.is_empty() {
        return Ok(Files::new());
    }
    let mut child = Command::new("git")
        .args(["cat-file", "--batch"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    let mut input = child.stdin.take().unwrap();
    let mut output = BufReader::new(child.stdout.take().unwrap());
    let result = (|| -> std::io::Result<Files> {
        let mut files = Files::new();
        for (id, path) in entries {
            writeln!(input, "{id}")?;
            let mut header = String::new();
            output.read_line(&mut header)?;
            let size = header
                .split_whitespace()
                .nth(2)
                .and_then(|s| s.parse::<usize>().ok())
                .ok_or(std::io::ErrorKind::InvalidData)?;
            if size > 16 * 1024 * 1024 {
                return Err(std::io::Error::other(format!(
                    "File exceeds 16 MiB: {path}"
                )));
            }
            let mut data = vec![0; size + 1];
            output.read_exact(&mut data)?;
            data.pop();
            files.insert(path.to_owned(), String::from_utf8_lossy(&data).into_owned());
        }
        Ok(files)
    })();
    drop(input);
    drop(output);
    let status = child.wait().map_err(|e| e.to_string())?;
    if !status.success() {
        return Err("Git could not read the requested blobs".into());
    }
    result.map_err(|e| e.to_string())
}
