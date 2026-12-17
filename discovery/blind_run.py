"""Compare the historical guard with the actual enclosures on withheld inputs."""
from pathlib import Path
import json
from discover import discover
p=Path(__file__).parent
for j,obj in enumerate(json.loads((p/'blind.json').read_text())):
    discover(obj,p/'blind'/str(j),control=p/'repaired')
