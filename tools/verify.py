"""./verify: every verification layer in one command.

Layers (see zhiyin-studio/loops/LOOP-DESIGN.md, section 6):
  1 build hygiene   cargo build, clippy -D warnings, fmt --check
  2 unit tests      cargo test (unit tests in each crate)
  3 snapshots       cargo test (tests/snapshots, via insta; never updated here)
  4 schema          MusicXML validates against the official XSD
  5 reader          music21 and mido read the outputs; they must equal expected.notes
  6 diagnostics     diagnostics.json equals expected.diagnostics
  7 render          Verovio renders every score (skipped with --no-render)
  8 playground      browser tests P1-P7 in headless Chromium via Playwright
                    (playground/tests; skipped with --no-render, like layer 7)
  9 determinism     building twice gives byte-identical outputs
 10 wasm            compile() built for WebAssembly, run in Node, gives byte-identical
                    outputs to `zy build` for every fixture with input.zy (Q7)

Usage:
  ./verify                 all layers
  ./verify --no-render     skip layers 7 and 8 (CI on branches)
  ./verify --fixture ID    only that fixture for layers 4-7 and 9
  ./verify --selftest      run the deliberately broken fixtures and require each to FAIL

Writes target/verify/report.md and target/verify/report.json. Exit code 0 means everything passed.
"""

from __future__ import annotations

import datetime as dt
import filecmp
import json
import os
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FIXTURES = ROOT / "tests" / "fixtures"
OUT = ROOT / "target" / "verify"
PY = ROOT / ".venv" / "bin" / "python"
ZY = ROOT / "target" / "debug" / "zy"
PLAYGROUND = ROOT / "playground"
# The contract's browser tests (section 6); each must run in layer 8.
REQUIRED_BROWSER_TESTS = [f"P{n}" for n in range(1, 22) if n != 6]  # P6 (Feedback) was removed in 0.2, F22
WASM = ROOT / "target" / "wasm32-unknown-unknown" / "release" / "zy_wasm.wasm"


def run(cmd: list[str], env: dict | None = None) -> tuple[bool, str]:
    proc = subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True, env={**os.environ, **(env or {})})
    return proc.returncode == 0, (proc.stdout + proc.stderr)


def tail(text: str, lines: int = 25) -> str:
    return "\n".join(text.strip().splitlines()[-lines:])


def ensure_environment() -> None:
    if not PY.exists():
        print("creating .venv for the checks (one time)...", flush=True)
        subprocess.run([sys.executable, "-m", "venv", str(ROOT / ".venv")], check=True)
        subprocess.run([str(PY), "-m", "pip", "install", "-q", "-r", str(ROOT / "tools" / "requirements.txt")], check=True)
    # The commit-msg hook protects approved expectations; make sure git uses it.
    current = subprocess.run(["git", "config", "core.hooksPath"], cwd=ROOT, capture_output=True, text=True).stdout.strip()
    if current != "tools/hooks":
        subprocess.run(["git", "config", "core.hooksPath", "tools/hooks"], cwd=ROOT, check=True)


def fixture_dirs(selftest: bool, only: str | None) -> list[Path]:
    dirs = sorted(p for p in FIXTURES.iterdir() if p.is_dir())
    dirs = [d for d in dirs if (d / ".selftest").exists() == selftest]
    if only:
        dirs = [d for d in dirs if d.name == only]
    return dirs


def input_of(d: Path) -> Path | None:
    for name in ("input.zy", "input.ir.json"):
        if (d / name).exists():
            return d / name
    return None


