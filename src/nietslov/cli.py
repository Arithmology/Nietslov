"""Human and JSON interfaces to the public API."""

import argparse
from inspect import signature
import json
import sys

from . import (
    access,
    binary_span,
    cycles,
    decode,
    distinguish,
    factor,
    index,
    join,
    normalize,
    nullspace,
    reachable,
    supports,
)
from .research import list_experiments, run_experiment

_SOLVERS = {
    f.__name__: f
    for f in (
        factor,
        binary_span,
        supports,
        reachable,
        cycles,
        distinguish,
        normalize,
        nullspace,
        index,
        join,
        access,
    )
}
_OPERATIONS = {
    "list": list_experiments,
    "run": run_experiment,
    "decode": decode,
    **_SOLVERS,
}


def main(argv=None):
    parser = argparse.ArgumentParser(prog="nietslov")
    commands = parser.add_subparsers(dest="operation", required=True)
    commands.add_parser("list", help="list bundled experiments and requirements")
    run = commands.add_parser("run", help="reproduce an experiment")
    run.add_argument("name")
    run.add_argument("--output", help="save the evidence to a new directory")
    learn = commands.add_parser("decode", help="learn a decoder from a JSON matrix")
    learn.add_argument(
        "observations",
        nargs="?",
        default="[]",
        help='rows of observations, e.g. "[[1,2],[2,4]]"',
    )
    learn.add_argument(
        "--model", help="JSON with ports and weights from an earlier run"
    )
    learn.add_argument(
        "--relations", help="JSON array of tables of allowed assignments"
    )
    learn.add_argument("--live", help="JSON array of new values in port order")
    for name, function in _SOLVERS.items():
        cmd = commands.add_parser(
            name,
            help=function.__doc__.splitlines()[0],
            description=f"{name}{signature(function)}\n\n{function.__doc__}",
            formatter_class=argparse.RawDescriptionHelpFormatter,
        )
        cmd.add_argument("inputs", help="JSON object of arguments, or - for stdin")
    commands.add_parser(
        "agent",
        help="read one JSON request from stdin and write one JSON response",
        description='Use {"operation":"list"}, {"operation":"run","name":"observations"} '
        'or {"operation":"decode","observations":[[1,2]],"live":[3]}.',
    )
    args = vars(parser.parse_args(argv))
    agent = args["operation"] == "agent"
    try:
        if agent:
            args = json.load(sys.stdin, parse_float=str)
            if not isinstance(args, dict):
                raise ValueError("expected a JSON object")
        elif args["operation"] == "decode":
            for key in ("observations", "live", "model", "relations"):
                if args[key] is not None:
                    args[key] = json.loads(args[key], parse_float=str)
        elif args["operation"] in _SOLVERS:
            raw = args.pop("inputs")
            inputs = json.loads(
                sys.stdin.read() if raw == "-" else raw, parse_float=str
            )
            if not isinstance(inputs, dict) or "operation" in inputs:
                raise ValueError("expected a JSON object of solver arguments")
            args.update(inputs)
        operation = args.pop("operation", None)
        if operation not in _OPERATIONS:
            raise ValueError("expected an operation from " + ", ".join(_OPERATIONS))
        result = _OPERATIONS[operation](**args)
    except (
        LookupError,
        ValueError,
        TypeError,
        ArithmeticError,
        OSError,
        RuntimeError,
    ) as exc:
        if agent:
            print(json.dumps({"ok": False, "error": str(exc)}))
        else:
            print(f"nietslov: {exc}", file=sys.stderr)
        return 1

    if agent:
        print(json.dumps({"ok": True, "result": result}, default=str))
    elif operation in _SOLVERS:
        print(json.dumps(result, default=str))
    elif operation == "list":
        for item in result:
            requirements = ", ".join(item["requires"]) or "base"
            print(f"{item['name']:<26} {item['title']} [{requirements}]")
    else:
        for name, value in result.items():
            print(f"{name.replace('_', ' ')}  {json.dumps(value, default=str)}")
    return 0
