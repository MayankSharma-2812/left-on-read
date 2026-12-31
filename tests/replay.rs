use std::{fs, process::Command};
#[test]
fn fixtures() {
    let mut failures = vec![];
    for entry in fs::read_dir("tests/fixtures").unwrap() {
        let case = entry.unwrap().path();
        let expected: serde_json::Value =
            serde_json::from_slice(&fs::read(case.join("expected.json")).unwrap()).unwrap();
        let dir = std::env::temp_dir().join(format!(
            "lor-{}-{}",
            std::process::id(),
            case.file_name().unwrap().to_str().unwrap()
        ));
        fs::create_dir_all(&dir).unwrap();
        let git = |args: &[&str]| {
            assert!(
                Command::new("git")
                    .current_dir(&dir)
                    .args(args)
                    .output()
                    .unwrap()
                    .status
                    .success()
            )
        };
        git(&["init", "-q"]);
        for phase in ["base", "head"] {
            for item in fs::read_dir(&dir).unwrap() {
                let path = item.unwrap().path();
                if path.is_file() {
                    fs::remove_file(path).unwrap()
                }
            }
            for item in fs::read_dir(case.join(phase)).unwrap() {
                let item = item.unwrap();
                fs::copy(item.path(), dir.join(item.file_name())).unwrap();
            }
            git(&["add", "."]);
            git(&[
                "-c",
                "user.name=Fixture",
                "-c",
                "user.email=test@example.invalid",
                "commit",
                "--allow-empty",
                "-qm",
                phase,
            ]);
        }
        let run = |args: &[&str]| {
            Command::new(env!("CARGO_BIN_EXE_left-on-read"))
                .current_dir(&dir)
                .env_remove("CHAINGUARD_BASE_REVISION")
                .args(args)
                .output()
                .unwrap()
        };
        let no_base = case.ends_with("no-base");
        let out = if no_base {
            run(&[])
        } else {
            run(&["--base", "HEAD^", "--format", "json"])
        };
        let body = String::from_utf8(out.stdout).unwrap();
        let warn = body.contains("\"verdict\":\"WARN\"");
        if out.status.code().map(i64::from) != expected["exit"].as_i64() || warn != expected["warn"]
        {
            failures.push(format!(
                "{} {body} {}",
                case.display(),
                String::from_utf8_lossy(&out.stderr)
            ))
        }
        if case.ends_with("injection") {
            let out = run(&["--base", "HEAD^", "--format", "sandbox"]);
            let s = String::from_utf8(out.stdout).unwrap();
            assert_eq!(s.matches("::error ").count(), 1);
            assert_eq!(s.matches("::sandbox-summary::").count(), 1);
        }
        fs::remove_dir_all(dir).unwrap();
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"))
}