def check_fixture(d: Path, render: bool) -> list[dict]:
    results = []
    inp = input_of(d)
    if inp is None:
        return [{"layer": "fixture", "ok": False, "detail": "no input.zy or input.ir.json"}]
    if not (d / "expected.notes").exists() and not (d / "expected.diagnostics").exists():
        results.append({"layer": "fixture", "ok": False, "detail": "no expected.notes or expected.diagnostics: every fixture needs an approved expectation"})
    out_a, out_b = OUT / "fixtures" / d.name, OUT / "fixtures-again" / d.name
    for out in (out_a, out_b):
        shutil.rmtree(out, ignore_errors=True)
        proc = subprocess.run([str(ZY), "build", str(inp), "--out", str(out)], cwd=ROOT, capture_output=True, text=True)
        if proc.returncode == 2:
            return results + [{"layer": "build", "ok": False, "detail": tail(proc.stderr)}]
    # Layer 9: determinism.
    names = sorted(p.name for p in out_a.iterdir())
    same = names == sorted(p.name for p in out_b.iterdir()) and all(filecmp.cmp(out_a / n, out_b / n, shallow=False) for n in names)
    results.append({"layer": "9-determinism", "ok": same, "detail": "" if same else "two builds of the same input differ"})
    # Layers 4-7.
    cmd = [str(PY), str(ROOT / "tools" / "oracle.py"), str(d), str(out_a)] + (["--render"] if render else [])
    proc = subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True)
    try:
        results.extend(json.loads(proc.stdout))
    except json.JSONDecodeError:
        results.append({"layer": "oracle", "ok": False, "detail": tail(proc.stdout + proc.stderr)})
    # Layer 7b (contract 0.4, Revision 1, R4): `zy render` draws what the fixture says it should.
    if render and (d / "expected.render").exists():
        results.append(check_zy_render(d, inp))
    return results


def check_zy_render(d: Path, inp: Path) -> dict:
    """Runs `zy render` twice. `expected.render` is `nothing` (exit 1, no SVG) or `pages N`,
    `notes N`, `ties N` for the SVG: well-formed XML with that many note heads and ties, and two
    runs give identical files. A missing `verovio` program fails the check; it is never skipped."""
    import xml.etree.ElementTree as ET

    wanted = [l.split() for l in (d / "expected.render").read_text().splitlines() if l.strip() and not l.startswith("#")]
    spec = {w[0]: int(w[1]) if len(w) > 1 else 0 for w in wanted}
    outs = []
    for tag in ("a", "b"):
        out = OUT / "render" / tag / d.name
        shutil.rmtree(out, ignore_errors=True)
        env = {**os.environ, "PATH": str(Path.home() / ".local" / "bin") + os.pathsep + os.environ.get("PATH", "")}
        proc = subprocess.run([str(ZY), "render", str(inp), "--out", str(out)], cwd=ROOT, capture_output=True, text=True, env=env)
        outs.append((out, proc))
    layer = "7-zy-render"
    out, proc = outs[0]
    svgs = sorted(out.glob("score*.svg")) if out.exists() else []
    if "nothing" in spec:
        ok = proc.returncode == 1 and not svgs
        return {"layer": layer, "ok": ok, "detail": "" if ok else f"expected exit 1 and no SVG, got exit {proc.returncode} and {len(svgs)} file(s)"}
    if proc.returncode != 0:
        return {"layer": layer, "ok": False, "detail": f"zy render exited {proc.returncode}: {tail(proc.stderr)}"}
    notes = ties = 0
    for svg in svgs:
        try:
            root = ET.parse(svg).getroot()
        except ET.ParseError as e:
            return {"layer": layer, "ok": False, "detail": f"{svg.name} is not well-formed XML: {e}"}
        for el in root.iter():
            classes = el.get("class", "").split()
            notes += "note" in classes and el.tag.endswith("g")
            ties += "tie" in classes and el.tag.endswith("g")
    problems = []
    for key, got in (("pages", len(svgs)), ("notes", notes), ("ties", ties)):
        if key in spec and spec[key] != got:
            problems.append(f"expected {spec[key]} {key}, the SVG has {got}")
    other = sorted(p.name for p in outs[1][0].glob("score*.svg"))
    if other != [p.name for p in svgs] or any(not filecmp.cmp(a, outs[1][0] / a.name, shallow=False) for a in svgs):
        problems.append("two runs of zy render differ")
    return {"layer": layer, "ok": not problems, "detail": "; ".join(problems)}


