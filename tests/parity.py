"""Compare two complete sets of installed CLI runs. See experiments/parity.md."""

import hashlib
import json
from pathlib import Path
import sys


def evidence(folder):
    # Include frozen JSON inputs too. A missing or extra file is a difference.
    files = {
        p.relative_to(folder)
        for p in folder.rglob("*")
        if p.suffix in {".json", ".html", ".yaml", ".in", ".cpp", ".hpp"}
    }
    if Path("result.json") not in files:
        raise ValueError(f"No result in {folder}")
    return files


def canonical(folder, path):
    raw = (folder / path).read_bytes()
    if folder.name != "discovery" or path.suffix != ".json":
        return raw
    value = json.loads(raw)
    if path == Path("validation.json"):
        # Check each run against its own source before removing its source digest.
        actual = hashlib.sha256((folder / "discover.py").read_bytes()).hexdigest()
        if value["hashes"].pop("discover.py") != actual:
            raise ValueError(f"Incorrect source digest in {folder}")
    elif path == Path("expanded-result.json"):
        value.pop("elapsed")
    elif path.name == "summary.json" and path.parts[0] in {"blind", "main"}:
        for record in value["orders"].values():
            record.pop("seconds")
    return json.dumps(value, sort_keys=True).encode()


def compare(before, after):
    paths = evidence(before)
    mismatch = paths ^ evidence(after)
    if mismatch:
        raise ValueError(f"{before.name} changed its evidence set {mismatch}")
    identical = 0
    digest = hashlib.sha256()
    for path in sorted(paths):
        left = canonical(before, path)
        right = canonical(after, path)
        if left != right:
            raise ValueError(f"Different evidence in {before.name}/{path}")
        identical += (before / path).read_bytes() == (after / path).read_bytes()
        digest.update(path.as_posix().encode() + b"\0" + hashlib.sha256(left).digest())
    return len(paths), identical, digest.hexdigest()


if __name__ == "__main__":
    old, new = map(Path, sys.argv[1:])
    catalog = json.loads((old / "catalog.json").read_text())
    names = sorted(item["name"] for item in catalog["result"])
    if not names:
        raise ValueError("No baseline runs")
    for name in names:
        print(name, *compare(old / name, new / name))
