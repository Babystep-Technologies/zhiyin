"""Writes THIRD-PARTY-LICENSES.txt: the licence texts of the libraries inside the `zy` program.

  python3 tools/licences.py           writes the file
  python3 tools/licences.py --check   exits 1 when the file is not up to date

MIT asks that its text travels with the program, so every package carries this file (Q20).
"""

from __future__ import annotations

import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FILE = ROOT / "THIRD-PARTY-LICENSES.txt"
MIT = """Permission is hereby granted, free of charge, to any person obtaining a copy of
this software and associated documentation files (the "Software"), to deal in
the Software without restriction, including without limitation the rights to
use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies
of the Software, and to permit persons to whom the Software is furnished to do
so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE."""
# Its package has no licence file; this is LICENSE.txt of https://github.com/sinshu/rustysynth.
WITHOUT_FILE = {
    "rustysynth": "MIT License\n\nMeltySynth:\nCopyright (C) 2021 Nobuaki Tanaka\n\n"
    "RustySynth:\nCopyright (C) 2022 Nobuaki Tanaka\n\n" + MIT,
}


def cargo(*args: str) -> str:
    return subprocess.run(["cargo", *args], cwd=ROOT, capture_output=True, text=True, check=True).stdout


def libraries() -> list[dict]:
    """The libraries linked into `zy` on any platform, without those that only run at build time."""
    tree = cargo("tree", "-p", "zhiyin", "-e", "normal,no-proc-macro", "--target", "all", "--prefix", "none", "-f", "{p}")
    linked = {tuple(line.split()[:2]) for line in tree.splitlines() if line.strip()}
    packages = json.loads(cargo("metadata", "--format-version", "1"))["packages"]
    found = [p for p in packages if p["source"] and (p["name"], "v" + p["version"]) in linked]
    return sorted(found, key=lambda p: (p["name"], p["version"]))


def text_of(package: dict) -> str:
    file = Path(package["manifest_path"]).parent / "LICENSE-MIT"
    if file.exists():
        return file.read_text(encoding="utf-8").strip()
    if package["name"] in WITHOUT_FILE:
        return WITHOUT_FILE[package["name"]]
    sys.exit(f"{package['name']} {package['version']} ({package['license']}) has no LICENSE-MIT; find its text and add it here")


def contents() -> str:
    parts = ["The `zy` program contains these libraries. Each is used under the MIT licence, printed below it."]
    for package in libraries():
        parts.append(f"{package['name']} {package['version']}\n{package['repository']}\n\n{text_of(package)}")
    parts.append(
        "The Rust standard library\nhttps://github.com/rust-lang/rust\n\n"
        "Copyright (c) The Rust Project Contributors\n\n" + MIT
    )
    return ("\n\n" + "-" * 80 + "\n\n").join(parts) + "\n"


def main() -> int:
    new = contents()
    if "--check" not in sys.argv[1:]:
        FILE.write_text(new, encoding="utf-8")
        return 0
    if FILE.exists() and FILE.read_text(encoding="utf-8") == new:
        return 0
    print("THIRD-PARTY-LICENSES.txt is out of date; run `python3 tools/licences.py`")
    return 1


if __name__ == "__main__":
    sys.exit(main())
