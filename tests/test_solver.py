import json
from fractions import Fraction
from itertools import product
from random import Random
from unittest import TestCase
from unittest.mock import patch

import nietslov as ns
from installed_cli import command


class ExactTests(TestCase):
    def test_batch_and_stream_choose_same_sites(self):
        # The second port arrives before the first in the stream.
        rows = [[0, 3], [2, 0], [1, 2]]
        result = ns.factor(rows, queries=[[7, 5]])
        self.assertEqual(result["ports"], [0, 1])
        self.assertEqual(result["queries"], [[Fraction(5, 3), Fraction(7, 2)]])
        model = ns.decode(list(zip(*rows)))
        self.assertEqual(model["ports"], (1, 0))
        self.assertEqual(tuple(result["weights"][2][::-1]), model["weights"][2])

    def test_a_failed_query_stays_outside_after_later_pivots(self):
        self.assertEqual(ns.factor([[0, 1]], queries=[[1, 1]])["queries"], [None])
        self.assertEqual(ns.factor([], queries=[[0], [1]])["queries"], [[], None])
        self.assertEqual(ns.factor([[], []])["weights"], [[], []])
        with self.assertRaises(ValueError):
            ns.factor([[0], [0, 1]])

    def test_exact_coordinate_reconstruction(self):
        rng = Random(378)
        for modulus in [None, 2, 7, 101]:
            for _ in range(25):
                rows = [[rng.randrange(-5, 6) for _ in range(4)] for _ in range(6)]
                fit = ns.factor(rows, modulus=modulus)
                for row, weights in zip(rows, fit["weights"]):
                    for j, expected in enumerate(row):
                        value = sum(
                            c * rows[i][j] for i, c in zip(fit["ports"], weights)
                        )
                        difference = value - expected
                        self.assertEqual(
                            difference % modulus if modulus else difference, 0
                        )
        with self.assertRaises(ValueError):
            ns.factor([[2]], modulus=4)

    def test_linear_laws_and_bit_vectors(self):
        result = ns.nullspace([[1, 2, 3], [2, 4, 6]])
        self.assertEqual(result["basis"], [[-2, 1, 0], [-3, 0, 1]])
        for rows in product(range(8), repeat=3):
            values = {0}
            for row in rows:
                values |= {v ^ row for v in values}
            self.assertEqual(1 << len(ns.binary_span(rows)), len(values))
        with self.assertRaises(ValueError):
            ns.binary_span([-1])


