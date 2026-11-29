"""Independent checks on one fixture's outputs (layers 4, 5, 6 and 7).

None of these checks use Zhiyin's own code to read the outputs:
  4. schema     xmllint validates score.musicxml against the official MusicXML 4.0 XSD
  5. reader     music21 reads the MusicXML and mido reads the MIDI file; both must equal expected.notes
  6. diagnostics diagnostics.json must equal expected.diagnostics (error fixtures)
  7. render     Verovio renders the MusicXML to SVG without errors

Usage: python tools/oracle.py <fixture-dir> <output-dir> [--render]
Prints one JSON object per layer to stdout.
"""

from __future__ import annotations

import json
import subprocess
import sys
import xml.etree.ElementTree as ET
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
XSD = ROOT / "tests" / "schema" / "musicxml-4.0" / "musicxml.xsd"
TICKS_PER_WHOLE = 3840
STEPS = {"C": 0, "D": 2, "E": 4, "F": 5, "G": 7, "A": 9, "B": 11}


def result(layer: str, ok: bool, detail: str = "") -> dict:
    return {"layer": layer, "ok": ok, "detail": detail}


# ---------- expected.notes ----------

def parse_pitch(text: str) -> tuple[str, int, int]:
    """'F#4' -> ('F', 1, 4); 'Bb3' -> ('B', -1, 3); 'F=4' -> ('F', 0, 4)."""
    letter, rest = text[0], text[1:]
    alter = 0
    while rest and not rest[0].isdigit():
        ch, rest = rest[0], rest[1:]
        alter += {"#": 1, "b": -1, "=": 0}[ch]
    return letter, alter, int(rest)


def midi_of(letter: str, alter: int, octave: int) -> int:
    return 12 * (octave + 1) + STEPS[letter] + alter


def load_expected(path: Path) -> list[dict]:
    rows = []
    for line in path.read_text().splitlines():
        line = line.split("#", 1)[0].strip() if line.lstrip().startswith("#") else line.strip()
        if not line:
            continue
        cols = line.split()
        row = {
            "staff": cols[0],
            "bar": int(cols[1]),
            "start": Fraction(cols[2]),
            "length": Fraction(cols[3]),
            "pitch": parse_pitch(cols[4]),
        }
        if len(cols) > 5:
            row["sign"] = None if cols[5] == "-" else cols[5]
        rows.append(row)
    return rows


def fmt_row(r: dict) -> str:
    letter, alter, octave = r["pitch"]
    acc = {-2: "bb", -1: "b", 0: "", 1: "#", 2: "##"}[alter]
    sign = f" sign={r['sign']}" if "sign" in r else ""
    return f"{r['staff']} bar {r['bar']} start {r['start']} length {r['length']} {letter}{acc}{octave}{sign}"


# ---------- layer 4: schema ----------

def check_schema(xml: Path) -> dict:
    proc = subprocess.run(
        ["xmllint", "--noout", "--nonet", "--schema", str(XSD), str(xml)],
        capture_output=True,
        text=True,
    )
    return result("4-schema", proc.returncode == 0, proc.stderr.strip()[-2000:])


# ---------- layer 5: independent readers ----------

def notes_from_musicxml(xml: Path) -> list[dict]:
    import music21  # imported here so layers 4 and 6 run without it

    score = music21.converter.parse(str(xml), format="musicxml")
    printed = printed_accidentals(xml)
    # music21 renames parts after their part-name, so take the ids from the file itself, in order.
    part_ids = [p.get("id") for p in ET.parse(xml).getroot().iter("part")]
    rows = []
    for part, staff in zip(score.parts, part_ids):
        notes = [n for n in part.flatten().notes]
        signs = printed.get(staff, [])
        for i, n in enumerate(notes):
            p = n.pitch
            alter = int(p.accidental.alter) if p.accidental is not None else 0
            row = {
                "staff": staff,
                "bar": n.measureNumber,
                "start": Fraction(n.getOffsetInHierarchy(part)) / 4,
                "length": Fraction(n.quarterLength) / 4,
                "pitch": (p.step, alter, p.octave),
                "sign": signs[i] if i < len(signs) else None,
            }
            rows.append(row)
    return rows


def printed_accidentals(xml: Path) -> dict[str, list[str | None]]:
    """The <accidental> printed on each note, per part, in document order."""
    tree = ET.parse(xml)
    out: dict[str, list[str | None]] = {}
    for part in tree.getroot().iter("part"):
        signs = []
        for note in part.iter("note"):
            if note.find("rest") is not None:
                continue
            acc = note.find("accidental")
            signs.append(acc.text if acc is not None else None)
        out[part.get("id")] = signs
    return out


