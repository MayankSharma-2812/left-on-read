# Left on Read · Captioned demo

Use the same browser tab throughout. Run `./demo/reset.sh` from main and click Reset demo once. With a fresh clone, fetch the PR branch first. In a second terminal change just the served files using the commands below. The browser origin must stay the same.

| Time | On screen | Voiceover |
|---|---|---|
| 0:00–0:06 | Guest account, three prints, $92 | Yesterday I saved these three prints. The shop remembers me and my cart. |
| 0:06–0:13 | First commit in PR #1, fresh-browser test | I renamed two storage keys. A fresh browser starts empty and the smoke test passes. |
| 0:13–0:20 | Reload the same tab | Returning shoppers see an empty bag and a sign-in screen. Their old data is still there. |
| 0:20–0:30 | Red report | Left on Read compares the reads in both commits. It points to the two missing keys and shows how to read them again. |
| 0:30–0:38 | Follow-up diff | Read the new name first and try the old name when the new one is missing. |
| 0:38–0:44 | Passing run | Same Check, same pull request. Both old keys have readers. |
| 0:44–0:50 | Reload, $92 | My cart and guest session are back. I never reset the browser. |
| 0:50–0:58 | Copy config and validate | In a second repository with Checks enabled and no config, copy this one file. The pinned image includes Git and the detector. |
| 0:58–1:06 | Closing line | You can redeploy your code. You can't redeploy your users' saved data. |

## Live replay

Use a disposable clone so the edits stay outside your working directory.

```sh
git clone https://github.com/MayankSharma-2812/left-on-read shop-replay
cd shop-replay
./demo/replay.sh
./demo/reset.sh
```

In a second terminal in shop-replay, after using Reset demo, run these one at a time and reload after each change.

```sh
git show origin/demo/tidy-storage-keys~1:demo/keys.js > demo/keys.js
node demo/smoke.test.js
git show origin/demo/tidy-storage-keys:demo/keys.js > demo/keys.js
git restore demo/keys.js
```

The captioned video uses screenshots from Chromium and captured CLI output. Config installation is illustrated. A hosted sandbox requires the GitHub App and an organization linked to Checks.
