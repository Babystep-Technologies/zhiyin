"""./verify: every verification layer in one command.

Layers (see zhiyin-studio/loops/LOOP-DESIGN.md, section 6):
  1 build hygiene   cargo build, clippy -D warnings, fmt --check
  2 unit tests      cargo test (unit tests in each crate)
  3 snapshots       cargo test (tests/snapshots, via insta; never updated here)
  4 schema          MusicXML validates against the official XSD
  5 reader          music21 and mido read the outputs; they must equal expected.notes, and
                    expected.rests, .names, .marks, .loudness, .directions, .tempo, .beams,
                    .tuplets, .small, .octaves, .clefs,
                    .repeats, .endings and .played where those exist; a piece with repeat signs
                    must sound exactly as its written-out.zy
  6 diagnostics     diagnostics.json equals expected.diagnostics
  7 render          Verovio renders every score (skipped with --no-render)
  8 playground      browser tests P1-P88 in headless Chromium via Playwright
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

import contextlib
import datetime as dt
import filecmp
import functools
import io
import json
import multiprocessing
import os
import re
import shutil
import subprocess
import sys
import traceback
from concurrent.futures import ProcessPoolExecutor
from fractions import Fraction
from pathlib import Path

import oracle

ROOT = Path(__file__).resolve().parent.parent
FIXTURES = ROOT / "tests" / "fixtures"
OUT = ROOT / "target" / "verify"
FIXTURES_AT_ONCE = min(os.cpu_count() or 1, 5)  # leaves a larger computer some room for other work
PY = ROOT / ".venv" / "bin" / "python"
ZY = ROOT / "target" / "debug" / "zy"
PLAYGROUND = ROOT / "playground"
# The contract's browser tests (section 6); each must run in layer 8.
REQUIRED_BROWSER_TESTS = [f"P{n}" for n in range(1, 89) if n != 6]  # P6 (Feedback) was removed in 0.2, F22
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
    # The rest runs in the environment the checks need, so that the processes that check fixtures
    # load music21 once each and not once for every fixture.
    if Path(sys.prefix).resolve() != (ROOT / ".venv").resolve():
        os.execv(PY, [str(PY), *sys.argv])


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


def ask_oracle(d: Path, out: Path, render: bool) -> list[dict]:
    """What `python tools/oracle.py <fixture> <out> [--render]` prints, without a new process: loading
    music21 takes longer than most checks."""
    printed, args = io.StringIO(), sys.argv
    sys.argv = ["oracle.py", str(d), str(out)] + (["--render"] if render else [])
    try:
        with contextlib.redirect_stdout(printed):
            oracle.main()
        return json.loads(printed.getvalue())
    except Exception:  # a check that stops halfway has not passed
        return [{"layer": "oracle", "ok": False, "detail": tail(printed.getvalue() + traceback.format_exc())}]
    finally:
        sys.argv = args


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
    results.extend(ask_oracle(d, out_a, render))
    if (out_a / "score.musicxml").exists() and (goes_back(out_a) or (d / "written-out.zy").exists()):
        results.append(check_written_out(d, out_a))
    # Layer 5b (contract 0.5, Revision 1, D19): listen to the notes and the rests.
    if not (d / ".selftest").exists() and (d / "expected.notes").exists():
        wav = OUT / "sound" / f"{d.name}.wav"
        wav.parent.mkdir(parents=True, exist_ok=True)
        wav.unlink(missing_ok=True)
        proc = subprocess.run([str(ZY), "play", str(inp), "--out", str(wav)], cwd=ROOT, capture_output=True, text=True)
        if proc.returncode != 0 or not wav.exists():
            results.append({"layer": "5b-sound", "ok": False, "detail": f"zy play exited {proc.returncode}: {tail(proc.stderr)}"})
        else:
            # Where the oracle has written the score out in the order it is played, listen by that one.
            played = out_a / "played"
            results.append(check_sound_wav(d, played if played.exists() else out_a, wav.read_bytes()))
    # Layer 7b-play (contract 0.5, Revision 1, D17): `zy play` as the fixture says it should.
    if (d / "expected.play").exists():
        results.append(check_zy_play(d, inp))
    # Layer 7b (contract 0.4, Revision 1, R4): `zy render` draws what the fixture says it should.
    if render and (d / "expected.render").exists():
        results.append(check_zy_render(d, inp))
    return results


def goes_back(out: Path) -> bool:
    """Whether a score has repeat signs, a *D.C.* or a *D.S.*"""
    score = (out / "score.musicxml").read_text()
    return any(sign in score for sign in ("<repeat ", 'dacapo="', 'dalsegno="'))


def check_written_out(d: Path, out: Path) -> dict:
    """A piece with repeat signs or jumps sounds exactly as its twin `written-out.zy`, which has every bar as often
    as it is played and no signs (contract 0.13, D5)."""
    layer, twin = "5-written-out", OUT / "fixtures-written-out" / d.name
    if not (d / "written-out.zy").exists():
        return {"layer": layer, "ok": False, "detail": "the score has repeat signs or a jump but written-out.zy is missing"}
    shutil.rmtree(twin, ignore_errors=True)
    proc = subprocess.run([str(ZY), "build", str(d / "written-out.zy"), "--out", str(twin)], cwd=ROOT, capture_output=True, text=True)
    if proc.returncode != 0 or not (twin / "score.musicxml").exists():
        return {"layer": layer, "ok": False, "detail": f"written-out.zy: {tail(proc.stdout + proc.stderr)}"}
    problems = ["written-out.zy has repeat signs or a jump itself"] if goes_back(twin) else []
    for name in ("score.mid", "performance.mid"):
        if (out / name).read_bytes() != (twin / name).read_bytes():
            problems.append(f"{name} is not the one of written-out.zy")
    return {"layer": layer, "ok": not problems, "detail": "\n".join(problems)}


def check_zy_render(d: Path, inp: Path) -> dict:
    """Runs `zy render` twice. `expected.render` is `nothing` (exit 1, no SVG) or `pages N`,
    `notes N`, `ties N`, `names N` (printed chord names) for the SVG: well-formed XML with that many note heads and ties, and two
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
    notes = ties = names = 0
    for svg in svgs:
        try:
            root = ET.parse(svg).getroot()
        except ET.ParseError as e:
            return {"layer": layer, "ok": False, "detail": f"{svg.name} is not well-formed XML: {e}"}
        for el in root.iter():
            classes = el.get("class", "").split()
            notes += "note" in classes and el.tag.endswith("g")
            ties += "tie" in classes and el.tag.endswith("g")
            names += "harm" in classes and el.tag.endswith("g")
    problems = []
    for key, got in (("pages", len(svgs)), ("notes", notes), ("ties", ties), ("names", names)):
        if key in spec and spec[key] != got:
            problems.append(f"expected {spec[key]} {key}, the SVG has {got}")
    other = sorted(p.name for p in outs[1][0].glob("score*.svg"))
    if other != [p.name for p in svgs] or any(not filecmp.cmp(a, outs[1][0] / a.name, shallow=False) for a in svgs):
        problems.append("two runs of zy render differ")
    return {"layer": layer, "ok": not problems, "detail": "; ".join(problems)}


