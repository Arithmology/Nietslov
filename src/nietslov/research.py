"""Public research API. Only archived experiments need the research extra."""

import json
import os
import shutil
import subprocess
import sys
import tempfile
from hashlib import sha256
from importlib.util import find_spec
from pathlib import Path

import _nietslov_archive

from ._studies import INPUTS, STEPS

_ROOT = Path(next(iter(_nietslov_archive.__path__)))
_NUMERICAL = "numerical-representations"
_BASE = {
    "observations": "Can successive rational readings replace one algebraic snapshot?",
    "implications": "When does the span of closed observations admit an impossible reading?",
    "joints": "Can identical streams require different joint observations?",
}


def list_experiments():
    """Return each bundled experiment's name, question and prerequisites."""
    result = []
    for name in (*_BASE, _NUMERICAL, *STEPS):
        requires = []
        if name in _BASE:
            title = _BASE[name]
        else:
            requires.append("research")
            if name in ("law", "interaction"):
                requires.append("c++17")
            source = _ROOT / name / "README.md"
            if name == _NUMERICAL:
                source = _ROOT / "numerical-representations.md"
            elif name == "discovery":
                source = _ROOT / "discovery/findings.md"
            title = source.read_text(encoding="utf-8").splitlines()[0].lstrip("# ")
        result.append({"name": name, "title": title, "requires": requires})
    return result


def _check_inputs(folder):
    for manifest in (
        "SHA256SUMS",
        "frozen.sha256",
        "clock.sha256",
        "clock/source.sha256",
    ):
        path = folder / manifest
        if path.is_file():
            for line in path.read_text().splitlines():
                digest, filename = line.split(maxsplit=1)
                if sha256((path.parent / filename).read_bytes()).hexdigest() != digest:
                    raise RuntimeError(f"Checksum mismatch in {folder.name}/{filename}")


def _regenerate(name, work):
    if any(find_spec(module) is None for module in ("milfoil", "scipy", "z3")):
        raise RuntimeError(
            "Install nietslov[research] to reproduce archived experiments"
        )
    if name in ("interaction", "law") and not shutil.which("c++"):
        raise RuntimeError(f"{name} requires a C++17 compiler named c++")

    source = _ROOT / ("evidence" if name == _NUMERICAL else name)
    _check_inputs(source)
    inputs = set(INPUTS.get(name, "").split())

    def generated(file):
        if file.suffix not in {".json", ".html"}:
            return False
        if name == _NUMERICAL:
            return file.name.endswith(
                (".receipt.json", ".profile.json", ".result.json")
            )
        return file.relative_to(source).as_posix() not in inputs

    outputs = [p.relative_to(source) for p in source.rglob("*") if generated(p)]

    def ignore(path, files):
        return [f for f in files if f == "__pycache__" or generated(Path(path) / f)]

    shutil.copytree(source, work, ignore=ignore)
    steps = "reproduce" if name == _NUMERICAL else STEPS[name]
    report = "verification.json" if name == "discovery" else "replay.json"
    env = dict(os.environ, PYTHONHASHSEED="0", PYTHONDONTWRITEBYTECODE="1")
    env.pop("PYTHONOPTIMIZE", None)
    env["PATH"] = (
        str(Path(sys.executable).parent) + os.pathsep + env.get("PATH", os.defpath)
    )
    with (work / "run.log").open("w") as log:
        for step in steps.split():
            script = work / (step + ".py")
            args = [sys.executable, script]
            if name == _NUMERICAL:
                args.append(source)
            elif name == "discovery" and step == "discover":
                args.extend(["resonance.json", "main"])
            elif name == "discovery" and step == "sweep":
                args = [
                    sys.executable,
                    _ROOT / "evidence/reproduce.py",
                    source,
                    "reference/sweep.yaml",
                ]
            print(step, file=log, flush=True)
            task = subprocess.run(
                args,
                cwd=script.parent,
                env=env,
                stdout=log,
                stderr=subprocess.PIPE,
                text=True,
            )
            if task.returncode:
                raise RuntimeError(f"{name}/{step} failed: {task.stderr[-1000:]}")
    for path in outputs:
        if not (work / path).is_file():
            raise RuntimeError(f"{name} did not regenerate {path}")
    actual = json.loads((work / report).read_text())
    if (source / report).exists():
        expected = json.loads((source / report).read_text())
        for key in expected.keys() - {
            "version",
            "versions",
            "milfoil",
            "solver",
            "python",
        }:
            if actual.get(key) != expected[key]:
                raise RuntimeError(f"{name} disagrees with {report} at {key}")
    # Only the verified replay report gets a new digest for its runtime metadata.
    manifest = work / "SHA256SUMS"
    if manifest.exists():
        original = sha256((source / report).read_bytes()).hexdigest()
        current = sha256((work / report).read_bytes()).hexdigest()
        manifest.write_text(manifest.read_text().replace(original, current))
        _check_inputs(work)
    return {k: v for k, v in actual.items() if k != "files"}


def run_experiment(name, output=None):
    """Run a named experiment, optionally keeping its evidence in a new directory."""
    if name not in (*_BASE, _NUMERICAL, *STEPS):
        raise ValueError(f"Unknown experiment: {name}")
    if output is not None and Path(output).exists():
        raise FileExistsError(f"Output directory already exists: {output}")
    with tempfile.TemporaryDirectory() as temp:
        work = Path(temp) / name
        if name in _BASE:
            from importlib import import_module

            result = import_module(f"_nietslov_archive.experiments.{name}").run()
            work.mkdir()
        else:
            result = _regenerate(name, work)
        if output is not None:
            (work / "result.json").write_text(json.dumps(result, indent=2) + "\n")
            shutil.copytree(work, output)
        return result
