"""Research bindings for the Rust engine. Only convert Python and wire types here."""

from dataclasses import dataclass
from fractions import Fraction
import json

from . import _native

__all__ = [
    "Conflict",
    "Decoder",
    "certify",
    "compile_manifest",
    "manifest",
    "construct",
    "reduce",
    "questions",
    "verify",
    "lean_source",
    "decode",
    "closure",
    "sweep",
    "successor_sweep",
    "factor",
    "nullspace",
    "binary_span",
    "supports",
    "reachable",
    "cycles",
    "affine",
    "interactions",
    "renewal",
    "transfer",
    "blindspots",
    "spectrum",
    "necessity",
    "induce",
    "exclusion",
    "history",
    "distinguish",
    "normalize",
    "index",
    "access",
    "prepare",
    "join",
]


def _tables(tables):
    # JSON coerces object keys to strings. Reject lossy conversions before
    # a negative site or collision can masquerade as a hidden name.
    if tables is None:
        return None
    if isinstance(tables, (str, bytes, dict)):
        raise ValueError("expected an array of relation tables")
    result = [list(t) for t in tables]
    for table in result:
        for row in table:
            if not isinstance(row, dict) or any(
                not isinstance(k, str)
                and (type(k) is not int or k < 0 or str(k) in row)
                for k in row
            ):
                raise ValueError("invalid or duplicate site")
    return result


def _dump(value):
    return json.dumps(value, default=str, separators=(",", ":"), allow_nan=False)


def _call(op, **kwargs):
    # None is an argument the caller left out.
    given = {k: v for k, v in kwargs.items() if v is not None}
    return json.loads(_native.invoke(op, _dump(given)))


def _row(values):
    if isinstance(values, (str, bytes, dict)):
        raise ValueError("expected an array of numbers")
    return list(values)


def _weights(rows):
    return [None if row is None else list(map(Fraction, row)) for row in rows]


def sweep(factors, observations=(), *, objective="worst", column=None):
    """Choose a probe across independent finite response tables."""
    return _call(
        "sweep",
        factors=factors,
        observations=list(observations),
        objective=objective,
        column=column,
    )


def successor_sweep(sites, observations=(), *, probes=None, objective="worst"):
    """Count and distinguish possible successor reachability behaviors."""
    return _call(
        "successor_sweep",
        sites=sites,
        observations=list(observations),
        probes=probes,
        objective=objective,
    )


def closure(sites, observations=(), *, queries=(), budget=None):
    """Bound settled responses and ask for a distinguishing seed."""
    return _call(
        "closure",
        sites=sites,
        observations=list(observations),
        queries=list(queries),
        budget=budget,
    )


def certify(seeds, updates, target, *, budget=None):
    """Export a portable cyclic limit certificate."""
    return _call(
        "certify", seeds=list(seeds), updates=list(updates), target=target, budget=budget
    )


def questions(polynomials=None, *, budget=None, certificate=None, answers=None):
    """Discover reductions among zero tests or complete partial answers."""
    if polynomials is not None:
        polynomials = [_row(p) for p in polynomials]
    if answers is not None:
        answers = [_row(a) for a in answers]
    return _call("questions", **{k: v for k, v in locals().items() if v is not None})


def reduce(branches=None, through=None, depth=None, *, extra=None, budget=None,
           certificate=None, starts=None):
    """Discover reductions, or apply a certificate to a list of starts."""
    return _call("reduce", **{k: v for k, v in locals().items() if v is not None})


def construct(problem, *, budget=None, strategy=None):
    """Solve an explicit mathematical request or discover a power-sum family."""
    return _call("construct", **{k: v for k, v in locals().items() if v is not None})


def compile_manifest(manifest):
    """Check a declaration and inspect its coordinates without search."""
    return _call("compile_manifest", manifest=manifest)


def manifest(manifest, *, budget=None):
    """Compile and solve one formal mathematical declaration."""
    return _call("manifest", **{k: v for k, v in locals().items() if v is not None})


def verify(certificate, *, verifier="native", manifest=None, budget=None):
    """Check a proof, optionally binding it to a submitted declaration."""
    return _call("verify", **{k: v for k, v in locals().items() if v is not None})


