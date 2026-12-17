"""Common Milfoil bindings and independent witness checks."""
from pathlib import Path
import json,itertools,collections,math
from fractions import Fraction
from _nietslov_archive.experiments.certificates import audit, check, claim, cmp, run
base=Path(__file__).parent
def get(path):return json.loads((base/path).read_text())
def save(path,data):(base/path).write_text(json.dumps(data,separators=(',',':'))+'\n')
