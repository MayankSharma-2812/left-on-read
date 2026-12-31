# History review

These are examples of changes in public patches to localStorage calls. Each pair is a candidate for human review. A migration elsewhere or an intentional reset may make it safe. These examples do not count as confirmed incidents or measured results.

| Removed argument | Added argument | Source |
|---|---|---|
| `pt_fame_best` | `pt_best_score` | [Diff e53b34b](https://github.com/mahidevscience/PERIODIC-TABLE-/commit/e53b34bf08461255fbcdf5b71bba5b4a084877ee) |
| `danang_products` | `touchwt_products_v2` | [Diff b697f87](https://github.com/tronghuy17102006/touchwt.peace/commit/b697f8769ad11f6c0624bf1d842670f77bfce4c5) |
| `via_home_theme` | `xb_home_theme` | [Diff 5a8a001](https://github.com/chuerxiatian/xbrowser-home/commit/5a8a0014c47d63ae35704bcead86c0311a3b2721) |
| `scanty_sessions` | `scanty_session_vault_v1` | [Diff a64073c](https://github.com/g819480-ai/SCANTY-WHATSAPP-MANAGER-/commit/a64073c996fb3f683dfd3c741b6746293280dbeb) |
| `lodgelink_user` | `lodgeLinkUser` | [Diff e11fc04](https://github.com/uduak5960-gift/Lodge-link-/commit/e11fc0457f5efd245ef8700a0afd5f1d56e23311) |
| `ov_bank_qr_img` | `clean_ov_ch` | [Diff a0605e7](https://github.com/kinggopan-commits/Live-comment-/commit/a0605e706c34e9b70df0719fb78cf5453967d75a) |
| `pirates_tg_id` | `kop_tg_id` | [Diff 1244a45](https://github.com/Mustavojj/P-DROP/commit/1244a4531286f1f215a63d34756e09c346daf10a) |
| `checkin_admin_pin` | `checkin_e1_admin_pin` | [Diff 5d85127](https://github.com/RANCIDHUBERT/hubert-checkin-pro-empresa-01-/commit/5d85127adab35efde728de77a55291fcccbb2333) |
| `cart` | `tenaciousCart` | [Diff d980f46](https://github.com/Hilda-12-cloud/tenacious-store/commit/d980f46fb844e18c3aff73a3f6f1654b9e90e30a) |
| `alnair-lang` | `3abqar-lang` | [Diff 3511a50](https://github.com/abomosaa/3abqar-studio/commit/3511a5090d1cfd358bc856ddd30c801729645d63) |

## First-parent replay

Ran the release CLI on 15 adjacent changes per repository. Each row counts every parse or unresolved-name warning in every report, including repeats. No finding reached the rename/removal review queue. This sample cannot establish precision or recall. The repos include libraries implementing storage rather than apps relying on specific names.

| Repository | Tip | Comparisons | Warnings | Blocking |
|---|---|---:|---:|---:|
| [async-storage](https://github.com/react-native-async-storage/async-storage) | [`aa816874`](https://github.com/react-native-async-storage/async-storage/commit/aa816874569f51284410e9023f4450b39089c941) | 15 | 15 | 0 |
| [bullmq](https://github.com/taskforcesh/bullmq) | [`7a7c789a`](https://github.com/taskforcesh/bullmq/commit/7a7c789a3d38392940651feaaec4fe19cf67eda4) | 15 | 60 | 0 |
| [express](https://github.com/expressjs/express) | [`2b406871`](https://github.com/expressjs/express/commit/2b40687138943154feb41dbf378b3c795db54c72) | 15 | 16 | 0 |
| [redux-persist](https://github.com/rt2zz/redux-persist) | [`0771b457`](https://github.com/rt2zz/redux-persist/commit/0771b457730d8753e50e8d3a20661bd52850461e) | 15 | 45 | 0 |
| [zustand](https://github.com/pmndrs/zustand) | [`6fd8b392`](https://github.com/pmndrs/zustand/commit/6fd8b3920fcfeab8d3b977db40e548ff66e5264b) | 15 | 60 | 0 |

Check out each linked tip with at least 16 first-parent commits. Build with `cargo build --locked --release`. Run `python3 docs/replay.py path/to/checkout ...` from the project root. Each JSON line contains the exact pair of revisions and its findings. Review lost names against the before and after code together with the maintainer. Record intentional removals separately. Add a reduced regression under tests/fixtures for each false alarm.


### What the warnings mean

I sampled the newest pair from each checkout. Async Storage contains a bundled Yarn release that failed to parse. Zustand had syntax warnings in its TypeScript middleware and stores. BullMQ benchmark code uses runtime key expressions. Express passes a request parameter into a Redis lookup. Redux Persist's migration adapter accepts the name as an argument. Those warnings need separate review from the blocking verdict. The 196 occurrences include repeats across consecutive snapshots.
