import json
from fractions import Fraction
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest import TestCase

from nietslov import closure, decode
from installed_cli import command
from nietslov.research import list_experiments, run_experiment


def agent(**request):
    proc = command("agent", stdin=json.dumps(request))
    response = json.loads(proc.stdout)
    assert response["ok"] == (proc.returncode == 0)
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
        with TemporaryDirectory() as tmp:
            target = Path(tmp) / "evidence"
            self.assertEqual(command("run", "observations", "--output", str(target)).returncode, 0)
            self.assertEqual(json.loads((target / "result.json").read_text()), result)
            revision = agent(operation="describe")["result"]["revision"]
            self.assertEqual((target / "revision.txt").read_text().strip(), revision)
            with self.assertRaises(FileExistsError):
                run_experiment("observations", target)

    def test_equivalence_rejects_mixed_research_installations(self):
        from unittest.mock import patch
        from _nietslov_archive.experiments import runner

        build = agent(operation="describe")["result"]
        version, revision = build["version"], build["revision"]
        with TemporaryDirectory() as tmp, patch.object(runner, "run_experiment") as run:
            output = Path(tmp) / "evidence"
            for other in [("older", revision), (version, "different"), (version, "unknown")]:
                with self.assertRaisesRegex(RuntimeError, "NIETSLOV_PYTHON"):
                    runner._checked_run(*other, "interpretation", output)
                run.assert_not_called()
                self.assertFalse(output.exists())
            runner._checked_run(version, revision, "interpretation", output)
            run.assert_called_once_with("interpretation", output)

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
        proc = command("decode", json.dumps(rows), "--relations", json.dumps(tables))
        self.assertEqual(proc.returncode, 0, proc.stderr)
        lines = dict(line.split("  ", 1) for line in proc.stdout.splitlines())
        self.assertEqual(json.loads(lines["rejected"]), [[1, 0], [2, 0]])

    def test_joints_experiment(self):
        self.assertIn("joints", {entry["name"] for entry in list_experiments()})
        result = run_experiment("joints")
        self.assertEqual(result["shared"]["terms"], [[1, 1], [2, 1]])
        self.assertEqual(result["shared"]["rejected"], 2)
        self.assertEqual(result["separate"]["rejected"], 0)
        self.assertEqual(agent(operation="run", name="joints")["result"], result)

    def test_unseen_readings_with_equal_size_and_frequency(self):
        observations = [[[0], [0, 2, 3]], [[1], [1, 2, 3]]]
        queries = [[0, 1], [2, 3], [2]]
        result = closure(4, observations, queries=queries)
        self.assertEqual(
            result["answers"],
            [
                {"lower": [0, 1, 2, 3], "upper": [0, 1, 2, 3], "reading": "excluded"},
                {"lower": [2, 3], "upper": [2, 3], "reading": "forced"},
                {"lower": [2], "upper": [2, 3], "reading": "undetermined"},
            ],
        )

    def test_implications(self):
        result = run_experiment("implications")
        self.assertEqual(result["readings"], 4096)
        self.assertEqual(result["admissible"], 1584)
        self.assertEqual(result["linear_exact_maps"], 24)
        self.assertEqual(result["linear_false_positives"], 1288)
        self.assertEqual(result["constrained_exact_maps"], result["maps"])
        self.assertEqual(agent(operation="run", name="implications")["result"], result)
