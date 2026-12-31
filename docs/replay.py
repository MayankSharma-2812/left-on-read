"""Run from the project root with five checkout paths as arguments."""
import json
from pathlib import Path
import subprocess
import sys

binary = Path("target/release/left-on-read").resolve()
for folder in sys.argv[1:]:
    refs = subprocess.check_output(
        ["git", "rev-list", "--first-parent", "--max-count=16", "HEAD"],
        cwd=folder, text=True
    ).splitlines()
    for head, base in zip(refs, refs[1:]):
        result = subprocess.run(
            [binary, "--base", base, "--head", head, "--format", "json"],
            cwd=folder, text=True, capture_output=True
        )
        if result.returncode not in (0, 1):
            raise RuntimeError(result.stderr)
        report = json.loads(result.stdout)
        print(json.dumps({"repo": Path(folder).name, "base": base, "head": head,
                          "findings": report["findings"], "warnings": len(report["warnings"])}), flush=True)
