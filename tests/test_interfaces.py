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

    def test_conflicts_round_trip_through_both_interfaces(self):
        tables = [[{i: x, "source": x} for x in (0, 1)] for i in (0, 1)]
        rows = [[0, 0], [1, 0], [1, 0]]
        model = agent(operation="decode", observations=rows, relations=tables)["result"]
        self.assertEqual(model["ports"], [])
        self.assertEqual(model["rejected"], [[1, 0], [2, 0]])
        conflict, = model["conflicts"]
        self.assertEqual(conflict["terms"], [[0, "1"], [1, "0"]])
        self.assertEqual(len(conflict["witnesses"]), 2)
        again = agent(operation="decode", model=model, observations=[[1, 1], [1, 0]])
        self.assertEqual(again["result"]["ports"], [0])
        self.assertEqual(again["result"]["rejected"], [[1, 0]])
        self.assertFalse(agent(operation="decode", model=model, relations=[])["ok"])
        for bad in ([[1]], {}, [[{"0": 0, "00": 0}]]):
            self.assertFalse(agent(operation="decode", observations=rows, relations=bad)["ok"])
        output = io.StringIO()
        with redirect_stdout(output):
            self.assertEqual(main(["decode", json.dumps(rows), "--relations", json.dumps(tables)]), 0)
        self.assertIn('rejected  [[1, 0], [2, 0]]', output.getvalue())

    def test_joints_experiment(self):
        self.assertIn("joints", {entry["name"] for entry in list_experiments()})
        result = run_experiment("joints")
        self.assertEqual(result["shared"]["terms"], [[1, 1], [2, 1]])
        self.assertEqual(result["shared"]["rejected"], 2)
        self.assertEqual(result["separate"]["rejected"], 0)
        self.assertEqual(agent(operation="run", name="joints")["result"], result)

    def test_implications(self):
        result = run_experiment("implications")
        self.assertEqual(result["readings"], 4096)
        self.assertEqual(result["admissible"], 1584)
        self.assertEqual(result["linear_exact_maps"], 24)
        self.assertEqual(result["linear_false_positives"], 1288)
        self.assertEqual(result["constrained_exact_maps"], result["maps"])
        self.assertEqual(agent(operation="run", name="implications")["result"], result)
