# Left on Read

A **Chainguard Check** that flags pull requests that drop the last read of a saved key, cookie, event or queue name. It compares two Git commits offline, without running your app.

[Try the demo](#the-92-cart) · [Install](#install) · [Run locally](#run-locally) · [Developer test report](docs/qa/README.md) · [All 33 cases](docs/qa/FIXTURES.md)

## The $92 cart

In [PR #1](https://github.com/MayankSharma-2812/left-on-read/pull/1), we deliberately renamed two storage keys in a print shop. The fresh-session smoke test passed on both commits. Then we reloaded the same Chromium tab with a returning shopper’s cart.

| Build | What the shopper saw | Left on Read |
|---|---|---|
| Original | Guest session, 3 prints, $92 | Comparison base |
| Rename the cart and session keys | Signed out, empty cart, $0 | **FAIL** · 2 missing reads |
| Add fallback reads | Guest session, 3 prints, $92 | **PASS** · 0 findings |

The original values stayed in the browser. One extra lookup per key brought them back.

```diff
- const saved = localStorage.getItem("saved_cart")
+ const saved = localStorage.getItem("saved_cart") ?? localStorage.getItem("savedCart")
```

[Watch the demo](https://github.com/MayankSharma-2812/left-on-read/raw/main/demo/left-on-read.mp4) · [Failing run](https://github.com/MayankSharma-2812/left-on-read/actions/runs/52926529292) · [Passing run](https://github.com/MayankSharma-2812/left-on-read/actions/runs/52926606984)

![The CLI identifies the old cart and session keys, suggests fallback reads, and passes the repair](docs/media/results.png)

Replay both commits from a full clone with Git and Rust installed. The script compares each commit to the same base and checks for exit 1 followed by exit 0.

```sh
git clone https://github.com/MayankSharma-2812/left-on-read.git
cd left-on-read
./demo/replay.sh
```

[Run the shop in your browser](demo/SCRIPT.md) · [Inspect the saved browser state](docs/qa/evidence/browser.json)

## Install

Enable [Chainguard Checks](https://www.chainguard.dev/docs/chainguard/checks/getting-started) for the target repository. Copy [one YAML file](.chainguard/ci.yaml) to the matching destination.

| Current setup | Destination |
|---|---|
| First Check | `.chainguard/ci.yaml` |
| Already have `.chainguard/ci.yaml` | `.chainguard/left-on-read.yaml` |
| Already have `.chainguard/ci/` | `.chainguard/ci/left-on-read.yaml` |

For a repository with no existing Checks, run these commands from its root. The guard stops the download if a configuration already exists.

```sh
(
  set -eu
  mkdir -p .chainguard
  if [ -e .chainguard/ci.yaml ] || [ -d .chainguard/ci ]; then
    echo "Existing configuration found. Use the table above."
    exit 1
  fi
  curl -fsSL https://raw.githubusercontent.com/MayankSharma-2812/left-on-read/main/.chainguard/ci.yaml -o .chainguard/ci.yaml
  chainctl checks validate .
)
```

Commit the file and open a pull request. Look for **Chainguard Checks (presubmit)** on the Checks tab. The pinned image includes Git and the detector. The job needs no network access or project dependencies.

[Verify all three layouts](docs/install-test.sh) · [Troubleshoot setup](docs/qa/REPRODUCE.md)

## Run locally

Build the Rust binary in this clone. Run it from the repository you want to inspect. Both revisions must be available locally.

```sh
cargo build --locked --release
scanner="$PWD/target/release/left-on-read"
"$scanner" --base HEAD~1
"$scanner" --base HEAD~1 --head HEAD --format json
```

The CLI compares committed snapshots and defaults to `HEAD`. Pass `--base` to override `CHAINGUARD_BASE_REVISION`. Uncommitted edits stay outside the comparison.

| Verdict | Exit | What to do |
|---|---:|---|
| PASS | 0 | No lost reads detected. Review any intentional exceptions. |
| WARN | 0 | Review the unresolved name, expiry or syntax warning. |
| FAIL | 1 | Restore the reader, migrate the data or document an intentional removal. |
| Tool error | 2 | Check the revisions and Git access before retrying. |

## What it catches

Git streams the base and head trees to a Rust binary. Tree-sitter parses files in parallel. The detector resolves simple constants and relative imports, then compares names across files. A reader can move between files. A write or deletion alone cannot recover an old value.

| Surface | Examples |
|---|---|
| Browser and mobile | localStorage, React Native AsyncStorage including literal multiGet arrays |
| Persisted stores | Zustand persist name, redux-persist key and keyPrefix |
| Cookies | Express request cookies, js-cookie, Python request.cookies |
| Redis | Common ioredis, node-redis and redis-py reads |
| Events and jobs | Named Socket.IO events, BullMQ workers and Celery queue options |

## Fix a finding

1. Check the original reader and the suggested replacement. Confirm they refer to the same app, storage scope and value format.
2. Read the new key first and fall back to the old key when the new one is missing. For a permanent migration, verify the new write before deleting the original. Zustand needs the old storage name to find the data before a version migration can run.
3. Reload with state created by the previous build. Change the value, reload again and confirm the edit survives. For events and queues, keep old listeners or workers available until older clients and pending jobs retire.

For an intentional retirement, add an entry to `.leftonreadignore` in the repository root. Give the exact surface, a space-free name and a reason. The report lists each exception.

```text
localStorage tourCompleted retired after the onboarding redesign
```

## Verification

| Evidence | Result |
|---|---|
| [Git fixtures](docs/qa/FIXTURES.md) | 33 of 33 matched their expected verdict, including deliberate failures |
| [Chromium replay](docs/qa/evidence/browser.json) | Eight checkpoints passed, including edits to the restored cart |
| [PR checks](https://github.com/MayankSharma-2812/left-on-read/pull/1/checks) | GitHub Actions failed then passed. Hosted Chainguard verified the fixed commit. |
| [History replay](docs/HISTORY.md) | 75 comparisons across five repositories produced 196 warning occurrences and zero lost-name findings |

The history sample yielded no positive predictions, and the changes lack complete labels. Precision and recall remain unmeasured. The [developer report](docs/qa/README.md) includes timings and six boundary cases, including two missed breaks and a false alarm.

[Repeat the tests](docs/qa/REPRODUCE.md) · [Inspect the evidence](docs/qa/evidence) · [Understand the Rust](docs/EXPLAIN.md)

## Limits

- JS, JSX, TS, TSX and Python only. The detector follows simple bindings and relative imports. Wrappers, shadowing, aliases and computed configuration can hide a read or point at the wrong one.
- Names are compared across the repository. Two separate apps using the same key can mask a loss. An unreachable fallback can also satisfy this static check. Review suggested replacements before pasting them.
- A literal prefix of at least three characters makes a template eligible to block. Unresolved calls and syntax errors appear in the report. Short-lived Redis entries, cache version changes, sessionStorage and write-only names get warnings. Expiry is a heuristic.
- Socket.IO named events have direction. Raw WebSocket message payloads, arbitrary queue routing and stored value schemas need separate review. Tests, mocks, generated code and build outputs are skipped.
- The scanner needs both Git commits. It reads committed files only. A relevant blob above 16 MiB stops the run. Check logs can include names from source, so use synthetic keys for demonstrations.

## Release image

The [image workflow](.github/workflows/image.yml) runs the checks and publishes Linux amd64 and arm64 builds. The [Chainguard config](.chainguard/ci.yaml) and [demo workflow](.github/workflows/compatibility.yml) pin this image by digest.

```text
ghcr.io/mayanksharma-2812/left-on-read@sha256:6c2261771dc3996e624d92af9b8860c109f3c3d9e0dfb4cf87f8129edb7c8402
```

After publishing a new build, update both pins and rerun the [installation test](docs/install-test.sh).

## Licence and credits

[MIT](LICENSE). Built for [Checkmate](https://www.wemakedevs.org/hackathons/checkmate) with Rust, Tree-sitter, Git and [Chainguard Checks](https://www.chainguard.dev/docs/chainguard/checks). The [example workflows](https://github.com/erikaheidi/checks-examples) and [Rollback Witness](https://github.com/AUMANSH/rollback-witness) informed the packaging and demo research.
