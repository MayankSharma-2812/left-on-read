use crate::{Format, diff::Report};
use std::fmt::Write;
pub fn safe(value: &str) -> String {
    value
        .chars()
        .map(|c| match c {
            ':' | '%' | '|' | ',' | '`' | '<' | '>' | '[' | ']' | '&' | '*' | '#' | '\\' => {
                format!("%{:02X}", c as u32)
            }
            c if c.is_control() || matches!(c, '\u{2028}' | '\u{2029}') => {
                format!("%{:02X}", c as u32)
            }
            c => c.into(),
        })
        .collect()
}
pub fn print(report: &Report, format: Format) {
    if matches!(format, Format::Json) {
        println!(
            "{}",
            serde_json::to_string(report)
                .unwrap()
                .replace("::", "\\u003a\\u003a")
        );
        return;
    }
    if matches!(format, Format::Text) {
        println!("{} • Left on Read", report.verdict);
        for finding in &report.findings {
            let at = finding.replacement.as_ref().unwrap_or(&finding.old);
            let replacement = finding
                .replacement
                .as_ref()
                .map(|r| safe(&r.name))
                .unwrap_or_else(|| "removed".into());
            println!(
                "\n{}  {}:{}  {}  {} → {}\n{}\n    {}",
                finding.severity,
                safe(&at.file),
                at.line,
                at.surface,
                safe(&finding.old.name),
                replacement,
                finding.affected,
                safe(&finding.fix)
                    .replace("%3A", ":")
                    .replace("::", "%3A%3A")
            );
        }
        for entry in &report.ignored {
            println!("Intentional removal • {}", safe(entry));
        }
        for warning in &report.warnings {
            println!("Review • {}", safe(warning));
        }
        if report.verdict == "PASS" {
            println!("No lost reads detected.");
        }
        return;
    }
    let mut summary = format!("## {} • Left on Read\n\n", report.verdict);
    if !report.findings.is_empty() {
        let groups: std::collections::BTreeSet<_> =
            report.findings.iter().map(|f| f.affected).collect();
        writeln!(summary,"{}\n\n| Level | Surface | Previous name | Possible replacement | Location |\n|---|---|---|---|---|",groups.into_iter().collect::<Vec<_>>().join(", ")).unwrap();
    }
    let mut fixes = String::new();
    for (idx, f) in report.findings.iter().enumerate() {
        let r = f.replacement.as_ref().unwrap_or(&f.old);
        let name = safe(&f.old.name);
        let path = safe(&r.file);
        let new = f
            .replacement
            .as_ref()
            .map(|v| safe(&v.name))
            .unwrap_or_else(|| "removed".into());
        writeln!(
            summary,
            "| {} | {} | `{}` | `{}` | {}:{} |",
            f.severity, r.surface, name, new, path, r.line
        )
        .unwrap();
        writeln!(
            fixes,
            "\n**{}** Restore compatibility for `{}`\n\n    {}",
            r.surface,
            name,
            f.fix
                .replace("::", "\\u003a\\u003a")
                .replace(['\r', '\n'], " ")
        )
        .unwrap();
        if idx < 50 {
            println!(
                "::{} file={},line={},title=Left on Read • {}::{} may lose {}. Restore the old read or migrate.",
                if f.severity == "warn" {
                    "warning"
                } else {
                    "error"
                },
                path,
                r.line,
                r.surface,
                f.affected,
                name
            )
        }
    }
    summary.push_str(&fixes);
    for item in &report.ignored {
        writeln!(summary, "\nIntentional removal • {}", safe(item)).unwrap()
    }
    for warning in &report.warnings {
        writeln!(summary, "\nReview • {}", safe(warning)).unwrap()
    }
    if report.verdict == "PASS" {
        summary.push_str("No lost reads detected.\n")
    }
    if summary.len() > 52 * 1024 {
        eprintln!("{summary}");
        let cut = summary[..summary.floor_char_boundary(51 * 1024)]
            .rfind('\n')
            .unwrap_or(0);
        summary.truncate(cut);
        summary.push_str("\nFull report in the log.");
    }
    println!("::sandbox-summary::\n{summary}::end-sandbox-summary::")
}
