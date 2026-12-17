"""Index a bounded integer relation by eliminating one bit at a time."""

from collections import Counter
from fractions import Fraction as Q
from math import comb, gcd, lcm


def _interval(t, box, tighten=False):
    if not isinstance(t, list):
        if isinstance(t, str) and t.startswith("x"):
            return box[t]
        c = t if type(t) is int else Q(t)
        return c, c
    op, a, b = t
    x, y = _interval(a, box, tighten)
    u, v = _interval(b, box, tighten)
    if op == "+":
        return x + u, y + v
    if op == "-":
        return x - v, y - u
    if op == "*":
        points = x * u, x * v, y * u, y * v
        return (0 if tighten and a == b and x <= 0 <= y else min(points)), max(points)
    raise ValueError("expected +, - or *")


def _lower(expr, bounds):
    # Square a reciprocal square root only after proving positivity.
    if (
        isinstance(expr, list)
        and expr[:1] == ["-"]
        and isinstance(expr[1], list)
        and expr[1][0] == "/"
    ):
        (_, f, rad), t = expr[1:]
        if rad[0] != "sqrt" or len(rad) != 2 or Q(f) <= 0 or Q(t) <= 0:
            raise ValueError("expected a positive numerator and threshold")
        box = {f"x{i}": (0, b) for i, b in enumerate(bounds)}
        if _interval(rad[1], box, True)[0] <= 0:
            raise ValueError("could not establish a positive radicand")
        return ["-", ["*", f, f], ["*", ["*", t, t], rad[1]]]
    return expr


def normalize(bounds, expr):
    """Lower expr >= 0 and return its primitive polynomial as exponent/coefficient pairs."""
    if any(type(b) is not int or b < 0 for b in bounds):
        raise ValueError("expected nonnegative integer bounds")
    t = _lower(expr, bounds)
    return dict(expression=t, terms=_primitive(_polynomial(t, len(bounds))))


