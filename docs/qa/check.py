"""Measure the built release CLI against temporary commits. No repository is modified."""
import argparse
import csv
import json
import os
import statistics
import subprocess
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
BIN = ROOT / "target/release/left-on-read"
ENV = dict(os.environ, GIT_AUTHOR_NAME="Fixture", GIT_AUTHOR_EMAIL="qa@example.invalid",
           GIT_COMMITTER_NAME="Fixture", GIT_COMMITTER_EMAIL="qa@example.invalid",
           GIT_CONFIG_GLOBAL=os.devnull, GIT_CONFIG_NOSYSTEM="1")
for variable in ("CHAINGUARD_BASE_REVISION", "GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE"):
    ENV.pop(variable, None)

if not __debug__:
    raise RuntimeError("Run Python with assertions enabled")


def git(repo, *args):
    return subprocess.check_output(["git", *args], cwd=repo, text=True, env=ENV).strip()


def snapshot(repo, sources):
    # Only the fixture repository created below is ever staged.
    git(repo, "rm", "-rqf", "--ignore-unmatch", ".")
    for name, body in sources.items():
        path = repo / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(body)
    git(repo, "add", ".")
    git(repo, "commit", "--allow-empty", "-qm", "snapshot")
    return git(repo, "rev-parse", "HEAD")


def run(repo, *args, **env):
    return subprocess.run([BIN, *args], cwd=repo, env={**ENV, **env},
                          capture_output=True, text=True, timeout=90)


def cli(repo, base, head="HEAD"):
    return run(repo, "--base", base, "--head", head, "--format", "json")


def fixtures(repo, dest):
    rows = []
    for case in sorted((ROOT / "tests/fixtures").iterdir()):
        expected = json.loads((case / "expected.json").read_text())
        for phase in ("base", "head"):
            snapshot(repo, {f.name: f.read_bytes() for f in (case / phase).iterdir()})
        code = expected["exit"]
        want = {0: "WARN" if expected["warn"] else "PASS", 1: "FAIL", 2: "ERROR"}[code]
        result = run(repo) if case.name == "no-base" else cli(repo, "HEAD^")
        report = json.loads(result.stdout) if result.stdout else {}
        actual = report.get("verdict", "ERROR")
        findings = report.get("findings", [])
        block = sum(f["severity"] == "error" for f in findings)
        reviews = len(findings) - block + len(report.get("warnings", []))
        rows.append([case.name, want, actual, result.returncode, block, reviews,
                     len(report.get("ignored", []))])
        assert (actual, result.returncode) == (want, code), (case.name, result.stderr, report)
        if case.name == "ignore":
            assert any("retired" in item for item in report["ignored"])
        if case.name == "injection":
            check_sandbox(run(repo, "--base", "HEAD^", "--format", "sandbox"), 1)
    with (dest / "fixtures.csv").open("w", newline="") as output:
        writer = csv.writer(output, lineterminator="\n")
        writer.writerow(["case", "expected", "observed", "exit", "blocking", "review", "ignored"])
        writer.writerows(rows)
    print(len(rows), "fixture pairs matched")


def check_sandbox(result, annotations):
    s = result.stdout
    assert result.returncode == 1
    assert s.count("::error ") == annotations
    assert s.count("::sandbox-summary::") == s.count("::end-sandbox-summary::") == 1
    size = len(s.split("::sandbox-summary::")[1].split("::end-sandbox-summary::")[0].encode())
    assert size < 53 * 1024
    return size