def notes_from_midi(mid: Path) -> list[dict]:
    import mido

    f = mido.MidiFile(str(mid))
    assert f.ticks_per_beat == TICKS_PER_WHOLE // 4, f"ticks per quarter is {f.ticks_per_beat}"
    rows = []
    for track in f.tracks:
        name, now, open_notes = None, 0, {}
        for msg in track:
            now += msg.time
            if msg.type == "track_name":
                name = msg.name
            elif msg.type == "note_on" and msg.velocity > 0:
                open_notes[msg.note] = now
            elif msg.type in ("note_off", "note_on"):
                start = open_notes.pop(msg.note)
                rows.append({"staff": name, "start": Fraction(start, TICKS_PER_WHOLE), "length": Fraction(now - start, TICKS_PER_WHOLE), "key": msg.note})
    rows.sort(key=lambda r: (r["staff"], r["start"], r["key"]))
    return rows


def check_reader(fixture: Path, out: Path) -> dict:
    expected_path = fixture / "expected.notes"
    xml, mid = out / "score.musicxml", out / "score.mid"
    if not expected_path.exists():
        if xml.exists():
            return result("5-reader", False, "outputs exist but expected.notes is missing")
        return result("5-reader", True, "skipped: error fixture, no score expected")
    if not (xml.exists() and mid.exists()):
        return result("5-reader", False, "expected.notes exists but score.musicxml or score.mid is missing")
    expected = load_expected(expected_path)
    problems = []

    got = notes_from_musicxml(xml)
    check_sign = any("sign" in r for r in expected)
    for i in range(max(len(expected), len(got))):
        e = expected[i] if i < len(expected) else None
        g = got[i] if i < len(got) else None
        if e is None or g is None:
            problems.append(f"MusicXML note {i + 1}: expected {fmt_row(e) if e else 'nothing'}, got {fmt_row(g) if g else 'nothing'}")
            continue
        keys = ["staff", "bar", "start", "length", "pitch"] + (["sign"] if check_sign and "sign" in e else [])
        if any(e[k] != g[k] for k in keys):
            g_show = {k: g[k] for k in keys}
            problems.append(f"MusicXML note {i + 1}: expected {fmt_row(e)}, got {fmt_row(g_show)}")

    midi = notes_from_midi(mid)
    exp_midi = sorted(
        ({"staff": e["staff"], "start": e["start"], "length": e["length"], "key": midi_of(*e["pitch"])} for e in expected),
        key=lambda r: (r["staff"], r["start"], r["key"]),
    )
    if midi != exp_midi:
        for i in range(max(len(midi), len(exp_midi))):
            e = exp_midi[i] if i < len(exp_midi) else None
            g = midi[i] if i < len(midi) else None
            if e != g:
                problems.append(f"MIDI note {i + 1}: expected {e}, got {g}")
                break

    return result("5-reader", not problems, "\n".join(problems[:10]))


# ---------- layer 6: diagnostics ----------

def check_diagnostics(fixture: Path, out: Path) -> dict:
    got = json.loads((out / "diagnostics.json").read_text())
    expected_path = fixture / "expected.diagnostics"
    if expected_path.exists():
        expected = json.loads(expected_path.read_text())
    else:
        expected = []
    if got == expected:
        return result("6-diagnostics", True)
    return result("6-diagnostics", False, f"expected {json.dumps(expected)}\ngot {json.dumps(got)}")


# ---------- layer 7: render ----------

def check_render(out: Path) -> dict:
    xml = out / "score.musicxml"
    if not xml.exists():
        return result("7-render", True, "skipped: no score")
    import verovio

    tk = verovio.toolkit()
    verovio.enableLog(verovio.LOG_WARNING)
    if not tk.loadData(xml.read_text()):
        return result("7-render", False, "Verovio could not load the MusicXML")
    pages = tk.getPageCount()
    if pages < 1:
        return result("7-render", False, "Verovio produced no pages")
    svg = tk.renderToSVG(1)
    (out / "score.svg").write_text(svg)
    log = tk.getLog().strip()
    errors = [l for l in log.splitlines() if "error" in l.lower()]
    return result("7-render", not errors, "\n".join(errors[:10]) or f"{pages} page(s); score.svg written")


def main() -> int:
    fixture, out = Path(sys.argv[1]), Path(sys.argv[2])
    render = "--render" in sys.argv[3:]
    results = []
    xml = out / "score.musicxml"
    results.append(check_schema(xml) if xml.exists() else result("4-schema", True, "skipped: no score"))
    results.append(check_reader(fixture, out))
    results.append(check_diagnostics(fixture, out))
    if render:
        results.append(check_render(out))
    print(json.dumps(results))
    return 0 if all(r["ok"] for r in results) else 1


if __name__ == "__main__":
    sys.exit(main())
