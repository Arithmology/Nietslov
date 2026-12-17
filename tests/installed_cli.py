"""Exercise the installed binary, including JSON transport and exit status."""
from pathlib import Path
import subprocess
import sysconfig


def command(*args, stdin=None):
    return subprocess.run(
        [Path(sysconfig.get_path("scripts")) / "nietslov", *args],
        input=stdin,
        text=True,
        capture_output=True,
    )
