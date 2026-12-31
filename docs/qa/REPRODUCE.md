# Reproduce the verification run

[Results](README.md) · [Fixture matrix](FIXTURES.md) · [Raw evidence](evidence)

Start at the repository root. Use a full clone, a current stable Rust toolchain with Clippy and rustfmt, Git with a configured commit identity, Python 3.10+ and Node 20+. Install a C compiler for the Tree-sitter grammars. Docker and chainctl are needed only for the deployment section. The repository under analysis never needs its dependencies installed.

Run each section in order in one Bash session. The commands write to a new directory in the system temporary folder. Keep the recorded files in `docs/qa/evidence/` intact for comparison.

## 1. Confirm the demo revision

```bash
git status -sb
git fetch origin pull/1/head:refs/remotes/origin/pr-1
git log -3 --oneline origin/pr-1
out=$(mktemp -d)
echo "$out"
unset CHAINGUARD_BASE_REVISION
```

The browser and release scripts use the exact commit IDs from [checks.json](evidence/checks.json). The shell convenience script resolves a named branch instead. For a clone missing that branch, create a remote-tracking reference with the command below. Skip this step when the demo branch is already present.

```bash
git fetch origin pull/1/head:refs/remotes/origin/demo/tidy-storage-keys
```

If the PR has advanced, compare the recorded head IDs with the three log entries before using the convenience script. A shallow checkout needs both ancestors of the fixed commit.

## 2. Run the release checks

```bash
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked --release
node demo/smoke.test.js
./demo/replay.sh
python3 docs/qa/check.py "$out"
python3 docs/qa/matrix.py "$out/fixtures.csv" > "$out/FIXTURES.md"
diff -u docs/qa/evidence/fixtures.csv "$out/fixtures.csv"
python3 -B docs/qa/boundaries.py > "$out/boundaries.json"
```

The [runner](check.py) uses temporary Git commits to exercise the release binary. Leave Python assertions enabled. Check the exit codes and the JSON verdicts before comparing timings. The boundary probes intentionally record counterexamples. Inspect any change to those verdicts, especially a pass on an actual lost read.

## 3. Recreate the returning shopper

Install Playwright outside the project. Use the Playwright version from the run or a current compatible release. The bundled browser installation needs network access once.

```bash
npm install --prefix "$out" playwright@1.66.1
"$out/node_modules/.bin/playwright" install chromium
NODE_PATH="$out/node_modules" node docs/qa/browser.cjs > "$out/browser.json"
cat "$out/browser.json"
```

The recorded run used Chromium 158 on Linux. To use an existing compatible Chromium build, set `CHROMIUM_PATH` to its executable. Test code uses Playwright's request interception to serve the HTML, stylesheet and key reader from Git. No HTTP server or customer credentials are needed. Keep the tab alive through the rename and repair. The script exits nonzero on an assertion failure.

For a manual check, use the [live demo instructions](../../demo/SCRIPT.md). If the repaired page starts empty, check the browser origin and make sure you seeded the cart before changing builds.

## 4. Test installation and the image

Use Docker, Git and chainctl on PATH. Pull the pinned image once. The install test runs it with networking disabled.

```bash
chainctl checks validate .
image=$(awk '/^  image:/{print $2}' .chainguard/ci.yaml)
docker pull "$image"
./docs/install-test.sh
```

Expected output includes three caught renames. Compare the two real commits in the locked image using this Bash function. The first argument chooses the head. The second is its expected exit status.

```bash
fixed=$(python3 -c 'import json; print(json.load(open("docs/qa/evidence/checks.json"))["demo"][1]["head"])')
compare_image() {
  local status=0
  docker run --rm --network none -v "$PWD:/work:ro" -w /work \
    "$image" --base "$fixed~2" --head "$1" --format json || status=$?
  test "$status" -eq "$2"
}
compare_image "$fixed^" 1
compare_image "$fixed" 0
```

Read the JSON for the cart and session on the first comparison and an empty findings array on the second. A Docker failure such as exit 125 indicates an execution problem. Check the image digest and mount before investigating the detector.

## 5. Replay the five histories

Use the [five repository links and tip SHAs](../HISTORY.md). In a separate directory for each project, check out the listed revision with at least 16 first-parent commits. The following example operates in a disposable clone.

```bash
git clone --no-checkout https://github.com/expressjs/express.git "$out/express"
tip=$(python3 -c 'import json; print(next(json.loads(s)["head"] for s in open("docs/qa/evidence/history.jsonl") if json.loads(s)["repo"]=="express"))')
git -C "$out/express" checkout --detach "$tip"
python3 docs/replay.py "$out/express" > "$out/express.jsonl"
wc -l "$out/express.jsonl"
```

Expect 15 lines. Pass all five checkouts to [replay.py](../replay.py) in one invocation to generate 75 rows. Compare the base/head pairs before comparing the counts. A warning occurrence can be the same unresolved expression across many commits.

## 6. Verify a hosted change

Use an account linked to Chainguard Checks and a repository with the GitHub App enabled. The [existing PR checks](https://github.com/MayankSharma-2812/left-on-read/pull/1/checks) can be inspected without editing the branch.

For a new hosted demonstration, start with a passing Check on the base branch. Use an isolated synthetic shop. Open a PR with the renamed reads, wait for the hosted result, and verify that both old names appear. Save the failed job URL before pushing the fallback to the same PR. Save the passing job URL and verify the old browser state again. Keep the detector digest and ignore policy fixed during the comparison.

| Symptom | First diagnostic | Next step |
|---|---|---|
| Exit 2 or invalid base | `git rev-parse --verify 'HEAD^'` | Fetch the required history and supply a base revision |
| Warning with exit 0 | Inspect JSON warnings and findings | Resolve the expression or syntax error before accepting the report |
| Only GitHub Actions appears | `chainctl guardener github status` | Confirm the installation can access the repository and Checks are enabled |
| Config validates but the job fails to start | Inspect the hosted check logs | Check anonymous image access, architecture and Git permissions in /work |
| A safe change blocks | Inspect where the old value reaches the reader | Reduce the pattern to a fixture and verify a real fallback before changing policy |
