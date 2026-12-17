import io
import json
from contextlib import redirect_stdout
from fractions import Fraction
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest import TestCase
from unittest.mock import patch

from nietslov import decode
from nietslov.cli import main
from nietslov.research import list_experiments, run_experiment


def agent(**request):
    output = io.StringIO()
    with patch("sys.stdin", io.StringIO(json.dumps(request))), redirect_stdout(output):
        code = main(["agent"])
    response = json.loads(output.getvalue())
    assert response["ok"] == (code == 0)
    return response


class InterfaceTests(TestCase):
    def test_resume_from_json_without_history(self):
        first = agent(operation="decode", observations=[[2, 1, 0]])["result"]
        self.assertEqual(first["weights"], [["1"], ["1/2"], ["0"]])
        updated = agent(operation="decode", model=first, observations=[[0, 1, 1]])[
            "result"
        ]
        self.assertEqual(updated["ports"], [0, 1])
        values = decode(model=updated, live=[3, 5])["values"]
        self.assertEqual(values, (3, 5, Fraction(7, 2)))
        self.assertEqual(
            agent(operation="decode", model=updated, live=[3, 5])["result"]["values"],
            ["3", "5", "7/2"],
        )

    def test_bad_inputs_fail_explicitly(self):
        for model in (
            {"ports": [0], "weights": [[2]]},
            {"ports": [1], "weights": [[1]]},
        ):
            self.assertFalse(agent(operation="decode", model=model)["ok"])
        self.assertFalse(agent(operation="run", name="../unknown")["ok"])
        self.assertFalse(agent(operation="decode", observations=[[1, 2], [3]])["ok"])

    def test_research_interfaces_agree(self):
        catalog = list_experiments()
        self.assertEqual(agent(operation="list")["result"], catalog)
        self.assertIn("continuation", {study["name"] for study in catalog})
        result = run_experiment("observations")
        self.assertEqual(result["successive"], [5, 24, 57, 84, 104, 112])
        self.assertEqual(result["seventh_reconstructed"], 112)
        self.assertEqual(agent(operation="run", name="observations")["result"], result)
        with TemporaryDirectory() as tmp, redirect_stdout(io.StringIO()):
            target = Path(tmp) / "evidence"
            self.assertEqual(main(["run", "observations", "--output", str(target)]), 0)
            self.assertEqual(json.loads((target / "result.json").read_text()), result)
            with self.assertRaises(FileExistsError):
                run_experiment("observations", target)