SOUND_RATE = 44100
NOTE_FLOOR = 0.003  # a note is heard: loudness (RMS) from 50 ms to 150 ms after it starts
REST_CEILING = 0.002  # a rest is quiet: loudness from 300 ms to 400 ms after it starts


def read_wav(data: bytes) -> tuple[int, int, int, list[list[float]]]:
    """(sample rate, channels, bits, each channel as floats) of a 16-bit PCM WAV file."""
    import array
    import io
    import wave

    with wave.open(io.BytesIO(data)) as w:
        rate, channels, bits, frames = w.getframerate(), w.getnchannels(), w.getsampwidth() * 8, w.getnframes()
        raw = w.readframes(frames)
    samples = array.array("h")
    samples.frombytes(raw)
    return rate, channels, bits, [[x / 32768 for x in samples[c::channels]] for c in range(channels)]


def rms(sides: list[list[float]], start: float, end: float) -> float:
    """How loud it is between two times, in the louder channel: a piano's high notes are on the right
    (0.12, Q16)."""
    a, b = int(start * SOUND_RATE), int(end * SOUND_RATE)
    windows = [side[a:b] for side in sides]
    return max(((sum(x * x for x in w) / len(w)) ** 0.5 for w in windows if w), default=0.0)


def check_sound_wav(d: Path, out: Path, wav: bytes) -> dict:
    """Layer 5b (contract 0.5, Revision 1, D19): the notes are heard and the rests are quiet."""
    sys.path.insert(0, str(ROOT / "tools"))
    import oracle

    layer = "5b-sound"
    try:
        sides = read_wav(wav)[3]
        tempos = oracle.performed_tempos(out / "score.musicxml", oracle.has_final_rit(d))
        pedals = oracle.pedals_of(out / "score.musicxml")
    except Exception as e:  # noqa: BLE001
        return {"layer": layer, "ok": False, "detail": f"cannot read the sound: {e}"}
    seconds = functools.cache(lambda whole: oracle.seconds_at(tempos, whole))  # asked for every rest and note
    notes = oracle.load_expected(d / "expected.notes")
    rests = oracle.load_expected_rests(d / "expected.rests") if (d / "expected.rests").exists() else []
    # A note softer than `mf` (80) may be as much quieter as its loudness number says: a sound's
    # size goes with the square of the number (contract 0.9, D4).
    loudness = {}
    if (d / "expected.loudness").exists():
        rows = [l.split() for l in (d / "expected.loudness").read_text().splitlines() if l.strip() and not l.startswith("#")]
        loudness = {(staff, start, pitch): int(v) for staff, _, start, pitch, v in rows}
    # `zy play` plays the performance (contract 0.10, D4): the oracle has worked out how long and how
    # loud each of these notes is there, in the same order.
    played = out / "performance.json"
    performed = json.loads(played.read_text()) if played.exists() else []
    problems = []
    for i, n in enumerate(notes):
        letter, alter, octave = n["pitch"]
        spelled = f"{letter}{'#' * alter}{'b' * -alter}{octave}"
        sounds, loud_as = n["length"], loudness.get((n["staff"], str(n["start"]), spelled), 80)
        if i < len(performed):
            sounds, loud_as = Fraction(performed[i][0]), performed[i][1]
        floor = NOTE_FLOOR * min(1, loud_as / 80) ** 2
        t = seconds(n["start"])
        length = seconds(n["start"] + sounds) - t
        end = t + min(0.15, length)
        if end - (t + 0.05) < 0.02:
            continue  # too short to measure
        loud = rms(sides, t + 0.05, end)
        if loud < floor:
            problems.append(f"{n['staff']} bar {n['bar']}: the note at {t:.2f} s is not heard (loudness {loud:.4f}, needs {floor:.4f})")
    # Where each note stops sounding: the pedal holds it after its key comes up (contract 0.12, D5).
    ends = [oracle.until_lifted(pedals.get(oracle.part_of(n["staff"]), []), n["start"] + n["length"]) for n in notes]
    for r in rests:
        t = seconds(r["start"])
        length = seconds(r["start"] + r["length"]) - t
        if length < 0.4:
            continue
        sounding = [(n, end) for n, end in zip(notes, ends) if seconds(n["start"]) < t + length and t < seconds(end)]
        loud = rms(sides, t + 0.3, t + 0.4)
        if sounding:
            # Something else sounds in this rest. What only the pedal holds, and has not held for long, is heard.
            held = all(n["start"] + n["length"] <= r["start"] and t - seconds(n["start"]) < 2 and t + 0.4 < seconds(end) for n, end in sounding)
            if held and loud < REST_CEILING:
                problems.append(f"{r['staff']} bar {r['bar']}: the pedal is down in the rest at {t:.2f} s, but nothing is heard (loudness {loud:.4f})")
            continue
        if loud >= REST_CEILING:
            problems.append(f"{r['staff']} bar {r['bar']}: the rest at {t:.2f} s is not quiet (loudness {loud:.4f}, needs below {REST_CEILING})")
    return {"layer": layer, "ok": not problems, "detail": "\n".join(problems[:6])}


