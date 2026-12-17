"""Exact coordinates from observations, with no numerical rank tolerance."""

from fractions import Fraction


def _numbers(values):
    if isinstance(values, (str, bytes, dict)):
        raise ValueError("expected an array of rational numbers")
    return tuple(map(Fraction, values))


def _extend(weights, ports, values, sites, modulus=None):
    """Adjoin a column. Query rows after sites can never become ports."""
    live = [values[p] for p in ports]
    residual = [
        x - sum(a * b for a, b in zip(row, live)) for x, row in zip(values, weights)
    ]
    if modulus:
        residual = [x % modulus for x in residual]
    pivot = next((i for i in range(sites) if residual[i]), None)
    if pivot is None:
        # A nonzero residual on a dependent column disproves membership
        # permanently, even when later columns reveal new ports.
        return [i for i in range(sites, len(weights)) if residual[i]]

    # This correction vanishes on all previous columns.
    old = weights[pivot]
    if modulus:
        inverse = pow(residual[pivot], -1, modulus)
        for i, row in enumerate(weights):
            k = residual[i] * inverse % modulus
            weights[i] = tuple((a - k * b) % modulus for a, b in zip(row, old)) + (k,)
    else:
        for i, row in enumerate(weights):
            k = residual[i] / residual[pivot]
            weights[i] = tuple(a - k * b for a, b in zip(row, old)) + (k,)
    ports.append(pivot)
    return ()


def factor(rows, *, queries=(), modulus=None):
    """Express rows and optional queries in the first independent input rows.

    By default use rational arithmetic. For modular arithmetic supply integer
    entries and a prime modulus. A non-invertible pivot is an error.
    """
    if modulus is not None and (type(modulus) is not int or modulus < 2):
        raise ValueError("expected a modulus of at least two")

    def normalize(row):
        if modulus is None:
            return _numbers(row)
        values = tuple(row)
        if any(type(x) is not int for x in values):
            raise ValueError("modular rows require integers")
        return values

    matrix = list(map(normalize, rows))
    sites = len(matrix)
    matrix.extend(map(normalize, queries))
    weights = [()] * len(matrix)
    ports = []
    outside = set()
    for column in zip(*matrix, strict=True):
        outside.update(_extend(weights, ports, column, sites, modulus))
    order = sorted(range(len(ports)), key=ports.__getitem__)
    coordinates = [
        None if i in outside else [row[j] for j in order]
        for i, row in enumerate(weights)
    ]
    return dict(
        ports=sorted(ports), weights=coordinates[:sites], queries=coordinates[sites:]
    )


def binary_span(rows):
    """Return a GF(2) echelon basis of packed bit vectors by leading bit."""
    pivots = {}
    for value in rows:
        if type(value) is not int or value < 0:
            raise ValueError("expected nonnegative integer bit vectors")
        while value:
            bit = value.bit_length() - 1
            if bit not in pivots:
                pivots[bit] = value
                break
            value ^= pivots[bit]
    return pivots


def nullspace(rows):
    """Return free columns and a basis for solutions of rows @ x = 0."""
    rows = list(rows)
    if not rows:
        raise ValueError("expected at least one equation")
    model = factor(zip(*rows, strict=True))
    pivots = model["ports"]
    free = []
    basis = []
    for i, coords in enumerate(model["weights"]):
        if i in pivots:
            continue
        vector = [Fraction(0)] * len(model["weights"])
        vector[i] = Fraction(1)
        for j, c in zip(pivots, coords):
            vector[j] = -c
        basis.append(vector)
        free.append(i)
    return dict(pivots=pivots, free=free, basis=basis)