def smoke(repo):
    old = b'localStorage.getItem("cart")'
    new = b'localStorage.getItem("bag")'
    base = snapshot(repo, {"app.ts":old})
    head = snapshot(repo, {"app.ts":new})
    assert run(repo, "--version").returncode == 0
    assert run(repo, "--help").returncode == 0
    assert cli(repo, "invalid-revision").returncode == 2
    assert run(repo, CHAINGUARD_BASE_REVISION=base).returncode == 1
    assert run(repo, "--base", head, CHAINGUARD_BASE_REVISION=base).returncode == 0
    (repo / "app.ts").write_bytes(old)
    assert cli(repo, base).returncode == 1
    assert cli(repo, head).returncode == 0
    assert cli(repo, base).stdout == cli(repo, base).stdout
    assert run(repo, "--base", base, "--format", "text").stdout.count("::sandbox-summary::") == 0
    names = "".join(f'localStorage.getItem("{i:04}{"é"*90}");\n' for i in range(180))
    snapshot(repo, {"app.ts":names.encode()})
    snapshot(repo, {"app.ts":b""})
    report = cli(repo, "HEAD^")
    assert report.returncode == 1 and len(json.loads(report.stdout)["findings"]) == 180
    out = run(repo, "--base", "HEAD^", "--format", "sandbox")
    size = check_sandbox(out, 50)
    assert out.stderr and "0179" in out.stderr
    return {"version":run(repo,"--version").stdout.strip(), "bulkFindings":180,
            "annotations":50, "summaryBytes":size, "fullReportOnStderr":True}


def demo():
    # PR branches can move or be deleted after merging. Replay the recorded pair.
    pair = json.loads(Path(__file__).with_name("evidence").joinpath("checks.json").read_text())["demo"]
    base, broken, fixed = pair[0]["base"], pair[0]["head"], pair[1]["head"]
    git(ROOT, "rev-parse", "--verify", fixed + "^{commit}")
    results = []
    for head, expected in [(broken,1), (fixed,0)]:
        smoke_test = git(ROOT, "show", head + ":demo/smoke.test.js")
        reader = git(ROOT, "show", head + ":demo/keys.js")
        with tempfile.TemporaryDirectory() as tmp:
            Path(tmp,"smoke.test.js").write_text(smoke_test)
            Path(tmp,"keys.js").write_text(reader)
            subprocess.run(["node","smoke.test.js"], cwd=tmp, check=True)
        out = cli(ROOT,base,head)
        report = json.loads(out.stdout)
        assert out.returncode == expected
        assert {f["old"]["name"] for f in report["findings"]} == ({"savedCart","shopSession"} if expected else set())
        results.append({"base":base,"head":head,"exit":expected,"freshBrowserSmoke":"pass",**report})
    return results


def timings(repo):
    rows = []
    for count in (10, 100, 500):
        def files(suffix):
            return {f"src/file{i}.ts": "".join(
                f'localStorage.getItem("cart_{i}_{k}{suffix if i==0 and k==0 else ""}");\n'
                for k in range(20)).encode() for i in range(count)}
        base = snapshot(repo, files(""))
        snapshot(repo, files("_new"))
        for trial in range(11):
            start = time.perf_counter_ns()
            out = cli(repo,base)
            ms = (time.perf_counter_ns() - start) / 1e6
            report = json.loads(out.stdout)
            assert out.returncode == 1 and len(report["findings"]) == 1 and report["findings"][0]["old"]["name"] == "cart_0_0"
            if trial:
                rows.append({"filesPerRevision":count,"trial":trial,"ms":round(ms,2)})
        samples = [s["ms"] for s in rows if s["filesPerRevision"]==count]
        print(count, min(samples),statistics.median(samples),max(samples),flush=True)
    return rows


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("output", type=Path)
    dest = parser.parse_args().output
    dest.mkdir(parents=True, exist_ok=True)
    if not BIN.is_file():
        parser.error("Run cargo build --locked --release first")
    with tempfile.TemporaryDirectory() as folder:
        repo = Path(folder)
        git(repo, "init", "-q")
        fixtures(repo, dest)
        evidence = {"source":git(ROOT,"rev-parse","HEAD"),"demo":demo(),
                    "smoke":smoke(repo),"timings":timings(repo)}
        (dest/"checks.json").write_text(json.dumps(evidence,indent=2)+"\n")
