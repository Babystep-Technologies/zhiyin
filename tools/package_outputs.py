"""Tests a packaged `zy` on every fixture (release dry run, Q23).

  python tools/package_outputs.py run <zy> <folder>     builds every fixture into <folder>
  python tools/package_outputs.py compare <one> <two>   exits 1 unless both hold the same files

The files must be the same byte for byte, and so must the exit codes, whatever the platform.
"""

from __future__ import annotations

import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

FIXTURES = Path(__file__).resolve().parent.parent / "tests" / "fixtures"


def run(zy: str, out: Path) -> int:
    program = str(Path(zy).resolve())

    def one(folder: Path) -> bool:
        source = next((folder / n for n in ("input.zy", "input.ir.json") if (folder / n).exists()), None)
        if source is None:
            return False
        target = out / folder.name
        target.mkdir(parents=True, exist_ok=True)
        done = subprocess.run([program, "build", str(source), "--out", str(target)], capture_output=True)
        (target / "exit").write_bytes(str(done.returncode).encode())
        return True

    with ThreadPoolExecutor() as pool:
        count = sum(pool.map(one, sorted(FIXTURES.iterdir())))
    print(f"built {count} fixtures with {program}")
    return 0 if count else 1


def compare(one: Path, two: Path) -> int:
    def files(root: Path) -> dict[str, bytes]:
        return {p.relative_to(root).as_posix(): p.read_bytes() for p in root.rglob("*") if p.is_file()}

    a, b = files(one), files(two)
    different = sorted(n for n in a.keys() | b.keys() if a.get(n) != b.get(n))
    for name in different[:20]:
        print(f"different: {name}")
    built = [int(v) for n, v in a.items() if n.endswith("/exit")]
    print(f"{len(a)} files of {len(built)} fixtures, {len(different)} different")
    # A program that does not run at all would fail every fixture alike.
    return 1 if different or not a or 0 not in built else 0


if __name__ == "__main__":
    if len(sys.argv) != 4 or sys.argv[1] not in ("run", "compare"):
        sys.exit(__doc__)
    if sys.argv[1] == "run":
        sys.exit(run(sys.argv[2], Path(sys.argv[3])))
    sys.exit(compare(Path(sys.argv[2]), Path(sys.argv[3])))
