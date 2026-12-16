#!/usr/bin/env python3
"""Build the example views, validate them with Rust, and write a preview."""

from __future__ import annotations

import argparse
import subprocess
import sys
import webbrowser
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
BUILD = HERE / "build"
CSS = (HERE / "app.css").read_text(encoding="utf-8")


def run(
    command: list[str], *, cwd: Path, capture: bool = False, quiet: bool = False
) -> str:
    printable = " ".join(f'"{part}"' if " " in part else part for part in command)
    if not quiet:
        print(f"$ {printable}", flush=True)
    result = subprocess.run(
        command,
        cwd=cwd,
        check=True,
        capture_output=capture,
        text=True,
    )
    return result.stdout if capture else ""


def build_view(python: str, stem: str) -> Path:
    source = HERE / f"{stem}.px"
    output = BUILD / f"{stem}.view.json"
    run(
        [
            python,
            "-m",
            "velo_pyjsx",
            "build",
            str(source),
            "--pretty",
            "--check",
            "-o",
            str(output),
        ],
        cwd=ROOT,
    )
    return output


def render_html(view: Path) -> str:
    return run(
        [
            "cargo",
            "run",
            "-q",
            "-p",
            "velo_ast",
            "--features",
            "serde",
            "--example",
            "pyjsx_check",
            "--",
            str(view),
            "--html",
        ],
        cwd=ROOT,
        capture=True,
    )


def write_preview(stem: str, markup: str) -> Path:
    path = BUILD / f"{stem}.html"
    page = f"""<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>velo-pyjsx · {stem}</title>
  <style>{CSS}</style>
</head>
<body>
{markup}
  <p class="note">Static server render of <code>{stem}.view.json</code>.
  Mount the same JSON with Veloasm to get live signals and events.</p>
</body>
</html>
"""
    path.write_text(page, encoding="utf-8")
    return path


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--python",
        default=sys.executable,
        help="interpreter that has velo-pyjsx installed",
    )
    parser.add_argument(
        "--no-cargo",
        action="store_true",
        help="only build JSON; skip Rust validation and preview",
    )
    parser.add_argument(
        "--open",
        action="store_true",
        help="open the generated app preview in a browser",
    )
    args = parser.parse_args()

    BUILD.mkdir(parents=True, exist_ok=True)
    try:
        run(
            [args.python, "-m", "velo_pyjsx", "--help"],
            cwd=ROOT,
            capture=True,
            quiet=True,
        )
    except subprocess.CalledProcessError:
        print(
            "velo-pyjsx is not installed for this interpreter.\n"
            f"Install it with: {args.python} -m pip install -e integrations/pyjsx",
            file=sys.stderr,
        )
        return 1
    except FileNotFoundError:
        print(f"cannot run Python interpreter: {args.python}", file=sys.stderr)
        return 1

    try:
        app_view = None
        for stem in ("hello", "app"):
            view = build_view(args.python, stem)
            if stem == "app":
                app_view = view
            if not args.no_cargo:
                preview = write_preview(stem, render_html(view))
                print(f"preview: {preview}", flush=True)

        if not args.no_cargo and args.open and app_view is not None:
            webbrowser.open((BUILD / "app.html").resolve().as_uri())
    except subprocess.CalledProcessError as error:
        if error.stdout:
            print(error.stdout, file=sys.stderr)
        if error.stderr:
            print(error.stderr, file=sys.stderr)
        print(f"command failed with exit code {error.returncode}", file=sys.stderr)
        return error.returncode or 1
    except FileNotFoundError as error:
        print(
            f"cannot run {error.filename}; install Rust or pass --no-cargo",
            file=sys.stderr,
        )
        return 1

    return 0


if __name__ == "__main__":
    raise SystemExit(main())
