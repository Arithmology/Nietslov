"""Recompute the finite grid and solver checks in numerical-representations.md."""

import json
import subprocess
import sys
from collections import Counter
from pathlib import Path


from nietslov import access, index, prepare


def sweep(source, reference):
    receipt = source.with_suffix(".receipt.json")
    expected = json.loads((reference / receipt).read_text())["result"]
    profile = subprocess.check_output(["milfoil", "profile", source])
    profile_path = source.with_suffix(".profile.json")
    if source.name == "sweep.yaml":
        profile_path = source.parent / "profile.json"
    assert json.loads(profile) == json.loads((reference / profile_path).read_text()), (
        source
    )
    profile_path.write_bytes(profile)
    raw = subprocess.check_output(["milfoil", "run", source])
    actual = json.loads(raw)["result"]
    # Newer Milfoil versions also annotate the two coin experiments with
    # forecast ranges. Compare every original field and keep the full receipt.
    if source.stem in {"flips", "certainty"}:
        for row in actual["rows"]:
            row.pop("forecast_ranges", None)
    assert actual == expected, source
    receipt.write_bytes(raw)
    replay = subprocess.check_output(["milfoil", "replay", receipt])
    assert json.loads(replay) == json.loads(raw), source


def plans(reference):
    statuses = Counter()
    for example in sorted(reference.rglob("*.result.json")):
        target = example.relative_to(reference)
        source = target.with_suffix("").with_suffix(".json")
        expected = json.loads(example.read_text())
        raw = subprocess.check_output(["milfoil", "agent"], input=source.read_bytes())
        actual = json.loads(raw)
        assert actual["ok"] and actual == expected, source
        target.write_bytes(raw)
        for row in actual["result"]["profiles"]["mathematical_possibility"]:
            statuses.update(item["status"] for item in row["evidence"])
    return statuses


def band(limit, center, width, reflect):
    height = limit - center + 1
    for row in range(height):
        for offset in range(-width, width + 1):
            if row + offset < height:
                yield row, row + center + offset
            elif reflect:
                yield 2 * height - 1 - row, 2 * limit + 1 - row - center - offset
            else:
                yield row + offset, row + center


def clipped(limit, low, high):
    for sign in (1, -1):
        a, b = (low, high) if sign == 1 else (-high, -low)
        a, b = max(a, int(sign < 0)), min(b, limit)
        if a > b:
            continue
        if (b - a) % 2:
            for i, j in band(limit, b, 0, True):
                yield (i, j) if sign == 1 else (j, i)
            b -= 1
        for i, j in band(limit, (a + b) // 2, (b - a) // 2, True):
            yield (i, j) if sign == 1 else (j, i)


def addresses_in(limit, low, high):
    # An integer is in [low, high] iff the product of its distances
    # from the two boundaries, measured towards the interior, is nonnegative.
    d = ["-", "x1", "x0"]
    expr = ["*", ["-", d, low], ["-", high, d]]
    graph = index([limit, limit], expr)["graph"]
    prepared = prepare(graph)
    return sorted(tuple(access(prepared, address=i)) for i in range(graph["count"]))


def audit():
    grids = cases = addresses = clipped_addresses = 0
    for limit in range(41):
        pairs = [(i, j) for i in range(limit + 1) for j in range(limit + 1)]
        for center in range(limit + 1):
            for width in range(min(center, limit - center) + 1):
                expected = addresses_in(limit, center - width, center + width)
                assert expected == [
                    (i, j) for i, j in pairs if abs(j - i - center) <= width
                ]
                for reflect in (False, True):
                    assert sorted(band(limit, center, width, reflect)) == expected
                grids += 1
                addresses += len(expected)
        if limit <= 20:
            for low in range(-limit - 2, limit + 3):
                for high in range(low, limit + 3):
                    expected = addresses_in(limit, low, high)
                    assert expected == [
                        (i, j) for i, j in pairs if low <= j - i <= high
                    ]
                    assert sorted(clipped(limit, low, high)) == expected
                    cases += 1
                    clipped_addresses += len(expected)
    assert (grids, addresses) == (6391, 1155539)
    assert (cases, clipped_addresses) == (8365, 991529)
    return {
        "grids": grids,
        "addresses": addresses,
        "clipped_cases": cases,
        "clipped_addresses": clipped_addresses,
    }


if __name__ == "__main__":
    reference = Path(sys.argv[1])
    if len(sys.argv) == 3:
        sweep(Path(sys.argv[2]), reference)
        sys.exit(0)
    sources = sorted(Path(".").glob("*.yaml")) + [
        Path(f"{name}.json") for name in ("flips", "certainty", "diamond")
    ]
    for source in sources:
        sweep(source, reference)
    result = dict(sweeps=len(sources), claims=plans(reference), **audit())
    Path("replay.json").write_text(json.dumps(result, indent=2))