class FiniteTests(TestCase):
    def test_question_reductions(self):
        rows = [[-6, -1, 1], [-2, 1, 1], [6, -5, -2, 1]]
        proof = ns.questions(iter(rows))["certificate"]
        self.assertTrue(ns.verify(proof)["valid"])
        answers = [[None, True, None], [False, False, True]]
        self.assertEqual(
            ns.questions(certificate=proof, answers=iter(answers)),
            [[None, True, True], None],
        )
        self.assertFalse(ns.questions(rows, budget=0)["finished"])
        proof["witness"]["decoders"].clear()
        self.assertFalse(ns.verify(proof)["valid"])

    def test_spectrum(self):
        system = [[0, 0, 0], [1, 0, 0], [0, 2, 0], [1, 2, 0]]
        d = ns.spectrum(iter(system), answers=[[True, None, None], [True, True, None]])
        self.assertEqual(d["answers"], [[True, False, True], None])
        self.assertEqual(len(d["spectrum"]["points"]), 2)
        self.assertFalse(ns.spectrum(system, budget=0)["finished"])
        self.assertIsNone(ns.spectrum([[1], [0]])["spectrum"]["questions"])

    def test_necessity(self):
        system = [[0], [0]]
        proof = ns.necessity(iter(system))["proof"]
        self.assertTrue(proof["pairs"][0]["forces_constant"])
        self.assertEqual(proof["pairs"][0]["erase"], 1)
        self.assertTrue(ns.necessity(system, proof=proof)["valid"])
        self.assertIsNone(ns.necessity(system, proof=proof, budget=0)["valid"])
        proof["pairs"][0]["erase"] = None
        self.assertFalse(ns.necessity(system, proof=proof)["valid"])

    def test_blindspots(self):
        systems = [[[1], [0]], [[1], [2], [3], [0]]]
        result = ns.blindspots(iter(systems))
        self.assertTrue(result["finished"])
        audit = result["audits"][2]
        self.assertTrue(ns.blindspots(systems, audit=audit)["valid"])
        self.assertIsNone(ns.blindspots(systems, budget=0, audit=audit)["valid"])
        audit["verdict"]["obstruction"]["words"][1].pop()
        self.assertFalse(ns.blindspots(systems, audit=audit)["valid"])

    def test_discovered_transfer_replays(self):
        systems = [[[0], [0], [1]], [[0, 0], [0, 0], [0, 1]]]
        result = ns.transfer(iter(systems))
        self.assertTrue(result["finished"])
        link = result["links"][0]
        self.assertEqual(link["backward"][0], [0, 0])
        self.assertTrue(ns.transfer(systems, link=link)["valid"])
        link["backward"][0].pop()
        self.assertFalse(ns.transfer(systems, link=link)["valid"])
        self.assertFalse(ns.transfer(systems, budget=0)["finished"])

    def test_return_without_supplied_boundaries(self):
        passive = ns.renewal("ABABABA")
        self.assertEqual(passive["access"]["through"], 6)
        self.assertIsNone(passive["learning"])
        report = ns.renewal("ABACA", attempts=iter([0, 1, 0, 1]))
        self.assertEqual(report["access"]["visits"], [4])
        self.assertIsNone(ns.renewal("ABA", budget=0)["access"])
        with self.assertRaises(ValueError):
            ns.renewal("ABA", attempts=[0])

    def test_all_completions_include_irrelevant_choices(self):
        a, b = [{0: 2}, {0: 3}, {0: 3}], [{"h": 0}, {"h": 1}]
        self.assertEqual(len(ns.join(1, [a, b])), 4)
        self.assertEqual(ns.join(1, [a, [{0: 0}]]), [])
        self.assertEqual(ns.join(1, []), [{}])
        self.assertEqual(ns.join(1, [[]]), [])

    def test_binary_bounds_against_exhaustive_search(self):
        rng = Random(519)
        for _ in range(60):
            rows = [[rng.randrange(4) for _ in range(6)] for _ in range(3)]
            bounds = [sorted([rng.randrange(10), rng.randrange(10)]) for row in rows]
            expected = []
            for subset in product(range(2), repeat=6):
                support = [j for j, bit in enumerate(subset) if bit]
                if all(
                    lo <= sum(r[j] for j in support) <= hi
                    for r, (lo, hi) in zip(rows, bounds)
                ):
                    expected.append(support)
            self.assertEqual(ns.supports(rows, *zip(*bounds)), sorted(expected))
        self.assertEqual(ns.supports([[1, 0]], [1]), [[0], [0, 1]])

    def test_paths_constraints_and_separating_words(self):
        graph = [[1, 2], [3], [0], [3]]
        self.assertEqual(ns.reachable(graph, [0], allowed=[0, 2])["states"], [0, 2])
        self.assertEqual(ns.reachable(graph, [0])["distances"], [0, 1, 1, 2])
        self.assertEqual(ns.cycles([1, 2, 1, 3]), [[1, 2], [3]])
        machine = dict(start=0, next=[[1, 0], [1, 2], [2, 2]], out=[0, 0, 1])
        self.assertIsNone(ns.distinguish(machine, machine))
        self.assertEqual(ns.distinguish(machine, dict(machine, out=[0, 0, 0])), [0, 1])
        self.assertEqual(ns.distinguish(machine, dict(machine, start=2)), [])


class IndexTests(TestCase):
    def test_all_addresses_under_scrambled_bit_orders(self):
        rng = Random(601)
        for _ in range(50):
            a, b = rng.randrange(9), rng.randrange(9)
            x = ["-", "x0", ["*", 2, "x1"]]
            threshold = rng.randrange(24)
            order = [
                (i, 1 << j) for i, m in enumerate([a, b]) for j in range(m.bit_length())
            ]
            rng.shuffle(order)
            graph = ns.index([a, b], ["-", threshold, ["*", x, x]], order=order)[
                "graph"
            ]
            ranks = []
            for p, q in product(range(a + 1), range(b + 1)):
                rank = ns.access(graph, point=[p, q])
                self.assertEqual(rank is not None, (p - 2 * q) ** 2 <= threshold)
                if rank is not None:
                    self.assertEqual(ns.access(graph, address=rank), [p, q])
                    ranks.append(rank)
            self.assertEqual(sorted(ranks), list(range(graph["count"])))

    def test_exhaustion_and_guards(self):
        limited = ns.index([7], "x0", budget=0)
        self.assertIsNone(limited["graph"])
        self.assertFalse(limited["stats"]["finished"])
        with self.assertRaises(ValueError):
            ns.index([2], "x0", order=[[0, 1]])
        with self.assertRaises(ValueError):
            ns.index([5], ["-", ["/", 1, ["sqrt", "x0"]], 2])
        with self.assertRaises(ValueError):
            ns.access(ns.index([0], -1)["graph"], address=0)


