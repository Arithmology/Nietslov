"""Learn linear representations from successive exact observations."""

from fractions import Fraction

from .relations import Conflict, Relations


class Decoder:
    """Reconstruct observations in the learned span from independent sites."""

    def __init__(self, sites: int, *, relations=()):
        if sites < 1:
            raise ValueError("a decoder needs at least one site")
        self._rows = [() for _ in range(sites)]
        self.ports = ()
        self._relations = Relations(sites, relations)

    @property
    def conflicts(self):
        """Joint observations derived so far, in discovery order."""
        return self._relations.conflicts

    def read(self, live):
        """Linearly reconstruct sites from ports without checking admissibility."""
        live = tuple(live)
        if len(live) != len(self.ports):
            raise ValueError("expected one value per port")
        return tuple(sum(a * b for a, b in zip(row, live)) for row in self._rows)

    def observe(self, values) -> Conflict | None:
        """Learn a compatible observation, or return a conflict without learning it."""
        values = tuple(map(Fraction, values))
        if len(values) != len(self._rows):
            raise ValueError("expected one value per site")
        conflict = self._relations.conflict(values)
        if conflict is not None:
            return conflict
        predicted = self.read(values[i] for i in self.ports)
        residual = [x - y for x, y in zip(values, predicted)]
        pivot = next((i for i, x in enumerate(residual) if x), None)
        if pivot is None:
            return

        # The new port contributes only its departure from the old prediction.
        # This correction vanishes on every previously represented observation.
        old = self._rows[pivot]
        for i, row in enumerate(self._rows):
            weight = residual[i] / residual[pivot]
            self._rows[i] = tuple(a - weight * b for a, b in zip(row, old)) + (weight,)
        self.ports += (pivot,)
