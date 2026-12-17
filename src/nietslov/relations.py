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
            if not isinstance(row, dict):
                raise ValueError("expected a dictionary of assignments")
            result = {}
            for key, value in row.items():
                # JSON object keys arrive as strings.
                if isinstance(key, str) and key.isdecimal():
                    key = int(key)
                if type(key) is int:
                    if not 0 <= key < sites:
                        raise ValueError("site outside the observation")
                elif not isinstance(key, str):
                    raise ValueError("expected a site index or a hidden variable name")
                if key in result:
                    raise ValueError("duplicate assignment")
                result[key] = Fraction(value)
            return result

        if isinstance(tables, (str, bytes, dict)):
            raise ValueError("expected an array of relation tables")
        self._tables = tuple(tuple(map(normalize, table)) for table in tables)
        self._last = {key: i for i, table in enumerate(self._tables)
                      for row in table for key in row}
        self.conflicts = ()
        if self._complete({}) is None:
            raise ValueError("relations have no common completion")

    @property
    def tables(self):
        return tuple(tuple(row.copy() for row in table) for table in self._tables)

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