def lean_source(certificate, *, manifest=None, budget=None):
    """Return a self-contained Lean proof file."""
    return _call("lean_source", **{k: v for k, v in locals().items() if v is not None})


def factor(rows, *, queries=(), modulus=None):
    """Factor a matrix using independent rows."""
    rows = list(map(_row, rows))
    queries = list(map(_row, queries))
    if modulus is not None:
        if type(modulus) is not int or any(
            type(x) is not int for row in (*rows, *queries) for x in row
        ):
            raise ValueError("modular arithmetic requires integers")
        return _native.modular(rows, queries, modulus)
    result = _call("factor", rows=rows, queries=queries)
    for k in ("weights", "queries"):
        result[k] = _weights(result[k])
    return result


def nullspace(rows):
    """Return a basis of the homogeneous system."""
    result = _call("nullspace", rows=list(map(_row, rows)))
    result["basis"] = _weights(result["basis"])
    return result


def binary_span(rows):
    """Return an echelon basis of packed bit vectors."""
    rows = list(rows)
    if any(type(x) is not int or x < 0 for x in rows):
        raise ValueError("expected nonnegative bit vectors")
    return _native.binary_span(rows)


def supports(rows, lower, upper=None):
    """Find all binary supports within inclusive bounds."""
    return _call("supports", rows=rows, lower=lower, upper=upper)


def reachable(graph, starts, allowed=None):
    """Return reachable vertices and shortest distances."""
    labels = None
    if isinstance(graph, dict):
        labels = list(graph)
        ids = {label: i for i, label in enumerate(labels)}
        graph = [[ids[t] for t in graph[label]] for label in labels]
        starts = [ids[t] for t in starts]
        if allowed is not None:
            allowed = [ids[t] for t in allowed]
    states, distances = _native.reachable(
        [list(row) for row in graph],
        list(starts),
        None if allowed is None else list(allowed),
    )
    if labels is not None:
        states = [labels[i] for i in states]
    return dict(states=states, distances=distances)


def cycles(successor):
    """Return each recurrent cycle in traversal order."""
    if isinstance(successor, dict):
        labels = list(successor)
        ids = {label: i for i, label in enumerate(labels)}
        found = _native.cycles([ids[successor[k]] for k in labels])
        return [[labels[i] for i in row] for row in found]
    return _native.cycles(list(successor))


def affine(seeds, updates, below, *, budget=None):
    """Discover the reachable machine for affine updates and strict comparisons."""
    return _call(
        "affine", seeds=list(seeds), updates=list(updates), below=list(below), budget=budget
    )


def spectrum(system, *, budget=None, answers=None):
    """Discover local values, shared points and possible zero tests."""
    return _call(
        "spectrum", system=[list(row) for row in system], budget=budget,
        answers=None if answers is None else [list(row) for row in answers],
    )


def necessity(system, *, budget=None, proof=None):
    """Discover what erasing each difference entails, or check a proof."""
    return _call(
        "necessity", system=[list(row) for row in system], budget=budget, proof=proof,
    )


def blindspots(systems, *, budget=None, audit=None):
    """Audit the original state measurements or replay a returned audit."""
    return _call(
        "blindspots", systems=[[list(row) for row in table] for table in systems],
        budget=budget, audit=audit,
    )


def transfer(systems, *, budget=None, link=None):
    """Discover shared measurements and action translations, or check a link."""
    return _call(
        "transfer", systems=[[list(row) for row in table] for table in systems],
        budget=budget, link=link,
    )


def renewal(readings, *, attempts=None, budget=None):
    """Discover reusable trials and challenge them from one continuous trace."""
    return _call(
        "renewal",
        readings=list(readings),
        attempts=None if attempts is None else list(attempts),
        budget=budget,
    )


def interactions(trials):
    """Infer predictive states and effects or request a distinguishing trial."""
    return _call("interactions", trials=list(trials))


def induce(readings, *, queries=None, budget=None, model=None):
    """Infer states and interactions or check a proposed assignment."""
    return _call(
        "induce",
        readings=list(readings),
        queries=None if queries is None else list(queries),
        budget=budget,
        model=model,
    )


def exclusion(seeds, updates, target=None, *, budget=None, proof=None):
    """Find excluded residue classes or check a specific target or proof."""
    return _call(
        "exclusion",
        seeds=list(seeds),
        updates=list(updates),
        target=target,
        budget=budget,
        proof=proof,
    )


