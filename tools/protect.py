"""Protection against weakening the checks (LOOP-DESIGN section 7).

Changing or deleting an approved expectation, a snapshot, a version contract,
or the verification tools themselves needs Marshall's approval, written in the
commit message as a line `approved-by: Marshall`. Adding new files is allowed.
In features.json, agents may change only `passes` and `evidence`.

  python3 tools/protect.py commit-msg <message-file>   (git commit-msg hook: checks staged changes)
  python3 tools/protect.py range <base> <head>         (CI: checks every commit in base..head)

Exit code 1 lists every protected change that lacks approval.
"""

from __future__ import annotations

import fnmatch
import json
import subprocess
import sys

APPROVAL = "approved-by: Marshall"
PROTECTED = [
    "tests/fixtures/*/expected.*",
    "tests/fixtures/*/input.zy",
    "tests/fixtures/*/.selftest",
    "crates/*/tests/*",
    "playground/tests/*",
    "playground/playwright.config.mjs",
    "tests/snapshots/*",
    "tests/schema/*",
    "loops/*/CONTRACT.md",
    "tools/*",
    "verify",
    ".github/workflows/*",
]
AGENT_FIELDS = {"passes", "evidence"}


def git(*args: str) -> str:
    return subprocess.run(["git", *args], capture_output=True, text=True, check=True).stdout


def protected(path: str) -> bool:
    return any(fnmatch.fnmatch(path, pat) for pat in PROTECTED)


def features_change_ok(old: str, new: str) -> bool:
    """True if only `passes` and `evidence` changed in loops/*/features.json."""
    try:
        a, b = json.loads(old), json.loads(new)
    except json.JSONDecodeError:
        return False

    def strip(doc: dict) -> dict:
        doc = dict(doc)
        doc["features"] = [{k: v for k, v in f.items() if k not in AGENT_FIELDS} for f in doc.get("features", [])]
        return doc

    return strip(a) == strip(b)


def violations(changes: list[tuple[str, str]], old_of, new_of) -> list[str]:
    found = []
    for status, path in changes:
        if status.startswith("A"):
            # New files are allowed, except a .selftest marker: it would quietly
            # drop an approved fixture from the normal run (Q10, E17).
            if fnmatch.fnmatch(path, "tests/fixtures/*/.selftest"):
                found.append(f"{path}: added (moves a fixture out of the normal run)")
            continue
        if fnmatch.fnmatch(path, "loops/*/features.json"):
            if status.startswith("D") or not features_change_ok(old_of(path), new_of(path)):
                found.append(f"{path}: changed fields other than passes/evidence")
        elif protected(path):
            verb = "deleted" if status.startswith("D") else "changed"
            found.append(f"{path}: {verb}")
    return found


def parse_name_status(text: str) -> list[tuple[str, str]]:
    out = []
    for line in text.splitlines():
        parts = line.split("\t")
        if parts[0].startswith("R"):
            out.append(("D", parts[1]))  # a rename removes the old path
            out.append(("A", parts[2]))
        elif len(parts) >= 2:
            out.append((parts[0], parts[1]))
    return out


def check_staged(message_file: str) -> int:
    message = open(message_file).read()
    if APPROVAL in message:
        return 0
    changes = parse_name_status(git("diff", "--cached", "--name-status"))
    found = violations(changes, lambda p: git("show", f"HEAD:{p}"), lambda p: git("show", f":{p}"))
    return report(found, "this commit")


def check_range(base: str, head: str) -> int:
    commits = git("rev-list", "--reverse", f"{base}..{head}").split()
    all_found = []
    for c in commits:
        message = git("log", "-1", "--format=%B", c)
        if APPROVAL in message:
            continue
        changes = parse_name_status(git("diff", "--name-status", f"{c}^", c))
        found = violations(changes, lambda p, c=c: git("show", f"{c}^:{p}"), lambda p, c=c: git("show", f"{c}:{p}"))
        all_found += [f"{c[:8]} {f}" for f in found]
    return report(all_found, f"{base[:8]}..{head[:8]}")


def report(found: list[str], scope: str) -> int:
    if not found:
        return 0
    print(f"Protected changes in {scope} need Marshall's approval ('{APPROVAL}' in the commit message):", file=sys.stderr)
    for f in found:
        print(f"  - {f}", file=sys.stderr)
    print("Agents: stop, write the reason to loops/<version>/QUESTIONS.md, and ask Marshall. Never use --no-verify.", file=sys.stderr)
    return 1


if __name__ == "__main__":
    if len(sys.argv) >= 3 and sys.argv[1] == "commit-msg":
        sys.exit(check_staged(sys.argv[2]))
    if len(sys.argv) >= 4 and sys.argv[1] == "range":
        sys.exit(check_range(sys.argv[2], sys.argv[3]))
    print(__doc__, file=sys.stderr)
    sys.exit(2)
