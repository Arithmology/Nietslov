"""Can identical streams require different joint observations?"""

from itertools import product

from nietslov import Decoder


def sensors(shared):
    # Two independent sensor laws. Only the identity of the source changes.
    left = [{"source": i, 1: int(i == 0)} for i in range(3)]
    name = "source" if shared else "second"
    right = [{name: i, 2: int(i == 2)} for i in range(3)]
    return left, right


def independent_choices(count):
    # The hidden bits occur in one table each. No later law reads them.
    left, right = sensors(True)
    middle = [[{f"bit{i}": value} for value in (0, 1)] for i in range(count)]
    decoder = Decoder(4, relations=[left, *middle, right])
    conflict = decoder.observe((1, 1, 1, 0))
    if conflict is None or conflict.terms != ((1, 1), (2, 1)):
        raise AssertionError("independent bits changed the conflict")
    return 2**count


def run():
    # Site 0 is constant. Site 3 is an unrelated reading.
    history = [(1, x, y, z) for x, y in [(0, 0), (0, 1), (1, 0)] for z in (0, 1)]
    unseen = [(1, 1, 1, z) for z in (0, 1)]
    results = {}
    for name, tables in [("linear", ()), ("shared", sensors(True)), ("separate", sensors(False))]:
        decoder = Decoder(4, relations=tables)
        for row in history:
            if decoder.observe(row) is not None:
                raise AssertionError("rejected a valid reading")
        before = decoder.ports
        rejected = [row for row in unseen if decoder.observe(row) is not None]
        if len(before) != 4 or decoder.ports != before:
            raise AssertionError("linear rank should already be full")
        if rejected != (unseen if name == "shared" else []):
            raise AssertionError("unexpected rejection")
        results[name] = dict(rank=len(before), rejected=len(rejected), joints=len(decoder.conflicts))
        if rejected:
            joint, = decoder.conflicts
            # Enumerate physical sources independently of the decoder.
            legal = {(1, int(i == 0), int(i == 2), z) for i, z in product(range(3), range(2))}
            for bits in product(range(2), repeat=3):
                row = (1, *bits)
                if joint.matches(row) == (row in legal):
                    raise AssertionError("joint disagrees with the source")
            results[name]["terms"] = [[i, int(value)] for i, value in joint.terms]
    results["independent_assignments"] = independent_choices(16)
    return results


if __name__ == "__main__":
    print(run())
