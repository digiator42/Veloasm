#!/usr/bin/env python3
"""Build app.px into a veloasm WASM bundle and serve it locally.

    python examples/pyjsx-tasks/run.py

Requires `velo-pyjsx` (pip install -e integrations/pyjsx), Rust, and trunk.
Use --no-serve to only produce dist/, --open to launch a browser.
"""

from __future__ import annotations

import argparse
import os
import subprocess
import sys
import webbrowser
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
OUT = ROOT / "target" / "veloasm-python" / "pyjsx-tasks"


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--python", default=sys.executable, help="interpreter with velo-pyjsx installed"
    )
    parser.add_argument("--port", type=int, default=8088, help="static server port")
    parser.add_argument(
        "--no-serve", action="store_true", help="build only, do not start a server"
    )
    parser.add_argument("--open", action="store_true", help="open the built app")
    args = parser.parse_args()

    cmd = [
        "cargo",
        "run",
        "--quiet",
        "--manifest-path",
        str(ROOT / "Cargo.toml"),
        "-p",
        "veloasm-cli",
        "--",
        "build",
        str(HERE / "app.px"),
        "--python",
        args.python,
        "--out",
        str(OUT),
    ]
    subprocess.run(cmd, cwd=ROOT, check=True)

    dist = OUT / "dist"
    if not (dist / "view.json").is_file() or not any(dist.glob("*_bg.wasm")):
        print("build finished but dist/ is missing view.json or the WASM bundle", file=sys.stderr)
        return 1

    url = f"http://127.0.0.1:{args.port}/index.html"
    print(f"veloasm bundle: {dist}")
    print(f"serving at: {url}")
    if args.open:
        webbrowser.open(url)
    if args.no_serve:
        return 0

    os.chdir(dist)
    subprocess.run([args.python, "-m", "http.server", str(args.port), "--bind", "127.0.0.1"])
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
