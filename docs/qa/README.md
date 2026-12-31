# Left on Read • Developer verification guide

**Both builds passed the fresh-session test. Only the fallback restored the returning shopper’s $92 cart.** The Check identified two missing reads. Restoring those reads brought back all three items and the guest session in the same browser.

[Watch the demo](../../demo/left-on-read.mp4) · [Inspect PR #1](https://github.com/MayankSharma-2812/left-on-read/pull/1) · [Review all 33 fixture pairs](FIXTURES.md) · [Reproduce the run](REPRODUCE.md)

## Replay the breaking change

From the root of a full clone, run `./demo/replay.sh` with Git and Rust installed. It compares two PR commits with the **same base**. The script succeeds only if the first comparison exits 1 and the second exits 0. The first build can take longer while Cargo fetches dependencies.

| Real demo revision | Empty-storage smoke test | Returning shopper in Chromium | Release detector |
|---|---|---|---|
| Before deployment | — | Guest, 3 prints, $92 | Comparison base |
| Rename both keys | Passed | Signed out, 0 prints, $0 | **FAIL** · 2 lost reads |
| Add fallback reads | Passed | Guest, 3 prints, $92 | **PASS** · 0 findings |

The shop is a deliberately staged regression. The Node smoke test stubs every storage read as missing. Chromium keeps the same origin and browser storage across both reloads. A comparison of the sorted storage entries confirmed that the data stayed in the browser. The rename made it invisible.

![The two storage keys flagged by the CLI and the passing result after the fallback](../media/results.png)

[Browser state and commit IDs](evidence/browser.json) · [Detection reports and suggested fixes](evidence/checks.json) · [Terminal transcript](evidence/terminal.txt)

## How the comparison works

Git streams the files from the base and proposed commits. Tree-sitter identifies reads, writes and removals. Left on Read resolves names and compares the two sets across the repository. Moving a reader preserves the old name. Replacing the last read with a deletion strands the value.

For the cart, the repair was one extra lookup.

```js
const saved = localStorage.getItem("saved_cart") ?? localStorage.getItem("savedCart")
```

## What ran

Recorded on 31 December 2026 with the Linux x86-64 release build of Left on Read 0.1.0. The [run record](evidence/checks.json) identifies the source revision. Each row has its own unit of measurement. Replaying a scenario in multiple runners adds evidence for that scenario.

| Layer | Scope | Observed result | Evidence |
|---|---|---|---|
| Build | Formatting, Clippy with warnings denied, locked Rust tests | All three exited 0 | [Command log](evidence/terminal.txt) |
| Git integration | 33 synthetic pairs, each with two real commits | **33/33 matched** · 15 blocks, 8 warnings, 9 passes, 1 tool error | [Per-case matrix](FIXTURES.md) |
| Product E2E | One browser context, eight consecutive checkpoints | All eight matched, zero page errors | [Browser trace](evidence/browser.json) |
| Deployment | Empty, single-file and directory layouts | All three validated and caught the planted rename offline | [Installer](../install-test.sh) |
| CI | One pull request with a regression and a repair | GitHub Actions failed then passed. Chainguard passed the repair | [Hosted records](evidence/hosted.json) |
| Repository history | Five projects, 15 changes each | 75 comparisons, 196 warning occurrences, 0 lost-name findings | [Raw replay](evidence/history.jsonl) |
| Scale | 10, 100 and 500 TypeScript files per revision | All 30 measured invocations found the one removed name | [Timings](evidence/checks.json) |
| Semantic limits | Six hand-built examples including two controls | Two in-scope misses and one unnecessary block | [Probe inputs and verdicts](evidence/boundaries.json) |

Cargo reports **one integration test**. Its loop exercises all 33 pairs. The [independent CLI runner](check.py) reads each expected result and records exit status, verdict, finding counts and exceptions in [CSV](evidence/fixtures.csv).

## End-to-end browser matrix

The [Playwright test](browser.cjs) serves the three Git revisions through an intercepted localhost origin. It checks the visible account label, number of cart rows and subtotal. No reset occurs between the rename and the fallback.

| Step | Action | Session | Items | Subtotal | What it proves |
|---|---|---|---:|---:|---|
| 1 | Visit with empty storage | Signed out | 0 | $0 | Defaults render |
| 2 | Seed the original shop once | Guest | 3 | $92 | Establish saved state |
| 3 | Reload with renamed readers | Signed out | 0 | $0 | Reproduces the user-visible bug |
| 4 | Reload with fallback reads | Guest | 3 | $92 | Original values are readable again |
| 5 | Remove the $32 print and reload | Guest | 2 | $60 | An edit survives reload |
| 6 | Add it again and reload | Guest | 3 | $92 | The cart still accepts writes |
| 7 | Set a new one-item cart and an empty session | Signed out | 1 | $24 | New values win, including an empty string |
| 8 | Clear storage and reload | Signed out | 0 | $0 | Clean start still works |

The page also fit a 390 × 844 viewport without horizontal overflow. The browser assertions cover Chromium and this shop. The other surfaces use source fixtures. Redis servers, mobile devices, brokers and external clients were outside this run.

## Smoke and reporting matrix

| Check | Test input | Observed result |
|---|---|---|
| CLI starts | `--version`, `--help` | Both exited 0 |
| Missing history | No base, then an invalid revision | Both exited 2 |
| Hosted base | Set `CHAINGUARD_BASE_REVISION` to the old commit | Rename blocked, exit 1 |
| Override | Pass the new commit as `--base` with the old environment value set | Identical snapshots, exit 0 |
| Dirty checkout | Restore the original read on disk without committing it | Committed rename still blocked |
| Repeatability | Run the same JSON comparison twice | Identical stdout |
| Local report | Request text output with no hosted environment | No sandbox summary markers |
| Annotation injection | Put a forged error command in a key | One legitimate annotation and one summary |
| Large report | Remove 180 distinct keys containing multibyte text | 180 JSON findings, 50 annotations, 52,220 summary bytes and full report on stderr |
| Intentional exception | Provide a reason in the ignore file | One visible exception, zero blocks |
| Syntax isolation | Compare a broken reader and a rename with an unrelated syntax error | Affected file warns. Independent rename still blocks |

**Exit contract.** Exit 0 can mean PASS or WARN. Check the JSON verdict before marking a report clean. Exit 1 means a blocking finding. Exit 2 means the tool could not complete the comparison. Treat a missing revision as an infrastructure failure.

## Installation and hosted checks

| Existing setup | Check location | Local validation | Offline image |
|---|---|---|---|
| No configuration | `.chainguard/ci.yaml` | Passed | Exit 1, identified savedCart |
| Existing ci.yaml | `.chainguard/left-on-read.yaml` | Passed | Exit 1, identified savedCart |
| Existing ci/ | `.chainguard/ci/left-on-read.yaml` | Passed | Exit 1, identified savedCart |

[Install test](../install-test.sh) ran the digest in [ci.yaml](../../.chainguard/ci.yaml) with networking disabled and a read-only mount at `/work`. It created temporary Git repositories and validated each layout with chainctl. Only the hosted PR tested the Chainguard service.

| Runner | Rename | Fallback |
|---|---|---|
| Release CLI | Blocked, two reads | Passed, zero findings |
| Pinned container, network disabled | Exit 1, two reads | Exit 0, zero findings |
| GitHub Actions | [Failed on both names](https://github.com/MayankSharma-2812/left-on-read/actions/runs/52926529292) | [Passed](https://github.com/MayankSharma-2812/left-on-read/actions/runs/52926606984) |
| Hosted Chainguard | No run recorded | [Passed on the fixed PR](https://github.com/MayankSharma-2812/left-on-read/pull/1/checks) |

The GitHub App was connected after the repair. The hosted pass verifies that Chainguard could start the image and read the repository. A future breaking PR needs its own hosted failure. The [workflow](../../.github/workflows/compatibility.yml) and [Check](../../.chainguard/ci.yaml) pin the same image in this snapshot. The [historical run records](evidence/hosted.json) retain the results for the original commits.

## What the detector can miss

The [boundary test](boundaries.py) asks whether a shopper can still use the saved value. Each sample has an explicit before and after program. These six deliberately difficult examples are separate from the 33 regression expectations.

| Change | Detector | Meaning for review |
|---|---|---|
| Remove the last reader | FAIL | Correct block |
| Keep an old-key fallback | PASS | Correct pass |
| A second app still reads the same name | PASS | Miss. A repository-wide match masked the loss in the first app |
| Put a read inside `if (false)` | PASS | Miss. The parser sees an unreachable call |
| Read the old literal through a helper parameter | FAIL | False alarm. The detector cannot follow that argument into the helper |
| Change the value decoder while keeping the key | PASS | Outside name detection. Add a saved-value migration test |

A developer reviewing a finding should check the app boundary, confirm the old reader can actually run, and test an existing saved value. The [fallback in the demo](../../demo/SCRIPT.md) protects an old browser. A name match alone cannot establish that a migration preserves the value.

## Real repository replay

| Project | Comparisons | Warning occurrences | Lost-name findings |
|---|---:|---:|---:|
| Async Storage | 15 | 15 | 0 |
| BullMQ | 15 | 60 | 0 |
| Express | 15 | 16 | 0 |
| Redux Persist | 15 | 45 | 0 |
| Zustand | 15 | 60 | 0 |
| **Total** | **75** | **196** | **0** |

Every comparison emitted at least one warning. Consecutive revisions repeat some diagnostics. The [history review](../HISTORY.md) explains the sampled parser and dynamic-name warnings and links the checkout tips. The [JSONL](evidence/history.jsonl) records the exact revision pairs and warning counts.

**What this measures.** Zero predictions leave precision undefined. The histories lack verified labels for every true break, so recall remains unknown. The fixture match rate measures agreement with the project's chosen policy. The ten public rename examples in the history review form a separate review list.

## Local performance

| Files in each tree | Reads per tree | Minimum | Median | Maximum |
|---:|---:|---:|---:|---:|
| 10 | 200 | 31.19 ms | 33.64 ms | 35.97 ms |
| 100 | 2,000 | 92.68 ms | 110.00 ms | 119.31 ms |
| 500 | 10,000 | 393.07 ms | 406.52 ms | 419.86 ms |

The [timing harness](check.py) generated 20 literal reads per TypeScript file and renamed one key. Each size had one warm-up and ten timed release CLI processes on Linux x86-64. Wall time includes Git, parsing both snapshots and producing JSON. Compilation, fixture creation, container startup and hosted queue time are excluded. Use the [individual measurements](evidence/checks.json) to compare runs on the same machine.

[Reproduce the measurements](REPRODUCE.md) · [Explore each fixture](FIXTURES.md) · [Walk through the Rust](../EXPLAIN.md)
