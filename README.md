# Left on Read

**You can redeploy your code. You can't redeploy your users' saved data.**

The [print shop PR](https://github.com/MayankSharma-2812/left-on-read/pull/1) changed two strings. A fresh browser passed the smoke test. A returning shopper lost a $92 cart and a guest session. Left on Read pointed to the missing reads and passed once the author added fallbacks.

[Watch the demo](https://github.com/MayankSharma-2812/left-on-read/raw/main/demo/left-on-read.mp4) · [Failing run](https://github.com/MayankSharma-2812/left-on-read/actions/runs/52926529292) · [Passing run](https://github.com/MayankSharma-2812/left-on-read/actions/runs/52926606984)

![Terminal results for the rename and the recovery](docs/media/results.png)

## Install

With [Chainguard Checks](https://www.chainguard.dev/docs/chainguard/checks/getting-started) enabled, copy [this YAML file](.chainguard/ci.yaml) into your repo and commit it. Choose the destination that matches your current layout.

| Current layout | Save as |
|---|---|
| No Checks yet | `.chainguard/ci.yaml` |
| Existing `.chainguard/ci.yaml` | `.chainguard/left-on-read.yaml` |
| Existing `.chainguard/ci/` | `.chainguard/ci/left-on-read.yaml` |

For an unconfigured repository, from its root:

```sh
mkdir -p .chainguard
curl -fsSL https://raw.githubusercontent.com/MayankSharma-2812/left-on-read/main/.chainguard/ci.yaml -o .chainguard/ci.yaml
chainctl checks validate .
```

Run [the install smoke test](docs/install-test.sh) with Docker and chainctl to reproduce all three layouts. It compares two synthetic commits offline and asserts that the image catches the lost read.

Open a pull request to run it. Keep the image environment in its own file. An image already contains everything the Check runs. The GitHub Actions workflow here is a separate way to exercise the image on the demo PR.

## What it catches

```diff
- localStorage.getItem("savedCart")
+ localStorage.getItem("saved_cart")
```

The base still reads a name. The proposed commit has dropped its last reader. A delete or a write alone leaves that data stranded.

| Surface | Examples |
|---|---|
| Browser and mobile | localStorage, React Native AsyncStorage including literal multiGet arrays |
| Persisted stores | Zustand persist name, redux-persist key and keyPrefix |
| Cookies | Express request cookies, js-cookie, Python request.cookies |
| Redis | Common ioredis, node-redis and redis-py reads |
| Events and jobs | Named Socket.IO events, BullMQ workers and Celery queue options |

## Fix a finding

Read the new value first. Preserve an empty string by using a nullish fallback.

```js
const saved = localStorage.getItem("saved_cart") ?? localStorage.getItem("savedCart")
const cart = JSON.parse(saved ?? "[]")
```

A migration can read the old value, verify the write under its new name, then remove the original. Zustand needs the old storage name to find the data before its version migration runs. Keep old event listeners and queued workers available until their clients or jobs retire.

Intentional removals belong in the root `.leftonreadignore` with an exact surface, a space-free name and a reason, one per line. Example: `localStorage tourCompleted retired after the onboarding redesign`. Review the exceptions in the summary.

## Limits

- JS, JSX, TS, TSX and Python only. The detector follows simple bindings and relative imports. Wrappers, shadowing, aliases and computed configuration can hide a read or point at the wrong one.
- Names are compared across the repository. Two separate apps using the same key can mask a loss. An unreachable fallback can also satisfy this static check. Review suggested replacements before pasting them.
- A literal prefix of at least three characters makes a template eligible to block. Unresolved calls and syntax errors appear in the report. Short-lived Redis entries, cache version changes, sessionStorage and write-only names get warnings. Expiry is a heuristic.
- Socket.IO named events have direction. Raw WebSocket message payloads, arbitrary queue routing and stored value schemas need separate review. Tests, mocks, generated code and build outputs are skipped.
- The scanner needs both Git commits. It reads committed files only. A relevant blob above 16 MiB stops the run. Check logs can include names from source, so use synthetic keys for demonstrations.

## Results

I replayed 75 changes across five repositories. The scanner produced 196 warning occurrences and zero lost-name findings. The sample yielded zero true positives and zero false positives. Precision is undefined with no positive predictions. [Review the revisions and ten separate rename examples](docs/HISTORY.md).

The Git fixture suite has 33 cases. It expects 15 blocks, 8 warnings, 9 clean passes and one missing-base error. [Fixture cases](tests/fixtures) · [History replay](docs/HISTORY.md)

## How it works

Git lists two trees and streams blobs to the Rust process. Rayon parses files in parallel with Tree-sitter. The detector resolves simple constants and compares dependencies across the repository, so moving a file keeps its saved names alive. It never starts the target app. It runs offline.

```sh
cargo build --release --locked
target/release/left-on-read --base origin/main
target/release/left-on-read --base HEAD~1 --head HEAD --format json
```

The hosted base comes from `CHAINGUARD_BASE_REVISION`. A flag takes precedence. Exit codes are 0 for pass or warning, 1 for lost reads and 2 for tool errors. The Check prints sandbox Markdown and up to 50 annotations. JSON includes the full findings.

The [manual workflow](.github/workflows/image.yml) tests the source and publishes Linux amd64 and arm64 images. Git comes from Chainguard's Git image. Each installation pins the artifact in [ci.yaml](.chainguard/ci.yaml). After a release, update the digest in the Check and the PR workflow.

```text
ghcr.io/mayanksharma-2812/left-on-read@sha256:3e68b63b4b87633fcaadd49e48ea629c22db6d0f0b7a3370878ec3b8748790d0
```

[Explain the Rust](docs/EXPLAIN.md) · [Replay the demo](demo/SCRIPT.md)

## Where this fits

A schema migration test can verify the shape of a saved cart once it loads. An API compatibility test can verify the checkout endpoint. This Check asks whether the deployed shop can still find that cart in the first place.

## Licence and credits

[MIT](LICENSE). Built for [Checkmate](https://www.wemakedevs.org/hackathons/checkmate) with Rust, Tree-sitter, Git and [Chainguard Checks](https://www.chainguard.dev/docs/chainguard/checks). The [example workflows](https://github.com/erikaheidi/checks-examples) and [Rollback Witness](https://github.com/AUMANSH/rollback-witness) informed the packaging and demo research.
