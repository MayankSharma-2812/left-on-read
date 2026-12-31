"""Turn the recorded fixture outcomes into a linked developer reference."""
import csv
import sys
from collections import Counter
from pathlib import Path

cases = {
    "Storage and identity": {
        "rename": "Rename the last localStorage read",
        "delete": "Keep only a deletion of the old key",
        "async-single": "Remove one React Native AsyncStorage read",
        "async": "Remove both keys in a multiGet",
        "zustand": "Remove the persisted store name",
        "redux": "Remove the persisted reducer with a custom prefix",
        "cookie-js": "Remove a js-cookie read",
        "cookies": "Remove a Python request cookie read",
        "redis": "Remove a Redis read with a stable f-string prefix",
        "socket": "Change both listener and publisher event names",
        "bull": "Remove the queue a BullMQ worker consumes",
        "celery": "Remove an explicit Celery task queue",
    },
    "Compatibility and intentional change": {
        "fallback": "Try the previous key if the new key is missing",
        "migration": "Read the old value before writing and deleting",
        "move": "Move the reader to another file",
        "concat": "Replace concatenation with the same literal",
        "constant": "Change the value behind a relative import",
        "refactor": "Extract a key without changing its value",
        "ignore": "Record an exact exception and its reason",
    },
    "Noise and uncertainty": {
        "cache": "Bump the cache version",
        "session": "Switch from session storage to local storage",
        "session-name": "Retire a session-only name",
        "ttl": "Rename a time-limited Redis key in JS",
        "ttl-py": "Remove an expiring Redis key in Python",
        "write-only": "Remove a key with only a writer",
        "dynamic": "Compute a key using an unresolved call",
        "emitter": "Remove a plain EventEmitter listener",
        "noise": "Remove unrelated event and database calls",
        "empty": "Change only Markdown",
    },
    "Reporting and failure handling": {
        "syntax": "Break the file that used to read the key",
        "unrelated-parse": "Rename a key while a different file fails to parse",
        "injection": "Embed a forged annotation in a key",
        "no-base": "Omit both sources of the base commit",
    },
}

with Path(sys.argv[1]).open(newline="") as stream:
    rows = {row["case"]:row for row in csv.DictReader(stream)}
assert set(rows) == {case for group in cases.values() for case in group}
print("# Fixture results\n")
print("[Developer guide](README.md) · [Raw verdicts](evidence/fixtures.csv) · [Git harness](../../tests/replay.rs)\n")
print("Each link opens a before/after directory and its expected exit status. "
      "A matched FAIL means the detector correctly blocked the change. "
      "Review counts include nonblocking findings and diagnostic messages. "
      "The syntax case, for example, can report both a parse error and an uncertain loss.\n")
print(" | ".join(f"**{n} {label}**" for label,n in sorted(Counter(r["observed"] for r in rows.values()).items())))
for group, scenarios in cases.items():
    print(f"\n## {group}\n")
    print("| Case | Change | Expected | Observed | Exit | Blocks | Review |")
    print("|---|---|---|---|---:|---:|---:|")
    for key, goal in scenarios.items():
        r = rows[key]
        values = [r[k] for k in ("expected","observed","exit","blocking","review")]
        print(f"| [{key}](../../tests/fixtures/{key}) | {goal} | " + " | ".join(values) + " |")