def check_zy_play(d: Path, inp: Path) -> dict:
    """Layer 7b-play: `zy play --out` as `expected.play` says (status, WAV format, length), and two
    runs give the same file."""
    layer = "7b-zy-play"
    lines = [l.split(None, 1) for l in (d / "expected.play").read_text().splitlines() if l.strip() and not l.startswith("#")]
    spec = {l[0]: (l[1] if len(l) > 1 else "") for l in lines}
    wavs = []
    for tag in ("a", "b"):
        wav = OUT / "play" / tag / f"{d.name}.wav"
        wav.parent.mkdir(parents=True, exist_ok=True)
        wav.unlink(missing_ok=True)
        proc = subprocess.run([str(ZY), "play", str(inp), *spec.get("args", "").split(), "--out", str(wav)], cwd=ROOT, capture_output=True, text=True)
        wavs.append((wav, proc))
    wav, proc = wavs[0]
    want = int(spec["status"])
    if proc.returncode != want:
        return {"layer": layer, "ok": False, "detail": f"expected exit {want}, got {proc.returncode}: {tail(proc.stderr)}"}
    if "nothing" in spec:
        return {"layer": layer, "ok": not wav.exists(), "detail": "" if not wav.exists() else "a WAV file was written"}
    if not wav.exists():
        return {"layer": layer, "ok": False, "detail": "no WAV file was written"}
    rate, channels, bits, sides = read_wav(wav.read_bytes())
    left = sides[0]
    problems = []
    if f"{rate} {channels} {bits}" != spec["wav"].replace("wav ", ""):
        problems.append(f"the WAV is {rate} Hz, {channels} channels, {bits} bits; expected {spec['wav']}")
    seconds = float(spec["seconds"])
    if abs(len(left) - round(seconds * rate)) > 1:
        problems.append(f"the WAV has {len(left)} frames ({len(left) / rate:.3f} s); expected {seconds} s")
    if not filecmp.cmp(wavs[0][0], wavs[1][0], shallow=False):
        problems.append("two runs of zy play give different files")
    return {"layer": layer, "ok": not problems, "detail": "; ".join(problems)}


