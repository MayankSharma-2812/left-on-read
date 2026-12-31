# Fixture results

[Developer guide](README.md) · [Raw verdicts](evidence/fixtures.csv) · [Git harness](../../tests/replay.rs)

Each link opens a before/after directory and its expected exit status. A matched FAIL means the detector correctly blocked the change. Review counts include nonblocking findings and diagnostic messages. The syntax case, for example, can report both a parse error and an uncertain loss.

**1 ERROR** | **15 FAIL** | **9 PASS** | **8 WARN**

## Storage and identity

| Case | Change | Expected | Observed | Exit | Blocks | Review |
|---|---|---|---|---:|---:|---:|
| [rename](../../tests/fixtures/rename) | Rename the last localStorage read | FAIL | FAIL | 1 | 1 | 0 |
| [delete](../../tests/fixtures/delete) | Keep only a deletion of the old key | FAIL | FAIL | 1 | 1 | 0 |
| [async-single](../../tests/fixtures/async-single) | Remove one React Native AsyncStorage read | FAIL | FAIL | 1 | 1 | 0 |
| [async](../../tests/fixtures/async) | Remove both keys in a multiGet | FAIL | FAIL | 1 | 2 | 0 |
| [zustand](../../tests/fixtures/zustand) | Remove the persisted store name | FAIL | FAIL | 1 | 1 | 0 |
| [redux](../../tests/fixtures/redux) | Remove the persisted reducer with a custom prefix | FAIL | FAIL | 1 | 1 | 0 |
| [cookie-js](../../tests/fixtures/cookie-js) | Remove a js-cookie read | FAIL | FAIL | 1 | 1 | 0 |
| [cookies](../../tests/fixtures/cookies) | Remove a Python request cookie read | FAIL | FAIL | 1 | 1 | 0 |
| [redis](../../tests/fixtures/redis) | Remove a Redis read with a stable f-string prefix | FAIL | FAIL | 1 | 1 | 0 |
| [socket](../../tests/fixtures/socket) | Change both listener and publisher event names | FAIL | FAIL | 1 | 2 | 0 |
| [bull](../../tests/fixtures/bull) | Remove the queue a BullMQ worker consumes | FAIL | FAIL | 1 | 1 | 0 |
| [celery](../../tests/fixtures/celery) | Remove an explicit Celery task queue | FAIL | FAIL | 1 | 1 | 0 |

## Compatibility and intentional change

| Case | Change | Expected | Observed | Exit | Blocks | Review |
|---|---|---|---|---:|---:|---:|
| [fallback](../../tests/fixtures/fallback) | Try the previous key if the new key is missing | PASS | PASS | 0 | 0 | 0 |
| [migration](../../tests/fixtures/migration) | Read the old value before writing and deleting | PASS | PASS | 0 | 0 | 0 |
| [move](../../tests/fixtures/move) | Move the reader to another file | PASS | PASS | 0 | 0 | 0 |
| [concat](../../tests/fixtures/concat) | Replace concatenation with the same literal | PASS | PASS | 0 | 0 | 0 |
| [constant](../../tests/fixtures/constant) | Change the value behind a relative import | FAIL | FAIL | 1 | 1 | 0 |
| [refactor](../../tests/fixtures/refactor) | Extract a key without changing its value | PASS | PASS | 0 | 0 | 0 |
| [ignore](../../tests/fixtures/ignore) | Record an exact exception and its reason | PASS | PASS | 0 | 0 | 0 |

## Noise and uncertainty

| Case | Change | Expected | Observed | Exit | Blocks | Review |
|---|---|---|---|---:|---:|---:|
| [cache](../../tests/fixtures/cache) | Bump the cache version | WARN | WARN | 0 | 0 | 1 |
| [session](../../tests/fixtures/session) | Switch from session storage to local storage | WARN | WARN | 0 | 0 | 1 |
| [session-name](../../tests/fixtures/session-name) | Retire a session-only name | WARN | WARN | 0 | 0 | 1 |
| [ttl](../../tests/fixtures/ttl) | Rename a time-limited Redis key in JS | WARN | WARN | 0 | 0 | 1 |
| [ttl-py](../../tests/fixtures/ttl-py) | Remove an expiring Redis key in Python | WARN | WARN | 0 | 0 | 1 |
| [write-only](../../tests/fixtures/write-only) | Remove a key with only a writer | WARN | WARN | 0 | 0 | 1 |
| [dynamic](../../tests/fixtures/dynamic) | Compute a key using an unresolved call | WARN | WARN | 0 | 0 | 1 |
| [emitter](../../tests/fixtures/emitter) | Remove a plain EventEmitter listener | PASS | PASS | 0 | 0 | 0 |
| [noise](../../tests/fixtures/noise) | Remove unrelated event and database calls | PASS | PASS | 0 | 0 | 0 |
| [empty](../../tests/fixtures/empty) | Change only Markdown | PASS | PASS | 0 | 0 | 0 |

## Reporting and failure handling

| Case | Change | Expected | Observed | Exit | Blocks | Review |
|---|---|---|---|---:|---:|---:|
| [syntax](../../tests/fixtures/syntax) | Break the file that used to read the key | WARN | WARN | 0 | 0 | 2 |
| [unrelated-parse](../../tests/fixtures/unrelated-parse) | Rename a key while a different file fails to parse | FAIL | FAIL | 1 | 1 | 1 |
| [injection](../../tests/fixtures/injection) | Embed a forged annotation in a key | FAIL | FAIL | 1 | 1 | 0 |
| [no-base](../../tests/fixtures/no-base) | Omit both sources of the base commit | ERROR | ERROR | 2 | 0 | 0 |
