#!/usr/bin/env python3
"""Fetches the SoundFont the sound is made from (contract 0.5, Revision 1, D15).

GeneralUser GS 2.0.3 by S. Christian Collins, pinned to one commit of the author's repository and
checked by SHA-256; a file that does not match is refused. It goes in ~/.cache/zhiyin/, where
`zy play` and `./verify` look for it. Run it with no arguments; it does nothing if the file is there.
"""
import hashlib
import os
import sys
import urllib.request
from pathlib import Path

NAME = "GeneralUser-GS.sf2"
SHA256 = "9575028c7a1f589f5770fccc8cff2734566af40cd26ed836944e9a5152688cfe"
SIZE = 32_319_396
URL = f"https://raw.githubusercontent.com/mrbumpy409/GeneralUser-GS/97049183643d5fc5a9322a69c5b09efb667c6c3a/{NAME}"


def cache_path() -> Path:
    base = os.environ.get("XDG_CACHE_HOME") or str(Path.home() / ".cache")
    return Path(base) / "zhiyin" / NAME


def sha256(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def fetch() -> Path:
    """Returns the path of the verified SoundFont, downloading it first if needed."""
    path = cache_path()
    if path.exists() and path.stat().st_size == SIZE and sha256(path) == SHA256:
        return path
    path.parent.mkdir(parents=True, exist_ok=True)
    tmp = path.with_suffix(".part")
    print(f"downloading {NAME} ({SIZE // 1_000_000} MB) to {path}", file=sys.stderr)
    with urllib.request.urlopen(URL, timeout=120) as response, tmp.open("wb") as out:
        while chunk := response.read(1 << 20):
            out.write(chunk)
    if sha256(tmp) != SHA256:
        tmp.unlink(missing_ok=True)
        raise SystemExit(f"the downloaded {NAME} does not match its SHA-256; refusing it")
    tmp.replace(path)
    return path


if __name__ == "__main__":
    print(fetch())