def sound_selftests() -> list[tuple[str, bool, str]]:
    """The listening check must itself fail on silence where there are notes, and on sound where
    there is a rest (contract 0.5, Revision 1, D19). Each case is a made-up WAV."""
    import array
    import math
    import struct

    def make_wav(amplitude: float, seconds: float) -> bytes:
        frames = int(seconds * SOUND_RATE)
        data = array.array("h", [int(amplitude * 32767 * math.sin(2 * math.pi * 440 * i / SOUND_RATE)) for i in range(frames) for _ in (0, 1)])
        header = b"RIFF" + struct.pack("<I", 36 + len(data) * 2) + b"WAVEfmt " + struct.pack("<IHHIIHH", 16, 1, 2, SOUND_RATE, SOUND_RATE * 4, 4, 16) + b"data" + struct.pack("<I", len(data) * 2)
        return header + data.tobytes()

    d = FIXTURES / "017a-rest"  # C4/4 r D E: a rest from 0.5 s to 1.0 s
    out = OUT / "fixtures" / d.name
    shutil.rmtree(out, ignore_errors=True)
    subprocess.run([str(ZY), "build", str(input_of(d)), "--out", str(out)], cwd=ROOT, capture_output=True, text=True)
    silent = check_sound_wav(d, out, make_wav(0.0, 3.0))
    loud = check_sound_wav(d, out, make_wav(0.5, 3.0))
    return [
        ("silence-where-notes-are", not silent["ok"], "a silent WAV passed the listening check" if silent["ok"] else ""),
        ("sound-in-a-rest", not loud["ok"] and "rest" in loud["detail"], "a loud WAV passed the rest check" if loud["ok"] or "rest" not in loud["detail"] else ""),
    ]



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


