"""CLI: ``python -m velo_pyjsx build app.px``."""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

from .build import build_file, parse_payload, to_json, validate_view


def _parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        prog="python -m velo_pyjsx",
        description="Compile Python/PyJSX views into velo_ast View JSON.",
    )
    sub = parser.add_subparsers(dest="command", required=True)

    build = sub.add_parser("build", help="build one entry file into View JSON")
    build.add_argument("source", help="path to a .px or `# coding: jsx` .py file")
    build.add_argument(
        "--entry",
        default="App",
        help="module attribute to serialize (default: App)",
    )
    build.add_argument("--name", help="view name (default: source file stem)")
    build.add_argument(
        "-o",
        "--out",
        help="write JSON here instead of stdout",
    )
    build.add_argument(
        "--payload",
        action="append",
        default=[],
        metavar="KEY=VALUE",
        help="add static payload; VALUE is parsed as JSON when possible",
    )
    build.add_argument("--pretty", action="store_true", help="indent the JSON")
    build.add_argument(
        "--check",
        action="store_true",
        help="report signals, handlers, and portability warnings on stderr",
    )
    build.add_argument(
        "--strict",
        action="store_true",
        help="exit non-zero when --check reports a problem",
    )
    return parser


def main(argv: list[str] | None = None) -> int:
    args = _parser().parse_args(argv)
    if args.command != "build":
        return 2

    try:
        payload = parse_payload(args.payload)
        view = build_file(
            args.source,
            entry=args.entry,
            name=args.name,
            payload=payload,
        )
    except Exception as error:  # noqa: BLE001 - the CLI is the boundary
        print(f"velo_pyjsx: {type(error).__name__}: {error}", file=sys.stderr)
        return 1

    output = to_json(view, pretty=args.pretty)
    if args.out:
        destination = Path(args.out)
        destination.parent.mkdir(parents=True, exist_ok=True)
        destination.write_text(output + "\n", encoding="utf-8")
        if args.check:
            print(f"wrote {destination}", file=sys.stderr)
    else:
        print(output)

    problems = validate_view(view)
    if args.check:
        print(
            f"{view['name']}: {len(view['signals'])} signals, "
            f"{len(view['handlers'])} handlers, {len(view['payload'])} payload keys",
            file=sys.stderr,
        )
        for problem in dict.fromkeys(problems):
            print(f"  {problem}", file=sys.stderr)

    if args.strict and problems:
        return 2
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
