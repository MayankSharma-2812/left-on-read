"""Probe semantic limits separately from the fixture regression gate."""
import json
import tempfile
from pathlib import Path

from check import cli, git, snapshot

read = 'localStorage.getItem("cart")'
rename = 'localStorage.getItem("bag")'
examples = [
    ("Unrelated app keeps the same key", True,
     {"store/app.ts":read, "admin/app.ts":read},
     {"store/app.ts":rename, "admin/app.ts":read}),
    ("Old read is unreachable", True,
     {"app.ts":read}, {"app.ts":rename + "; if(false){" + read + "}"}),
    ("Helper reads the old key", False, {"app.ts":read},
     {"app.ts":'function load(k:string){return localStorage.getItem(k)}; load("cart")'}),
    ("Value format changes under same name", True,
     {"app.ts":read}, {"app.ts":'JSON.parse(' + read + ' ?? "[]")'}),
    ("Fallback uses the old key", False, {"app.ts":read}, {"app.ts":rename + " ?? " + read}),
    ("Last reader removed", True, {"app.ts":read}, {"app.ts":rename}),
]
rows = []
with tempfile.TemporaryDirectory() as folder:
    repo = Path(folder)
    git(repo, "init", "-q")
    for name, risk, before, after in examples:
        base = snapshot(repo, {k:v.encode() for k,v in before.items()})
        snapshot(repo, {k:v.encode() for k,v in after.items()})
        result = cli(repo, base)
        if result.returncode not in (0, 1):
            raise RuntimeError(result.stderr)
        report = json.loads(result.stdout)
        rows.append(dict(case=name, before=before, after=after, risk=risk,
                         verdict=report["verdict"], warnings=report["warnings"]))
print(json.dumps(rows, indent=2))
