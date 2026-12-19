from fractions import Fraction
from itertools import product
from unittest import TestCase

from nietslov import Decoder, join


class RelationTests(TestCase):
    def test_only_ascii_digits_identify_sites(self):
        self.assertEqual(join(1, [[{"0": 1, "٠": 2}]]), [{0: 1, "٠": 2}])
        for row in ({0: 1, "0": 2}, {"0": 1, "00": 2}):
            with self.assertRaises(ValueError):
                join(1, [[row]])

    def test_hidden_chain_discovers_and_reuses_a_joint(self):
        tables = [
            [{0: i, "a": i} for i in range(3)],
            [{"a": i, "b": 2 - i} for i in range(3)],
            [{"b": i, 2: i} for i in range(3)],
        ]
        decoder = Decoder(3, relations=tables)
        self.assertIsNone(decoder.observe((0, 0, 2)))
        failed = decoder.observe((1, 7, 2))
        self.assertEqual(failed.terms, ((0, 1), (2, 2)))
        self.assertEqual(decoder.ports, (2,))
        self.assertEqual(decoder.read([2]), (0, 0, 2))
        self.assertIs(decoder.observe((1, 8, 2)), failed)
        self.assertIsNone(decoder.observe((1, 8, 1)))
        self.assertEqual(decoder.conflicts, (failed,))

    def test_every_term_needed_even_when_all_pairs_are_possible(self):
        rows = [dict(enumerate((a, b, a ^ b))) for a, b in product(range(2), repeat=2)]
        decoder = Decoder(3, relations=[rows])
        for bits in product(range(2), repeat=3):
            conflict = decoder.observe(bits)
            if sum(bits) % 2 == 0:
                self.assertIsNone(conflict)
                continue
            self.assertEqual(conflict.terms, tuple(enumerate(bits)))
            self.assertEqual(len(conflict.witnesses), 3)
            for i, choices in enumerate(conflict.witnesses):
                witness = dict(choices)
                self.assertIn(witness, rows)
                self.assertEqual([j for j in range(3) if witness[j] != bits[j]], [i])

    def test_relations_are_exact_and_copied(self):
        source = {0: "1/3"}
        decoder = Decoder(2, relations=[[source]])
        source[0] = 0
        self.assertIsNone(decoder.observe((Fraction(1, 3), 5)))
        conflict = decoder.observe((0, 5))
        self.assertEqual(conflict.terms, ((0, 0),))
        self.assertTrue(conflict.matches((0, 6)))

    def test_backtracks_and_distinguishes_empty_row_from_empty_table(self):
        decoder = Decoder(1, relations=[[{"a": 0}, {"a": 1}], [{"a": 1}], [{}]])
        self.assertIsNone(decoder.observe([9]))
        for tables in ([[]], [[{"a": 0}], [{"a": 1}]], [[{-1: 0}]], [[{1: 0}]]):
            with self.subTest(tables=tables), self.assertRaises(ValueError):
                Decoder(1, relations=tables)

    def test_only_shared_assignments_can_constrain_later_tables(self):
        tables = [
            [{"link": 0}, {"link": 1}],
            [{"local": 4}, {"local": 5}],
            [{"link": 1, 0: 3}],
        ]
        decoder = Decoder(1, relations=tables)
        conflict = decoder.observe((2,))
        self.assertEqual(dict(conflict.witnesses[0]), {"link": 1, "local": 4, 0: 3})
        self.assertIsNone(decoder.observe((3,)))
