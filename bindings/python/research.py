"""Compatibility bindings for the installed experiment interface."""

import json
from pathlib import Path
import subprocess
import sysconfig


def _request(**request):
    binary = Path(sysconfig.get_path("scripts")) / "nietslov"
    reply = subprocess.run(
        [binary, "agent"], input=json.dumps(request), capture_output=True, text=True
    )
    body = json.loads(reply.stdout)
    if not body["ok"]:
        raise RuntimeError(body["error"])
    return body["result"]


def list_experiments():
    return _request(operation="list")


def run_experiment(name, output=None):
    if output is not None and Path(output).exists():
        raise FileExistsError(output)
    return _request(
        operation="run", name=name, output=None if output is None else str(output)
    )