def history(machine, words=()):
    """Find actions whose presence suffices to preserve future behavior."""
    return _call("history", machine=machine, words=list(words))


def distinguish(left, right):
    """Return a shortest separating word, if any."""
    return _call("distinguish", left=left, right=right)


def normalize(bounds, expr):
    """Lower an inequality and return its primitive polynomial."""
    result = _call("normalize", bounds=bounds, expr=expr)
    result["terms"] = tuple((tuple(p), c) for p, c in result["terms"])
    return result


def index(bounds, expr, order=None, budget=None, trace=False):
    """Build a counted decision graph."""
    result = _call(
        "index", bounds=bounds, expr=expr, order=order, budget=budget, trace=trace
    )
    result["trace"] = [
        (box, tuple(Fraction(v) if isinstance(v, str) else v for v in interval))
        for box, interval in result["trace"]
    ]
    return result


def prepare(graph):
    """Validate a serialized decision graph once for repeated access."""
    return _native.Graph(_dump(graph))


def access(graph, *, address=None, point=None):
    """Rank a point or retrieve the point at an address."""
    if (address is None) == (point is None):
        raise ValueError("supply exactly one address or point")
    if not isinstance(graph, _native.Graph):
        graph = prepare(graph)
    if address is not None and type(address) is not int:
        raise ValueError("expected an integer address")
    if point is not None and any(type(x) is not int for x in point):
        raise ValueError("expected one integer per coordinate")
    try:
        return graph.point(address) if point is None else graph.address(point)
    except OverflowError as exc:
        raise ValueError("address outside the relation") from exc


def _assignment(row):
    return {int(k) if k.isascii() and k.isdecimal() else k: Fraction(v) for k, v in row.items()}


def join(sites, tables):
    """Return the common completions of the supplied tables."""
    return list(map(_assignment, _call("join", sites=sites, tables=_tables(tables))))


def _laws(tables):
    return tuple(tuple(map(_assignment, t)) for t in tables)


def _conflict(data):
    terms = tuple((i, Fraction(x)) for i, x in data["terms"])
    witnesses = tuple(
        tuple((k, Fraction(x)) for k, x in row) for row in data["witnesses"]
    )
    return Conflict(terms, witnesses)


@dataclass(frozen=True)
class Conflict:
    terms: tuple
    witnesses: tuple

    def matches(self, values):
        return _call("matches", terms=self.terms, values=_row(values))


class Decoder:
    """A handle to a live Rust decoder."""

    def __init__(self, sites, *, relations=()):
        self._stream = _native.Stream(sites, _dump(_tables(relations)))
        self.conflicts = ()

    @classmethod
    def from_model(cls, model):
        decoder = cls.__new__(cls)
        decoder._stream = _native.Stream.resume(_dump(model))
        decoder.conflicts = ()
        return decoder

    @property
    def ports(self):
        return tuple(self._stream.ports())

    @property
    def weights(self):
        return tuple(map(tuple, _weights(json.loads(self._stream.model())["weights"])))

    @property
    def relations(self):
        return _laws(json.loads(self._stream.model()).get("relations", ()))

    def observe(self, values):
        i = self._stream.observe(_dump(_row(values)))
        if i is not None:
            if i == len(self.conflicts):
                self.conflicts += (_conflict(json.loads(self._stream.conflict(i))),)
            return self.conflicts[i]

    def read(self, live):
        return tuple(map(Fraction, self._stream.read(_dump(_row(live)))))


def decode(observations=(), live=None, model=None, relations=None):
    """Learn or resume a decoder."""
    result = _call(
        "decode",
        observations=list(map(_row, observations)),
        live=None if live is None else _row(live),
        model=model,
        relations=_tables(relations),
    )
    result["ports"] = tuple(result["ports"])
    result["weights"] = tuple(map(tuple, _weights(result["weights"])))
    if "values" in result:
        result["values"] = tuple(map(Fraction, result["values"]))
    if "relations" in result:
        result["relations"] = _laws(result["relations"])
        result["rejected"] = list(map(tuple, result["rejected"]))
        result["conflicts"] = [vars(_conflict(c)) for c in result["conflicts"]]
    return result
