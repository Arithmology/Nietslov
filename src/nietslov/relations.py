"""Find a joint observation excluded by finite, possibly overlapping relations."""

from dataclasses import dataclass
from fractions import Fraction


@dataclass(frozen=True)
class Conflict:
    """An excluded conjunction and one completion per omitted term, in order."""

    terms: tuple[tuple[int, Fraction], ...]
    witnesses: tuple[tuple[tuple[int | str, Fraction], ...], ...]

    def matches(self, values):
        """Measure the derived joint observation on another complete reading."""
        return all(Fraction(values[i]) == value for i, value in self.terms)


class Relations:
    """Each table permits any one of its rows. All tables must agree."""

    def __init__(self, sites, tables):
        def normalize(row):
            for key in row:
                if isinstance(key, str):
                    continue  # A hidden variable shared by name across tables.
                if type(key) is not int or not 0 <= key < sites:
                    raise ValueError("expected a site index or a hidden variable name")
            return {k: Fraction(v) for k, v in row.items()}

        self._tables = tuple(tuple(map(normalize, table)) for table in tables)
        self._last = {key: i for i, table in enumerate(self._tables)
                      for row in table for key in row}
        self.conflicts = ()
        if self._complete({}) is None:
            raise ValueError("relations have no common completion")

    def _complete(self, known):
        """Find one compatible choice of rows without materializing the join."""
        stack = [iter((known,))]
        while stack:
            current = next(stack[-1], None)
            if current is None:
                stack.pop()
            elif len(stack) > len(self._tables):
                return current
            else:
                stack.append(self._extensions(current, len(stack) - 1))
        return None

    def _extensions(self, current, index):
        for row in self._tables[index]:
            if all(current.get(k, v) == v for k, v in row.items()):
                yield current | row
                # If this choice added no constraint on later tables, a
                # different choice here cannot rescue a failed suffix.
                if all(k in current or self._last[k] == index for k in row):
                    return

    def conflict(self, values):
        if not self._tables:
            return None
        for conflict in self.conflicts:
            if conflict.matches(values):
                return conflict

        core = dict(enumerate(values))
        if self._complete(core) is not None:
            return None

        # Removing more terms can only make completion easier. A witness for
        # a necessary term therefore remains valid as the core shrinks.
        witnesses = []
        for site in tuple(core):
            trial = core.copy()
            del trial[site]
            witness = self._complete(trial)
            if witness is None:
                core = trial
            else:
                witnesses.append(tuple(witness.items()))

        conflict = Conflict(tuple(core.items()), tuple(witnesses))
        self.conflicts += (conflict,)
        return conflict
