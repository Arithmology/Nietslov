"""Can successive rational readings replace one algebraic snapshot?"""

import json
from fractions import Fraction
from pathlib import Path

from ..continuation.number import Field
from nietslov import Decoder, decode

SOURCE = Path(__file__).resolve().parents[1] / "continuation"


def readings(network):
    field = Field(d=1, c=1, p=0)  # Rational arithmetic, unit drive.
    state = field.zero()
    while True:
        state = field.step(network["edges"], state)
        yield tuple(site[0] for site in state)


def reconstruct(decoder, values):
    return decoder.read(values[i] for i in decoder.ports)


def matches(decoder, network):
    # Equal dimension plus containment of every reference column proves equality.
    if len(decoder.ports) != len(network["ports"]):
        return False
    for column in zip(*network["decoder"], strict=True):
        values = tuple(map(Fraction, column))
        if reconstruct(decoder, values) != values:
            return False
    return True


def run():
    networks = json.loads((SOURCE / "networks.json").read_text())
    single = set()
    misses = [set() for _ in range(6)]
    for network in networks:
        stream = readings(network)
        model = None
        for step, missed in enumerate(misses, 1):
            values = next(stream)
            model = decode([values], model=model)
            if not matches(Decoder.from_model(model), network):
                missed.add(network["id"])
            if step == 4:
                control = Decoder(6)
                control.observe(values)
                if not matches(control, network):
                    single.add(network["id"])

        unseen = next(stream)
        live = [unseen[i] for i in model["ports"]]
        if decode(model=model, live=live)["values"] != unseen:
            raise RuntimeError(f"Seventh reading failed on network {network['id']}")

    total = len(networks)
    controls = json.loads((SOURCE / "controls.json").read_text())["degrees"]
    by_degree = {case["d"]: set(case["miss"]) for case in controls}
    if single != by_degree[1]:
        raise RuntimeError("Single snapshot disagrees with the rational control")
    for step, missed in enumerate(misses, 1):
        if missed != by_degree[step]:
            raise RuntimeError(f"Different networks recovered at degree {step}")

    return {
        "networks": total,
        "single_snapshot": total - len(single),
        "successive": [total - len(missed) for missed in misses],
        "seventh_reconstructed": total,
    }