def _primitive(poly):
    # Drop positive common factors, which do not affect a sign decision.
    d = lcm(*(Q(c).denominator for c in poly.values()))
    v = [(m, int(c * d)) for m, c in poly.items() if c]
    g = gcd(*(c for m, c in v)) or 1
    return tuple(sorted((m, c // g) for m, c in v))


def _polynomial(t, n):
    if isinstance(t, list):
        op, a, b = t
        A = _polynomial(a, n)
        B = _polynomial(b, n)
        if op == "*":
            out = Counter()
            for u, i in A.items():
                for v, j in B.items():
                    out[tuple(a + b for a, b in zip(u, v))] += i * j
            return out
        if op not in ["+", "-"]:
            raise ValueError("expected +, - or *")
        for v, j in B.items():
            A[v] += j if op == "+" else -j
        return A
    if str(t).startswith("x"):
        j = int(t[1:])
        if not 0 <= j < n or t != f"x{j}":
            raise ValueError("unknown variable")
        return Counter({tuple(int(i == j) for i in range(n)): Q(1)})
    return Counter({(0,) * n: Q(t)})


def _translate(poly, j, h, fixed):
    # Substitute x_j = h + u_j. When u_j has no bits left it is identically zero.
    if not h and not fixed:
        return poly
    out = Counter()
    for m, c in poly:
        for i in range(1 if fixed else m[j] + 1):
            out[m[:j] + (i,) + m[j + 1 :]] += c * comb(m[j], i) * h ** (m[j] - i)
    return _primitive(out)


class _Limit(Exception):
    pass


def index(bounds, expr, order=None, budget=None, trace=False):
    """Build a reduced decision diagram. An exhausted budget yields no graph.

    A state is the remaining box and the primitive residual polynomial.
    Equal states have exactly the same completions. A skipped bit doubles
    the number of addresses represented by a child. The budget limits when
    a new expansion can start, based on the number of completed states.
    """
    bounds = tuple(bounds)
    n = len(bounds)
    normalized = normalize(bounds, expr)
    t = normalized["expression"]
    poly = normalized["terms"]
    levels = [(j, 1 << k) for j, b in enumerate(bounds) for k in range(b.bit_length())]
    if order is None:
        order = sorted(levels, key=lambda t: (-t[1], t[0]))
    else:
        order = list(map(tuple, order))
        if sorted(order) != levels or any(type(i) is not int for p in order for i in p):
            raise ValueError("expected each coordinate bit exactly once")
    if budget is not None and (type(budget) is not int or budget < 0):
        raise ValueError("expected a nonnegative state budget")
    for j, b in enumerate(bounds):
        if not b:
            poly = _translate(poly, j, 0, True)
    N = len(order)
    bits = [(1 << b.bit_length()) - 1 for b in bounds]
    one = (((0,) * n, 1),)
    nodes = [(N, 0, 0, 0), (N, 1, 1, 1)]
    unique = {}
    seen = {}
    log = []
    stats = Counter()

    def ways(node, depth):
        return nodes[node][3] << (nodes[node][0] - depth)

    def visit(level, lo, mask, cap, p):
        key = level, cap, p
        if key in seen:
            stats["reused"] += 1
            return seen[key]
        if budget is not None and len(seen) >= budget:
            raise _Limit()
        if not p or (len(p) == 1 and not any(p[0][0])):
            sign = int(not p or p[0][1] >= 0)
        else:
            box = {f"x{i}": [x, x + c] for i, (x, c) in enumerate(zip(lo, cap))}
            a, b = _interval(t, box)
            if trace:
                log.append((box, (a, b)))
            sign = 1 if a >= 0 else (0 if b < 0 else -1)
            stats[["mixed", "negative", "nonnegative"][sign + 1]] += 1
        if sign == 0 or (sign == 1 and cap == mask):
            idx = sign
        else:
            if level >= N:
                raise ArithmeticError("undecided point")
            j, h = order[level]
            rest = mask[:j] + (mask[j] - h,) + mask[j + 1 :]
            child = []
            for add in [0, h]:
                if add > cap[j]:
                    child.append(0)
                    continue
                cc = cap[:j] + (min(cap[j] - add, rest[j]),) + cap[j + 1 :]
                start = lo[:j] + (lo[j] + add,) + lo[j + 1 :]
                q = one if sign == 1 else _translate(p, j, add, cc[j] == 0)
                child.append(visit(level + 1, start, rest, cc, q))
            a, b = child
            if a == b:
                idx = a
            else:
                edge = level, a, b
                if edge not in unique:
                    unique[edge] = len(nodes)
                    nodes.append((*edge, ways(a, level + 1) + ways(b, level + 1)))
                idx = unique[edge]
        seen[key] = idx
        return idx

    out = None
    try:
        root = visit(0, (0,) * n, tuple(bits), bounds, poly)
        out = dict(
            dimensions=n, order=order, root=root, nodes=nodes, count=ways(root, 0)
        )
    except _Limit:
        pass
    stats = dict(
        stats, states=len(seen), branches=len(nodes) - 2, finished=out is not None
    )
    return dict(graph=out, stats=stats, trace=log)


def access(graph, *, address=None, point=None):
    """Unrank an address or rank a point. Nonmembers have no address."""
    if (address is None) == (point is None):
        raise ValueError("supply exactly one address or point")
    if address is not None and (
        type(address) is not int or not 0 <= address < graph["count"]
    ):
        raise ValueError("address outside the relation")
    if point is not None and (
        len(point) != graph["dimensions"] or not all(type(v) is int for v in point)
    ):
        raise ValueError("expected one integer per coordinate")
    order = graph["order"]
    nodes = graph["nodes"]
    id_ = graph["root"]
    out = [0] * graph["dimensions"]
    rank = 0
    for level, (j, h) in enumerate(order):
        d, left, right, _ = nodes[id_]
        if d < level or d > len(order):
            raise ValueError("inconsistent decision graph")
        if level < d:
            left = right = id_
        split = nodes[left][3] << (nodes[left][0] - level - 1)
        high = address >= rank + split if point is None else bool(point[j] & h)
        if high:
            out[j] += h
            rank += split
        id_ = right if high else left
    if point is None:
        if id_ != 1 or rank != address:
            raise ValueError("inconsistent decision graph")
        return out
    return rank if id_ == 1 and list(point) == out else None
