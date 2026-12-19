"""Preserve the producing revision when building from the Python source archive."""

from pathlib import Path
import subprocess

from setuptools import setup
from setuptools.command.sdist import sdist


class SourceDistribution(sdist):
    def make_release_tree(self, base_dir, files):
        super().make_release_tree(base_dir, files)
        if Path(".git").exists():
            revision = subprocess.check_output(
                ["git", "describe", "--always", "--abbrev=40", "--dirty", "--exclude", "*"]
            )
            (Path(base_dir) / "REVISION").write_bytes(revision)


setup(cmdclass={"sdist": SourceDistribution})
