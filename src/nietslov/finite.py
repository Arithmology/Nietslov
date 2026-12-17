"""Finite transition relations and witnesses."""

from collections import deque


def _walk(starts, neighbors):
    """Breadth first. Each reachable state has one shortest predecessor chain."""
    seen = set(starts)
    queue = deque((s, 0) for s in dict.fromkeys(starts))
    while queue:
        state, distance = queue.popleft()
        yield state, distance
        for child in neighbors(state):
            if child not in seen:
                seen.add(child)
                queue.append((child, distance + 1))


def reachable(graph, starts, allowed=None):
    """Reachable states in an induced subgraph, with shortest distances."""
    domain = graph.keys() if isinstance(graph, dict) else range(len(graph))
    mask = None if allowed is None else set(allowed)
    starts = list(starts)
    if mask is not None and any(x not in domain for x in mask):
        raise ValueError("unknown state in restriction")
    if any(x not in domain or (mask is not None and x not in mask) for x in starts):
        raise ValueError("unknown or excluded start")

    def neighbors(x):
        for y in graph[x]:
            if y not in domain:
                raise ValueError("unknown successor")
            if mask is None or y in mask:
                yield y

    states = []
    distances = []
    for state, distance in _walk(starts, neighbors):
        states.append(state)
        distances.append(distance)
    return dict(states=states, distances=distances)


def cycles(successor):
    """All recurrent cycles of a finite function, once each in traversal order."""
    domain = successor.keys() if isinstance(successor, dict) else range(len(successor))
    seen = set()
    result = []
    for state in domain:
        path = {}
        while state not in seen:
            if state not in domain:
                raise ValueError("unknown successor")
            path[state] = len(path)
            seen.add(state)
            state = successor[state]
        if state in path:
            result.append(list(path)[path[state] :])
    return result


def distinguish(left, right):
    """Shortest separating input to two deterministic machines, or None."""

    def validate(machine):
        transitions = machine["next"]
        n = len(transitions)
        if not n or len(machine["out"]) != n:
            raise ValueError("expected one output per state")
        width = len(transitions[0])
        if any(len(row) != width for row in transitions):
            raise ValueError("inconsistent alphabet")

        def valid(x):
            return type(x) is int and 0 <= x < n

        if not valid(machine["start"]) or not all(
            valid(x) for row in transitions for x in row
        ):
            raise ValueError("unknown state")
        return width

    if validate(left) != validate(right):
        raise ValueError("different alphabets")
    start = left["start"], right["start"]
    parent = {}

    def neighbors(state):
        i, j = state
        for symbol, pair in enumerate(zip(left["next"][i], right["next"][j])):
            parent.setdefault(pair, (state, symbol))
            yield pair

    for state, _ in _walk([start], neighbors):
        i, j = state
        if left["out"][i] != right["out"][j]:
            word = []
            while state != start:
                state, symbol = parent[state]
                word.append(symbol)
            return word[::-1]
    return None


def supports(rows, lower, upper=None):
    """Enumerate supports of binary x with lower <= rows @ x <= upper.

    Coefficients and bounds are nonnegative integers. Omitting upper asks
    for equality. Branch on the unsatisfied row with fewest remaining terms.
    """
    if not rows:
        raise ValueError("expected at least one constraint")
    width = len(rows[0])
    upper = lower if upper is None else upper
    if len(lower) != len(rows) or len(upper) != len(rows):
        raise ValueError("expected one bound per constraint")
    if any(len(row) != width for row in rows):
        raise ValueError("inconsistent row widths")
    if any(type(x) is not int or x < 0 for row in (*rows, lower, upper) for x in row):
        raise ValueError("expected nonnegative integer coefficients and bounds")
    columns = [[(i, w) for i, w in enumerate(col) if w] for col in zip(*rows)]

    def walk(rest, need, room, chosen):
        active = [j for j in rest if all(room[i] >= w for i, w in columns[j])]
        best = None
        for i, k in enumerate(need):
            if k <= 0:
                continue
            row = rows[i]
            options = [j for j in active if row[j]]
            if room[i] < k or sum(row[j] for j in options) < k:
                return
            if best is None or len(options) < len(best):
                best = options
        if not active:
            yield sorted(chosen)
            return
        j = (best or active)[0]
        active.remove(j)
        after, left = list(need), list(room)
        for i, w in columns[j]:
            after[i] -= w
            left[i] -= w
        yield from walk(active, after, left, chosen + [j])
        yield from walk(active, need, room, chosen)

    return sorted(walk(range(width), lower, upper, []))