def tampered_sign_checks() -> list[tuple[str, bool, str]]:
    """Self-test of two signs of contract 0.11 (Q15, E11): the oracle must catch a score without its
    final barline, and one whose dynamic for the right hand stands where one for both hands does. And of five
    of contract 0.12 (Q25): an `8va` turned into an `8vb`, a clef that is missing, a small note of the usual
    size, a wrong note at the end of a trill, and a performance without the romantic style. And three of contract
    0.13: a repeat sign that is missing, an upbeat that the page counts as a bar, and a *Fine* that is missing; and
    two more (Q11): words for the player that are not in italics, and a marcato that points down."""
    results = []
    for what, name, cut, put, layers in (
        ("no-final-barline", "001-one-note", r"\s*<barline.*?</barline>", "", {"5-barline"}),
        ("dynamic-for-the-wrong-hand", "068a-right-hand-only", r'placement="above"', 'placement="below"', {"5-directions", "5-loudness"}),
        ("8va-turned-over", "076a-8va", r'type="down"', 'type="up"', {"5-octaves"}),
        ("clef-missing", "076b-clef", r'\s*<clef number="2"><sign>G</sign><line>2</line></clef>', "", {"5-clef"}),
        ("small-note-of-usual-size", "075a-small", r'\A(.*?)<type size="cue">', r"\1<type>", {"5-small"}),
        ("wrong-note-at-a-trill's-end", "077a-trill-end", r"(<grace[^>]*/>\s*<pitch><step>)E", r"\1D", {"5-reader"}),
        ("repeat-sign-missing", "086a-a-repeat", r'<repeat direction="backward"/>', "", {"5-played", "5-reader"}),
        ("upbeat-counted-as-a-bar", "088a-an-upbeat", r' implicit="yes"', "", {"5-played"}),
        ("fine-missing", "089a-dc-al-fine", r'\s*<direction placement="above"><direction-type><words[^>]*>Fine</words></direction-type><sound fine="yes"/></direction>', "", {"5-played"}),
        ("words-not-in-italics", "090a-a-word", r' font-style="italic"', "", {"5-directions"}),
        ("marcato-turned-over", "091b-marcato", r'<strong-accent type="up"/>', '<strong-accent type="down"/>', {"5-marks"}),
        ("performance-without-its-style", "084f-a-cadenza", None, "084g-without-the-line", {"5-performance"}),
    ):
        fixture, out = FIXTURES / name, OUT / "selftest-signs" / what
        shutil.rmtree(out, ignore_errors=True)
        subprocess.run([str(ZY), "build", str(fixture / "input.zy"), "--out", str(out)], cwd=ROOT, capture_output=True, text=True)
        xml = out / "score.musicxml"
        if cut is None:  # the performance of another fixture, with the same score
            other = OUT / "selftest-signs" / put
            subprocess.run([str(ZY), "build", str(FIXTURES / put / "input.zy"), "--out", str(other)], cwd=ROOT, capture_output=True, text=True)
            same = (other / "score.musicxml").read_bytes() == xml.read_bytes()
            shutil.copy(other / "performance.mid", out / "performance.mid")
            count = int(same)
        else:
            text, count = re.subn(cut, put, xml.read_text(), flags=re.DOTALL)
            xml.write_text(text)
        proc = subprocess.run([str(PY), str(ROOT / "tools" / "oracle.py"), str(fixture), str(out)], cwd=ROOT, capture_output=True, text=True)
        try:
            failed = {r["layer"] for r in json.loads(proc.stdout) if not r["ok"]}
            caught = count == 1 and layers <= failed
            detail = f"changed {count} place(s); caught by {', '.join(sorted(failed)) or 'nothing'}"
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

    print("zhiyin verify", flush=True)
    # The SoundFont the sound is made from (contract 0.5, Revision 1, D15): fetched and checked.
    sound = subprocess.run([sys.executable, str(ROOT / "tools" / "fetch_soundfont.py")], cwd=ROOT, capture_output=True, text=True)
    record("soundfont", "0-soundfont", sound.returncode == 0, tail(sound.stderr + sound.stdout) if sound.returncode else "")
    if sound.returncode:
        return finish(report)
    soundfont_path = Path(sound.stdout.strip().splitlines()[-1])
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

    def record_fixture(d: Path, results: list[dict]) -> None:
        if selftest:
            # A self-test fixture is wrong on purpose: the check passes only if verify catches it.
            caught = [r for r in results if not r["ok"]]
            record(d.name, "selftest-must-fail", bool(caught), "caught by: " + ", ".join(r["layer"] for r in caught) if caught else "NOT caught: the harness missed a deliberate error")
        else:
            for r in results:
                record(d.name, r["layer"], r["ok"], r.get("detail", "") if not r["ok"] else "")

    dirs = fixture_dirs(selftest, only)
    if not dirs:
        record("fixtures", "fixture", False, "no fixtures found")
    wasm_built = False
    if not selftest:
        ok, out = run(["cargo", "build", "-p", "zy-wasm", "--target", "wasm32-unknown-unknown", "--release"])
        record("workspace", "10-wasm-build", ok, "" if ok else tail(out))
        wasm_built = ok
    # Each fixture writes only to its own folders, so several are checked at once, each in a
    # process of its own: threads would take turns. `map` gives the results back in the fixtures'
    # order, and a process that stops still stops the run.
    with ProcessPoolExecutor(FIXTURES_AT_ONCE, multiprocessing.get_context("spawn")) as pool:
        for d, results in zip(dirs, pool.map(check_fixture, dirs, [render] * len(dirs))):
            record_fixture(d, results)
    if selftest and not only:
        for what, ok, detail in tampered_tie_checks():
            record("oracle-tied-piece", f"selftest-{what}", ok, detail)
        for what, ok, detail in tampered_sign_checks():
            record("oracle-signs", f"selftest-{what}", ok, detail)
        for what, ok, detail in sound_selftests():
            record("listening-check", f"selftest-{what}", ok, detail)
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
    # Layer 10, sound (D20): the WebAssembly synthesizer and `zy play` make the same WAV file.
    if wasm_built and not only:
        ok, out = run(["cargo", "build", "-p", "zy-synth", "--target", "wasm32-unknown-unknown", "--release"])
        record("workspace", "10-synth-build", ok, "" if ok else tail(out))
        if ok:
            names = ["026a-piano-two-hands", "027a-chord-triad", "029b-chord-tie-one-pitch"]
            wavs = OUT / "sound-equal"
            wavs.mkdir(parents=True, exist_ok=True)
            for n in names:
                subprocess.run([str(ZY), "play", str(FIXTURES / n / "input.zy"), "--out", str(wavs / f"{n}.wav")], cwd=ROOT, capture_output=True, text=True)
            synth = ROOT / "target" / "wasm32-unknown-unknown" / "release" / "zy_synth.wasm"
            cmd = ["node", str(ROOT / "tools" / "synth_check.mjs"), str(synth), str(soundfont_path), str(OUT / "fixtures"), str(wavs), *names]
            try:
                proc = subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True)
                checks = json.loads(proc.stdout)
            except FileNotFoundError:
                checks = [{"fixture": "synth", "ok": False, "detail": "node is not installed"}]
            except json.JSONDecodeError:
                checks = [{"fixture": "synth", "ok": False, "detail": tail(proc.stdout + proc.stderr)}]
            for r in checks:
                record(r["fixture"], "10-synth-equal", r["ok"], r.get("detail", ""))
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
