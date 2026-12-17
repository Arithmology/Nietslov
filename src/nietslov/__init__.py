"""Learn linear representations from successive exact observations."""

from fractions import Fraction

from .relations import Conflict, Relations


def _numbers(values):
    if isinstance(values, (str, bytes, dict)):
        raise ValueError("expected an array of rational numbers")
    return tuple(map(Fraction, values))


class Decoder:
    """Reconstruct observations in the learned span from independent sites."""

    def __init__(self, sites: int, *, relations=()):
        if sites < 1:
            raise ValueError("a decoder needs at least one site")
        self._rows = [() for _ in range(sites)]
        self.ports = ()
        self._relations = Relations(sites, relations)

    @property
    def relations(self):
        """A copy of the exact laws needed to resume this decoder."""
        return self._relations.tables

    @property
    def conflicts(self):
        """Joint observations derived so far, in discovery order."""
        return self._relations.conflicts

    def read(self, live):
        """Linearly reconstruct sites from ports without checking admissibility."""
        live = _numbers(live)
        if len(live) != len(self.ports):
            raise ValueError("expected one value per port")
        return tuple(sum(a * b for a, b in zip(row, live)) for row in self._rows)

    def observe(self, values) -> Conflict | None:
        """Learn a compatible observation, or return a conflict without learning it."""
        values = _numbers(values)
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

    @property
    def weights(self):
        """One immutable row of reconstruction weights per site, in port order."""
        return tuple(self._rows)

    @classmethod
    def from_model(cls, model):
        """Resume from the ports and weights returned by decode."""
        if not isinstance(model, dict) or not {"ports", "weights"} <= model.keys():
            raise ValueError("expected a model with ports and weights")
        ports = tuple(model["ports"])
        rows = [_numbers(row) for row in model["weights"]]
        if any(len(row) != len(ports) for row in rows):
            raise ValueError("expected one weight per port in each row")
        for index, port in enumerate(ports):
            if type(port) is not int or not 0 <= port < len(rows):
                raise ValueError("port outside the model")
            if any(value != (j == index) for j, value in enumerate(rows[port])):
                raise ValueError("port rows must form the identity matrix")
        decoder = cls(len(rows), relations=model.get("relations", ()))
        decoder.ports, decoder._rows = ports, rows
        return decoder


def decode(observations=(), live=None, model=None, relations=None):
    """Learn or resume a model. Rejection indices refer to this batch only."""
    if model is not None and relations is not None:
        raise ValueError("a resumed model already specifies its relations")
    decoder = Decoder.from_model(model) if model is not None else None
    rejected = []
    for index, sample in enumerate(observations):
        if decoder is None:
            decoder = Decoder(len(sample), relations=() if relations is None else relations)
        conflict = decoder.observe(sample)
        if conflict is not None:
            rejected.append((index, decoder.conflicts.index(conflict)))
    if decoder is None:
        raise ValueError("expected a model or at least one observation")
    result = {"ports": decoder.ports, "weights": decoder.weights}
    tables = decoder.relations
    if tables:
        result["relations"] = tables
        result["rejected"] = rejected
        result["conflicts"] = [
            {"terms": c.terms, "witnesses": c.witnesses} for c in decoder.conflicts
        ]
    if live is not None:
        result["values"] = decoder.read(live)
    return result
