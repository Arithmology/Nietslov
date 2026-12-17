from fractions import Fraction
from unittest import TestCase

from nietslov import Decoder


class DecoderTests(TestCase):
    def test_only_new_directions_add_ports(self):
        decoder = Decoder(3)
        decoder.observe((0, 0, 0))
        self.assertEqual(decoder.ports, ())
        self.assertEqual(decoder.read(()), (0, 0, 0))

        decoder.observe((0, 2, 1))
        decoder.observe((0, -4, -2))
        self.assertEqual(decoder.ports, (1,))
        self.assertEqual(decoder.read([1]), (0, 1, Fraction(1, 2)))

    def test_new_port_preserves_previous_observations(self):
        decoder = Decoder(3)
        decoder.observe((1, 2, 3))
        decoder.observe((1, 4, 5))
        self.assertEqual(decoder.ports, (0, 1))
        self.assertEqual(decoder.read((1, 2)), (1, 2, 3))
        self.assertEqual(decoder.read((2, 6)), (2, 6, 8))

    def test_wrong_dimensions(self):
        decoder = Decoder(2)
        with self.assertRaises(ValueError):
            decoder.observe([1])
        with self.assertRaises(ValueError):
            decoder.read([1])
