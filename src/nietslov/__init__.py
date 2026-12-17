"""Discover and query representations of exact observations and finite relations."""

from .finite import cycles, distinguish, reachable, supports
from .grid import access, index, normalize
from .linear import _extend, _numbers, binary_span, factor, nullspace
from .relations import Conflict, Relations, join


__all__ = [
    "Conflict",
    "Decoder",
    "decode",
    "factor",
    "nullspace",
    "binary_span",
    "supports",
    "reachable",
    "cycles",
    "distinguish",
    "normalize",
    "index",
    "access",
    "join",
]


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
        ports = list(self.ports)
        _extend(self._rows, ports, values, len(self._rows))
        self.ports = tuple(ports)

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
        for position, port in enumerate(ports):
            if type(port) is not int or not 0 <= port < len(rows):
                raise ValueError("port outside the model")
            if any(value != (j == position) for j, value in enumerate(rows[port])):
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
    for position, sample in enumerate(observations):
        if decoder is None:
            decoder = Decoder(
                len(sample), relations=() if relations is None else relations
            )
        conflict = decoder.observe(sample)
        if conflict is not None:
            rejected.append((position, decoder.conflicts.index(conflict)))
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