def tampered_tie_checks() -> list[tuple[str, bool, str]]:
    """Self-test of layer 5 on tied notes (evaluator finding E01 of 0.4): the oracle must catch a
    score whose second tied piece is a different pitch, or prints a sign. Builds `021a` and
    changes its MusicXML on purpose."""
    fixture = FIXTURES / "021a-tie-in-bar"
    results = []
    for what, _unused in (
        ("different-pitch", None),
        ("printed-sign", None),
    ):
        out = OUT / "selftest-tie" / what
        shutil.rmtree(out, ignore_errors=True)
        subprocess.run([str(ZY), "build", str(fixture / "input.zy"), "--out", str(out)], cwd=ROOT, capture_output=True, text=True)
        xml = out / "score.musicxml"
        text = xml.read_text()
        if what == "different-pitch":
            # Only the second D (the piece that stops the tie) becomes an E.
            first = text.index("<step>D</step>")
            second = text.index("<step>D</step>", first + 1)
            text = text[:second] + "<step>E</step>" + text[second + len("<step>D</step>"):]
        else:
            stop = text.index('<tie type="stop"/>')
            at = text.index("<notations>", stop)
            text = text[:at] + "<accidental>sharp</accidental>" + text[at:]
        xml.write_text(text)
        proc = subprocess.run([str(PY), str(ROOT / "tools" / "oracle.py"), str(fixture), str(out)], cwd=ROOT, capture_output=True, text=True)
        try:
            layers = {r["layer"]: r for r in json.loads(proc.stdout)}
            caught = not layers["5-reader"]["ok"]
            detail = "caught by 5-reader" if caught else "NOT caught: layer 5 accepted a wrong tied piece"
        except (json.JSONDecodeError, KeyError):
            caught, detail = False, tail(proc.stdout + proc.stderr)
        results.append((what, caught, detail))
    return results


def main() -> int:
    args = sys.argv[1:]
    render = "--no-render" not in args
    selftest = "--selftest" in args
    only = args[args.index("--fixture") + 1] if "--fixture" in args else None
    ensure_environment()
    OUT.mkdir(parents=True, exist_ok=True)

    report: list[dict] = []

    def record(scope: str, layer: str, ok: bool, detail: str = "") -> None:
        report.append({"scope": scope, "layer": layer, "ok": ok, "detail": detail})
        mark = "PASS" if ok else "FAIL"
        print(f"  {mark}  {scope:<28} {layer}", flush=True)
        if not ok and detail:
            print("        " + detail.replace("\n", "\n        "), flush=True)

    print("Zhiyin verify", flush=True)
    if not selftest:
        ok, out = run(["cargo", "build", "--workspace", "--all-targets"])
        record("workspace", "1-build", ok, "" if ok else tail(out))
        if not ok:
            return finish(report)
        ok, out = run(["cargo", "clippy", "--workspace", "--all-targets", "--", "-D", "warnings"])
        record("workspace", "1-clippy", ok, "" if ok else tail(out))
        ok, out = run(["cargo", "fmt", "--all", "--check"])
        record("workspace", "1-fmt", ok, "" if ok else tail(out))
        ok, out = run(["cargo", "test", "--workspace"], env={"INSTA_UPDATE": "no", "CI": "true"})
        record("workspace", "2/3-tests-and-snapshots", ok, "" if ok else tail(out, 40))
    else:
        ok, out = run(["cargo", "build", "--workspace"])
        if not ok:
            record("workspace", "1-build", ok, tail(out))
            return finish(report)

    dirs = fixture_dirs(selftest, only)
    if not dirs:
        record("fixtures", "fixture", False, "no fixtures found")
    wasm_built = False
    if not selftest:
        ok, out = run(["cargo", "build", "-p", "zy-wasm", "--target", "wasm32-unknown-unknown", "--release"])
        record("workspace", "10-wasm-build", ok, "" if ok else tail(out))
        wasm_built = ok
    for d in dirs:
        results = check_fixture(d, render)
        if selftest:
            # A self-test fixture is wrong on purpose: the check passes only if verify catches it.
            caught = [r for r in results if not r["ok"]]
            record(d.name, "selftest-must-fail", bool(caught), "caught by: " + ", ".join(r["layer"] for r in caught) if caught else "NOT caught: the harness missed a deliberate error")
        else:
            for r in results:
                record(d.name, r["layer"], r["ok"], r.get("detail", "") if not r["ok"] else "")
    if selftest and not only:
        for what, ok, detail in tampered_tie_checks():
            record("oracle-tied-piece", f"selftest-{what}", ok, detail)
    # Layer 10: needs the `zy build` outputs the fixture loop just wrote.
    if wasm_built:
        cmd = ["node", str(ROOT / "tools" / "wasm_check.mjs"), str(WASM), str(FIXTURES), str(OUT / "fixtures")] + ([only] if only else [])
        try:
            proc = subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True)
            checks = json.loads(proc.stdout)
        except FileNotFoundError:
            checks = [{"fixture": "wasm", "ok": False, "detail": "node is not installed"}]
        except json.JSONDecodeError:
            checks = [{"fixture": "wasm", "ok": False, "detail": tail(proc.stdout + proc.stderr)}]
        for r in checks:
            record(r["fixture"], "10-wasm", r["ok"], r.get("detail", ""))
    # Layer 8: the playground in a real browser. Needs the wasm build (layer 10).
    if wasm_built and render and not only:
        for r in playground_checks():
            record(r["scope"], "8-playground", r["ok"], r["detail"])
    return finish(report)


