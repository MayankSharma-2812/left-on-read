use crate::{Record, Snapshot};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
#[derive(Serialize)]
pub struct Finding {
    pub severity: &'static str,
    pub old: Record,
    pub replacement: Option<Record>,
    pub affected: &'static str,
    pub fix: String,
}
#[derive(Serialize)]
pub struct Report {
    pub verdict: &'static str,
    pub findings: Vec<Finding>,
    pub warnings: Vec<String>,
    pub ignored: Vec<String>,
}
impl Report {
    pub fn blocking(&self) -> bool {
        self.verdict == "FAIL"
    }
}
fn depends(r: &Record) -> bool {
    matches!(r.operation.as_str(), "read" | "publish") && r.confidence != "dynamic"
}
fn audience(surface: &str) -> &'static str {
    match surface {
        "WebSocket" => "Clients running the previous event protocol",
        "cookie" => "Returning visitors with existing cookies",
        "Redis" => "Requests using previously stored Redis values",
        "Celery" | "BullMQ" => "Jobs waiting on the original queue",
        _ => "Returning users with saved state",
    }
}
fn repair(old: &Record, new: Option<&Record>) -> String {
    let name = &old.name;
    let key = serde_json::to_string(name).unwrap();
    let next = new.map(|r| serde_json::to_string(&r.name).unwrap());
    let surface = &old.surface;
    if matches!(
        surface.as_str(),
        "localStorage" | "sessionStorage" | "AsyncStorage"
    ) {
        let prefix = if surface == "AsyncStorage" {
            "await "
        } else {
            ""
        };
        let fallback = format!("{prefix}{surface}.getItem({key})");
        return next.map_or(fallback.clone(), |v| {
            format!("{prefix}{surface}.getItem({v}) ?? {fallback}")
        });
    }
    match surface.as_str() {
        "zustand" => format!("{{ name: {key} }}"),
        "redux-persist" => format!("{{ keyPrefix: \"\", key: {key} }}"),
        "cookie" if old.file.ends_with(".py") => format!("request.cookies.get({key})"),
        "cookie" => format!("req.cookies[{key}]"),
        "WebSocket" => format!(
            "socket.{}({key}, {})",
            if old.operation == "publish" {
                "emit"
            } else {
                "on"
            },
            if old.operation == "publish" {
                "payload"
            } else {
                "handler"
            }
        ),
        "BullMQ" => format!("new Worker({key}, processor)"),
        "Celery" => format!("@app.task(queue={key})"),
        "Redis" if old.file.ends_with(".py") => format!(
            "r.get({})",
            key.replace("{}", "{id}")
                .replace("\"user:{id}\"", "f\"user:{id}\"")
        ),
        _ => format!("await redis.get({key})"),
    }
}
pub fn compare(
    before: Snapshot,
    after: Snapshot,
    ignore: Option<&String>,
) -> Result<Report, String> {
    let mut ignored = Vec::new();
    let mut exceptions = BTreeSet::new();
    for line in ignore
        .into_iter()
        .flat_map(|v| v.lines())
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
    {
        let mut parts = line.splitn(3, ' ');
        let (Some(surface), Some(name), Some(reason)) = (parts.next(), parts.next(), parts.next())
        else {
            return Err("Expected surface name reason in .leftonreadignore".into());
        };
        if surface.is_empty() || name.is_empty() || reason.trim().is_empty() {
            return Err("Ignore entries require an exact name and reason".into());
        }
        exceptions.insert((surface, name));
        ignored.push(line.to_string());
    }
    let incomplete: BTreeSet<_> = after
        .warnings
        .iter()
        .filter_map(|w| {
            w.strip_prefix("Parse error in ")?
                .strip_suffix(". Review reads manually.")
                .map(str::to_owned)
        })
        .collect();
    let mut warnings = before.warnings;
    warnings.extend(after.warnings);
    let mut current = BTreeMap::new();
    for r in before
        .records
        .iter()
        .chain(after.records.iter())
        .filter(|r| r.confidence == "dynamic")
    {
        warnings.push(format!(
            "{}:{} • Unresolved {} name {}",
            r.file, r.line, r.surface, r.name
        ));
    }
    let id = |r: &Record| {
        (
            r.surface.clone(),
            r.name.clone(),
            if r.surface == "WebSocket" {
                r.operation.clone()
            } else {
                String::new()
            },
        )
    };
    for r in &after.records {
        current.entry(id(r)).or_insert(false);
        if depends(r) {
            current.insert(id(r), true);
        }
    }
    let mut prior = BTreeMap::new();
    let mut ttl = BTreeSet::new();
    for r in &before.records {
        if r.confidence == "dynamic" || r.operation == "delete" {
            continue;
        }
        if r.ttl {
            ttl.insert(id(r));
        }
        let prev = prior.entry(id(r)).or_insert(r);
        if !depends(prev) && depends(r) {
            *prev = r
        }
    }
    let mut findings = vec![];
    for (key, old) in &prior {
        if current.get(key).is_some_and(|read| *read || !depends(old))
            || exceptions.contains(&(old.surface.as_str(), old.name.as_str()))
        {
            continue;
        }
        let mut candidates = after.records.iter().filter(|r| {
            r.surface == old.surface
                && r.operation == old.operation
                && r.confidence != "dynamic"
                && !prior.contains_key(&id(r))
        });
        let mut replacement = candidates.next();
        if candidates.next().is_some() {
            replacement = after.records.iter().find(|r| {
                r.surface == old.surface
                    && r.operation == old.operation
                    && r.file == old.file
                    && r.line == old.line
                    && !prior.contains_key(&id(r))
            })
        }
        let weak = old.confidence == "pattern"
            && old.name.split("{}").next().unwrap_or_default().len() < 3;
        let cache = old.name.to_lowercase().contains("cache")
            && replacement.is_some_and(|r| {
                old.name.replace(|c: char| c.is_ascii_digit(), "")
                    == r.name.replace(|c: char| c.is_ascii_digit(), "")
            });
        let warn = incomplete.contains(&old.file)
            || !depends(old)
            || weak
            || cache
            || ttl.contains(key)
            || old.surface == "sessionStorage";
        findings.push(Finding {
            severity: if warn { "warn" } else { "error" },
            old: (*old).clone(),
            replacement: replacement.cloned(),
            affected: audience(&old.surface),
            fix: repair(old, replacement),
        });
    }
    findings.sort_by_key(|f| f.severity);
    warnings.sort();
    warnings.dedup();
    let verdict = if findings.iter().any(|f| f.severity == "error") {
        "FAIL"
    } else if !findings.is_empty() || !warnings.is_empty() {
        "WARN"
    } else {
        "PASS"
    };
    Ok(Report {
        verdict,
        findings,
        warnings,
        ignored,
    })
}