class InterfaceTests(TestCase):
    def test_inferred_models_and_forks(self):
        record = list("ABACAD")
        result = ns.induce(record)
        self.assertEqual(result["forks"], [[0, 2, 4]])
        self.assertEqual(len(result["frontier"]), 3)
        for model in result["frontier"]:
            self.assertTrue(ns.induce(record, model=model)["valid"])
        limited = ns.induce(record, budget=0)
        self.assertFalse(limited["finished"])
        self.assertEqual(len(limited["extremes"]), 2)

    def test_exclusions_without_a_target(self):
        params = dict(seeds=[0], updates=[[3, 0], [3, 1]])
        proof = ns.exclusion(**params, budget=5)
        self.assertEqual(proof["classes"][0]["excluded"], [2])
        self.assertTrue(ns.exclusion(**params, proof=proof)["valid"])
        params["updates"].append([0, 2])
        self.assertFalse(ns.exclusion(**params, proof=proof)["valid"])

    def test_text_goal_answers_are_bound_to_the_input(self):
        question = "Solve u*v=20; u*v-u=10"
        result = ns.construct(question)
        self.assertEqual(result["answer"]["values"], {"u": "10", "v": "2"})
        self.assertEqual(ns.verify(result["certificate"])["problem"], question)
        self.assertEqual(ns.construct(question, budget=0)["status"], "unknown")

    def test_measured_quantity(self):
        question = "Measure A:Motion; A=3 km; A=20 min; find A in m/s"
        result = ns.construct(question)
        self.assertEqual(result["unit"], "m/s")
        self.assertEqual(result["answer"]["value"], "5/2")
        self.assertEqual(ns.verify(result["certificate"])["problem"], question)

    def test_symbolic_sequence(self):
        question = "Model real x; seq real s 3=x,x+2,x+4; find pvar(s)"
        result = ns.construct(question)
        self.assertEqual(result["answer"]["value"], "8/3")
        self.assertEqual(ns.verify(result["certificate"])["problem"], question)

    def test_conditioned_space(self):
        result = ns.construct("Space draw x,y from [1,1,1,2,2]; probability x=y")
        self.assertEqual(result["answer"]["value"], "2/5")
        self.assertEqual(result["trials"][0]["index"]["count"], "20")
        self.assertTrue(ns.verify(result["certificate"]))

    def test_theory(self):
        result = ns.construct("Theory R:Rectangle; R.area=21; R.height=3; find R.width")
        self.assertEqual(result["answer"]["value"], "7")
        self.assertEqual(ns.construct(result["interpretation"])["answer"], result["answer"])
        self.assertTrue(ns.verify(result["certificate"]))

    def test_manifest_binding(self):
        manifest = {"version": 1, "goal": {"evaluate": "7*13"}}
        result = ns.manifest(manifest)
        self.assertEqual(result["compiled"], ns.compile_manifest(manifest)["compiled"])
        self.assertTrue(ns.verify(result["certificate"], manifest=manifest)["valid"])
        manifest["goal"]["evaluate"] = "13*7"
        self.assertFalse(ns.verify(result["certificate"], manifest=manifest)["valid"])

    def test_formal_model(self):
        result = ns.construct("Model positive x; x^2=9; find x")
        self.assertEqual(result["answer"]["value"], "3")
        self.assertTrue(ns.verify(result["certificate"])["valid"])
        self.assertEqual(ns.construct("Let x be a positive number. If x^2=9, find x.")["status"], "unknown")

    def test_relational_model(self):
        question = "Model positive u; rate(35,u,7); find u"
        result = ns.construct(question)
        self.assertEqual(result["answer"]["value"], "5")
        self.assertTrue(ns.verify(result["certificate"])["valid"])

    def test_observable_projection(self):
        question = "Image x+y given x^2+y^2=25; x*y=12"
        result = ns.construct(question)
        self.assertEqual(result["answer"]["values"], ["-7","7"])
        self.assertTrue(ns.verify(result["certificate"])["valid"])
        self.assertEqual(ns.construct("Determine x^4 given x^2=49")["answer"]["value"], "2401")

    def test_matrix_observation(self):
        question = "Evaluate nullspace([[1,2,3],[0,1,1]])"
        result = ns.construct(question)
        self.assertEqual(result["answer"]["basis"], [["-1", "-1", "1"]])
        self.assertEqual(ns.verify(result["certificate"])["problem"], question)
        self.assertEqual(ns.construct("Evaluate inverse([[0]])")["answer"]["kind"], "singular")

    def test_polynomial_calculus(self):
        question = "Integrate (x+2)^2 from -1 to 3"
        result = ns.construct(question)
        self.assertEqual(result["answer"]["value"], "124/3")
        self.assertEqual(ns.verify(result["certificate"])["problem"], question)
        self.assertEqual(ns.construct("Differentiate x^3 at x=-2")["answer"]["value"], "12")

    def test_binding_preserves_the_model(self):
        question = "Determine p given p/100*45=12"
        result = ns.construct(question)
        self.assertEqual(result["answer"]["value"], "80/3")
        self.assertEqual(ns.verify(result["certificate"])["problem"], question)

    def test_exact_scalars_in_constraints(self):
        question = "Determine (x+y)^2 given x+y=choose(8,3)"
        result = ns.construct(question)
        self.assertEqual(result["answer"]["value"], "3136")
        self.assertEqual(ns.verify(result["certificate"])["problem"], question)
        self.assertEqual(ns.construct("Evaluate sqrt(2)")["status"], "unknown")

    def test_list_observations_retain_convention_and_multiplicity(self):
        question = "Determine pvar(r,s,t) given r-s=2; s-t=2"
        result = ns.construct(question)
        self.assertEqual(result["answer"]["value"], "8/3")
        self.assertEqual(ns.verify(result["certificate"])["problem"], question)
        self.assertEqual(ns.construct("Evaluate median(2,2,9)")["answer"]["value"], "2")
        self.assertEqual(ns.construct("Find the variance of 1, 2")["status"], "unknown")

    def test_polynomial_sum_and_empty_range(self):
        question = "Sum 3j^2-5j+7 for j=4..n"
        result = ns.construct(question)
        self.assertEqual(result["answer"]["coefficients"], ["-33", "5", "-1", "1"])
        self.assertEqual(ns.verify(result["certificate"])["problem"], question)
        self.assertEqual(ns.construct("Sum 6 for x=4..2")["answer"]["value"], "0")

    def test_observation_on_a_free_parameter(self):
        question = "Let f(t)=t^4-2t. Find f(b+c) given b+c=5"
        result = ns.construct(question)
        self.assertEqual(result["answer"]["value"], "615")
        self.assertEqual(result["trials"][0]["parameters"], 1)
        self.assertEqual(ns.verify(result["certificate"])["problem"], question)

    def test_complete_solution_set_and_multiplicity(self):
        question = "Solve 4u^2+4u+1=0"
        result = ns.construct(question)
        self.assertEqual(result["answer"]["roots"], [["-1/2", 2]])
        self.assertEqual(ns.verify(result["certificate"])["problem"], question)
        self.assertEqual(ns.construct("Factor u^2+1")["status"], "unknown")

    def test_integer_domain_is_preserved_in_text_goals(self):
        question = "Determine r*s given r+s=1 over nonnegative integers"
        result = ns.construct(question)
        self.assertEqual(result["answer"]["value"], "0")
        self.assertEqual(ns.verify(result["certificate"])["problem"], question)
        self.assertEqual(ns.construct("Count r+s=1 over 0..5")["answer"]["count"], "2")

    def test_auxiliary_questions_replay_the_requested_claim(self):
        question = {"run": {"power": 3, "counts": [4, 4]}}
        self.assertEqual(ns.construct(question, strategy="direct")["status"], "unknown")
        result = ns.construct(question)
        self.assertEqual(result["auxiliary"]["blocked"], [0, 1])
        self.assertEqual(ns.verify(result["certificate"])["problem"], question)
        self.assertEqual(result["status"], "found")

    def test_engine_operations_match_both_interfaces(self):
        machine = dict(start=0, next=[[0]], out=[0])
        params = dict(bounds=[3], expr=["-", "x0", 1])
        problem = dict(seeds=[1], updates=[["1/2", 0]], target=0)
        certificate = ns.certify(**problem)
        inputs = dict(
            certify=problem,
            questions=dict(polynomials=[[-6, -1, 1], [-2, 1, 1], [6, -5, -2, 1]]),
            reduce=dict(branches=[[1, 0], [3, 2]], through=100, depth=24, extra=24),
            compile_manifest=dict(manifest=dict(version=1, goal=dict(evaluate="7*13"))),
            manifest=dict(manifest=dict(version=1, goal=dict(evaluate="7*13"))),
            construct=dict(problem={"run": {"power": 3, "counts": [4, 4]}}),
            verify=dict(certificate=certificate),
            lean_source=dict(certificate=certificate),
            sweep=dict(factors=[[[0, 1], [1, 0]], [[0, 0], [1, 0]]]),
            successor_sweep=dict(sites=4, observations=[[[0], [0, 2]]]),
            closure=dict(sites=3, observations=[[[0], [0, 1]]], queries=[[0], [1]]),
            factor=dict(rows=[[2], [1]]),
            nullspace=dict(rows=[[1, 2]]),
            binary_span=dict(rows=[2, 3]),
            reachable=dict(graph=[[0]], starts=[0]),
            cycles=dict(successor=[1, 0]),
            join=dict(sites=1, tables=[[{"0": "1/2"}]]),
            supports=dict(rows=[[1, 1]], lower=[1]),
            affine=dict(seeds=[0], updates=[[3, 0], [3, 1]], below=[1, 64]),
            exclusion=dict(seeds=[1], updates=[["1/2", 0]], target=0),
            interactions=dict(trials=[dict(word=[], reading=0), dict(word=[7], reading=0)]),
            renewal=dict(readings=list("XABACA"), attempts=[9, 0, 1, 1, 0]),
            transfer=dict(systems=[[[0], [0], [1]], [[0, 0], [0, 0], [0, 1]]]),
            blindspots=dict(systems=[[[1], [0]], [[1], [2], [3], [0]]]),
            spectrum=dict(system=[[1], [0]]),
            necessity=dict(system=[[1], [2], [3], [0]]),
            induce=dict(readings=["A", "B", "A", "C"], queries=[[3, 2, 0]]),
            history=dict(machine=machine, words=[[0, 0]]),
            distinguish=dict(left=machine, right=machine),
            normalize=params,
            index=dict(**params, trace=True),
            access=dict(graph=ns.index(**params)["graph"], address=1),
        )
        self.assertEqual(
            set(inputs), set(ns.__all__) - {"Decoder", "Conflict", "decode", "prepare"}
        )
        for name, kwargs in inputs.items():
            expected = json.loads(json.dumps(getattr(ns, name)(**kwargs), default=str))
            with self.subTest(operation=name):
                proc = command(name, json.dumps(kwargs))
                self.assertEqual(proc.returncode, 0, proc.stderr)
                self.assertEqual(json.loads(proc.stdout), expected)
                request = json.dumps(dict(operation=name, **kwargs))
                response = command("agent", stdin=request)
                self.assertEqual(response.returncode, 0, response.stderr)
                self.assertEqual(
                    json.loads(response.stdout), dict(ok=True, result=expected)
                )


class ReproductionTests(TestCase):
    def test_reference_output_cannot_fill_in_for_a_missing_computation(self):
        from pathlib import Path
        from tempfile import TemporaryDirectory
        from _nietslov_archive.experiments import runner as research

        with TemporaryDirectory() as tmp:
            root = Path(tmp)
            study = root / "probe"
            study.mkdir()
            (study / "input.json").write_text("[1,2]")
            (study / "answer.json").write_text("3")
            (study / "replay.json").write_text("{}")
            (study / "measure.py").write_text(
                "from pathlib import Path\n"
                "assert Path('input.json').is_file()\n"
                "assert not Path('answer.json').exists()\n"
                "Path('replay.json').write_text('{}')\n"
            )
            with (
                patch.object(research, "_ROOT", root),
                patch.object(research, "find_spec", return_value=True),
                patch.dict(research.STEPS, probe="measure"),
                patch.dict(research.INPUTS, probe="input.json"),
                self.assertRaisesRegex(RuntimeError, "did not regenerate answer.json"),
            ):
                research.run_experiment("probe")