def playground_checks() -> list[dict]:
    """Runs playground/tests with Playwright; one check per test (P1, P2, ...)."""
    def fail(detail: str) -> list[dict]:
        return [{"scope": "playground", "ok": False, "detail": detail}]

    if not (PLAYGROUND / "node_modules").exists():
        try:
            proc = subprocess.run(["npm", "ci", "--no-audit", "--no-fund"], cwd=PLAYGROUND, capture_output=True, text=True)
        except FileNotFoundError:
            return fail("npm is not installed")
        if proc.returncode != 0:
            return fail(tail(proc.stdout + proc.stderr))
    try:
        proc = subprocess.run(["npx", "playwright", "test", "--reporter=json"], cwd=PLAYGROUND, capture_output=True, text=True)
    except FileNotFoundError:
        return fail("npx is not installed")
    try:
        data = json.loads(proc.stdout)
    except json.JSONDecodeError:
        return fail(tail(proc.stdout + proc.stderr))

    checks: list[dict] = []

    def walk(suite: dict) -> None:
        for spec in suite.get("specs", []):
            errors = [
                e.get("message", "")
                for t in spec.get("tests", [])
                for res in t.get("results", [])
                for e in res.get("errors", [])
            ]
            checks.append({"scope": spec["title"].split(":")[0], "ok": bool(spec.get("ok")), "detail": tail("\n".join(errors)) if not spec.get("ok") else ""})
        for child in suite.get("suites", []):
            walk(child)

    for suite in data.get("suites", []):
        walk(suite)
    # Every approved browser test must run; a missing one fails (Q10, E03).
    found = {c["scope"] for c in checks}
    for name in REQUIRED_BROWSER_TESTS:
        if name not in found:
            checks.append({"scope": name, "ok": False, "detail": f"approved browser test {name} did not run"})
    for e in data.get("errors", []):
        checks.append({"scope": "playground", "ok": False, "detail": tail(e.get("message", ""))})
    return checks or fail("Playwright found no tests:\n" + tail(proc.stdout + proc.stderr))


def finish(report: list[dict]) -> int:
    failed = [r for r in report if not r["ok"]]
    stamp = dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%d %H:%M UTC")
    commit = subprocess.run(["git", "rev-parse", "--short", "HEAD"], cwd=ROOT, capture_output=True, text=True).stdout.strip() or "uncommitted"
    lines = [f"# Verify report", "", f"{stamp}, commit {commit}: **{'PASS' if not failed else 'FAIL'}**, {len(report) - len(failed)} of {len(report)} checks passed.", "", "| Scope | Layer | Result |", "| --- | --- | --- |"]
    lines += [f"| {r['scope']} | {r['layer']} | {'pass' if r['ok'] else 'FAIL'} |" for r in report]
    if failed:
        lines += ["", "## Failures", ""]
        for r in failed:
            lines += [f"### {r['scope']}: {r['layer']}", "", "```", r["detail"] or "(no detail)", "```", ""]
    (OUT / "report.md").write_text("\n".join(lines) + "\n")
    (OUT / "report.json").write_text(json.dumps({"time": stamp, "commit": commit, "passed": not failed, "checks": report}, indent=2))
    print(f"\n{'PASS' if not failed else 'FAIL'}: {len(report) - len(failed)}/{len(report)} checks. Report: target/verify/report.md", flush=True)
    return 0 if not failed else 1


if __name__ == "__main__":
    sys.exit(main())
