"""When does the span of closed observations admit an impossible reading?"""

from itertools import product

from nietslov import Decoder, access, binary_span, cycles, index, join, reachable


def relation(successor):
    # A lit site requires its successor to be lit. Encode the violations as
    # nonnegative monomials on the binary cube and require their sum to vanish.
    expr = 0
    tables = []
    for i, j in enumerate(successor):
        expr = ["-", expr, ["*", f"x{i}", ["-", 1, f"x{j}"]]]
        tables.append(
            [
                {i: a, j: b}
                for a, b in product(range(2), repeat=2)
                if a <= b and (i != j or a == b)
            ]
        )
    return expr, tables


def run():
    n = 4
    cube = list(product(range(2), repeat=n))
    admitted = impossible = exact = constrained_exact = 0
    for successor in product(range(n), repeat=n):
        expected = {
            x for x in cube if all(not x[i] or x[j] for i, j in enumerate(successor))
        }
        transitions = [[j] for j in successor]
        plain = Decoder(n)
        expr, tables = relation(successor)
        constrained = Decoder(n, relations=tables)
        packed = []
        # Train only on the least closed reading containing each site.
        for seed in range(n):
            seen = reachable(transitions, [seed])["states"]
            x = tuple(int(i in seen) for i in range(n))
            plain.observe(x)
            if constrained.observe(x) is not None:
                raise RuntimeError(f"Rejected a closed reading for {successor}")
            packed.append(sum(1 << i for i in seen))

        predicted_rank = n - sum(len(c) - 1 for c in cycles(successor))
        if not len(binary_span(packed)) == len(plain.ports) == predicted_rank:
            raise RuntimeError(f"Inconsistent ranks for {successor}")
        predicted = {x for x in cube if plain.read(x[i] for i in plain.ports) == x}
        allowed = {x for x in cube if constrained.observe(x) is None}
        joined = {tuple(row[i] for i in range(n)) for row in join(n, tables)}
        graph = index([1] * n, expr)["graph"]
        addressed = {tuple(access(graph, address=i)) for i in range(graph["count"])}
        if not (
            len(addressed) == graph["count"]
            and addressed == joined == allowed == expected <= predicted
            and constrained.ports == plain.ports
        ):
            raise RuntimeError(f"Disagreement for {successor}")
        exact += predicted == expected
        constrained_exact += allowed == expected
        admitted += len(expected)
        impossible += len(predicted - expected)
    return dict(
        maps=n**n,
        readings=n**n * len(cube),
        admissible=admitted,
        linear_exact_maps=exact,
        linear_false_positives=impossible,
        constrained_exact_maps=constrained_exact,
    )
