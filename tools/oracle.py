"""Independent checks on one fixture's outputs (layers 4, 5, 6 and 7).

None of these checks use zhiyin's own code to read the outputs:
  4. schema     xmllint validates score.musicxml against the official MusicXML 4.0 XSD
  5. reader     music21 reads the MusicXML and mido reads the MIDI file; both must equal expected.notes;
                the rests must equal expected.rests, and no MIDI note may sound inside one;
                an ornament in the score is worked out here, and expected.marks lists every
                ornament sign, finger number and playing mark the score prints; expected.loudness
                lists how loud each note is, which both outputs must show, and
                expected.directions the dynamics and hairpins the score prints;
                the performance (performance.mid) is worked out here from the printed score by the
                rules of contract 0.10, for every fixture that sounds, and expected.performance
                lists its notes and expected.performance-tempo when they start, in seconds;
                every beam is worked out here from the printed notes by the rules of contract 0.11,
                and expected.beams lists which notes are under one;
                every tuplet is read here from the printed lengths, by the rules of contract 0.12, and
                expected.tuplets lists them;
                each voice of a staff is read by itself, and which way the stems must point and which
                signs a reader of the staff needs is worked out here; expected.stems lists the stems;
                expected.small lists what the score prints small, which keeps its full length;
                every part ends with a final barline, and has no other but the repeat signs that
                expected.repeats lists;
                a piece with repeat signs is written out here in the order it is played, which
                expected.played lists, and what it sounds like is checked on that (contract 0.13, D5);
                expected.clefs lists the clefs of a staff that changes its clef, and expected.octaves the
                lines of an `8va`, whose notes the signs are read at, and drawn, an octave away;
                a guitar, and nothing else, has a treble clef with an 8 below
  6. diagnostics diagnostics.json must equal expected.diagnostics (error fixtures)
  7. render     Verovio renders the MusicXML to SVG without errors

Usage: python tools/oracle.py <fixture-dir> <output-dir> [--render]
Prints one JSON object per layer to stdout.
"""

from __future__ import annotations

import copy
import json
import math
import re
import shutil
import subprocess
import sys
import unicodedata
import xml.etree.ElementTree as ET
from collections import Counter
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
XSD = ROOT / "tests" / "schema" / "musicxml-4.0" / "musicxml.xsd"
TICKS_PER_WHOLE = 3840
STEPS = {"C": 0, "D": 2, "E": 4, "F": 5, "G": 7, "A": 9, "B": 11}


def on_tick(at: Fraction) -> Fraction:
    """The whole MIDI tick a place falls on, rounded down. Only some tuplets are between two ticks
    (contract 0.12, D1)."""
    return Fraction(math.floor(at * TICKS_PER_WHOLE), TICKS_PER_WHOLE)


def exact(at) -> Fraction:
    """A place or length of music21 in whole notes, which it gives in quarter notes and sometimes as
    a float. No tuplet of contract 0.12 has a larger number below the line."""
    return Fraction(at).limit_denominator(20_000) / 4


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


def load_expected_rests(path: Path) -> list[dict]:
    """expected.rests: `staff bar start length style`, style `normal` or `fullbar`."""
    rows = []
    for line in path.read_text().splitlines():
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        cols = line.split()
        rows.append({"staff": cols[0], "bar": int(cols[1]), "start": Fraction(cols[2]), "length": Fraction(cols[3]), "style": cols[4]})
    return rows


def fmt_rest(r: dict) -> str:
    return f"{r['staff']} bar {r['bar']} start {r['start']} length {r['length']} {r['style']} rest"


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

PAGES: dict[Path, ET.Element] = {}


def page(xml: Path) -> ET.Element:
    """The score with a staff for each voice (contract 0.12, D3), so that every voice is read by itself:
    where a staff of the file has two voices, its notes get a staff number each. What belongs to the
    staff, a dynamic or a clef, goes with the upper voice, except a sign that says its voice. Each part
    says the names of its staves: `pno.rh`, `pno.lh` and, for the lower voice, `pno.lh.2`."""
    if xml in PAGES:
        return PAGES[xml]
    root = ET.parse(xml).getroot()
    for part in root.iter("part"):
        staves = int(part.findtext(".//staves") or 1)
        voices: dict[int, set[int]] = {n: set() for n in range(1, staves + 1)}
        for note in part.iter("note"):
            voices[int(note.findtext("staff") or 1)].add(int(note.findtext("voice") or 1))
        lines = [(n, v) for n in voices for v in sorted(voices[n]) or [0]]
        hands = [part.get("id")] if staves == 1 else [f"{part.get('id')}.{'rh' if n == 1 else 'lh'}" for n in voices]
        part.set("lines", " ".join(hands[n - 1] + ("" if v in (0, min(voices[n])) else ".2") for n, v in lines))
        if len(lines) == staves:
            continue
        number = {at: str(k) for k, at in enumerate(lines, 1)}
        first = {n: next(number[at] for at in lines if at[0] == n) for n in voices}
        for el in [*part.iter("note"), *part.iter("direction"), *part.iter("forward")]:
            staff, voice = int(el.findtext("staff") or 1), el.findtext("voice")
            if el.find("staff") is None:
                # After what comes before it by the schema, which music21 does not mind.
                ET.SubElement(el, "staff")
            el.find("staff").text = first[staff] if voice is None else number[staff, int(voice)]
        for attributes in part.iter("attributes"):
            clefs = attributes.findall("clef")
            if attributes.find("staves") is not None:
                attributes.find("staves").text = str(len(lines))
            elif clefs:
                attributes.insert(list(attributes).index(clefs[0]), ET.fromstring(f"<staves>{len(lines)}</staves>"))
            for clef in clefs:
                at = list(attributes).index(clef)
                attributes.remove(clef)
                for n, v in reversed(lines):
                    if n == int(clef.get("number") or 1):
                        attributes.insert(at, ET.fromstring(ET.tostring(clef)))
                        attributes[at].set("number", number[n, v])
    PAGES[xml] = root
    return root


# ---------- the order played (contract 0.13, D1, D5, D6) ----------

def repeat_signs(part) -> list[tuple[bool, bool]]:
    """For each bar of a part, whether a repeated section starts before it, and whether one ends after it."""
    said = [{r.get("direction") for r in m.findall("barline/repeat")} for m in part.findall("measure")]
    return [("forward" in s, "backward" in s) for s in said]


def repeat_times(part) -> list[int]:
    """For each bar of a part, how often the section that ends with it is played: 2, or what its `:|` says
    (contract 0.14, D6)."""
    out = []
    for measure in part.findall("measure"):
        said = [int(r.get("times")) for r in measure.findall("barline/repeat") if r.get("times") is not None]
        assert all(n > 2 for n in said) and all(r.get("direction") == "backward" for r in measure.findall("barline/repeat[@times]")), f"bar {measure.get('number')}: a repeat has a wrong number"
        out.append(said[0] if said else 2)
    return out


def ending_numbers(part) -> list[int | None]:
    """The number of the ending each bar of a part stands in, read from the brackets: from the bar where one
    starts to the bar where it stops, or is left open."""
    out, now = [], None
    for measure in part.findall("measure"):
        ends = {b.get("location"): b.find("ending") for b in measure.findall("barline") if b.find("ending") is not None}
        if "left" in ends:
            assert now is None and ends["left"].get("type") == "start", f"bar {measure.get('number')}: a bracket starts wrongly"
            now = int(ends["left"].get("number"))
        out.append(now)
        if "right" in ends:
            assert ends["right"].get("type") in ("stop", "discontinue") and ends["right"].get("number") == str(now), f"bar {measure.get('number')}: a bracket stops wrongly"
            now = None
    assert now is None, "a bracket is never closed"
    return out


def order_by_signs(part) -> list[int]:
    """The bars in the order the repeat signs give, counted from 0: a section that ends with `:|` sounds twice, from the
    last `|:` before it, or from the beginning, or as often as its number says. One with endings sounds once with each of them: on pass k, the
    bars in the brackets with other numbers are left out."""
    signs, endings, times = repeat_signs(part), ending_numbers(part), repeat_times(part)
    out: list[int] = []
    since = i = 0
    while i < len(signs):
        if signs[i][0]:
            since = i
        last = next(k for k in range(i, len(signs)) if k + 1 == len(signs) or signs[k][1] or signs[k + 1][0])
        if not signs[last][1]:
            out += range(i, last + 1)
            i = last + 1
            continue
        # The brackets of this section follow each other.
        while endings[last] is not None and last + 1 < len(signs) and endings[last + 1] is not None and endings[last + 1] >= endings[last]:
            last += 1
        passes = max([k for k in endings[i : last + 1] if k is not None], default=times[last])
        for k in range(1, passes + 1):
            out += [n for n in range(since, last + 1) if endings[n] in (None, k)]
        since = i = last + 1
    return out


# What a page can say about where the music goes (contract 0.13, D4), and the attribute of `<sound>` that says the
# same to a player.
JUMPS = {"Fine": "fine", "To Coda": "tocoda", "D.C.": "dacapo", "D.S.": "dalsegno"}
JUMPS |= {f"D.{letter}. al {end}": JUMPS[f"D.{letter}."] for letter in "CS" for end in ("Fine", "Coda")}


def is_italic(words) -> bool:
    return words.get("font-style") == "italic"


def jump_words(direction) -> list:
    """The words of a `<direction>` that jump. Below a staff the same words are for the player to read (0.13, D7)."""
    return [w for w in direction.findall("direction-type/words") if w.text in JUMPS and is_for_everyone(direction)]


def times_words(direction) -> list:
    """*3×* over a repeat sign: how often the section is played (contract 0.14, D6)."""
    return [w for w in direction.findall("direction-type/words") if re.fullmatch(r"\u00a0\d+×", w.text or "") and is_italic(w) and is_for_everyone(direction)]


def way_words(direction) -> list:
    """The words that say what is played next."""
    return jump_words(direction) + times_words(direction)


def times_printed(part) -> list[int]:
    """What the words at the end of each bar say, or 2. They hang over no barline, above the first staff."""
    out = []
    for label, measure in zip(bar_labels(part), part.findall("measure")):
        out.append(2)
        for child, pos in zip(measure, ends_of(measure)):
            for word in times_words(child) if child.tag == "direction" else []:
                assert out[-1] == 2 and pos == max(ends_of(measure), default=0), f"{word.text} is not at the end of bar {label}"
                assert child.get("placement") == "above" and child.findtext("staff") in (None, "1") and word.get("halign") == "right", f"{word.text} is in the wrong place at bar {label}"
                out[-1] = int(word.text.strip()[:-1])
    return out


def jump_marks(measure) -> list[tuple]:
    """The segno, the coda and the words for a jump in a bar, each with its `<direction>` and its place in the
    bar. What is printed and what a player is told must agree."""
    out = []
    for child, pos in zip(measure, ends_of(measure)):
        sound = child.find("sound") if child.tag == "direction" else None
        told = [a for a in ("segno", "coda", "fine", "tocoda", "dacapo", "dalsegno") if sound is not None and sound.get(a)]
        printed = [m.tag for m in child.findall("direction-type/*") if m.tag in ("segno", "coda")]
        printed += [w.text for w in jump_words(child)]
        assert told == [JUMPS.get(p, p) for p in printed], f"bar {measure.get('number')} prints {printed} and tells a player {told}"
        out += [(p, child, pos) for p in printed]
    return out


def jumps_of(part) -> list[str]:
    """`bar sign` for each of them: the signs at the start of a bar, and the words at its end."""
    out = []
    for label, measure in zip(bar_labels(part), part.findall("measure")):
        for name, child, pos in jump_marks(measure):
            at = 0 if name in ("segno", "coda") else max(ends_of(measure), default=0)
            assert pos == at, f"{name} stands in the middle of bar {label}"
            assert child.get("placement") == "above" and child.findtext("staff") in (None, "1"), f"{name} is not above the first staff"
            assert all(w.get("halign") == "right" for w in jump_words(child)), f"{name} hangs over the barline after bar {label}"
            out.append(f"{label} {name}")
    return out


def order_played(part, page=None) -> list[int]:
    """The bars in the order they sound, counted from 0. The words that jump are read from the first part of the
    `page`, which has them for all. Up to the last time the bar with *D.C.* or *D.S.* ends, the repeat signs give
    the order. Then the bars from the beginning or the segno sound once each, without the brackets that are not
    the last of their section, up to *Fine* and no further, or up to *To Coda* and on with what the coda sign
    stands at; or past the jump. Everything that comes after it in the text has its repeats."""
    order = order_by_signs(part)
    names = [{name for name, *_ in jump_marks(m)} for m in (page if page is not None else part).findall("measure")]
    at = lambda *words: next((i for i, here in enumerate(names) if here & set(words)), None)
    back = [i for i, here in enumerate(names) if any(JUMPS.get(n) in ("dacapo", "dalsegno") for n in here)]
    if not back:
        return order
    assert len(back) == 1, "the music goes back twice"
    jump = back[0]
    start = at("segno") if any(JUMPS.get(n) == "dalsegno" for n in names[jump]) else 0
    assert start is not None, "there is no segno to go back to"
    ends = len(order) - order[::-1].index(jump)
    rest = order[ends:]
    brackets = ending_numbers(part) + [None]
    skipped, later = set(), None
    for i in reversed(range(len(names))):
        # The bracket right behind this one has a higher number: this one is not the last.
        later = brackets[i + 1] if brackets[i + 1] != brackets[i] else later
        if brackets[i] is not None and later is not None and later > brackets[i]:
            skipped.add(i)
    again = [i for i in range(start, jump + 1) if i not in skipped]
    if at("Fine") in again:
        return order[:ends] + again[: again.index(at("Fine")) + 1]
    if at("To Coda") in again:
        assert rest and rest[0] == at("coda"), "the coda does not come right behind the jump"
        return order[:ends] + again[: again.index(at("To Coda")) + 1] + rest
    return order[:ends] + again + rest


def is_later_part(measure) -> bool:
    """Whether a bar is counted from its end: an upbeat, or the part of a bar behind a sign inside it
    (contract 0.13, D3). The page gives it no number of its own."""
    return measure.get("implicit") == "yes"


def bar_labels(part) -> list[str]:
    """What the expected files call each bar: its number, `u` for an upbeat, `2b` for the second part of bar 2."""
    return ["u" if is_later_part(m) and i == 0 else m.get("number") + "b" * is_later_part(m) for i, m in enumerate(part.findall("measure"))]


def bars_that_do_not_fit(part, free: set[int], page) -> list[str]:
    """In the order played, every bar is as long as its time signature, a bar in two parts together (contract
    0.13, D3). Only an upbeat is shorter, and then the last bar may be short by its length. `free` has the
    numbers of the bars in free time, which are as long as they are."""
    measures, labels = part.findall("measure"), bar_labels(part)
    lengths, divisions, whole = [], 1, Fraction(1)
    for measure in measures:
        divisions = int(measure.findtext("attributes/divisions") or divisions)
        if measure.find("attributes/time") is not None:
            whole = Fraction(int(measure.findtext("attributes/time/beats")), int(measure.findtext("attributes/time/beat-type")))
        lengths.append((Fraction(max(ends_of(measure), default=0), 4 * divisions), whole))
    order, heard = order_played(part, page), []
    for n, i in enumerate(order):
        if n and is_later_part(measures[i]):
            heard[-1].append(i)
        else:
            heard.append([i])
    upbeat = lengths[0][0] if is_later_part(measures[0]) else Fraction(0)
    # A last section that begins with an upbeat of its own leaves room for that one too, in every ending (Q11).
    signs, last = repeat_signs(part), len(measures) - 1
    start = max((i for i in range(last + 1) if signs[i][0]), default=0)
    closes = signs[last][1] or ending_numbers(part)[last] is not None
    own = lengths[start][0] if closes and is_later_part(measures[start]) else upbeat
    problems = []
    for n, bar in enumerate(heard):
        lasts, whole = sum(lengths[i][0] for i in bar), lengths[bar[-1]][1]
        fits = {whole} | ({whole - upbeat, whole - own} if n == len(heard) - 1 else set())
        if n == 0 and upbeat:
            ok = lasts < whole
        else:
            ok = lasts in fits or any(int(measures[i].get("number")) in free for i in bar)
        if not ok:
            problems.append(f"{part.get('id')}: {' and '.join(labels[i] for i in bar)}, heard as one bar, last {lasts} and not {whole}")
    return list(dict.fromkeys(problems))


def bars_played(xml: Path) -> list[int]:
    """The number each bar of the sound has on the page. For a score written out by `played_out`, which has
    it beside it, that is the page it comes from."""
    beside = xml.with_name("played.json")
    if beside.exists():
        return json.loads(beside.read_text())
    part = next(ET.parse(xml).getroot().iter("part"))
    numbers = [int(m.get("number")) for m in part.findall("measure")]
    return [numbers[i] for i in order_played(part)]


def played_out(out: Path) -> Path:
    """The folder with the score as it sounds: the one given, or, for a score with repeat signs or jumps, one with
    the bars written out in the order they are played, numbered from 1, or from 0 for an upbeat, and the same two
    MIDI files. Two parts of one bar have the same number (0.13, D3). Where the
    music goes back, the page says once what holds twice, so it is said again there: the key, the clef and
    the time signature, and the dynamic and the tempo that the place had the first time (D6). Where it goes on
    into a later ending, everything is as it was at the end of the bar before."""
    xml = out / "score.musicxml"
    if not xml.exists() or not any(sign in xml.read_text() for sign in ("<repeat ", 'dacapo="', 'dalsegno="')):
        return out
    folder = out / "played"
    folder.mkdir(exist_ok=True)
    for name in ("score.mid", "performance.mid"):
        if (out / name).exists():
            shutil.copy(out / name, folder / name)
    root = ET.parse(xml).getroot()
    parts = list(root.iter("part"))
    order, numbers = order_played(parts[0]), ending_numbers(parts[0])
    pages = [part.findall("measure") for part in parts]
    for part, measures in zip(parts, pages):
        for measure in measures:
            part.remove(measure)
    before = [attributes_before(measures) for measures in pages]
    lengths = [Fraction(max(ends_of(m), default=0), 4 * d) for m, d in zip(pages[0], before[0][1])]
    starts = [sum((lengths[k] for k in order[:n]), Fraction(0)) for n in range(len(order) + 1)]
    down = [False] * len(parts)
    # The bars that end at a repeat sign or a jump, or right before the first ending.
    joins = [any(b.find("repeat[@direction='backward']") is not None for b in m.findall("barline")) or numbers[i + 1 : i + 2] == [1] and numbers[i] != 1 for i, m in enumerate(pages[0])]
    marks = [[name for name, *_ in jump_marks(m)] for m in pages[0]]
    joins = [there or any(name in JUMPS for name in names) for there, names in zip(joins, marks)]
    # Written out, there is nothing left to say about them.
    for measure in pages[0]:
        for _, direction, _ in jump_marks(measure):
            measure.remove(direction)
        for direction in [d for d in measure.findall("direction") if times_words(d)]:
            measure.remove(direction)
    target = folder / "score.musicxml"
    later = [is_later_part(m) for m in pages[0]]
    number = 0 if later[0] else 1
    for n, i in enumerate(order):
        number += n > 0 and not later[i]
        jumps = n > 0 and order[n - 1] != i - 1
        there = order.index(i)
        if jumps:
            # What is written out so far says how loud and how fast it is.
            target.write_text(ET.tostring(root, encoding="unicode"))
            PAGES.pop(target, None)
            printed, tempos = directions_from_musicxml(target), tempos_of(target)
        for index, part in enumerate(parts):
            measure = copy.deepcopy(pages[index][i])
            measure.set("number", str(number))
            measure.attrib.pop("implicit", None)
            for sound in measure.iter("sound"):
                if there < n:
                    sound.set("again", "yes")  # only `tempos_of` reads it: this has sounded before
            for barline in measure.findall("barline"):
                if barline.find("repeat") is not None or barline.find("ending") is not None:
                    measure.remove(barline)
            goes_back = n + 1 < len(order) and order[n + 1] != i + 1
            if jumps:
                standing, divisions = before[index]
                hidden = Hidden(measure, divisions[i])
                hidden.attributes(standing[i])
                # An ending that is played for the first time.
                first = starts[there] if there < n else None
                hidden.dynamics(part, printed, first, starts[n], n)
                hidden.tempo(tempos, first, starts[n], index == 0)
                hidden.ties(part.findall("measure")[-1])
            down[index] = lift_pedal(measure, down[index], goes_back)
            if goes_back:
                # What a hairpin arrives at there is not what the next bar starts with.
                arrivals_only(measure)
            if n > 0 and joins[order[n - 1]]:
                settle_arrivals(target, root, part, measure, starts[n], jumps)
            part.append(measure)
    target.write_text(ET.tostring(root, encoding="unicode"))
    (folder / "played.json").write_text(json.dumps([int(pages[0][i].get("number")) for i in order]))
    PAGES.pop(target, None)
    return folder


def attributes_before(measures: list) -> tuple[list[dict], list[int]]:
    """What `<attributes>` say before each bar: the key, the time signature, the number of staves and the clef
    of each staff; and the divisions of a quarter note."""
    standing, divisions, now = [], [], {}
    for measure in measures:
        # The divisions a bar starts with are its own, if it has any.
        standing.append(dict(now))
        divisions.append(int(measure.findtext("attributes/divisions") or (now["divisions"].text if now else 1)))
        for attributes in measure.findall("attributes"):
            now |= {(el.tag, el.get("number") or "1") if el.tag == "clef" else el.tag: el for el in attributes}
    return standing, divisions


class Hidden:
    """What a player keeps in mind where the music jumps to `measure`."""

    def __init__(self, measure, divisions: int):
        self.measure, self.divisions = measure, divisions

    def attributes(self, standing: dict) -> None:
        if not standing:
            return  # back to the first bar, which says them itself
        own = self.measure[0] if len(self.measure) and self.measure[0].tag == "attributes" else None
        said = {(el.tag, el.get("number") or "1") if el.tag == "clef" else el.tag for el in own} if own is not None else set()
        merged = {k: el for k, el in standing.items() if k not in said}
        if own is not None:
            merged |= {(el.tag, el.get("number") or "1") if el.tag == "clef" else el.tag: el for el in own}
            self.measure.remove(own)
        rank = ["divisions", "key", "time", "staves", "clef"]
        out = ET.Element("attributes")
        out.extend(copy.deepcopy(el) for _, el in sorted(merged.items(), key=lambda x: (rank.index(x[1].tag), str(x[0]))))
        self.measure.insert(0, out)

    def before_the_notes(self, el) -> None:
        self.measure.insert(1 if self.measure[0].tag == "attributes" else 0, el)

    def dynamics(self, part, printed: list[tuple], first: Fraction | None, now: Fraction, last_bar: int) -> None:
        """The dynamic each staff had when this bar began the first time, unless the page says it there again;
        with no `first`, the one it has now. `printed` is what is written out so far, `last_bar` bars."""
        names = [part.get("id")] if self.staves(part) == 1 else [f"{part.get('id')}.rh", f"{part.get('id')}.lh"]
        said = [where for where, _ in dynamics_at_start(part.get("id"), self.measure)]
        for n, staff in enumerate(names, 1):
            here = any(heard_by(staff, (where, 0, 0, "", place)) for where, place in said)
            arrives = any(r[2] == now and (r[3] in LEVELS or r[3].startswith("arrive:")) and heard_by(staff, r) for r in printed)
            level = level_at(printed, staff, now if first is None else first)
            if here or not arrives and level == level_at(printed, staff, now):
                continue
            word = next(w for w, v in LEVELS.items() if v == level)
            place = "above" if staff.endswith(".rh") else "below"
            self.before_the_notes(ET.fromstring(f'<direction placement="{place}"><direction-type><dynamics><{word}/></dynamics></direction-type><staff>{n}</staff></direction>'))

    def staves(self, part) -> int:
        return int(self.measure.findtext("attributes/staves") or 1)

    def tempo(self, tempos: list, first: Fraction | None, now: Fraction, says: bool) -> None:
        """The tempo of the first time, and the one that *a tempo* goes back to, unless a new one is
        printed there. `main` and `lands` are not in MusicXML: only `tempos_of` reads them."""
        pos = 0
        for child in list(self.measure):
            pos += int(child.findtext("duration") or 0) if child.tag in ("note", "forward") else 0
            if pos:
                break
            is_mark = first == 0 and (child.find("sound") is not None or child.find("direction-type/metronome") is not None)
            if child.tag == "sound" or is_mark:
                self.measure.remove(child)  # the tempo of the piece is said once, with its metronome mark
        bends = tempos[-1][2] is not None
        printed = any(c.find("sound") is not None and c.find("direction-type/words[@font-style='italic']") is None for c in self.at_start())
        if first is None:
            # A *rit.* that ends here goes where it went the first time, or two thirds down.
            if says and bends and not any(c.find("sound") is not None for c in self.at_start()):
                self.before_the_notes(ET.fromstring('<sound tempo="1" lands="yes"/>'))
            return
        again = [t for t in tempos if t[0] <= first and t[2] is None]
        there = again[-1][1], main_tempo(tempos, first)
        if says and not printed and (bends or (tempos[-1][1], main_tempo(tempos, now)) != there):
            self.before_the_notes(ET.fromstring(f'<sound tempo="{float(there[0])}" main="{float(there[1])}"/>'))

    def at_start(self) -> list:
        out = []
        for child in self.measure:
            if child.tag in ("note", "forward", "backup"):
                break
            out.append(child)
        return out

    def ties(self, before) -> None:
        """A tie at the end of `before` goes on into the bar the music goes back to, and a tie the page has
        into that bar does not come from there."""
        tied = Counter()
        length = max(ends_of(before), default=0)
        for note, _, end in placed_notes(before):
            if end == length and note.find("tie[@type='start']") is not None:
                tied[spelled(note)] += 1
        for note, start, _ in placed_notes(self.measure):
            if start != 0 or note.find("grace") is not None:
                continue
            for stop in note.findall("tie[@type='stop']"):
                note.remove(stop)
            for notations in note.findall("notations"):
                for stop in notations.findall("tied[@type='stop']"):
                    notations.remove(stop)
            if tied[spelled(note)]:
                tied[spelled(note)] -= 1
                for sign in note.findall("accidental"):
                    note.remove(sign)  # it is for the first time, when nothing is tied into the note
                note.insert(list(note).index(note.find("duration")) + 1, ET.fromstring('<tie type="stop"/>'))
                notations = note.find("notations")
                if notations is None:
                    notations = ET.SubElement(note, "notations")
                notations.insert(0, ET.fromstring('<tied type="stop"/>'))


def dynamics_at_start(part: str, measure) -> list[tuple[tuple[str, str], str]]:
    """The staff and the side of every dynamic at the start of a bar, and which one it is."""
    two, pos, out = int(measure.findtext("attributes/staves") or 1) > 1, 0, []
    two = two or any(note.findtext("staff") == "2" for note in measure.findall("note"))
    for child in measure:
        if pos == 0:
            for word in child.findall("direction-type/dynamics/*"):
                hand = "" if not two else ".rh" if (child.findtext("staff") or "1") == "1" else ".lh"
                out += [((part + hand, child.get("placement") or "unplaced"), word.tag)] if word.tag in LEVELS else []
        if child.tag == "backup":
            pos -= int(child.findtext("duration"))
        elif child.tag == "forward" or child.tag == "note" and child.find("chord") is None:
            pos += int(child.findtext("duration") or 0)
    return out


def heard_by(staff: str, row: tuple) -> bool:
    """Whether what is printed at `row` holds for a staff: between the staves it is for both hands."""
    where, place = row[0], row[4]
    return where == staff and (place == "below" or where.endswith(".rh")) or (
        part_of(where) == part_of(staff) and where.endswith(".rh") and place == "below"
    )


def main_tempo(tempos: "Tempos", at: Fraction) -> Fraction:
    """The tempo that *a tempo* goes back to at `at`."""
    return [tempo for start, tempo in tempos.mains if start <= at][-1]


def spelled(note) -> tuple:
    return note.findtext("staff"), note.findtext("voice"), note.findtext("pitch/step"), note.findtext("pitch/alter"), note.findtext("pitch/octave")


def placed_notes(measure) -> list[tuple]:
    """Every note of a bar that has a pitch, with where it starts and ends in it, in divisions."""
    rows, pos, start = [], 0, 0
    for child in measure:
        length = int(child.findtext("duration") or 0)
        if child.tag == "backup":
            pos -= length
        elif child.tag == "forward":
            pos += length
        elif child.tag == "note":
            if child.find("chord") is None:
                start, pos = pos, pos + length
            if child.find("pitch") is not None:
                rows.append((child, start, start + length))
    return rows


def ends_of(measure) -> list[int]:
    pos, out = 0, []
    for child in measure:
        if child.tag == "backup":
            pos -= int(child.findtext("duration"))
        elif child.tag == "forward" or child.tag == "note" and child.find("chord") is None:
            pos += int(child.findtext("duration") or 0)
        out.append(pos)
    return out


def lift_pedal(measure, down: bool, goes_back: bool) -> bool:
    """A star lifts nothing where the pedal is up: it was pressed before the `|:`. One that is down where the
    music goes back comes up there. Returns whether it is down after the bar."""
    for child in list(measure):
        pedal = child.find("direction-type/pedal")
        if pedal is None:
            continue
        if pedal.get("type") == "stop" and not down:
            measure.remove(child)
        down = pedal.get("type") == "start"
    if down and goes_back:
        raise ValueError(f"the pedal is still down at the repeat sign after bar {measure.get('number')} of the sound")
    return down


def arrivals_only(measure) -> None:
    """A dynamic at the end of a bar where the music goes back is where the hairpin before it goes."""
    length = max(ends_of(measure), default=0)
    for child, pos in zip(list(measure), ends_of(measure)):
        if child.find("direction-type/dynamics") is not None and pos == length and child.find("offset") is None:
            child.insert(list(child).index(child.findall("direction-type")[-1]) + 1, ET.fromstring("<offset>-1</offset>"))


def settle_arrivals(target: Path, root, part, measure, now: Fraction, jumps: bool) -> None:
    """What stands before a sign or the first ending, and what stands behind it, may be one dynamic: said twice
    here, the second one is not sudden. One that a hairpin does not go to, `cresc { } p :|`, is no arrival; where
    the music goes on, it is simply the next dynamic."""
    before = part.findall("measure")[-1]
    ends = [c for c in before if c.find("offset") is not None and any(w.tag in LEVELS for w in c.findall("direction-type/dynamics/*"))]
    if not ends:
        return
    target.write_text(ET.tostring(root, encoding="unicode"))
    PAGES.pop(target, None)
    printed, order = directions_from_musicxml(target), list(LEVELS)
    lines = next(staff_names_of(p) for p in page(target).iter("part") if p.get("id") == part.get("id"))
    staves = list(dict.fromkeys(staff_of(line) for line in lines))
    for child in ends:
        staff, side = staves[int(child.findtext("staff") or 1) - 1], child.get("placement")
        word = child.find("direction-type/dynamics/*").tag
        begin, kind = max((r[2], r[3]) for r in printed if r[0] == staff and r[4] == side and r[3] in ("cresc", "dim"))
        step = order.index(word) - [LEVELS[w] for w in order].index(level_at(printed, staff, begin))
        goes = step > 0 if kind == "cresc" else step < 0
        behind = [w for where, w in dynamics_at_start(part.get("id"), measure) if heard_by(staff, (where[0], 0, 0, "", where[1]))]
        if not behind and not jumps:
            child.remove(child.find("offset"))
        elif not goes or word in behind:
            before.remove(child)


def ties_into_the_coda(part, first_part) -> list[str]:
    """A tie at *To Coda* goes into the coda as well as into the next bar."""
    measures = part.findall("measure")
    names = [[name for name, *_ in jump_marks(m)] for m in first_part.findall("measure")]
    leaves, coda = ([m for m, here in zip(measures, names) if sign in here] for sign in ("To Coda", "coda"))
    if not leaves or not coda:
        return []
    length = max(ends_of(leaves[0]), default=0)
    held = Counter(spelled(n) for n, _, end in placed_notes(leaves[0]) if end == length and n.find("tie[@type='start']") is not None)
    first = [n for n, start, _ in placed_notes(coda[0]) if start == 0 and n.find("tie[@type='stop']") is not None]
    if held != Counter(spelled(n) for n in first):
        return [f"bar {coda[0].get('number')} of {part.get('id')}: the ties into the coda are not those at To Coda"]
    return [f"bar {coda[0].get('number')} of {part.get('id')}: an accidental on a tied note" for n in first if n.find("accidental") is not None]


def ties_into_endings(part) -> list[str]:
    """A tie before the first ending goes into every ending: each starts with the end of a tie on that pitch,
    and with no accidental for it."""
    measures, numbers, problems = part.findall("measure"), ending_numbers(part), []
    before = None
    for i, number in enumerate(numbers):
        if number is None or i and numbers[i - 1] == number:
            continue
        before = measures[i - 1] if number == 1 else before
        length = max(ends_of(before), default=0)
        held = Counter(spelled(n) for n, _, end in placed_notes(before) if end == length and n.find("tie[@type='start']") is not None)
        first = [n for n, start, _ in placed_notes(measures[i]) if start == 0 and n.find("tie[@type='stop']") is not None]
        if held != Counter(spelled(n) for n in first):
            problems.append(f"bar {measures[i].get('number')} of {part.get('id')}: the ties into ending {number} are not those before ending 1")
        problems += [f"bar {measures[i].get('number')} of {part.get('id')}: an accidental on a tied note" for n in first if n.find("accidental") is not None]
    return problems


def check_played(fixture: Path, out: Path) -> dict:
    """expected.repeats: `bar |:`, `bar :|` or `bar :| times 3` for every sign, which every staff has. expected.endings: `number
    first-bar last-bar` for every bracket. expected.jumps: `bar sign` for every segno, coda, *Fine*, *D.C.* and so
    on, which stand in the first part alone. expected.played: the bars in the order they sound, by `bar_labels`."""
    layer, xml = "5-played", out / "score.musicxml"
    paths = fixture / "expected.repeats", fixture / "expected.played"
    if not xml.exists():
        there = [p.name for p in paths if p.exists()]
        return result(layer, not there, f"there is no score, but there is {there}" if there else "")
    problems, read = [], []
    for part in ET.parse(xml).getroot().iter("part"):
        numbers = bar_labels(part)
        signs = repeat_signs(part)
        try:
            times = repeat_times(part)
            # The page says it once, above everything; each part says it to a player.
            if times_printed(part) != (times if not read else [2] * len(times)):
                problems.append(f"{part.get('id')} prints {times_printed(part)} times, and tells a player {times}")
        except AssertionError as e:
            return result(layer, False, str(e))
        ends = [":|" if n == 2 else f":| times {n}" for n in times]
        read.append([f"{n} {sign}" for n, both, end in zip(numbers, signs, ends) for sign, there in zip(("|:", end), both) if there])
        if read[-1] != read[0]:
            problems.append(f"{part.get('id')} has the signs {read[-1]}, but the first part {read[0]}")
    lines = lambda path: [" ".join(l.split()) for l in path.read_text().splitlines() if l.strip() and not l.startswith("#")]
    parts = list(ET.parse(xml).getroot().iter("part"))
    wanted = fixture / "expected.jumps"
    try:
        jumps = [jumps_of(part) for part in parts]
    except AssertionError as e:
        return result(layer, False, str(e))
    if any(jumps[1:]) or jumps[0] != (lines(wanted) if wanted.exists() else []):
        problems.append(f"the jumps are {jumps}, which are not those of expected.jumps, once in the first part")
    if jumps[0] or read[0] or any(is_later_part(m) for m in parts[0].findall("measure")) or any(p.exists() for p in paths):
        missing = [p.name for p in paths if not p.exists()]
        if missing:
            return result(layer, False, f"the score has repeat signs, jumps or an upbeat, but there is no {' and no '.join(missing)}")
        if lines(paths[0]) != read[0]:
            problems.append(f"the signs are {read[0]}, expected {lines(paths[0])}")
        brackets = fixture / "expected.endings"
        try:
            for part in ET.parse(xml).getroot().iter("part"):
                bars = list(zip((int(m.get("number")) for m in part.findall("measure")), ending_numbers(part)))
                starts = [(n, k) for (n, k), before in zip(bars, [(0, None), *bars]) if k is not None and k != before[1]]
                got = [f"{k} {n} {max(b for b, j in bars if j == k and all(i == k for a, i in bars if n <= a <= b) and b >= n)}" for n, k in starts]
                if got != (lines(brackets) if brackets.exists() else []):
                    problems.append(f"{part.get('id')} has the brackets {got}, which are not those of expected.endings")
            for part in ET.parse(xml).getroot().iter("part"):
                for measure in part.findall("measure"):
                    back = measure.find("barline/repeat[@direction='backward']") is not None
                    stop = measure.find("barline[@location='right']/ending")
                    if stop is not None and stop.get("type") != ("stop" if back else "discontinue"):
                        problems.append(f"bar {measure.get('number')}: a bracket is closed only where the music goes back")
            for part in ET.parse(xml).getroot().iter("part"):
                problems += ties_into_endings(part) + ties_into_the_coda(part, parts[0])
        except AssertionError as e:
            return result(layer, False, str(e))
        want = " ".join(lines(paths[1])).split()
        for part in parts:
            labels = bar_labels(part)
            got = [labels[i] for i in order_played(part, parts[0])]
            if want != got:
                problems.append(f"by its signs {part.get('id')} is played {got}, expected {want}")
            problems += bars_that_do_not_fit(part, free_bars(fixture), parts[0])
    return result(layer, not problems, "\n".join(problems))


def octave_shifts(xml: Path) -> dict[ET.Element, int]:
    """How many octaves lower than it sounds each note of `page(xml)` is printed, where that is not 0
    (contract 0.12, D8): it stands under an `8va`. A reader of the file takes the lines in the order of the file,
    as Verovio does, and a player in the order of time; both must agree."""
    out: dict[ET.Element, int] = {}
    for part in page(xml).iter("part"):
        now: dict[str, int] = {}
        spans: dict[str, list[list]] = {}
        notes, start = [], 0
        for measure in part.findall("measure"):
            pos = longest = start
            for el in measure:
                if el.tag == "backup":
                    pos -= int(el.findtext("duration"))
                elif el.tag == "forward":
                    pos += int(el.findtext("duration"))
                elif el.tag == "direction":
                    for shift in el.findall("direction-type/octave-shift"):
                        staff, kind = staff_of(line_of(part, el)), {"down": 1, "up": -1, "stop": 0}[shift.get("type")]
                        assert shift.get("size") == "8", "a line for more than one octave"
                        assert (kind == 0) == bool(now.get(staff)), f"a line on {staff} starts inside another or ends where none is"
                        now[staff] = kind
                        if kind:
                            spans.setdefault(staff, []).append([pos, None, kind])
                        else:
                            spans[staff][-1][1] = pos
                elif el.tag == "note":
                    if el.find("chord") is None:
                        onset = pos
                        pos += int(el.findtext("duration") or 0)
                    if el.find("rest") is None:
                        staff = staff_of(line_of(part, el))
                        notes.append((el, staff, onset, now.get(staff, 0)))
                longest = max(longest, pos)
            start = longest
        assert not any(now.values()), "a line never ends"
        for el, staff, onset, by_file in notes:
            # The small notes that end a trill stand before the place where its note ends.
            under = lambda begin, end: begin < onset <= end if is_trill_end(el) else begin <= onset < end
            by_time = next((kind for begin, end, kind in spans.get(staff, []) if under(begin, end)), 0)
            assert by_time == by_file, f"a note of {staff} is under a line for a player but not for a program, or the reverse"
            if by_file:
                out[el] = by_file
    return out


def check_octaves(fixture: Path, out: Path) -> dict:
    """The lines of `8va` and `8vb` (contract 0.12, D8). expected.octaves, needed when there is one, has `staff bar
    start bar end 8va|8vb place`: where the first note under it starts and the last one ends."""
    layer, xml, path = "5-octaves", out / "score.musicxml", fixture / "expected.octaves"
    if not xml.exists():
        return result(layer, not path.exists(), "expected.octaves exists but there is no score" if path.exists() else "")
    try:
        octave_shifts(xml)
    except AssertionError as e:
        return result(layer, False, f"{e}")
    lines = []
    for part in page(xml).iter("part"):
        divisions, start, open_ones = int(part.findtext("measure/attributes/divisions")), 0, {}
        for measure in part.findall("measure"):
            pos = longest = start
            for el in measure:
                if el.tag == "backup":
                    pos -= int(el.findtext("duration"))
                elif el.tag == "forward" or el.tag == "note" and el.find("chord") is None:
                    pos += int(el.findtext("duration") or 0)
                for shift in el.findall("direction-type/octave-shift"):
                    staff, here = staff_of(line_of(part, el)), f"{measure.get('number')} {Fraction(pos, 4 * divisions)}"
                    if shift.get("type") != "stop":
                        open_ones[staff] = (here, {"down": "8va", "up": "8vb"}[shift.get("type")], el.get("placement"))
                    else:
                        begin, name, place = open_ones.pop(staff)
                        lines.append(f"{staff} {begin} {here} {name} {place}")
                longest = max(longest, pos)
            start = longest
    if not path.exists():
        return result(layer, not lines, "the score has lines for an octave but expected.octaves is missing" if lines else "")
    expected = [" ".join(l.split()) for l in path.read_text().splitlines() if l.strip() and not l.startswith("#")]
    ok = sorted(expected) == sorted(lines)
    return result(layer, ok, "" if ok else f"expected.octaves has {'; '.join(expected)}\nthe score has {'; '.join(lines) or 'nothing'}")


def drawn_octaves(xml: Path, mei: str) -> str:
    """What is wrong with the octaves Verovio draws notes in, from its own file: under an `8va` each
    note is drawn in another one than it sounds in, and nowhere else."""
    ns = "{http://www.music-encoding.org/ns/mei}"
    drawn, wanted = Counter(), Counter()
    for n, measure in enumerate(ET.fromstring(mei).iter(f"{ns}measure")):
        for note in measure.iter(f"{ns}note"):
            drawn[n, note.get("pname").upper(), int(note.get("oct")), int(note.get("oct.ges") or note.get("oct"))] += 1
    shifts = octave_shifts(xml)
    for part in page(xml).iter("part"):
        for n, measure in enumerate(part.findall("measure")):
            for note in measure.findall("note"):
                if note.find("pitch") is not None:
                    octave = int(note.findtext("pitch/octave"))
                    wanted[n, note.findtext("pitch/step"), octave - shifts.get(note, 0), octave] += 1
    return "" if drawn == wanted else f"Verovio draws {dict(drawn - wanted)}, the page has {dict(wanted - drawn)}"


def page_file(xml: Path) -> Path:
    """The same as a file, for music21; the score itself when no staff has two voices and no bar is in free
    time. Music21 takes a rest for the whole bar, and a whole rest alone in one, to be as long as the time
    signature, whatever its `<duration>`, so in a bar of another length (contract 0.12, D6) it reads
    any other rest of that duration."""
    root = copy.deepcopy(page(xml))
    odd = False
    for part in root.iter("part"):
        divisions = whole = 1
        for measure in part.findall("measure"):
            divisions = int(measure.findtext("attributes/divisions") or divisions)
            if measure.find("attributes/time") is not None:
                whole = Fraction(4 * int(measure.findtext("attributes/time/beats")), int(measure.findtext("attributes/time/beat-type")))
            for note in measure.findall("note"):
                rest = note.find("rest")
                kind = note.find("type")
                full = rest is not None and (rest.get("measure") == "yes" or kind is not None and kind.text == "whole")
                if full and int(note.findtext("duration")) != whole * divisions:
                    rest.attrib.pop("measure", None)
                    if kind is None:
                        kind = ET.Element("type")
                        note.insert(list(note).index(note.find("voice")) + 1, kind)
                    kind.text = "half"
                    odd = True
    if not has_two_voices(xml) and not odd:
        return xml
    path = xml.with_name("score.voices.musicxml")
    path.write_text(ET.tostring(root, encoding="unicode"))
    return path


def has_two_voices(xml: Path) -> bool:
    return any(line != staff_of(line) for line in staff_names(page(xml)))


def staff_names(root) -> list[str]:
    """One name per staff and voice, in the order music21 lists them: a part with `<staves>2</staves>`
    (the piano) gives `id.rh` and `id.lh` for its staves 1 and 2 (contract 0.5, D3)."""
    return [name for part_el in root.iter("part") for name in staff_names_of(part_el)]


def staff_names_of(part_el) -> list[str]:
    return part_el.get("lines").split()


def line_of(part_el, el) -> str:
    """The name of the staff and voice a note stands in, or a direction."""
    return staff_names_of(part_el)[int(el.findtext("staff") or 1) - 1]


def staff_of(line: str) -> str:
    """The staff a voice stands on: `pno.lh` for `pno.lh` and `pno.lh.2`."""
    return line.removesuffix(".2")


def label(line: str, names: list[str]) -> str:
    """How the expected files call a voice: `pno.lh`, or `pno.lh.1` and `pno.lh.2` where there are two."""
    return line + ".1" if f"{line}.2" in names else line


def part_of(staff: str) -> str:
    """The part a staff belongs to: `pno.rh` is part `pno`, and `vn` is part `vn`."""
    return staff.split(".")[0]


def rings_on(xml: Path) -> dict[tuple[str, Fraction], Fraction]:
    """The last note of a voice that ends before its bar does, in free time, sounds until the barline
    (contract 0.12, D6): how much longer than printed, by voice and place, both in whole notes. Not a rest, nor
    a note with a dot, which is played short."""
    out = {}
    for part in page(xml).iter("part"):
        divisions, start = 1, 0
        began: dict[str, set[str]] = {}
        for measure in part.findall("measure"):
            divisions = int(measure.findtext("attributes/divisions") or divisions)
            pos = longest = start
            last: dict[str, tuple] = {}
            for el in measure:
                length = int(el.findtext("duration") or 0)
                if el.tag == "backup":
                    pos -= length
                elif el.tag == "forward":
                    pos += length
                elif el.tag == "note" and el.find("grace") is None and el.find("chord") is None:
                    silent = el.find("rest") is not None or is_short(el, began.setdefault(line_of(part, el), set()))
                    last[line_of(part, el)] = (pos, pos + length, silent)
                    pos += length
                longest = max(longest, pos)
            for line, (at, end, silent) in last.items():
                if end < longest and not silent:
                    out[line, Fraction(at, 4 * divisions)] = Fraction(longest - end, 4 * divisions)
            start = longest
    return out


def is_short(note, began: set[str]) -> bool:
    """Whether the marks on a printed note say it stops early: a dot, a stroke, or a wedge with neither a line
    nor a fermata, which say how long it is themselves (contract 0.13, D10). A wedge or a line where its tie
    began counts too; `began` keeps those from note to note."""
    marks = {a.tag for a in note.findall("notations/articulations/*")} | {f.tag for f in note.findall("notations/fermata")}
    if not any(t.get("type") == "stop" for t in note.findall("tie")):
        began.clear()
    began |= marks & {"strong-accent", "tenuto"}
    return bool(marks & {"staccato", "staccatissimo"}) or "strong-accent" in began and "tenuto" not in began and "fermata" not in marks


def notes_from_musicxml(xml: Path, modern: bool = False, performed: bool = False, rings: bool = True, romantic: Romantic | None = None) -> list[dict]:
    """The notes a reader of the score plays: exactly as printed, or `performed`, by the rules of
    contract 0.10, and with `romantic` by those of 0.12 (D15, D16) too. Without `rings`, each is only as long as it is printed (`rings_on`)."""
    import music21  # imported here so layers 4 and 6 run without it

    score = music21.converter.parse(str(page_file(xml)), format="musicxml")
    printed = printed_accidentals(xml)
    # music21 renames parts after their part-name, so take the ids from the file itself, in order.
    part_ids = staff_names(page(xml))
    all_rests = rests_from_musicxml(xml) if modern else []
    longer = rings_on(xml) if rings else {}
    tempos = tempos_of(xml)
    rows = []
    for part, staff in zip(score.parts, part_ids):
        # A chord is read as one note per pitch, low to high as written (contract 0.5, D10); each
        # keeps the chord's bar, start and length.
        notes = []
        for n in part.flatten().notes:
            if isinstance(n, music21.harmony.Harmony):
                continue  # a printed chord name (0.6) is read by check_names, and is not a note
            where = (n.measureNumber, exact(n.getOffsetInHierarchy(part)), exact(n.quarterLength))
            for single in (n.notes if n.isChord else [n]):
                single.editorial.written_at = where[1]
                notes.append((single, where))
        ending = ends_trill(xml).get(staff, [])
        ends = trill_ends(notes, ending)
        notes = [n for n, is_end in zip(notes, ending) if not is_end]
        own = lambda rows: [r for r, is_end in zip(rows, ending) if not is_end]  # without the ends of trills
        all_signs = printed.get(staff, [])
        signs = own(all_signs)
        ornaments = own(printed_ornaments(xml).get(staff, []))
        touches = own(printed_touches(xml).get(staff, []))
        slurs = own(printed_slurs(xml).get(staff, []))
        plain = own(printed_plain(xml).get(staff, [])) if performed else []
        wedges = own(printed_wedges(xml).get(staff, []))
        rolls = own(printed_rolls(xml).get(staff, []))
        # What is left of `ticks` of printed note `i` with the marks on it, for how a chord is rolled.
        marked = lambda i: {t for t, _ in touches[i]} & {"staccato", "staccatissimo", "portato"} | (slurs[i] & {"under"}) | ({"wedge"} if wedges[i] else set())
        short = lambda i, ticks: ticks - int(early(Fraction(ticks, TICKS_PER_WHOLE), marked(i), tempos, Fraction(ticks, TICKS_PER_WHOLE)) * TICKS_PER_WHOLE)
        notes = time_graces(notes, tempos, printed_graces(xml).get(staff, []), modern, [r for r in all_rests if r["line"] == staff], {at: more for (line, at), more in longer.items() if line == staff}, rolls, short)
        dynamics = directions_from_musicxml(xml)
        under = under_the_melody(xml).get(staff_of(staff), set()) if performed else set()
        sounds = []  # the row of each printed note
        for i, (n, (bar, start, length)) in enumerate(notes):
            p = n.pitch
            alter = alter_of(n)
            # Staccato and portato shorten the written piece they are printed on (contract 0.9, D2,
            # D3), which an ornament then fills.
            touch = {t for t, _ in touches[i]} if i < len(touches) else set()
            touch |= slurs[i] if i < len(slurs) else set()
            touch |= {"gap"} if i < len(plain) and plain[i] else set()
            touch |= {"wedge"} if i < len(wedges) and wedges[i] else set()
            on = Fraction(0) if n.duration.isGrace else longer.get((staff, n.editorial.written_at), Fraction(0))
            cut = early(length, touch, tempos, start + length + on) - on
            # A note that continues a tie is the same sound as the note before it (contract 0.4,
            # T6): one row, from the first piece's start, as long as all the pieces together.
            if n.tie is not None and n.tie.type in ("stop", "continue") and rows:
                # The note this one continues: the row of the same pitch that ends where this one
                # starts (a chord has several rows to choose from); failing that, the row before,
                # which a tie between different notes then reports.
                target = next(
                    (r for r in reversed(rows) if r["line"] == staff and r["pitch"] == (p.step, alter, p.octave) and r["start"] + r["length"] == start),
                    rows[-1],
                )
                target["length"] += length - cut
                # A joined piece must be the same pitch and print no sign (T4); a score that
                # draws a tie between different notes is wrong even if the sound is right.
                if (p.step, alter, p.octave) != target["pitch"]:
                    target.setdefault("bad_tie", []).append(f"a tied piece is {p.step}{alter:+d}/{p.octave} but the note is {target['pitch']}")
                if i < len(signs) and signs[i] is not None:
                    target.setdefault("bad_tie", []).append(f"a tied piece prints the sign {signs[i]}")
                sounds.append(target)
                continue
            # A note of a rolled chord enters later, or before the beat, and ends with the others (contract 0.14, D1).
            enters = n.editorial.enters if "enters" in n.editorial else Fraction(0)
            row = {
                "staff": staff_of(staff),
                "line": staff,
                "bar": bar,
                "start": start + enters,
                "length": length - cut - enters,
                "enters": enters,
                "loudness": louder(touch, level_at(dynamics, staff_of(staff), n.editorial.written_at)),
                "pitch": (p.step, alter, p.octave),
                "sign": signs[i] if i < len(signs) else None,
            }
            if performed:
                row["under"] = 8 if (bar, n.editorial.written_at) in under else 0
                if romantic is not None:
                    at = n.editorial.written_at
                    row["gesture"], level = romantic.level_at(staff, at, level_at(dynamics, staff_of(staff), at))
                    row["loudness"] = louder(touch, level)
                    if row["under"] and romantic.is_after_a_lead(staff_of(staff), at):
                        row["under"] = 16
            if (n.duration.isGrace and "taken_from_before" in n.editorial) or enters < 0:
                row["before_beat"] = True
            if i < len(ornaments) and ornaments[i] is not None:
                row["ornament"] = ornaments[i]
            rows.append(row)
            sounds.append(row)
        for i, group in ends.items():
            # On the trill among the notes of the chord before it, or tied into that.
            trills = [r for r in chord_at(notes, sounds, i) if r.get("ornament", {}).get("kind") == "tr"]
            if len(trills) != 1:
                rows[-1].setdefault("bad_tie", []).append(f"{len(trills)} trills before the small notes that end one")
                continue
            trills[0]["ends"] = [(n, all_signs[k]) for k, n in group]
    rows = play_ornaments(rows, tempos, bar_starts(xml), modern)
    if performed:
        for row in rows:
            row["loudness"] = as_performed(row["loudness"], row.get("key", midi_of(*row["pitch"])), row.pop("under"), row.pop("gesture", False))
    return struck_once(rows) if has_two_voices(xml) else rows


def is_trill_end(note) -> bool:
    """One of the small notes that end the trill before them (contract 0.12, D10): a grace note that takes
    its time from what is before it."""
    grace = note.find("grace")
    return grace is not None and grace.get("steal-time-previous") is not None


def ends_trill(xml: Path) -> dict[str, list[bool]]:
    """For each printed note, per staff and voice in document order, `is_trill_end`."""
    out: dict[str, list[bool]] = {}
    for part in page(xml).iter("part"):
        for note in part.iter("note"):
            if note.find("rest") is None:
                out.setdefault(line_of(part, note), []).append(is_trill_end(note))
    return out


def trill_ends(notes: list, ending: list[bool]) -> dict[int, list]:
    """The small notes that end a trill, each with its place among all printed notes, by the number of
    the last note before them that is not one."""
    out: dict[int, list] = {}
    others = 0
    for k, ((n, _), is_end) in enumerate(zip(notes, ending)):
        if is_end:
            out.setdefault(others - 1, []).append((k, n))
        else:
            others += 1
    return out


def chord_at(notes: list, sounds: list[dict], i: int) -> list[dict]:
    """What sounds with printed note `i`, the last of its chord."""
    place = lambda k: None if notes[k][0].duration.isGrace else notes[k][0].editorial.written_at
    return [sounds[k] for k in range(i + 1) if place(k) == place(i)]


def struck_once(rows: list[dict]) -> list[dict]:
    """A key that both voices of a staff strike at one moment sounds once: as long as the longer note,
    and as loud as the louder one (contract 0.12, D3). The rows by staff, start and key."""
    out: dict[tuple, dict] = {}
    staves = list(dict.fromkeys(r["staff"] for r in rows))
    for row in rows:
        # A note of a rolled chord is struck where its chord is (contract 0.14, D1).
        key = (staves.index(row["staff"]), on_tick(row["start"] - row.get("enters", 0)), row.get("key", midi_of(*row["pitch"])))
        other = out.get(key)
        if other is None or other["line"] == row["line"]:
            out[key if other is None else (*key, len(out))] = row
        else:
            longer = max((other, row), key=lambda r: r["start"] + r["length"])
            ends = longer["start"] + longer["length"]
            start = min(other["start"], row["start"])
            out[key] = {**other, "start": start, "length": ends - start, "loudness": max(other["loudness"], row["loudness"]), "held_by": longer["line"]}
    return sorted((out[key] for key in sorted(out)), key=lambda r: (staves.index(r["staff"]), on_tick(r["start"]), r.get("key", midi_of(*r["pitch"]))))


def under_the_melody(xml: Path) -> dict[str, set[tuple[int, Fraction]]]:
    """Where a pianist's left hand plays under the melody (contract 0.10, D8): for each left-hand
    staff, the bar and place of every note printed in a bar in which the right hand has a note too,
    unless the page gives the two hands different dynamics or hairpins there."""
    out: dict[str, set[tuple[int, Fraction]]] = {}
    directions = directions_from_musicxml(xml)
    starts = measure_starts(xml)
    for part in page(xml).iter("part"):
        if not any(name.endswith(".rh") for name in staff_names_of(part)):
            continue
        right, left = part.get("id") + ".rh", part.get("id") + ".lh"
        divisions, last = 1, None
        for measure, start in zip(part.findall("measure"), starts):
            divisions = int(measure.findtext("attributes/divisions") or divisions)
            number, at = int(measure.get("number")), 0
            if number != last:  # two parts of one bar are read together (contract 0.13, D3)
                places, melody, last = set(), False, number
            for el in measure:
                length = int(el.findtext("duration") or 0)
                if el.tag == "backup":
                    at -= length
                elif el.tag == "forward":
                    at += length
                elif el.tag == "note":
                    if el.find("rest") is None and staff_of(line_of(part, el)) == left:
                        places.add(start + Fraction(at, 4 * divisions))
                    elif el.find("rest") is None:
                        melody = True
                    at += length if el.find("chord") is None else 0
            if melody:
                same = {p for p in places if balance_at(directions, right, p) == balance_at(directions, left, p)}
                out.setdefault(left, set()).update((number, p) for p in same)
    return out


def as_performed(written: int, key: int, under: int, gesture: bool = False) -> int:
    """How loud a player gives a note (contract 0.10, D7, D8, D11): a step for every whole two
    semitones from C4, up or down, and `under` less for a left hand under the melody, within 30 to 127
    together; a note written softer than 30 is left alone. In a `gesture` no
    note is softer than 30 (contract 0.12, D16)."""
    steps = abs(key - midi_of("C", 0, 4)) // 2
    louder_by = (steps if key > midi_of("C", 0, 4) else -steps) - under
    return written if written < 30 and not gesture else min(127, max(30, written + louder_by))


def bar_starts(xml: Path) -> list[tuple[Fraction, int]]:
    """Where each bar starts, in whole notes, and its number. Two parts of one bar, which have one number, are
    one bar (contract 0.13, D3)."""
    out: list[tuple[Fraction, int]] = []
    for start, measure in zip(measure_starts(xml), ET.parse(xml).getroot().find("part").findall("measure")):
        if not out or out[-1][1] != int(measure.get("number")):
            out.append((start, int(measure.get("number"))))
    return out


def measure_starts(xml: Path) -> list[Fraction]:
    """Where each `<measure>` starts, in whole notes, from what is in the ones before it: one in free time
    may be longer or shorter than its time signature (contract 0.12, D6)."""
    out, at, divisions = [], Fraction(0), 1
    for measure in ET.parse(xml).getroot().find("part").findall("measure"):
        divisions = int(measure.findtext("attributes/divisions") or divisions)
        out.append(at)
        pos = longest = 0
        for el in measure:
            length = int(el.findtext("duration") or 0) if el.find("chord") is None else 0
            pos += -length if el.tag == "backup" else length
            longest = max(longest, pos)
        at += Fraction(longest, 4 * divisions)
    return out


# The ornament signs of contract 0.8 (D10), and what this file calls them.
ORNAMENTS = {"trill-mark": "tr", "mordent": "mordent", "inverted-mordent": "prall", "turn": "turn"}


def printed_ornaments(xml: Path) -> dict[str, list[dict | None]]:
    """For each printed note, per staff and voice in document order, its ornament and the keys of the
    notes above and below it (contract 0.8, D5), worked out as a player reads them off the page: the next
    line or space, with the key signature and the signs printed before it in the bar, in either voice
    (contract 0.12, D3). A small sign over or under the ornament says it instead."""
    out: dict[str, list[dict | None]] = {}
    order = "CDEFGAB"
    for part in page(xml).iter("part"):
        fifths, found = 0, {}
        names, shifts = staff_names_of(part), octave_shifts(xml)
        keys = [m.findtext("attributes/key/fifths") for m in part.findall("measure")]
        for key, (_, bar) in zip(keys, printed_events(part)):
            fifths = int(key or fifths)
            sharps, flats = "FCGDAEB"[: max(fifths, 0)], "BEADGCF"[: max(-fifths, 0)]
            in_force: dict[tuple[str, str, int], int | None] = {}
            # From left to right, grace notes before the notes at their place, the upper voice first.
            events = [((e["from"], not e["grace"], names.index(name), k), name, e) for name in names for k, e in enumerate(bar[name]) if not e["rest"]]
            last_signs: dict[tuple, tuple] = {}
            for (at, main_note, *_), name, e in sorted(events, key=lambda x: x[0]):
                for el in e["notes"]:
                    step, octave = el.findtext("pitch/step"), int(el.findtext("pitch/octave"))
                    alter = int(el.findtext("pitch/alter") or 0)
                    shift = shifts.get(el, 0)
                    place = (staff_of(name), step, octave - shift)
                    if el.find("accidental") is not None:
                        # Two voices with two signs at one moment leave the line open.
                        clash = main_note and last_signs.get(place, (None, alter))[0] == at and last_signs[place][1] != alter
                        in_force[place] = None if clash else alter
                        if main_note:
                            last_signs[place] = (at, alter)
                    main = midi_of(step, alter, octave)
                    small = {m.get("placement"): SIGNS[m.text] for m in el.findall("notations/ornaments/accidental-mark")}

                    def next_note(direction: int) -> int:
                        there = 7 * octave + order.index(step) + direction
                        letter, its_octave = order[there % 7], there // 7
                        plain = (letter in sharps) - (letter in flats)
                        read = in_force.get((staff_of(name), letter, its_octave - shift), plain)
                        said = small.get("above" if direction > 0 else "below", read)
                        if said is None:
                            return -1  # the page does not say
                        key = midi_of(letter, said, its_octave)
                        # Never the same key as the note, nor on its other side: a semitone at least.
                        return max(key, main + 1) if direction > 0 else min(key, main - 1)

                    kinds = [ORNAMENTS[o.tag] for o in el.findall("notations/ornaments/*") if o.tag in ORNAMENTS]
                    found[el] = {"kind": kinds[0], "above": next_note(1), "below": next_note(-1)} if kinds else None
        for el in part.iter("note"):
            if el.find("rest") is None:
                out.setdefault(line_of(part, el), []).append(found[el])
    return out


# The articulations of contract 0.9 (D14); dot and line together are a portato.
ARTICULATIONS = {"staccato": "staccato", "tenuto": "tenuto", "accent": "accent", "strong-accent": "marcato"}  # and staccatissimo, contract 0.13 (D10)


def articulation(sign) -> str:
    """A wedge points up, on either side of the staff (Q11 of contract 0.13)."""
    down = sign.tag == "strong-accent" and sign.get("type", "up") != "up"
    return ARTICULATIONS.get(sign.tag, sign.tag) + ("-turned-over" if down else "")


PLAIN = 80  # how loud a note is with no mark and no dynamic (contract 0.9, D4)


def printed_touches(xml: Path) -> dict[str, list[list[tuple[str, str]]]]:
    """For each printed note, per staff in document order, its marks of contract 0.9 (D1) and the side
    of each, `-` where the file leaves it to the engraver. A chord's marks stand on its first note
    and hold for all of them; `sfz` is a direction before the note it is for. Between the staves of a
    piano it is for both hands (contract 0.11, Q14): the left hand's note there has it too, `between`.
    """
    out: dict[str, list[list[tuple[str, str]]]] = {}
    for part in page(xml).iter("part"):
        hand = lambda el: line_of(part, el)
        waiting: dict[tuple[str, int], list[tuple[str, str]]] = {}  # by voice and place in the bar
        pos, between = 0, set()  # where we are in the bar, and where an `sfz` for both hands is
        for el in part.iter():
            if el.tag == "measure":
                pos, between, waiting = 0, set(), {}
            if el.tag in ("backup", "forward"):
                pos += int(el.findtext("duration")) * (1 if el.tag == "forward" else -1)
            here_at = pos
            if el.tag == "note" and el.find("chord") is None:
                pos += int(el.findtext("duration") or 0)
            if el.tag == "direction" and el.find("direction-type/dynamics/sfz") is not None:
                # One that says no voice is for both (contract 0.12, D3).
                both = [hand(el)] if el.find("voice") is not None else [n for n in staff_names_of(part) if staff_of(n) == hand(el)]
                for name in both:
                    waiting.setdefault((name, here_at), []).append(("sfz", el.get("placement") or "unplaced"))
                if staff_of(hand(el)).endswith(".rh") and el.get("placement") == "below":
                    between.add(here_at)
            if el.tag != "note" or el.find("rest") is not None:
                continue
            name = hand(el)
            here = out.setdefault(name, [])
            if el.find("chord") is not None:
                here.append(here[-1])
                continue
            marks = [(articulation(a), a.get("placement") or "-") for a in el.findall("notations/articulations/*")]
            if {("staccato", "-"), ("tenuto", "-")} <= set(marks):
                marks = [m for m in marks if m[0] not in ("staccato", "tenuto")] + [("portato", "-")]
            marks += [("fermata", fermata_side(f)) for f in el.findall("notations/fermata")]
            marks += [("arpeggio", a.get("placement") or "-") for a in el.findall("notations/arpeggiate")]
            if staff_of(name).endswith(".lh") and here_at in between and el.find("grace") is None:
                marks.append(("sfz", "between"))
            # The upper voice's place for a sign may be before the lower one's grace notes, which it is not for.
            alone = f"{staff_of(name)}.2" not in staff_names_of(part)
            here.append(marks + (waiting.pop((name, here_at), []) if alone or el.find("grace") is None else []))
    return out


def printed_rolls(xml: Path) -> dict[str, list[bool]]:
    """For each printed note, per staff in document order, whether it is in a chord with a wavy line before it
    (contract 0.14, D1)."""
    out: dict[str, list[bool]] = {}
    for part in page(xml).iter("part"):
        for el in part.iter("note"):
            if el.find("rest") is None:
                out.setdefault(line_of(part, el), []).append(el.find("notations/arpeggiate") is not None)
    return out


def check_rolled_chords(out: Path) -> dict:
    """A wavy line stands before a whole chord of two notes or more, upward as the sound is, and two lines at one
    moment have two numbers: with one number a reader joins them into one (contract 0.14, D1)."""
    xml, problems = out / "score.musicxml", []
    if not xml.exists():
        return result("5-rolled-chords", True)
    for part in page(xml).iter("part"):
        for measure in part.findall("measure"):
            pos, chords = 0, []  # the chords of the bar: place, staff and voice, notes
            for el in measure:
                if el.tag in ("backup", "forward"):
                    pos += int(el.findtext("duration")) * (1 if el.tag == "forward" else -1)
                if el.tag != "note" or el.find("rest") is not None:
                    continue
                if el.find("chord") is None:
                    chords.append((pos, line_of(part, el), []))
                    pos += int(el.findtext("duration") or 0)
                chords[-1][2].append(el)
            numbers: dict[tuple[int, str], str] = {}
            for at, line, notes in chords:
                signs = [n.findall("notations/arpeggiate") for n in notes]
                if not any(signs):
                    continue
                where = f"{line}, bar {measure.get('number')}"
                if len(notes) < 2 or any(len(s) != 1 for s in signs):
                    problems.append(f"{where}: the wavy line is not before a whole chord")
                    continue
                same = {s[0].get("number") or "1" for s in signs}
                if len(same) != 1 or any(s[0].get("direction", "up") != "up" for s in signs):
                    problems.append(f"{where}: the wavy line is not one line, upward")
                other = numbers.setdefault((at, min(same)), line)
                if other != line:
                    problems.append(f"{where}: its wavy line has the number of the one of {other}")
    return result("5-rolled-chords", not problems, "\n".join(problems[:8]))


def fermata_side(sign) -> str:
    """`-` for an upright fermata, whose side the engraver knows, `inverted` for a lower voice's."""
    return "inverted" if sign.get("type") == "inverted" else sign.get("placement") or "-"


def printed_slurs(xml: Path) -> dict[str, list[set[str]]]:
    """For each printed note, per staff in document order, what the slurs on the page do to it
    (contract 0.9, D8): `under` from the note a slur starts on to the one it ends on; `lift` on the
    last, unless a tie takes it on or it is held long by a tenuto; `softer` on the second of exactly
    two notes. What ties join is one note."""
    out: dict[str, list[set[str]]] = {}
    for part in page(xml).iter("part"):
        # The notes of each staff, a chord together: where each is in `out`, and its element.
        staves: dict[str, list[list]] = {}
        for el in part.iter("note"):
            name = line_of(part, el)
            groups = staves.setdefault(name, [])
            if el.find("rest") is not None:
                continue
            here = out.setdefault(name, [])
            here.append(set())
            if el.find("chord") is None:
                groups.append([])
            groups[-1].append((len(here) - 1, el))
        for name, groups in staves.items():
            here, inside, struck, tenuto = out.get(name, []), False, [], False
            for group in groups:
                if group[0][1].find("grace") is not None:
                    continue
                ties = [{t.get("type") for t in el.findall("tie")} for _, el in group]
                held = all("stop" in t for t in ties)
                tenuto = any(el.find("notations/articulations/tenuto") is not None for _, el in group) or (held and tenuto)
                ends = {s.get("type") for _, el in group for s in el.findall("notations/slur")}
                if "start" in ends:
                    inside, struck = True, []
                if not inside:
                    continue
                if not held:
                    struck.append(group)
                for i, _ in group:
                    here[i].add("under")
                if "stop" in ends:
                    if not tenuto:
                        for (i, _), tie in zip(group, ties):
                            here[i] |= set() if "start" in tie else {"lift"}
                    if len(struck) == 2:
                        for i, _ in struck[1]:
                            here[i].add("softer")
                    inside = False
    return out


def printed_plain(xml: Path) -> dict[str, list[bool]]:
    """For each printed note, per staff in document order, whether a player leaves a small gap after
    it (contract 0.10, D6): not a grace note, not under a slur, not tied on, and with no staccato, staccatissimo,
    tenuto or fermata on it, nor a tenuto or marcato on the note its tie comes from."""
    out: dict[str, list[bool]] = {}
    for part in page(xml).iter("part"):
        slur_open: dict[str, bool] = {}
        long: dict[str, bool] = {}  # whether what sounds now began with a tenuto
        wedge: dict[str, bool] = {}  # or with a marcato (contract 0.13, D10)
        chord: dict[str, bool] = {}  # what holds for every note of the chord being read
        for el in part.iter("note"):
            name = line_of(part, el)
            if el.find("rest") is not None:
                continue
            here = out.setdefault(name, [])
            if el.find("grace") is not None:
                here.append(False)
                continue
            if el.find("chord") is None:
                slurs = {s.get("type") for s in el.findall("notations/slur")}
                marks = {a.tag for a in el.findall("notations/articulations/*")} | {f.tag for f in el.findall("notations/fermata")}
                under = slur_open.get(name, False) or "start" in slurs
                held = any(t.get("type") == "stop" for t in el.findall("tie"))
                long[name] = "tenuto" in marks or (held and long.get(name, False))
                wedge[name] = "strong-accent" in marks or (held and wedge.get(name, False))
                chord[name] = not (under or long[name] or wedge[name] or marks & {"staccato", "staccatissimo", "fermata"})
                slur_open[name] = "start" in slurs or (slur_open.get(name, False) and "stop" not in slurs)
            here.append(chord[name] and not any(t.get("type") == "start" for t in el.findall("tie")))
    return out


def printed_wedges(xml: Path) -> dict[str, list[bool]]:
    """For each printed note, per staff in document order, whether it ends early because it began with a
    marcato, itself or where its tie comes from (contract 0.13, D10): not where it is tied on, nor where a
    tenuto, a fermata, a dot or a stroke says how long it is."""
    out: dict[str, list[bool]] = {}
    for part in page(xml).iter("part"):
        began: dict[str, set[str]] = {}  # the marks what sounds now began with, along its ties
        cut: dict[str, bool] = {}  # what holds for every note of the chord being read
        for el in part.iter("note"):
            name = line_of(part, el)
            if el.find("rest") is not None:
                continue
            here = out.setdefault(name, [])
            if el.find("grace") is not None:
                here.append(False)
                continue
            ties = {t.get("type") for t in el.findall("tie")}
            if el.find("chord") is None:
                own = {a.tag for a in el.findall("notations/articulations/*")} | {f.tag for f in el.findall("notations/fermata")}
                before = began.get(name, set()) if "stop" in ties else set()
                began[name] = (own | before) & {"strong-accent", "tenuto"}
                cut[name] = "strong-accent" in began[name] and not (own | began[name]) & {"tenuto", "fermata", "staccato", "staccatissimo"}
            here.append(cut[name] and "start" not in ties)
    return out


# The MIDI loudness of each dynamic (contract 0.9, D4).
LEVELS = {"ppp": 30, "pp": 40, "p": 52, "mp": 66, "mf": 80, "f": 96, "ff": 112, "fff": 127}


def directions_from_musicxml(xml: Path, drawn: bool = False) -> list[tuple]:
    """Every dynamic, tempo word (its spaces as `_`), metronome mark and both ends of every hairpin of the score (contract 0.9, D14), read straight
    from the XML: the staff it
    stands at, the bar, where it is in whole notes, the word and its side.

    A hairpin with two dynamics after it ends at a barline, and the first of the two, `arrive:ff`
    here, is only where it goes. With `drawn`, both are where they are drawn, a little earlier
    (contract 0.10, D3), and the words for the player, such as *dolce*, are there too: they change nothing in
    the sound (0.13, D7). At the end of the piece the place is always the barline (0.9, Q14)."""
    rows = []
    for part in page(xml).iter("part"):
        divisions, measure_start = 1, 0
        open_wedges: dict[tuple, str] = {}
        for measure in part.findall("measure"):
            pos = longest = measure_start
            for n, child in enumerate(measure):
                if child.tag == "attributes":
                    divisions = int(child.findtext("divisions") or divisions)
                elif child.tag == "backup":
                    pos -= int(child.findtext("duration"))
                elif child.tag == "forward":
                    pos += int(child.findtext("duration"))
                elif child.tag == "note" and child.find("chord") is None:
                    pos += int(child.findtext("duration") or 0)
                elif child.tag == "direction":
                    earlier = int(child.findtext("offset") or 0) if not closes_the_piece(part, measure, n) else 0
                    place = Fraction(pos + (earlier if drawn else 0), 4 * divisions)
                    staff = staff_of(line_of(part, child))
                    for mark in child.findall("direction-type/*"):
                        if mark.tag == "words" and mark in way_words(child):
                            continue  # `check_played` reads those
                        if mark.tag == "words":
                            if is_italic(mark) and not is_for_everyone(child) and not drawn:
                                continue
                            name = "_".join(mark.text.split())
                            name = BENDS.get(mark.text, name) if is_italic(mark) and is_for_everyone(child) else name
                        elif mark.tag == "metronome":
                            name = f"{BEATS[mark.findtext('beat-unit')]}{'.' * len(mark.findall('beat-unit-dot'))}={mark.findtext('per-minute')}"
                        else:
                            continue
                        rows.append((staff, int(measure.get("number")), Fraction(pos + sounding_offset(child), 4 * divisions), name, child.get("placement") or "unplaced"))
                    for word in child.findall("direction-type/dynamics/*"):
                        if word.tag != "sfz":
                            name = word.tag if drawn or earlier == 0 else f"arrive:{word.tag}"
                            rows.append((staff, int(measure.get("number")), place, name, child.get("placement") or "unplaced"))
                    for wedge in child.findall("direction-type/wedge"):
                        side = (staff, child.get("placement") or "unplaced", wedge.get("number"))
                        kind = {"crescendo": "cresc", "diminuendo": "dim"}.get(wedge.get("type"))
                        word = open_wedges.pop(side, "unopened") + "-end" if kind is None else kind
                        if kind is not None:
                            open_wedges[side] = kind
                        rows.append((staff, int(measure.get("number")), place, word, side[1]))
                longest = max(longest, pos)
            measure_start = longest
    return rows


def closes_the_piece(part, measure, n: int) -> bool:
    """Whether child `n` of a measure stands after the last note of its staff in the whole piece."""
    if measure is not part.findall("measure")[-1]:
        return False
    for child in list(measure)[n:]:
        if child.tag == "backup":
            return True
        if child.tag == "note":
            return False
    return True


def level_at(directions: list[tuple], staff: str, at: Fraction) -> int:
    """How loud a plain note of `staff` at `at` is."""
    return balance_at(directions, staff, at)[0]


def balance_at(directions: list[tuple], staff: str, at: Fraction) -> tuple:
    """How loud a plain note of `staff` at `at` is, as a pianist reads the page (contract 0.9, D5 and
    D6): what is between the staves is for both hands, what is above the right hand's staff or below
    the left hand's for that hand alone. A part with one staff has its own. The last thing printed
    holds. A hairpin goes evenly, rounded down, to the dynamic it arrives at (contract 0.10, D3), or
    else the one printed at its end, if that is the right way, and otherwise to the next word; a hand with a hairpin of its own follows that one.

    With the loudness, inside a hairpin: the two it goes between, and its two ends."""
    ours, theirs = [], []
    for where, _, start, word, place in directions:
        if where == staff and (place == "below" or where.endswith(".rh")):
            own = place == "above" or where.endswith(".lh")
        elif part_of(where) == part_of(staff) and where.endswith(".rh") and place == "below":
            own = False
        else:
            continue
        (ours if own else theirs).append((start, word))
    # Each hairpin with its end: the next end of its kind on the same side.
    spans = [
        (start, end, word, next((w.partition(":")[2] for s, w in side if s == end and w.startswith("arrive:")), None))
        for side in (ours, theirs)
        for start, word in side
        if word in ("cresc", "dim")
        for end in [min(s for s, w in side if w == f"{word}-end" and s > start)]
    ]
    own_spans = [(s, e) for s, e, _, _ in spans if (s, "cresc") in ours or (s, "dim") in ours]
    # A dynamic for both does not stop a hairpin of this hand's own.
    words = [(s, w) for s, w in ours if w in LEVELS] + [(s, w) for s, w in theirs if w in LEVELS and not any(a < s < b for a, b in own_spans)]
    order = list(LEVELS)
    level = "mf"
    for start, what, word, end, arrives in sorted([(s, 0, w, s, "") for s, w in words] + [(s, 1, w, e, a or "") for s, e, w, a in spans]):
        if start > at:
            break
        if what == 0:
            level = word
            continue
        step = 1 if word == "cresc" else -1
        target = order[max(0, min(len(order) - 1, order.index(level) + step))]
        for s, w in [(end, arrives)] if arrives else words:
            if s == end and (order.index(w) - order.index(level)) * step > 0:
                target = w
        left = any(start < s <= at for s, _ in words)
        if at < end and not left:
            a, b = LEVELS[level], LEVELS[target]
            return int((a + (b - a) * (at - start) / (end - start)) // 1), a, b, start, end
        level = target
    return (LEVELS[level],)


# ---------- style romantic (contract 0.12, D14 to D16) ----------

class Romantic:
    """How a player shapes what the page says when the piece begins with `style romantic`: which loudness
    leads into a much louder dynamic, and how the small notes of a free bar go. `free` has the numbers of the
    bars in free time, which a page does not always show."""

    def __init__(self, xml: Path, free: set[int]):
        self.free = free
        self.directions = directions_from_musicxml(xml)
        self.bars = [at for at, _ in bar_starts(xml)] + [score_end(xml)]
        self.leads: dict[str, list[tuple]] = {}
        self.gestures: dict[str, list[dict]] = {}
        starts = measure_starts(xml)
        for part in page(xml).iter("part"):
            names = staff_names_of(part)
            for staff in dict.fromkeys(staff_of(n) for n in names):
                self.leads[staff] = self.leads_of(staff)
            divisions = int(part.findtext("measure/attributes/divisions"))
            for start, (number, lines) in zip(starts, printed_events(part)):
                for line, events in lines.items() if number in free else ():
                    self.gestures.setdefault(line, []).extend(self.gestures_in(staff_of(line), events, start, 4 * divisions))

    def for_hand(self, staff: str) -> tuple[dict, list[tuple]]:
        """The dynamics one hand reads, by place, and its hairpins: start, end, kind, and whether a dynamic of its
        own tells where it arrives."""
        right = part_of(staff) + ".rh"
        alone = [d for d in self.directions if d[0] == staff and (d[4] == "above" or staff != right)]
        both = [d for d in self.directions if d[0] == right and d[4] == "below"]
        spans, words = [], {}
        for group in (both, alone):
            for _, _, at, kind, _ in group:
                if kind in ("cresc", "dim"):
                    end = min(a for _, _, a, w, _ in group if w == f"{kind}-end" and a > at)
                    spans.append((at, end, kind, any(a == end and w.startswith("arrive:") for _, _, a, w, _ in group), group is alone))
        for _, _, at, word, _ in both:
            if word in LEVELS and not any(a < at < b and own for a, b, _, _, own in spans):
                words[at] = word
        words |= {at: word for _, _, at, word, _ in alone if word in LEVELS}
        return words, spans

    def leads_of(self, staff: str) -> list[tuple]:
        """Every way into a dynamic two words or more louder (D15): from, to, the loudness before, how much louder
        it gets, and until where a left hand is further under the melody."""
        words, spans = self.for_hand(staff)
        order, out = list(LEVELS), []
        for at, word in sorted(words.items()):
            if at == 0:
                continue
            into = [s for s in spans if s[1] == at]
            if any(s[3] for s in into):
                continue  # `cresc { } ff | fff`: the second one is sudden
            # What was there before: where a hairpin began, or else a moment before the new one.
            moment = into[-1][0] if into else max([a for a in words if a < at] + [e for _, e, *_ in spans if e < at] + [Fraction(0)])
            before = balance_at(self.directions, staff, moment)
            before = before[0] if len(before) == 1 else before[1]
            if order.index(word) - [LEVELS[w] for w in order].index(before) < 2:
                continue
            begin, end = max((a, b) for a, b in zip(self.bars, self.bars[1:]) if a < at)
            start = max([at - (end - begin) / 2] + [a for a in words if a < at] + [e for _, e, *_ in spans if e < at])
            if into and into[-1][0] <= start:
                continue
            with_right = staff.endswith(".lh") and self.for_hand(part_of(staff) + ".rh")[0].get(at) == word
            until = min((b for b in self.bars if b > at), default=at) if with_right else None
            out.append((start, at, before, LEVELS[word] - before - (8 if with_right else 0), until))
        return out

    def gestures_in(self, staff: str, events: list[dict], start: Fraction, whole: int) -> list[dict]:
        """Eight small notes or more in a row (D16): what ties hold is one, and a rest among them is none."""
        rows, out = [[]], []
        for e in events:
            if e["grace"]:
                continue
            if is_small(e["notes"][0]):
                rows[-1].append(e)
            else:
                rows.append([])
        for row in rows:
            row = [e for e in row if not e["rest"]]
            struck = [e for e in row if any("stop" not in {t.get("type") for t in n.findall("tie")} for n in e["notes"])]
            if len(struck) < 8:
                continue
            first, last = start + Fraction(row[0]["from"], whole), start + Fraction(row[-1]["to"], whole)
            tops = [e for _, e, kind, *_ in self.for_hand(staff)[1] if kind == "cresc" and first < e <= last]
            out.append({
                "from": first,
                "to": last,
                "top": max(tops) if tops else (first + last) / 2,
                "level": level_at(self.directions, staff, first),
                "notes": [(start + Fraction(e["from"], whole), e["notes"][0].findtext("type") in ("16th", "32nd", "64th", "128th") and (e["notes"][0].findtext("type") != "16th" or e["notes"][0].find("dot") is None)) for e in struck],
            })
        return out

    def level_at(self, line: str, at: Fraction, written: int) -> tuple[bool, int]:
        """Whether a note printed at `at` belongs to a cadenza, and its loudness before its marks."""
        for g in self.gestures.get(line, []):
            if g["from"] <= at < g["to"]:
                rises = at < g["top"]
                d = g["level"]
                first, top, last = Fraction(2200 + 33 * d, 100), Fraction(2800 + 55 * d, 100), Fraction(3300 + 14 * d, 100)
                a, b, begin, end = (first, top, g["from"], g["top"]) if rises else (top, last, g["top"], g["to"])
                level = int(a + (b - a) * (at - begin) / (end - begin))
                for n, (place, short) in enumerate(g["notes"]):
                    if place == at and short:
                        level -= (0, 3 * d // 28, d // 16, 3 * d // 28)[n % 4]
                return True, level
        for begin, end, before, rise, _ in self.leads[staff_of(line)]:
            if begin <= at < end:
                return False, before + int(Fraction(85, 100) * rise * (at - begin) / (end - begin))
        return False, written

    def is_after_a_lead(self, staff: str, at: Fraction) -> bool:
        return any(until is not None and end <= at < until for _, end, _, _, until in self.leads[staff])

    def hurried(self, tempos: Tempos, written: Tempos) -> Tempos:
        """`tempos` with each cadenza played up to 1.8 times as fast at its top, thirty-second by thirty-second, up to
        its first *rit.*; not where the page says how fast it goes, or everyone waits."""
        done = Fraction(0)
        order = list(self.gestures)
        for g in sorted((g for line in order for g in self.gestures[line]), key=lambda g: g["from"]):
            begin, end = g["from"], g["to"]
            if begin < done:
                continue
            done = end
            slowing = [at for at, tempo, until, last in written if until is not None and last < tempo and begin <= at < end]
            end = min([end] + slowing)
            said = any(begin < at < end or until is not None and at < end and until > begin for at, _, until, _ in written)
            if begin >= end or said or any(a < end and b > begin for a, b, _ in written.holds):
                continue
            top = g["top"] if g["top"] < end else (begin + end) / 2
            # A final ritard goes on after it, as slowly as it would have.
            on = max([t[2] for t in tempos if t[2] is not None and t[0] < end < t[2]], default=end)
            cells, at = [], begin
            while at < on:
                until = min(end if at < end else on, at + Fraction(1, 32))
                middle = (at + until) / 2
                way = 0 if at >= end else (middle - begin) / (top - begin) if middle < top else (end - middle) / (end - top)
                speed = 1 + 0.8 * math.sin(math.pi / 2 * float(way)) ** 2
                places = [at] + [t[0] for t in tempos if at < t[0] < until] + [until]
                for place, after in zip(places, places[1:]):
                    # In a final ritard the tempo changes all the time: its average.
                    lasts = seconds_at(list(tempos), after) - seconds_at(list(tempos), place)
                    cells.append((place, float(after - place) * 240 / lasts * speed, None, None))
                at = until
            back = [] if on > end or any(t[0] == end for t in tempos) else [(end, tempo_at(tempos, end, held=False), None, None)]
            holds = tempos.holds
            tempos = Tempos(sorted([t for t in tempos if not begin <= t[0] < on] + cells + back, key=lambda t: t[0]))
            tempos.holds = holds
        return tempos


def romantic_of(fixture: Path, xml: Path) -> Romantic | None:
    """The style of a piece whose input begins with `style romantic`, or has it in Core IR JSON. The score does
    not say, nor always which bars are in free time."""
    if (fixture / "input.zy").exists():
        text = (fixture / "input.zy").read_text()
        if re.search(r"^[ \t]*style[ \t]+romantic\b", text, re.M) is None:
            return None
    elif json.loads((fixture / "input.ir.json").read_text()).get("style") != "romantic":
        return None
    free, measures = free_bars(fixture), ET.parse(xml).getroot().find("part").findall("measure")
    return Romantic(xml, {int(m.get("number")) for m, printed in zip(measures, bars_played(xml)) if printed in free})


def free_bars(fixture: Path) -> set[int]:
    """The numbers the page gives the bars in free time, from the input."""
    if (fixture / "input.zy").exists():
        blocks = re.findall(r"^[ \t]*block[ \t]+(\d+)(?:\.\.(\d+))?[ \t]+free\b", (fixture / "input.zy").read_text(), re.M)
        return {n for a, b in blocks for n in range(int(a), int(b or a) + 1)}
    piece = json.loads((fixture / "input.ir.json").read_text())
    return {b["number"] for b in piece["parts"][0]["staves"][0]["bars"] if b.get("free")}


def early(length: Fraction, touch: set[str], tempos: list, end: Fraction) -> Fraction:
    """How much earlier a note ends (contract 0.9, D2, D8): a staccato keeps half, a portato, which a
    staccato under a slur is too, three quarters; the end of a slur gives up a quarter, but at most
    1/8 of a second before `end`, with every tempo and hold on the way. A staccatissimo keeps a quarter, and what
    began with a marcato three quarters (contract 0.13, D10). The gap after a plain note in
    a performance is as large (contract 0.10, D6). In whole MIDI
    ticks, and at least one of them is kept."""
    ticks = int((on_tick(end) - on_tick(end - length)) * TICKS_PER_WHOLE)
    end = on_tick(end)
    if ticks <= 0:
        return Fraction(0)
    if "staccatissimo" in touch:
        kept = ticks // 4
    elif "staccato" in touch and "under" not in touch:
        kept = ticks // 2
    elif touch & {"staccato", "portato", "wedge"}:
        kept = 3 * ticks // 4
    elif touch & {"lift", "gap"}:
        kept, most = 3 * ticks // 4, 0.125
        # The latest tick that is that long before the end (to a billionth), if that is later.
        when = seconds_at(tempos, end)
        while kept < ticks and when - seconds_at(tempos, end - Fraction(ticks - kept - 1, TICKS_PER_WHOLE)) >= most - 1e-9:
            kept += 1
    else:
        return Fraction(0)
    return Fraction(ticks - max(1, kept), TICKS_PER_WHOLE)


def louder(touch: set[str], level: int = PLAIN) -> int:
    """How loud a note with these marks is where a plain one has `level` (contract 0.9, D2)."""
    more = {"tenuto": 8, "accent": 16, "marcato": 24, "sfz": 32, "softer": -8}
    return min(127, level + sum(more.get(t, 0) for t in touch))


def alter_of(note) -> int:
    return int(note.pitch.accidental.alter) if note.pitch.accidental is not None else 0


def play_ornaments(rows: list[dict], tempos: list, bars: list[tuple[Fraction, int]], modern: bool) -> list[dict]:
    """The notes each ornament stands for, in place of the note it is printed on (contract 0.8, D4, D6, D7).

    A mordent is the note, the one below, the note; a prall the same with the one above. The first
    two sound 1/16 of a second each (tempo/960 of a quarter note), but together at most half of
    what the note sounds; rounded down to whole MIDI ticks. The last one keeps the rest.

    A turn is the note above, the note, the one below, the note: the first three 1/12 of a second
    each, or a quarter of the note if that is shorter. A trill fills the note with equal notes, no
    more than 12 a second. It ends on the main note and starts on the one above (an even number, at
    least 4), or with `modern` on the main note (an odd number, at least 3). Small notes that end it are
    of the same length, and inside the note's time (contract 0.12, D10)."""
    out = []
    for row in rows:
        ornament = row.pop("ornament", None)
        ends = row.pop("ends", [])
        if ornament is None:
            out.append(row)
            continue
        # An ornament goes on at its usual speed while the others wait (contract 0.9, D12): it is
        # worked out as if the holds were written out, and then put back on the page's time.
        first, last = on_tick(row["start"]), on_tick(row["start"] + row["length"])
        ticks = int((written_out(tempos, last) - written_out(tempos, first)) * TICKS_PER_WHOLE)
        tempo = tempo_at(tempos, first, held=False)
        main = midi_of(*row["pitch"])
        if ornament["kind"] in ("mordent", "prall"):
            each = min(int(tempo * (TICKS_PER_WHOLE // 4) / 960), ticks // 2 // 2)
            other = ornament["below"] if ornament["kind"] == "mordent" else ornament["above"]
            played = [(main, each), (other, each), (main, ticks - 2 * each)]
        elif ornament["kind"] == "turn":
            each = min(int(tempo * (TICKS_PER_WHOLE // 4) / 720), ticks // 4)
            played = [(ornament["above"], each), (main, each), (ornament["below"], each), (main, ticks - 3 * each)]
        else:
            seconds = Fraction(ticks, TICKS_PER_WHOLE // 4) * 60 / tempo
            count = 3 if modern else 4
            while count + 2 + len(ends) <= 12 * seconds:
                count += 2
            each = ticks // (count + len(ends))
            # Counted back from the end of the trill itself, which is always the main note.
            played = [(main if (count - 1 - n) % 2 == 0 else ornament["above"], each) for n in range(count)]
            played += [(midi_of(n.pitch.step, alter_of(n), n.pitch.octave), each) for n, _ in ends]
            played[-1] = (played[-1][0], ticks - (len(played) - 1) * each)
        at, done = first, 0
        for n, (key, length) in enumerate(played):
            done += length
            until = last if n + 1 == len(played) else on_the_page(tempos, written_out(tempos, first) + Fraction(done, TICKS_PER_WHOLE))
            bar = max((start, number) for start, number in bars if start <= at)[1]
            out.append({**row, "bar": bar, "start": at, "length": until - at, "key": key})
            if n >= len(played) - len(ends):
                small, sign = ends[n - len(played)]
                out[-1] |= {"pitch": (small.pitch.step, alter_of(small), small.pitch.octave), "sign": sign}
            at = until
    return out


BEATS = {"half": 2, "quarter": 4, "eighth": 8}

# The words in italics, as printed and as expected.directions has them (contract 0.9, D11).
BENDS = {"rit.": "rit", "accel.": "accel", "a tempo": "a-tempo"}


# What an editor may print instead of *rit.* or *accel.* (contract 0.13, D8), by how the word begins.
SLOWER = ("rit", "rall", "allarg", "calando", "morendo", "slent", "smorz")
FASTER = ("accel", "affrett", "string", "strett")


def is_for_everyone(direction) -> bool:
    """Whether the words of a `<direction>` are about the tempo or a jump, which are everyone's: those stand above
    the top staff. Words for the player are below a single staff, or between the two of a piano (0.13, D7)."""
    return direction.get("placement") == "above" and direction.findtext("staff") in (None, "1")


def bend_of(text: str, now: Fraction, then: Fraction | None) -> tuple[str, Fraction]:
    """Whether words in italics slow down or speed up, and how much of the tempo that is: a third, with *poco*
    half of it and with *molto* half as much again. *Poco a poco* is no *poco* (contract 0.13, D8). Words this
    does not know go the way of the tempo they reach, `then`."""
    words = re.findall(r"\w+", text.lower().replace("poco a poco", ""))
    kinds = ["rit"] * any(w.startswith(SLOWER) for w in words) + ["accel"] * any(w.startswith(FASTER) for w in words)
    if len(kinds) != 1:
        if then is None or then == now:
            raise ValueError(f"nothing says whether {text!r} is slower or faster")
        kinds = ["rit" if then < now else "accel"]
    much = next((w for w in words if w in ("poco", "molto")), "")
    return kinds[0], {"poco": Fraction(1, 6), "molto": Fraction(1, 2)}.get(much, Fraction(1, 3))


def from_before(word: str, main: Fraction, first: Fraction) -> Fraction | None:
    """The tempo that *Più mosso*, *Meno mosso* or *Tempo I* means where `main` is the last tempo printed and the
    piece starts at `first` (contract 0.13, D8); None for other words."""
    word = " ".join(unicodedata.normalize("NFD", word).encode("ascii", "ignore").decode().lower().split())
    if re.match(r"tempo (i|1|primo)\b", word):
        return first
    way = re.search(r"\b(piu|meno) mosso\b", word)
    if way is None:
        return None
    exact = main * (Fraction(6, 5) if way[1] == "piu" else Fraction(4, 5))
    return min(max(Fraction(int(exact + Fraction(1, 2))), Fraction(4)), Fraction(999))


def sounding_offset(direction) -> int:
    """How many divisions after its place in the file a direction stands. One that does not say
    `sound` only moves the drawing."""
    offset = direction.find("offset")
    return int(offset.text) if offset is not None and offset.get("sound") == "yes" else 0


class Tempos(list):
    """The stretches of `tempos_of`, and the holds: from, to, and how many times slower it goes there."""

    holds: list[tuple[Fraction, Fraction, Fraction]] = []
    # Where the tempo that *a tempo* goes back to is set.
    mains: list[tuple[Fraction, Fraction]] = []


def tempos_of(xml: Path) -> Tempos:
    """Every tempo of the score (contract 0.9, D9 to D11): where it starts, in whole notes, its quarter
    notes per minute, and for a *rit.* or *accel.* where it ends and the tempo it arrives at (None,
    None for the others). Read from `<sound tempo>`, whichever part it stands in; 120 without one.

    A *rit.* lasts until the next `<sound tempo>`, or to the end of the piece. It arrives at two thirds
    of its tempo, an *accel.* at four thirds, or where its words say (`bend_of`), unless a metronome mark or a
    tempo word stands there and lies that way. *Più mosso* and *Tempo I* without a number are checked where they
    sound the first time (`from_before`). What the page says and what it sounds must agree, else this raises.

    The holds are worked out from the printed fermatas (`holds_of`)."""
    found: dict[Fraction, Fraction] = {}
    kinds: dict[Fraction, str] = {}
    mains: dict[Fraction, Fraction] = {}
    bends: list[tuple[Fraction, str]] = []
    end = Fraction(0)
    relative: dict[Fraction, str] = {}
    for part in ET.parse(xml).getroot().iter("part"):
        divisions, measure_start = 1, 0
        for measure in part.findall("measure"):
            pos = longest = measure_start
            for child in measure:
                if child.tag == "attributes":
                    divisions = int(child.findtext("divisions") or divisions)
                elif child.tag == "backup":
                    pos -= int(child.findtext("duration"))
                elif child.tag == "forward" or (child.tag == "note" and child.find("chord") is None):
                    pos += int(child.findtext("duration") or 0)
                sound = child if child.tag == "sound" else child.find("sound")
                at = Fraction(pos + sounding_offset(child), 4 * divisions)
                printed = child.findall("direction-type/words")
                words = [w.text for w in printed if is_italic(w) and is_for_everyone(child) and w not in way_words(child)]
                is_again = sound is not None and sound.get("again")
                if child.find("direction-type/metronome") is None and not is_again:
                    relative |= {at: w.text for w in printed if not is_italic(w)}
                if sound is not None and sound.get("tempo"):
                    found[at] = Fraction(sound.get("tempo"))
                    kinds[at] = "back" if "a tempo" in words else "new" if sound.get("main") else "lands" if sound.get("lands") else "unprinted" if child.tag == "sound" else "new"
                    if sound.get("main"):  # from `played_out`: the music goes back
                        mains[at] = Fraction(sound.get("main"))
                bends += [(at, w) for w in words if w != "a tempo"]
                for mark in child.findall("direction-type/metronome"):
                    beat = Fraction(4, BEATS[mark.findtext("beat-unit")]) * (2 - Fraction(1, 2 ** len(mark.findall("beat-unit-dot"))))
                    if beat * int(mark.findtext("per-minute")) != found.get(at):
                        raise ValueError(f"the metronome mark at {at} does not say the tempo that sounds, {found.get(at)}")
                longest = max(longest, pos)
            measure_start = longest
            end = max(end, Fraction(longest, 4 * divisions))
    found = {Fraction(0): Fraction(120)} | found
    kinds[Fraction(0)] = "new"
    out = Tempos()
    now = main = arrives = None
    out.mains = []
    for at in sorted(found.keys() | {at for at, _ in bends}):
        if at in found:
            if kinds[at] == "lands":
                found[at] = arrives
            means = from_before(relative[at], main, found[Fraction(0)]) if at > 0 and at in relative else None
            if means is not None and means != found[at]:
                raise ValueError(f"{relative[at]} at {at} sounds at {found[at]}, and means {means}")
            if kinds[at] == "new" or at in mains:
                main = mains.get(at, found[at])
                out.mains.append((at, main))
            should = main if kinds[at] == "back" else arrives if kinds[at] == "unprinted" else found[at]
            if found[at] != should:
                raise ValueError(f"the tempo that sounds at {at} is {found[at]}, but the page says {should}")
            now = found[at]
            out.append((at, now, None, None))
        for text in [w for place, w in bends if place == at]:
            until = min([t for t in found if t > at], default=end)
            kind, much = bend_of(text, now, found.get(until) if kinds.get(until) != "lands" else None)
            usual = now * (1 - much if kind == "rit" else 1 + much)
            arrives = min(max(Fraction(int(usual * 100 + Fraction(1, 2)), 100), Fraction(4)), Fraction(999))
            if kinds.get(until) == "new" and (found[until] < now if kind == "rit" else found[until] > now):
                arrives = found[until]
            out.append((at, now, until, arrives))
    out.holds = holds_of(xml, out)
    return out


# How much a player changes a piece of a bar by how long it lasts (contract 0.10, D9), in thousandths of
# a second: rule DDC 1 of Friberg's "Generative Rules for Music Performance" (1991), page 60.
CONTRAST = [(30, 0.0), (200, -16.5), (400, -10.5), (600, 0.0)]


def contrast(ms: float) -> float:
    """That change, on straight lines between the numbers above and nothing outside them."""
    for (a, x), (b, y) in zip(CONTRAST, CONTRAST[1:]):
        if a <= ms <= b:
            return x + (y - x) * (ms - a) / (b - a)
    return 0.0


def performed_tempos(xml: Path, final_rit: bool = False) -> Tempos:
    """The tempos of the performance: by the rules of contract 0.10, and in a piece with `style romantic`
    those of 0.12 (D16). The score does not say the style, so `check_performance` writes it beside it, for the
    listening check too."""
    tempos, beside = steady_tempos(xml, final_rit), xml.with_name("romantic.json")
    return Romantic(xml, set(json.loads(beside.read_text()))).hurried(tempos, tempos_of(xml)) if beside.exists() else tempos


def steady_tempos(xml: Path, final_rit: bool = False) -> Tempos:
    """The tempos of the performance (contract 0.10, D9, D10): the printed ones, but in a bar where these are
    steady, each piece between two places where a note starts goes a little slower or faster by how
    long it lasts, so that the bar lasts as long as before. With
    `final-rit on` in the file (D16), a piece of two bars or more slows down over the bar before the last
    one, and stays there, unless the page says how it ends."""
    written = tempos_of(xml)
    starts = {on_tick(at) for at in note_starts(xml)}  # a MIDI file changes its tempo on a tick
    bars = [at for at, _ in bar_starts(xml)] + [score_end(xml)]
    pieces: dict[Fraction, tuple] = {}
    back: dict[Fraction, tuple] = {}
    ends = final_rit and len(bars) - 1 >= 2 and not ending_is_written(xml, written, bars[-3])
    for begin, end in zip(bars[: -3 if ends else None], bars[1:]):
        bent = any(until is not None and at < end and until > begin for at, _, until, _ in written)
        new = any(begin < at < end for at, _, _, _ in written)
        waits = any(a < end and b > begin for a, b, _ in written.holds)
        if bent or new or waits:
            continue
        tempo = tempo_at(written, begin)
        places = sorted({begin, end} | {s for s in starts if begin < s < end})
        lasts = [float((b - a) * 240 / tempo) for a, b in zip(places, places[1:])]
        played = [s + contrast(s * 1000) / 1000 for s in lasts]
        evenly = sum(lasts) / sum(played)
        for at, before, after in zip(places, lasts, played):
            pieces[at] = (at, float(tempo) * before / (after * evenly), None, None)
        back[end] = (end, tempo, None, None)
    # A bar that is left alone goes on at the written tempo.
    printed = {t[0] for t in written}
    kept = [t for t in written if t[0] not in pieces] + [t for at, t in back.items() if at not in pieces and at not in printed]
    if ends:
        # Along the curve of a *rit.*, to three quarters of the tempo; no slower than a MIDI file can say.
        slows, last = bars[-3], bars[-2]
        tempo = tempo_at(written, slows)
        arrives = max(tempo * Fraction(3, 4), Fraction(4))
        kept = [t for t in kept if t[0] != slows] + [(slows, tempo, last, arrives), (last, arrives, None, None)]
    out = Tempos(sorted(kept + list(pieces.values()), key=lambda t: t[0]))
    out.holds = written.holds
    return out


def ending_is_written(xml: Path, written: Tempos, begin: Fraction) -> bool:
    """Whether the page says anything about the tempo from `begin` on (contract 0.10, D10): a tempo word
    or metronome mark, *rit.*, *accel.*, *a tempo* or a fermata, or a *rit.* or *accel.* that lasts
    until there (Q17) or longer. A tempo at the very start of the piece is its tempo, not an ending."""
    loud = set(LEVELS) | {"cresc", "dim", "cresc-end", "dim-end"}
    said = [at for _, _, at, name, _ in directions_from_musicxml(xml) if name not in loud and not name.startswith("arrive:")]
    # Where the music goes back, the tempo of the first time is said again.
    said += [at for at, m in zip(measure_starts(xml), page(xml).find("part").findall("measure")) if m.find("sound[@main]") is not None]
    waits = [end for _, end, _ in written.holds]
    bends = [until for _, _, until, _ in written if until is not None]
    return any(at >= begin and at > 0 for at in said) or any(end > begin for end in waits) or any(end >= begin for end in bends)


def note_starts(xml: Path) -> set[Fraction]:
    """Where a printed note is struck, on any staff: not a rest, a grace note or a tied-on note."""
    starts = set()
    for part in ET.parse(xml).getroot().iter("part"):
        divisions, measure_start = 1, 0
        for measure in part.findall("measure"):
            pos = longest = onset = measure_start
            for child in measure:
                if child.tag == "attributes":
                    divisions = int(child.findtext("divisions") or divisions)
                length = int(child.findtext("duration") or 0)
                if child.tag == "backup":
                    pos -= length
                elif child.tag == "forward":
                    pos += length
                elif child.tag == "note" and child.find("grace") is None:
                    if child.find("chord") is None:
                        onset = pos
                        pos += length
                    if child.find("rest") is None and "stop" not in {t.get("type") for t in child.findall("tie")}:
                        starts.add(Fraction(onset, 4 * divisions))
                longest = max(longest, pos)
            measure_start = longest
    return starts


def holds_of(xml: Path, tempos: Tempos) -> list[tuple[Fraction, Fraction, Fraction]]:
    """Where everyone waits (contract 0.9, D12). A fermata makes the written note or rest under it
    twice as long, but at most 2 seconds longer. The extra time falls between the start of the last
    note that starts under it, on any staff, and its end; an appoggiatura comes before its note
    there. Fermatas that end together make one hold. A MIDI file cannot say a tempo with more than
    2^24 - 1 microseconds a quarter note, so a very short last note waits less."""
    starts: set[Fraction] = set()
    held: dict[Fraction, Fraction] = {}
    for part in page(xml).iter("part"):
        divisions, measure_start = 1, 0
        # By staff and voice: the grace notes waiting for their note, and how much later that note starts.
        graces: dict[str, list[tuple[bool, Fraction]]] = {}
        later: dict[str, Fraction] = {}
        for measure in part.findall("measure"):
            pos = longest = onset = measure_start
            for child in measure:
                if child.tag == "attributes":
                    divisions = int(child.findtext("divisions") or divisions)
                elif child.tag == "backup":
                    pos -= int(child.findtext("duration"))
                elif child.tag == "forward":
                    pos += int(child.findtext("duration"))
                if child.tag != "note":
                    continue
                hand = child.findtext("staff") or "1"
                if is_trill_end(child):
                    continue
                if child.find("grace") is not None:
                    graces.setdefault(hand, []).append(printed_grace(child))
                    continue
                if child.find("chord") is None:
                    onset = pos
                    pos += int(child.findtext("duration"))
                    longest = max(longest, pos)
                    group = graces.pop(hand, [])
                    # One without a slash is an appoggiatura, and sounds its written length.
                    later[hand] = on_tick(group[0][1] * in_time(child)) if len(group) == 1 and not group[0][0] else Fraction(0)
                start = Fraction(onset, 4 * divisions)
                end = start + Fraction(int(child.findtext("duration")), 4 * divisions)
                if child.find("notations/fermata") is not None:
                    held[end] = min(start, held.get(end, start))
                if child.find("rest") is None and "stop" not in {tie.get("type") for tie in child.findall("tie")}:
                    starts.add(start + later[hand])
            measure_start = longest
    holds: list[tuple[Fraction, Fraction, Fraction]] = []
    for end, start in sorted(held.items()):
        last = max([t for t in starts if start <= t < end], default=start)
        begin = max(last, holds[-1][1] if holds else last)
        waits = seconds_at(tempos, end) - seconds_at(tempos, begin)
        extra = min(seconds_at(tempos, end) - seconds_at(tempos, start), 2)
        inside = [begin, end] + [t[0] for t in tempos if begin < t[0] < end]
        slowest = min(q for t in inside for q in ([tempo_at(tempos, t)] if t < end else []) + ([tempo_at(tempos, t, ends=True)] if t > begin else []))
        most = Fraction(math.floor(slowest * (2**24 - 1) / 60_000_000 * 10_000), 10_000)
        slower = max(Fraction(1), min(Fraction(math.floor((1 + extra / waits) * 10_000 + 0.5 + 1e-6), 10_000), most))
        holds.append((begin, end, slower))
    return holds


def written_out(tempos: list, at: Fraction) -> Fraction:
    """Where `at` would be if the extra time of the holds were written as longer notes."""
    return at + sum((max(Fraction(0), min(at, end) - begin) * (slower - 1) for begin, end, slower in getattr(tempos, "holds", [])), Fraction(0))


def on_the_page(tempos: list, place: Fraction) -> Fraction:
    """The other way, rounded down to a whole MIDI tick."""
    at = place
    for begin, end, slower in getattr(tempos, "holds", []):
        out = written_out(tempos, begin)
        if place > out:
            at = begin + (place - out) / slower if place <= written_out(tempos, end) else end + (place - written_out(tempos, end))
    return Fraction(math.floor(at * TICKS_PER_WHOLE), TICKS_PER_WHOLE)


def curve(stretch: tuple, at: Fraction) -> tuple[float, float]:
    """The tempo at `at` in a *rit.* or *accel.*, and the seconds from its start (contract 0.9, D11): with
    x from 0 to 1 and w the last tempo as a part of the first, the tempo is (1 + (w³ - 1)x)^(1/3) of
    the first one, and the time is the integral of its inverse."""
    start, first, end, last = stretch
    x = float((at - start) / (end - start))
    a = float(last / first) ** 3 - 1
    whole = float((end - start) * 4 * 60 / first)
    if a == 0:
        return float(first), whole * x
    return float(first) * (1 + a * x) ** (1 / 3), whole * 3 / (2 * a) * ((1 + a * x) ** (2 / 3) - 1)


def tempo_at(tempos: list[tuple], at: Fraction, ends: bool = False, held: bool = True) -> Fraction:
    """The tempo of what starts at `at`, to a hundredth; with `ends`, of what ends there, where a new one
    that starts at `at` does not count yet. In a hold it is slower, unless `held` is False."""
    for begin, end, slower in getattr(tempos, "holds", []) if held else []:
        if (begin < at <= end) if ends else (begin <= at < end):
            return tempo_at(tempos, at, ends, held=False) / slower
    if at <= 0:
        return tempos[0][1]
    stretch = [t for t in tempos if t[0] < at or (t[0] == at and not ends)][-1]
    start, first, end, last = stretch
    if end is None or at == start:
        return first
    return last if at >= end else Fraction(round(curve(stretch, at)[0] * 100), 100)


def seconds_at(tempos: list[tuple], at: Fraction) -> float:
    """When `at` sounds, in seconds from the start, after every wait."""
    total = 0.0
    for begin, end, slower in getattr(tempos, "holds", []):
        if at > begin:
            plain = list(tempos)
            total += (seconds_at(plain, min(at, end)) - seconds_at(plain, begin)) * float(slower - 1)
    for i, stretch in enumerate(tempos):
        until = min(at, tempos[i + 1][0]) if i + 1 < len(tempos) else at
        if until <= stretch[0]:
            continue
        total += float((until - stretch[0]) * 4 * 60 / stretch[1]) if stretch[2] is None else curve(stretch, until)[1]
    return total


def tempos_of_midi(mid: Path) -> list[tuple]:
    """The same from the MIDI file's tempo track, where every tempo is steady."""
    import mido

    found, now = {}, 0
    for msg in mido.MidiFile(str(mid)).tracks[0]:
        now += msg.time
        if msg.type == "set_tempo":
            found[Fraction(now, TICKS_PER_WHOLE)] = Fraction(60_000_000, msg.tempo)
    return [(at, tempo, None, None) for at, tempo in sorted(({Fraction(0): Fraction(120)} | found).items())]


def check_tempo(fixture: Path, out: Path) -> dict:
    """expected.tempo: `start seconds`, needed in every piece whose tempo changes (contract 0.9, section
    6). The score's tempos and the MIDI file's tempo track must both agree with it, to a thousandth
    of a second."""
    xml, mid, path = out / "score.musicxml", out / "score.mid", fixture / "expected.tempo"
    if not (xml.exists() and mid.exists()):
        return result("5-tempo", not path.exists(), "expected.tempo exists but there is no score" if path.exists() else "")
    try:
        both = [("score", tempos_of(xml)), ("MIDI file", tempos_of_midi(mid))]
    except ValueError as e:
        return result("5-tempo", False, str(e))
    if not path.exists():
        changes = any(len(tempos) > 1 or getattr(tempos, "holds", []) for _, tempos in both)
        return result("5-tempo", not changes, "the tempo changes but expected.tempo is missing" if changes else "")
    problems = []
    for line in path.read_text().splitlines():
        if line.strip() and not line.startswith("#"):
            start, want = line.split()
            for what, tempos in both:
                got = seconds_at(tempos, Fraction(start))
                if abs(got - float(want)) > 0.001:
                    problems.append(f"{what}: {start} is at {got:.3f} s, expected {want}")
    return result("5-tempo", not problems, "\n".join(problems[:8]))


def printed_graces(xml: Path) -> dict[str, list[tuple[bool, Fraction]]]:
    """Each grace note's slash and printed length (in whole notes), per staff, in document order.
    Read from the file itself: music21 reports every grace note as slashed."""
    out: dict[str, list[tuple[bool, Fraction]]] = {}
    for part in page(xml).iter("part"):
        waiting: dict[str, list[tuple[bool, Fraction]]] = {}
        for note in part.iter("note"):
            name = line_of(part, note)
            if is_trill_end(note):
                continue
            if note.find("grace") is not None:
                waiting.setdefault(name, []).append(printed_grace(note))
            elif note.find("chord") is None:
                out.setdefault(name, []).extend((slash, on_tick(length * in_time(note))) for slash, length in waiting.pop(name, []))
    return out


def in_time(note) -> Fraction:
    """What a tuplet makes of the printed lengths in it (contract 0.12, D1): 2/3 in a triplet. A grace
    note has no such sign; it goes with its note."""
    ratio = note.find("time-modification")
    return Fraction(int(ratio.findtext("normal-notes")), int(ratio.findtext("actual-notes"))) if ratio is not None else Fraction(1)


def printed_grace(note) -> tuple[bool, Fraction]:
    """A grace note's slash and printed length."""
    base = {"whole": 1, "half": 2, "quarter": 4, "eighth": 8, "16th": 16, "32nd": 32, "64th": 64}
    length = Fraction(1, base[note.findtext("type")]) * (2 - Fraction(1, 2 ** len(note.findall("dot"))))
    return note.find("grace").get("slash") == "yes", length


def modern_ornaments(fixture: Path) -> bool:
    """Whether the input asks for grace notes before the beat (contract 0.7, D9): its header line
    `ornaments modern`, or the same field in Core IR JSON. The score does not say."""
    if (fixture / "input.zy").exists():
        return re.search(r"^[ \t]*ornaments[ \t]+modern\b", (fixture / "input.zy").read_text(), re.M) is not None
    return json.loads((fixture / "input.ir.json").read_text()).get("ornaments") == "modern"


def has_final_rit(fixture: Path) -> bool:
    """Whether the input asks for a slower ending (contract 0.10, D16): its header line `final-rit on`,
    or the same field in Core IR JSON. The score does not say."""
    if (fixture / "input.zy").exists():
        return re.search(r"^[ \t]*final-rit[ \t]+on\b", (fixture / "input.zy").read_text(), re.M) is not None
    return json.loads((fixture / "input.ir.json").read_text()).get("final_rit", False)


def time_graces(notes: list, tempos: list, printed: list, modern: bool, rests: list, longer: dict, rolls: list, short) -> list:
    """When grace notes sound (contract 0.7, D6), worked out here from the score alone.

    A grace note has no time in the bar, so music21 gives it length 0 at its main note's offset.
    Acciaccaturas are played on the beat, one after another, each 1/16 of a second: at `tempo`
    quarter notes per minute that is tempo/960 of a quarter note. A group never takes more than
    half of the main note's first written piece; rounded down to whole MIDI ticks. A grace note on
    its own without a slash is an appoggiatura: it sounds the length it is printed with. `printed`
    holds each grace note's slash and printed length, in order. The main note (every note of a main
    chord) starts that much later and is that much shorter.

    With `modern`, acciaccaturas end where the main note starts, and the note, chord or rest before
    them on the staff is that much shorter (never by more than half of what it still sounds). With
    nothing before them, or no time there to borrow, they stay on the beat.

    `longer` is how much longer than printed the last note before a free bar's end sounds, by its place. After one
    that does not go on, or a rest, the empty end of the bar gives the time (contract 0.12, D6).

    A rolled chord, one of whose notes `rolls` marks (contract 0.14, D1), enters from the lowest note up, 1/16 of a second
    apart, in the first half of what sounds of it: `short` says what its marks leave. With `modern` its highest
    note is on the beat, and the others before it, after the grace notes, all of them together as a group of
    those. What a tie holds is not struck. How much later than the chord each enters is its `enters`."""
    ticks_per_quarter = TICKS_PER_WHOLE // 4
    out, waiting = [], []
    printed = list(printed)
    shifted = None  # (offset of the main note as written, how much later it now sounds)
    written = []  # the offset each entry of `out` is written at; None for a grace note
    own = [None if n.duration.isGrace else n.editorial.written_at for n, _ in notes]
    goes_on = lambda m: m.tie is not None and m.tie.type in ("stop", "continue")
    for i, (n, (bar, start, length)) in enumerate(notes):
        if n.duration.isGrace:
            waiting.append((n, bar, start))
            continue
        first_of_chord = i == 0 or own[i - 1] != start
        rolled = [notes[k][0] for k in range(i, len(notes)) if own[k] == start] if first_of_chord and i < len(rolls) and rolls[i] else []
        whole = range(i, i + len(rolled))
        rolled = [m for m in rolled if not goes_on(m)]
        lower = max(len(rolled) - 1, 0)
        long = len(waiting) == 1 and not printed[0][0]
        after = len(waiting) + lower if modern and not long else len(waiting)
        if after:
            group, printed = printed[: len(waiting)], printed[len(waiting) :]
            # The event before, for `modern`: the latest one written before the main note.
            last_note = max((w for w in written if w is not None and w < start), default=None)
            last_rest = max((r for r in rests if r["start"] < start), key=lambda r: r["start"], default=None)
            before = modern and not long and (last_note is not None or last_rest is not None)
            after = after if before else len(waiting)
            lender = []  # the notes of the event before, as indexes into `out`
            if before and (last_note is None or (last_rest is not None and last_rest["start"] > last_note)):
                since, before_bar = last_rest["start"], last_rest["bar"]
                source = on_tick(since + last_rest["length"]) - on_tick(since)
            elif before:
                lender = [k for k, w in enumerate(written) if w == last_note]
                before_bar, since, source = out[lender[0]][1]
                # A tied note is one event: all its pieces lend.
                k = lender[0]
                while len(lender) == 1 and out[k][0].tie is not None and out[k][0].tie.type in ("stop", "continue"):
                    k -= 1
                    since = out[k][1][1]
                    source += out[k][1][2]
                source = on_tick(since + source + longer.get(last_note, 0)) - on_tick(since)
                # A rolled chord lends from what its last note sounds.
                source -= max([out[k][0].editorial.enters for k in lender if "enters" in out[k][0].editorial] + [0])
            else:
                source = on_tick(start + length) - on_tick(start)
            if before:
                empty = start - max([o[1][1] + o[1][2] + longer.get(w, 0) for o, w in zip(out, written) if w is not None and w < start] + [r["start"] + r["length"] for r in rests if r["start"] < start])
                if empty > 0:
                    lender, source = [], on_tick(start) - on_tick(start - empty)
            first = int(source * TICKS_PER_WHOLE)
            # Before the beat the old tempo still holds, on the beat a new one that starts there.
            tempo = tempo_at(tempos, start, ends=bool(before))
            each = int(tempo * ticks_per_quarter / 960)
            if after * each > first // 2:
                each = (first // 2) // after
            if before and each == 0:
                # No time to borrow: on the beat, from the main note (contract 0.7, section 8, Q13).
                before = False
                first = int((on_tick(start + length) - on_tick(start)) * TICKS_PER_WHOLE)
                each = min(int(tempo_at(tempos, start) * ticks_per_quarter / 960), (first // 2) // max(len(waiting), 1))
            step = group[0][1] if long else Fraction(each, TICKS_PER_WHOLE)
            if before:
                total = after * step
                for k in lender:
                    m, (mbar, mstart, mlength) = out[k]
                    if lower and m.tie is not None and m.tie.type in ("start", "continue") and any(notes[w][0].pitch.midi == m.pitch.midi for w in whole):
                        continue  # a tie holds it through the roll
                    out[k] = (m, (mbar, mstart, mlength - total))
                for j, (g, _, _) in enumerate(waiting):
                    g.editorial.taken_from_before = True
                    out.append((g, (before_bar, start - total + j * step, step)))
                    written.append(None)
                for j, m in enumerate(rolled if lower else []):
                    m.editorial.enters = (j - lower) * step
                waiting, shifted = [], None
                out.append((n, (bar, start, length)))
                written.append(start)
                continue
            for j, (g, gbar, gstart) in enumerate(waiting):
                out.append((g, (gbar, gstart + j * step, step)))
                written.append(None)
            shifted = (start, len(waiting) * step) if waiting else None
            waiting = []
        elif shifted is not None and start != shifted[0]:
            shifted = None
        if lower:
            # On the beat, or right after the grace notes that are there.
            left = int((on_tick(start + length) - on_tick(start) - (shifted[1] if shifted else 0)) * TICKS_PER_WHOLE)
            left = min(short(k, left) for k in whole)
            each = min(int(tempo_at(tempos, start) * ticks_per_quarter / 960), (left // 2) // lower)
            for j, m in enumerate(rolled):
                m.editorial.enters = Fraction(j * each, TICKS_PER_WHOLE)
        written.append(start)
        if shifted is not None:
            # The main note, and every other note of a main chord at the same offset.
            out.append((n, (bar, start + shifted[1], length - shifted[1])))
        else:
            out.append((n, (bar, start, length)))
    return out


def rests_from_musicxml(xml: Path) -> list[dict]:
    """The rests music21 finds, with the style the file declares (`measure="yes"` is fullbar), and
    `hidden` for those that print nothing (contract 0.12, D4)."""
    import music21

    score = music21.converter.parse(str(page_file(xml)), format="musicxml")
    rows = []
    lines = [(part, name) for part in page(xml).iter("part") for name in staff_names_of(part)]
    for part, (part_el, line) in zip(score.parts, lines):
        styles = [
            None if n.tag == "forward" else "hidden" if n.get("print-object") == "no" else "fullbar" if n.find("rest").get("measure") == "yes" else "normal"
            for n in part_el.iter()
            if (n.tag == "forward" or n.tag == "note" and n.find("rest") is not None) and line_of(part_el, n) == line
        ]
        for i, r in enumerate(part.flatten().getElementsByClass(music21.note.Rest)):
            if i < len(styles) and styles[i] is None:
                continue  # music21 has a rest for the empty end of a voice in a free bar; the page has nothing
            rows.append({
                "staff": staff_of(line),
                "line": line,
                "bar": r.measureNumber,
                "start": exact(r.getOffsetInHierarchy(part)),
                "length": exact(r.quarterLength),
                "style": styles[i] if i < len(styles) else "?",
            })
        # A voice that is silent for a whole bar may not be in the file at all.
        starts = measure_starts(xml)
        for m, start, end in zip(part_el.findall("measure"), starts, starts[1:] + [score_end(xml)]):
            if not any(line_of(part_el, n) == line for n in m.findall("note")):
                rows.append({"staff": staff_of(line), "line": line, "bar": int(m.get("number")), "start": start, "length": end - start, "style": "hidden"})
    return rows


def printed_accidentals(xml: Path) -> dict[str, list[str | None]]:
    """The <accidental> printed on each note, per staff and voice, in document order."""
    out: dict[str, list[str | None]] = {}
    for part in page(xml).iter("part"):
        for note in part.iter("note"):
            if note.find("rest") is not None:
                continue
            acc = note.find("accidental")
            out.setdefault(line_of(part, note), []).append(acc.text if acc is not None else None)
    return out


def notes_from_midi(mid: Path, loudness: bool = False) -> list[dict]:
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
                # One hand may strike a key that the other holds: then the first struck is the first to end.
                open_notes.setdefault(msg.note, []).append((now, msg.velocity))
            elif msg.type in ("note_off", "note_on"):
                start, velocity = open_notes[msg.note].pop(0)
                rows.append(({"loudness": velocity} if loudness else {}) | {"staff": name, "start": Fraction(start, TICKS_PER_WHOLE), "length": Fraction(now - start, TICKS_PER_WHOLE), "key": msg.note})
    rows.sort(key=lambda r: (r["staff"], r["start"], r["key"]))
    return rows


def midi_end(mid: Path) -> Fraction:
    """Where the MIDI file ends, in whole notes: the longest track up to its end-of-track."""
    import mido

    f = mido.MidiFile(str(mid))
    return Fraction(max(sum(m.time for m in track) for track in f.tracks), TICKS_PER_WHOLE)


def score_end(xml: Path) -> Fraction:
    """Where the score ends, in whole notes: the end of its last bar (contract 0.4, T8)."""
    import music21

    score = music21.converter.parse(str(page_file(xml)), format="musicxml")
    return Fraction(score.highestTime) / 4


def heard(start: Fraction, length: Fraction) -> dict:
    """Where the MIDI file has what lasts from one place to another: both ends on a whole tick, so
    that no gap or overlap comes of the rounding (contract 0.12, D1)."""
    return {"start": on_tick(start), "length": on_tick(start + length) - on_tick(start)}


def first_ends_first(notes: list[dict]) -> list[dict]:
    """What a MIDI file can say of a key that one voice or hand strikes while the other holds it: which
    start and which end belong together it does not say, so the first struck is the first to end, as
    `notes_from_midi` reads it. A key that both hands strike at one moment sounds once, as long as the
    longer note and as loud as the louder one (0.12, Q17). Each note has a `staff` (its part), `start`,
    `length` and `key`."""
    out: list[dict] = []
    by_key: dict[tuple, list[dict]] = {}
    for n in notes:
        by_key.setdefault((n["staff"], n["key"]), []).append(n)
    for same in by_key.values():
        once: dict[Fraction, dict] = {}
        for n in same:
            other = once.setdefault(n["start"], n)
            once[n["start"]] = {**other, **{k: max(other[k], n[k]) for k in ("length", "loudness") if k in n}}
        same = sorted(once.values(), key=lambda n: n["start"])
        ends = sorted(n["start"] + n["length"] for n in same)
        out += [{**n, "length": end - n["start"]} for n, end in zip(same, ends)]
    return out


def check_reader(fixture: Path, out: Path) -> dict:
    expected_path = fixture / "expected.notes"
    rests_path = fixture / "expected.rests"
    xml, mid = out / "score.musicxml", out / "score.mid"
    if not expected_path.exists() and not rests_path.exists():
        if xml.exists():
            return result("5-reader", False, "outputs exist but expected.notes is missing")
        return result("5-reader", True, "skipped: error fixture, no score expected")
    if not (xml.exists() and mid.exists()):
        return result("5-reader", False, "expected results exist but score.musicxml or score.mid is missing")
    # A fixture that is only silence has expected.rests and no expected.notes.
    expected = load_expected(expected_path) if expected_path.exists() else []
    problems = []

    # Rests (contract 0.3, L8): the score's rests must equal expected.rests, and a score with
    # rests needs the file. No MIDI note may sound inside a rest.
    two = has_two_voices(xml)
    of_line = [r for r in rests_from_musicxml(xml) if r["style"] != "hidden"]
    got_rests = [{k: r[k] for k in r if k != "line"} for r in of_line]
    exp_rests = load_expected_rests(rests_path) if rests_path.exists() else []
    if two:
        # Two voices: by staff and place, whichever voice a rest is in.
        names = [staff_of(n) for n in staff_names(page(xml))]
        in_order = lambda r: (names.index(r["staff"]) if r["staff"] in names else 0, r["start"], r["length"])
        of_line, got_rests, exp_rests = (sorted(rows, key=in_order) for rows in (of_line, got_rests, exp_rests))
        expected.sort(key=lambda e: (*in_order(e)[:2], midi_of(*e["pitch"])))
    if got_rests and not rests_path.exists():
        problems.append("the score has rests but expected.rests is missing")
    for i in range(max(len(exp_rests), len(got_rests))):
        e = exp_rests[i] if i < len(exp_rests) else None
        g = got_rests[i] if i < len(got_rests) else None
        if e != g:
            problems.append(f"MusicXML rest {i + 1}: expected {fmt_rest(e) if e else 'nothing'}, got {fmt_rest(g) if g else 'nothing'}")
            break

    got = notes_from_musicxml(xml, modern_ornaments(fixture))
    for i, g in enumerate(got):
        for why in g.get("bad_tie", []):
            problems.append(f"MusicXML note {i + 1}: {why}")
    check_sign = any("sign" in r for r in expected)
    for i in range(max(len(expected), len(got))):
        e = expected[i] if i < len(expected) else None
        g = got[i] if i < len(got) else None
        if e is None or g is None:
            problems.append(f"MusicXML note {i + 1}: expected {fmt_row(e) if e else 'nothing'}, got {fmt_row(g) if g else 'nothing'}")
            continue
        keys = ["staff", "bar", "start", "length", "pitch"] + (["sign"] if check_sign and "sign" in e else [])
        if "key" in g:
            # A note an ornament plays is known by its key, not its spelling: no reader prints it.
            keys.remove("pitch")
            g["pitch"] = e["pitch"] if midi_of(*e["pitch"]) == g["key"] else ("C", 0, -1)
            if midi_of(*e["pitch"]) != g["key"]:
                problems.append(f"MusicXML note {i + 1}: expected {fmt_row(e)}, but the ornament plays key {g['key']}")
                continue
        if any(e[k] != g[k] for k in keys):
            g_show = {k: g[k] for k in [*keys, "pitch"]}
            problems.append(f"MusicXML note {i + 1}: expected {fmt_row(e)}, got {fmt_row(g_show)}")

    # As long as each note is printed, where that is not how long it sounds (contract 0.12, D6).
    if (fixture / "expected.printed").exists():
        want = load_expected(fixture / "expected.printed")
        show = lambda rows: "; ".join(fmt_row(r) for r in rows)
        read = [{k: r[k] for k in want[0]} for r in notes_from_musicxml(xml, modern_ornaments(fixture), rings=False)]
        if want != read:
            problems.append(f"the score prints {show(read)}, expected {show(want)}")

    midi = notes_from_midi(mid)
    exp_midi = sorted(
        first_ends_first([{"staff": part_of(e["staff"]), "key": midi_of(*e["pitch"])} | heard(e["start"], e["length"]) for e in expected]),
        key=lambda r: (r["staff"], r["start"], r["key"]),
    )
    if midi != exp_midi:
        for i in range(max(len(midi), len(exp_midi))):
            e = exp_midi[i] if i < len(exp_midi) else None
            g = midi[i] if i < len(midi) else None
            if e != g:
                problems.append(f"MIDI note {i + 1}: expected {e}, got {g}")
                break

    # The sound lasts as long as the score, so a rest at the end is heard (contract 0.4, T8).
    sound_ends, score_ends = midi_end(mid), score_end(xml)
    if sound_ends != score_ends:
        problems.append(f"the MIDI file ends at {sound_ends} but the score ends at {score_ends}")

    pools = {}
    for line in {r["line"] for r in of_line}:
        # The sound has one track per part, so for one staff of two, or one voice, first take away
        # the notes the others of that part are expected to play (contract 0.5, D3).
        staff = staff_of(line)
        others = [(*heard(e["start"], e["length"]).values(), midi_of(*e["pitch"])) for e in expected if part_of(e["staff"]) == part_of(staff) and e["staff"] != staff]
        others += [(*heard(g["start"], g["length"]).values(), g.get("key", midi_of(*g["pitch"]))) for g in got if g["staff"] == staff and g.get("held_by", g["line"]) != line]
        left = [n for n in midi if n["staff"] == part_of(staff)]
        # Those that overlap another note of their key may have its length (`first_ends_first`).
        for exactly in (True, False):
            missed = []
            for start, length, key in others:
                same = [n for n in left if (n["start"], n["key"]) == (start, key) and (n["length"] == length or not exactly)]
                left.remove(same[0]) if same else missed.append((start, length, key))
            others = missed
        pools[line] = left
    for r in of_line:
        pool = pools[r["line"]]
        # Grace notes before the beat after a rest take their time from its end (contract 0.7, D6).
        borrowed = [g["start"] for g in got if g.get("before_beat") and g["line"] == r["line"] and r["start"] < g["start"] < r["start"] + r["length"]]
        silent_until = min(borrowed, default=r["start"] + r["length"])
        for n in pool:
            if n["start"] < on_tick(silent_until) and on_tick(r["start"]) < n["start"] + n["length"]:
                problems.append(f"MIDI note {n['key']} sounds at {n['start']} inside the rest {fmt_rest(r)}")

    return result("5-reader", not problems, "\n".join(problems[:10]))


def check_performance(fixture: Path, out: Path) -> dict:
    """performance.mid against the performance worked out here from the printed score (contract 0.10,
    D6 to D11), and against expected.performance: `staff bar start length pitch loudness`, and
    expected.performance-tempo: `start seconds`."""
    layer = "5-performance"
    xml, mid, path = out / "score.musicxml", out / "performance.mid", fixture / "expected.performance"
    if not xml.exists():
        there = [p.name for p in (mid, path) if p.exists()]
        return result(layer, not there, f"there is no score, but there is {there}" if there else "")
    if not mid.exists():
        return result(layer, False, "there is a score but no performance.mid")
    problems = []
    romantic = romantic_of(fixture, xml)
    xml.with_name("romantic.json").unlink(missing_ok=True)
    if romantic is not None:
        xml.with_name("romantic.json").write_text(json.dumps(sorted(romantic.free)))
    score = notes_from_musicxml(xml, modern_ornaments(fixture), performed=True, romantic=romantic)
    # For the listening check, in the order of expected.notes.
    (out / "performance.json").write_text(json.dumps([[str(n["length"]), n["loudness"]] for n in score]))
    rows = [(n["staff"], n["bar"], n["start"], n["length"], n.get("key", midi_of(*n["pitch"])), n["loudness"]) for n in score]
    sound = sorted((n["staff"], n["start"], n["length"], n["key"], n["loudness"]) for n in notes_from_midi(mid, loudness=True))
    lists = [("the score, played by the rules", rows)]
    if path.exists():
        expected = []
        for line in path.read_text().splitlines():
            if line.strip() and not line.startswith("#"):
                staff, bar, start, length, pitch, loudness = line.split()
                expected.append((staff, int(bar), Fraction(start), Fraction(length), midi_of(*parse_pitch(pitch)), int(loudness)))
        lists.append(("expected.performance", expected))
        if sorted(expected) != sorted(rows):
            problems.append("expected.performance is not what the score gives by the rules")
    show = lambda r: " ".join(map(str, r)) if r else "nothing"
    for what, wanted in lists:
        want = [{"staff": part_of(staff), "key": key, "loudness": v} | heard(start, length) for staff, _, start, length, key, v in wanted]
        want = sorted((n["staff"], n["start"], n["length"], n["key"], n["loudness"]) for n in first_ends_first(want))
        for i in range(max(len(want), len(sound))):
            e, g = (r[i] if i < len(r) else None for r in (want, sound))
            if e != g:
                problems.append(f"performance.mid, note {i + 1}: {what} has {show(e)}, got {show(g)}")
                break
    # The seconds, wherever a note starts and at every barline, to a thousandth (D9).
    played, wanted = tempos_of_midi(mid), performed_tempos(xml, has_final_rit(fixture))
    for at in sorted({on_tick(at) for at in note_starts(xml)} | {start for start, _ in bar_starts(xml)} | {score_end(xml)}):
        want, got = seconds_at(wanted, at), seconds_at(played, at)
        if abs(want - got) > 0.001:
            problems.append(f"performance.mid: {at} is at {got:.4f} s, by the rules at {want:.4f} s")
            break
    listed = fixture / "expected.performance-tempo"
    for line in listed.read_text().splitlines() if listed.exists() else []:
        if line.strip() and not line.startswith("#"):
            start, want = line.split()
            for what, tempos in (("the score, played by the rules", wanted), ("performance.mid", played)):
                got = seconds_at(tempos, Fraction(start))
                if abs(got - float(want)) > 0.001:
                    problems.append(f"{what}: {start} is at {got:.3f} s, expected {want}")
    if midi_end(mid) != score_end(xml):
        problems.append(f"performance.mid ends at {midi_end(mid)} but the score ends at {score_end(xml)}")
    return result(layer, not problems, "\n".join(problems))


# ---------- layer 6: diagnostics ----------

def names_from_musicxml(xml: Path) -> list[dict]:
    """Every `<harmony>` of the score (contract 0.6, D12), read straight from the XML with no
    help from the compiler: the staff, the bar number, the start counted in whole notes from the
    beginning of the piece, and the text a reader prints (root letter and sign, the `text` of its
    kind, `/` and the bass)."""
    root = ET.parse(xml).getroot()
    sign = {"1": "#", "-1": "b", "2": "##", "-2": "bb"}

    def pitch_class(el) -> str:
        step = el.findtext(f"{el.tag.split('-')[0]}-step")
        alter = el.findtext(f"{el.tag.split('-')[0]}-alter")
        return step + sign.get(str(int(float(alter))) if alter else "", "")

    rows = []
    for part_el in root.iter("part"):
        staff = part_el.get("id")
        staves = part_el.find(".//staves")
        if staves is not None and int(staves.text) > 1:
            staff = f"{part_el.get('id')}.rh"
        divisions, measure_start = 1, 0
        for measure in part_el.findall("measure"):
            pos = measure_start
            for child in measure:
                if child.tag == "attributes":
                    d = child.findtext("divisions")
                    if d:
                        divisions = int(d)
                elif child.tag == "note":
                    if child.find("chord") is None:
                        pos += int(child.findtext("duration") or 0)
                elif child.tag == "backup":
                    pos -= int(child.findtext("duration"))
                elif child.tag == "forward":
                    pos += int(child.findtext("duration"))
                elif child.tag == "harmony":
                    kind = child.find("kind")
                    text = pitch_class(child.find("root")) + (kind.get("text") or "")
                    bass = child.find("bass")
                    if bass is not None:
                        text += "/" + pitch_class(bass)
                    rows.append({"staff": staff, "bar": int(measure.get("number")), "start": Fraction(pos, 4 * divisions), "text": text})
            measure_start = pos
    return rows


def check_names(fixture: Path, out: Path) -> dict:
    """expected.names: `staff bar start text` per printed chord name, or the one word `none`."""
    xml = out / "score.musicxml"
    path = fixture / "expected.names"
    got = names_from_musicxml(xml) if xml.exists() else []
    if not path.exists():
        if got:
            return result("5-names", False, "the score prints chord names but expected.names is missing")
        return result("5-names", True)
    expected = []
    for line in path.read_text().splitlines():
        line = line.strip()
        if not line or line.startswith("#") or line == "none":
            continue
        cols = line.split()
        expected.append({"staff": cols[0], "bar": int(cols[1]), "start": Fraction(cols[2]), "text": cols[3]})
    fmt = lambda r: f"{r['staff']} bar {r['bar']} start {r['start']} {r['text']}"
    problems = []
    for i in range(max(len(expected), len(got))):
        e = expected[i] if i < len(expected) else None
        g = got[i] if i < len(got) else None
        if e != g:
            problems.append(f"name {i + 1}: expected {fmt(e) if e else 'nothing'}, got {fmt(g) if g else 'nothing'}")
    return result("5-names", not problems, "\n".join(problems[:6]))


def check_clefs(fixture: Path, out: Path) -> dict:
    """The guitar's clef, and only the guitar's, is a treble clef with an 8 below (contract 0.10, D2).
    music21 reads the pitch that sounds with or without the 8, so check_reader cannot see it missing. Every other
    staff has treble and bass clefs, and none that is there already (contract 0.12, D9). expected.clefs, needed
    when a staff has another clef than its instrument's, or a second one, has `staff bar start clef` for all of them."""
    xml, path = out / "score.musicxml", fixture / "expected.clefs"
    if not xml.exists():
        return result("5-clef", not path.exists(), "expected.clefs exists but there is no score" if path.exists() else "")
    root = ET.parse(xml).getroot()
    programs = {p.get("id"): p.findtext("midi-instrument/midi-program") for p in root.iter("score-part")}
    problems, lines, unusual = [], [], False
    for part in root.iter("part"):
        program, staves = programs[part.get("id")], int(part.findtext(".//staves") or 1)
        guitar = program == "25"
        clefs = [(c.findtext("sign"), c.findtext("line"), c.findtext("clef-octave-change")) for c in part.iter("clef")]
        if guitar and clefs != [("G", "2", "-1")]:
            problems.append(f"{part.get('id')}: a guitar has one clef, a G clef on line 2 with an 8 below, got {clefs}")
        if guitar:
            continue
        if any(octave is not None for _, _, octave in clefs):
            problems.append(f"{part.get('id')}: only the guitar's clef has an 8, got {clefs}")
        divisions, start = int(part.findtext("measure/attributes/divisions")), 0
        found: dict[int, list[str]] = {n: [] for n in range(1, staves + 1)}
        for measure in part.findall("measure"):
            pos = longest = start
            for el in measure:
                if el.tag == "backup":
                    pos -= int(el.findtext("duration"))
                elif el.tag == "forward" or el.tag == "note" and el.find("chord") is None:
                    pos += int(el.findtext("duration") or 0)
                for clef in el.findall("clef"):
                    n = int(clef.get("number") or 1)
                    staff = part.get("id") if staves == 1 else f"{part.get('id')}.{'rh' if n == 1 else 'lh'}"
                    name = {("G", "2"): "treble", ("F", "4"): "bass"}.get((clef.findtext("sign"), clef.findtext("line")), "unknown")
                    if found[n] and found[n][-1] == name:
                        problems.append(f"{staff} bar {measure.get('number')}: a second {name} clef changes nothing")
                    found[n].append(name)
                    lines.append(f"{staff} {measure.get('number')} {Fraction(pos, 4 * divisions)} {name}")
                longest = max(longest, pos)
            start = longest
        for n, names in found.items():
            unusual |= names != ["bass" if n == 2 or program == "43" else "treble"]
    if path.exists():
        expected = [" ".join(l.split()) for l in path.read_text().splitlines() if l.strip() and not l.startswith("#")]
        if sorted(expected) != sorted(lines):
            problems.append(f"expected.clefs has {'; '.join(expected)}\nthe score has {'; '.join(lines)}")
    elif unusual:
        problems.append("a staff changes its clef but expected.clefs is missing")
    return result("5-clef", not problems, "\n".join(problems))


def check_loudness(fixture: Path, out: Path) -> dict:
    """expected.loudness: `staff bar start pitch loudness` for every note, needed when one is not
    as loud as a plain note (contract 0.9, section 6). The score's marks, read by D2, and the MIDI
    file must both agree with it."""
    xml, mid, path = out / "score.musicxml", out / "score.mid", fixture / "expected.loudness"
    if not (xml.exists() and mid.exists()):
        return result("5-loudness", not path.exists(), "expected.loudness exists but there is no score" if path.exists() else "")
    midi = notes_from_midi(mid, loudness=True)
    marked = any(louder({t for t, _ in touch}) != PLAIN for notes in printed_touches(xml).values() for touch in notes)
    marked = marked or any(LEVELS.get(word, PLAIN) != PLAIN or word in ("cresc", "dim") for _, _, _, word, _ in directions_from_musicxml(xml))
    marked = marked or any("softer" in slurred for notes in printed_slurs(xml).values() for slurred in notes)
    if not path.exists():
        if marked or any(n["loudness"] != PLAIN for n in midi):
            return result("5-loudness", False, "a note is not as loud as a plain one but expected.loudness is missing")
        return result("5-loudness", True)
    expected = []
    for line in path.read_text().splitlines():
        if line.strip() and not line.startswith("#"):
            staff, bar, start, pitch, loudness = line.split()
            expected.append((staff, int(bar), Fraction(start), midi_of(*parse_pitch(pitch)), int(loudness)))
    problems = []
    score = [(g["staff"], g["bar"], g["start"], g.get("key", midi_of(*g["pitch"])), g["loudness"]) for g in notes_from_musicxml(xml, modern_ornaments(fixture))]
    sound = sorted((n["staff"], n["start"], n["key"], n["loudness"]) for n in midi)
    # A key that both hands strike at one moment sounds once, as loud as the louder one (contract 0.12, D3 and Q17).
    once: dict[tuple, int] = {}
    for staff, _, start, key, loudness in expected:
        struck = (part_of(staff), on_tick(start), key)
        once[struck] = max(once.get(struck, 0), loudness)
    both = [("score", sorted(expected), sorted(score)), ("MIDI file", sorted((*struck, loudness) for struck, loudness in once.items()), sound)]
    for what, want, got in both:
        for i in range(max(len(want), len(got))):
            e, g = (rows[i] if i < len(rows) else None for rows in (want, got))
            if e != g:
                show = lambda r: " ".join(map(str, r)) if r else "nothing"
                problems.append(f"{what}, note {i + 1}: expected {show(e)}, got {show(g)}")
                break
    return result("5-loudness", not problems, "\n".join(problems))


def marks_from_musicxml(xml: Path) -> list[tuple]:
    """Every ornament and finger number of the score (contract 0.8, D10), and every mark of
    contract 0.9 (D14; a chord's once, at its lowest note), read straight from the XML: the staff, the bar, the written start in whole notes, the pitch, the mark and its side."""
    sign = {-2: "bb", -1: "b", 0: "", 1: "#", 2: "##"}
    rows = []
    touches = {staff: iter(notes) for staff, notes in printed_touches(xml).items()}
    for part_el in page(xml).iter("part"):
        divisions, measure_start = 1, 0
        # Where each slur that is open started: a reader joins a start and a stop by their number,
        # so two open at once need two numbers, and a slur has both ends on one staff.
        open_slurs: dict[str, str] = {}
        for measure in part_el.findall("measure"):
            pos, onset, longest = measure_start, measure_start, measure_start
            for child in measure:
                if child.tag == "attributes":
                    divisions = int(child.findtext("divisions") or divisions)
                elif child.tag == "backup":
                    pos -= int(child.findtext("duration"))
                elif child.tag == "forward":
                    pos += int(child.findtext("duration"))
                elif child.tag == "note":
                    if child.find("chord") is None:
                        onset = pos
                        pos += int(child.findtext("duration") or 0)
                    longest = max(longest, pos)
                    staff = line_of(part_el, child)
                    marks = [(ORNAMENTS.get(o.tag, o.tag if o.tag != "accidental-mark" else f"small-{o.text}"), o.get("placement") or "unplaced") for o in child.findall("notations/ornaments/*") if o.tag != "wavy-line"]
                    marks += [(f"finger={f.text}", f.get("placement") or "unplaced") for f in child.findall("notations/technical/fingering")]
                    for slur in child.findall("notations/slur"):
                        number, starts = slur.get("number") or "1", slur.get("type") == "start"
                        joined = number not in open_slurs if starts else open_slurs.pop(number, None) == staff
                        if starts:
                            open_slurs[number] = staff
                        name = ("slur-start" if starts else "slur-end") if joined else "slur-crossed"
                        marks.append((name, slur.get("placement") or "-"))
                    if child.find("rest") is None:
                        touch = next(touches[staff])
                        marks += [t for t in touch if t[1] != "between"] if child.find("chord") is None else []
                    else:  # a rest has no pitch; it is written `r`
                        marks += [("fermata", fermata_side(f)) for f in child.findall("notations/fermata")]
                    for mark, place in marks:
                        pitch = "r" if child.find("rest") is not None else child.findtext("pitch/step") + sign[int(child.findtext("pitch/alter") or 0)] + child.findtext("pitch/octave")
                        rows.append((staff_of(staff), int(measure.get("number")), Fraction(onset, 4 * divisions), pitch, mark, place))
            measure_start = longest
    return rows


def check_marks(fixture: Path, out: Path) -> dict:
    """expected.marks: `staff bar start pitch mark place` per printed ornament, finger number or mark."""
    xml = out / "score.musicxml"
    path = fixture / "expected.marks"
    got = sorted(marks_from_musicxml(xml)) if xml.exists() else []
    if not path.exists():
        if got:
            return result("5-marks", False, "the score prints ornaments, fingers or marks but expected.marks is missing")
        return result("5-marks", True)
    expected = []
    for line in path.read_text().splitlines():
        if line.strip() and not line.startswith("#"):
            staff, bar, start, pitch, mark, place = line.split()
            expected.append((staff, int(bar), Fraction(start), pitch, mark, place))
    show = lambda rows: "; ".join(" ".join(map(str, r)) for r in rows) or "nothing"
    missing, extra = [r for r in expected if r not in got], [r for r in got if r not in expected]
    ok = sorted(expected) == got
    return result("5-marks", ok, "" if ok else f"missing from the score: {show(missing)}\nnot expected: {show(extra)}")


def check_wavy_lines(out: Path) -> dict:
    """A trill on a tied note has a wavy line from its sign to the last note of the tie, and nothing else has
    one (contract 0.13, D9). Two that are open at once in a part have two numbers."""
    xml, problems = out / "score.musicxml", []
    if not xml.exists():
        return result("5-wavy-lines", True)
    for part in page(xml).iter("part"):
        name_of = lambda el: "".join(el.findtext(f"pitch/{t}") or "" for t in ("step", "alter", "octave"))
        waiting: dict[str, str] = {}  # the pitch of the tied trill of each voice
        lines: dict[str, str] = {}  # the voice of each line that is open, by its number
        for measure in part.findall("measure"):
            for el in measure.findall("note"):
                if el.find("rest") is not None or el.find("grace") is not None:
                    continue
                voice, pitch, ties = line_of(part, el), name_of(el), {t.get("type") for t in el.findall("tie")}
                want = []
                if el.find("notations/ornaments/trill-mark") is not None and "start" in ties:
                    want, waiting[voice] = ["start"], pitch
                elif "stop" in ties and waiting.get(voice) == pitch and "start" not in ties:
                    want = ["stop"]
                    del waiting[voice]
                drawn = el.findall("notations/ornaments/wavy-line")
                where = f"{voice}, bar {measure.get('number')}, {pitch}"
                if [w.get("type") for w in drawn] != want:
                    problems.append(f"{where}: the wavy line is {[w.get('type') for w in drawn]}, expected {want}")
                for w in drawn:
                    number, starts = w.get("number") or "1", w.get("type") == "start"
                    if (number in lines) if starts else (lines.pop(number, None) != voice):
                        problems.append(f"{where}: wavy line {number} is not told apart from another")
                    if starts:
                        lines[number] = voice
                        sign = el.find("notations/ornaments/trill-mark")
                        if w.get("placement") != sign.get("placement"):
                            problems.append(f"{where}: the wavy line is not on the side of its trill")
        problems += [f"{voice}: a wavy line does not end" for voice in lines.values()]
    return result("5-wavy-lines", not problems, "\n".join(problems[:8]))


def check_directions(fixture: Path, out: Path) -> dict:
    """expected.directions: `staff bar start mark place` per printed dynamic, and per end of a hairpin."""
    xml, path = out / "score.musicxml", fixture / "expected.directions"
    got = sorted(directions_from_musicxml(xml, drawn=True)) if xml.exists() else []
    if not path.exists():
        return result("5-directions", not got, "the score prints dynamics, hairpins or tempos but expected.directions is missing" if got else "")
    expected = []
    for line in path.read_text().splitlines():
        if line.strip() and not line.startswith("#"):
            staff, bar, start, mark, place = line.split()
            expected.append((staff, int(bar), Fraction(start), mark, place))
    show = lambda rows: "; ".join(" ".join(map(str, r)) for r in rows) or "nothing"
    ok = sorted(expected) == got
    # Words for the player, and those that say where the music goes, are in italics (Q11 of contract 0.13).
    signs = [d for d in page(xml).iter("direction")] if xml.exists() else []
    upright = [w.text for d in signs for w in d.findall("direction-type/words") if not is_italic(w) and (w in way_words(d) or not is_for_everyone(d))]
    problems = [] if ok else [f"expected {show(sorted(expected))}\ngot {show(got)}"]
    problems += [f"not in italics: {', '.join(upright)}"] if upright else []
    return result("5-directions", not problems, "\n".join(problems))


def check_sections(fixture: Path, out: Path) -> dict:
    """expected.sections: `bar text` for every name in a box (contract 0.14, D4). Each stands once, above the first
    staff of the first part, at the beginning of its bar."""
    layer, xml, path = "5-sections", out / "score.musicxml", fixture / "expected.sections"
    got, problems = [], []
    for nth, part in enumerate(page(xml).iter("part") if xml.exists() else []):
        for label, measure in zip(bar_labels(part), part.findall("measure")):
            for child, pos in zip(measure, ends_of(measure)):
                for name in child.findall("direction-type/rehearsal") if child.tag == "direction" else []:
                    got.append(f"{label} {name.text}")
                    above = child.get("placement") == "above" and child.findtext("staff") in (None, "1")
                    if nth or pos or not above or name.get("enclosure") != "square" or name.get("halign") != "left":
                        problems.append(f"{name.text} is not in a box above the first staff that starts where bar {label} does")
    want = [l.strip() for l in path.read_text().splitlines() if l.strip() and not l.startswith("#")] if path.exists() else []
    if got != want:
        problems.append(f"the score has the sections {got}, expected {want}")
    return result(layer, not problems, "\n".join(problems))


# ---------- beams (contract 0.11, D1) ----------

BEAM_LINES = {"eighth": 1, "16th": 2, "32nd": 3, "64th": 4}


def beat_of(at: Fraction, beats: int, unit: int) -> tuple[int, Fraction, Fraction]:
    """The beat a place in the bar belongs to: its number, its start and its length. A bar in free time that
    is longer than its time signature counts on as if another began there (contract 0.12, D6)."""
    if unit >= 8:
        size = Fraction(3 if beats % 3 == 0 else 2, unit)
        count = max(1, beats // (3 if beats % 3 == 0 else 2))
    else:
        size, count = Fraction(1, 4), beats * 4 // unit
    whole = Fraction(beats, unit)
    before = at // whole
    at -= before * whole
    number = min(int(at / size), count - 1)  # an odd eighth or sixteenth belongs to the last beat
    return before * count + number, before * whole + number * size, (whole - number * size if number == count - 1 else size)


def joined(a: dict, b: dict, bar: list[dict], beats: int, unit: int) -> bool:
    """Whether a beam goes from one note of a bar to the next one."""
    if not (a["lines"] and b["lines"]):
        return False
    # A small note and a usual one have no beam together (contract 0.12, D7).
    if a["small"] != b["small"]:
        return False
    # A tuplet has a beam of its own (contract 0.12, D1).
    if a["tuplet"] is not None or b["tuplet"] is not None:
        return a["tuplet"] == b["tuplet"]
    one, two = beat_of(a["at"], beats, unit), beat_of(b["at"], beats, unit)
    if one[0] == two[0]:
        return True
    span = {(2, 4): Fraction(1, 2), (4, 4): Fraction(1, 2), (3, 4): Fraction(3, 4)}.get((beats, unit), Fraction(1, 2) if unit == 2 else None)
    if span is None or one[1] // span != two[1] // span:
        return False
    for number, start, length in (one, two):
        inside = [x for x in bar if start <= x["at"] < start + length]
        if any(x["length"] < Fraction(1, 8) or x["dotted"] or x["tuplet"] is not None for x in inside):
            return False
        # In 3/4 only a beat of two eighths joins, so that the bar does not look like 6/8.
        if (beats, unit) == (3, 4) and [(x["length"], bool(x["lines"])) for x in inside] != [(Fraction(1, 8), True)] * 2:
            return False
    return True


def beams_for(run: list[int]) -> list[list[tuple[str, str]]]:
    """The `<beam>` elements of each note under one beam, from how many lines each note has."""
    out: list[list[tuple[str, str]]] = [[] for _ in run]
    if len(run) < 2:
        return out
    for line in range(1, max(run) + 1):
        i = 0
        while i < len(run):
            stop = i
            while stop < len(run) and run[stop] >= line:
                stop += 1
            if stop - i == 1:
                out[i].append((str(line), "forward hook" if i == 0 else "backward hook"))
            for k in range(i, stop) if stop - i > 1 else ():
                out[k].append((str(line), "begin" if k == i else "end" if k == stop - 1 else "continue"))
            i = max(stop, i + 1)
    return out


def check_beams(fixture: Path, out: Path) -> dict:
    """Every beam of the score is worked out here from its printed notes and compared, grace notes
    too. expected.beams, where it exists, has `staff bar` and the notes, those under one beam in
    square brackets; a chord has brackets of its own."""
    xml, path = out / "score.musicxml", fixture / "expected.beams"
    if not xml.exists():
        return result("5-beams", not path.exists(), "expected.beams exists but there is no score" if path.exists() else "")
    problems, lines = [], []
    sign = {"-2": "bb", "-1": "b", "1": "#", "2": "##"}
    for part in page(xml).iter("part"):
        divisions, beats, unit = 1, 4, 4
        names = staff_names_of(part)
        for measure in part.findall("measure"):
            divisions = int(measure.findtext("attributes/divisions") or divisions)
            beats = int(measure.findtext("attributes/time/beats") or beats)
            unit = int(measure.findtext("attributes/time/beat-type") or unit)
            for number in range(1, len(names) + 1):
                staff = label(names[number - 1], names)
                # An upbeat, or the part of a bar behind a sign, is counted from the end of its bar (0.13, D3).
                begins = Fraction(beats, unit) - Fraction(max(ends_of(measure), default=0), 4 * divisions) if is_later_part(measure) else Fraction(0)
                place, at, bar, graces = f"{staff} bar {measure.get('number')}", begins, [], [[]]
                tuplet, count = None, 0
                for note in measure.findall("note"):
                    if int(note.findtext("staff") or 1) != number:
                        continue
                    name = "_" if note.get("print-object") == "no" else "r" if note.find("rest") is not None else note.findtext("pitch/step") + sign.get(note.findtext("pitch/alter"), "")
                    got = [(b.get("number"), b.text) for b in note.findall("beam")]
                    if note.find("chord") is not None:
                        bar[-1]["name"] = f"[{bar[-1]['name'].strip('[]')} {name}]"
                        problems += [f"{place}: a beam on a later note of a chord"] if got else []
                        continue
                    lines_here = BEAM_LINES.get(note.findtext("type"), 0) if name not in ("r", "_") else 0
                    if note.find("grace") is not None:
                        # The end of a trill has a beam of its own, apart from the next note's grace notes.
                        if graces[-1] and graces[-1][-1]["end"] != is_trill_end(note):
                            graces.append([])
                        graces[-1].append({"end": is_trill_end(note), "lines": lines_here, "got": got, "name": name})
                        continue
                    graces.append([])
                    length = Fraction(int(note.findtext("duration")), 4 * divisions)
                    ends = {t.get("type") for t in note.findall("notations/tuplet")}
                    if "start" in ends:
                        tuplet, count = count, count + 1
                    bar.append({"at": at, "length": length, "lines": lines_here, "dotted": note.find("dot") is not None, "got": got, "name": name, "tuplet": tuplet, "small": is_small(note)})
                    tuplet = None if "stop" in ends else tuplet
                    at += length
                runs: list[list[dict]] = []
                for i, note in enumerate(bar):
                    if i and joined(bar[i - 1], note, bar, beats, unit):
                        runs[-1].append(note)
                    else:
                        runs.append([note])
                for run in runs + [g for g in graces if g]:
                    for note, want in zip(run, beams_for([n["lines"] for n in run])):
                        if note["got"] != want:
                            problems.append(f"{place}: {note['name']} has the beams {note['got']}, the rules give {want}")
                if all(n["name"] == "_" for n in bar):
                    continue  # this voice is not printed in this bar
                text = [" ".join(n["name"] for n in run) for run in runs]
                lines.append(f"{staff} {measure.get('number')} " + " ".join(f"[{t}]" if len(run) > 1 else t for t, run in zip(text, runs)))
    if path.exists():
        expected = [l.strip() for l in path.read_text().splitlines() if l.strip() and not l.startswith("#")]
        if sorted(expected) != sorted(lines):
            problems.append(f"expected.beams has {'; '.join(expected)}\nthe score's notes give {'; '.join(lines)}")
    return result("5-beams", not problems, "\n".join(problems[:10]))


def check_tuplets(fixture: Path, out: Path) -> dict:
    """Every tuplet of the score, read from its printed notes and rests by the rules of contract 0.12
    (D1, and D2 for runs): each printed length times the ratio is the time it takes; a group lies in one bar, takes all
    of its notes' time and has one ratio; it is full, a multiple of as many notes as its number says
    of its shortest length; and it has a bracket, unless one beam joins all of it. expected.tuplets,
    needed when there is one, has `staff bar start length notes:time number sign`, the sign being
    `beam` or `bracket`."""
    xml, path = out / "score.musicxml", fixture / "expected.tuplets"
    if not xml.exists():
        return result("5-tuplets", not path.exists(), "expected.tuplets exists but there is no score" if path.exists() else "")
    base = {"whole": 1, "half": 2, "quarter": 4, "eighth": 8, "16th": 16, "32nd": 32, "64th": 64}
    problems, lines = [], []
    starts = measure_starts(xml)
    for part in page(xml).iter("part"):
        divisions, names = 1, staff_names_of(part)
        for measure, start in zip(part.findall("measure"), starts):
            divisions, number = int(measure.findtext("attributes/divisions") or divisions), int(measure.get("number"))
            for hand in range(1, len(names) + 1):
                staff = label(names[hand - 1], names)
                place, at, group = f"{staff} bar {number}", start, None
                for note in measure.findall("note"):
                    if int(note.findtext("staff") or 1) != hand:
                        continue
                    ratio, signs = in_time(note), note.findall("notations/tuplet")
                    if note.find("grace") is not None:
                        problems += [f"{place}: a grace note with the sign of a tuplet"] if signs or ratio != 1 else []
                        continue
                    lasts = Fraction(int(note.findtext("duration")), 4 * divisions)
                    if note.find("type") is not None:
                        printed = Fraction(1, base[note.findtext("type")]) * (2 - Fraction(1, 2 ** len(note.findall("dot"))))
                        if printed * ratio != lasts:
                            problems.append(f"{place}: a note printed as {printed} in a tuplet of {ratio} takes {lasts}")
                    if note.find("chord") is not None:
                        problems += [f"{place}: a tuplet's sign on a later note of a chord"] if signs else []
                        continue
                    if any(s.get("type") == "start" for s in signs):
                        problems += [f"{place}: a tuplet inside another"] if group else []
                        sign = next(s for s in signs if s.get("type") == "start")
                        group = {"from": at, "ratio": ratio, "said": (note.findtext("time-modification/actual-notes"), note.findtext("time-modification/normal-notes")), "sign": sign, "notes": []}
                    if (group["ratio"] if group else 1) != ratio:
                        problems.append(f"{place}: a note at {at} has the ratio {ratio}, its tuplet {group['ratio'] if group else 'none'}")
                    at += lasts
                    if group is None:
                        continue
                    group["notes"].append((base.get(note.findtext("type"), 1), lasts, note))
                    if any(s.get("type") == "stop" for s in signs):
                        notes, time = group["said"]
                        shortest = Fraction(1, max(b for b, _, _ in group["notes"]))
                        # A run may print the number of its notes where the ratio has another (D2):
                        # three quarters in 5/8 are 6:5 and a 3.
                        says = group["sign"].findtext("tuplet-actual/tuplet-number") or notes
                        full = shortest * group["ratio"] * int(says)
                        if (at - group["from"]) % full != 0:
                            problems.append(f"{place}: the tuplet at {group['from']} is not filled")
                        first_beams = [n.findtext("beam[@number='1']") for _, _, n in group["notes"]]
                        one_beam = len(first_beams) > 1 and first_beams == ["begin"] + ["continue"] * (len(first_beams) - 2) + ["end"]
                        bracket, shows = group["sign"].get("bracket"), group["sign"].get("show-number")
                        if bracket != ("no" if one_beam else "yes"):
                            problems.append(f"{place}: the tuplet at {group['from']} has bracket={bracket}, with the beams {first_beams}")
                        shown = {"actual": says, "both": f"{says}:{time}"}.get(shows, "none")
                        lines.append(f"{staff} {number} {group['from']} {at - group['from']} {notes}:{time} {shown} {'bracket' if bracket == 'yes' else 'beam'}")
                        group = None
                if group is not None:
                    problems.append(f"{place}: the tuplet at {group['from']} does not end in its bar")
    if path.exists():
        expected = [l.strip() for l in path.read_text().splitlines() if l.strip() and not l.startswith("#")]
        if sorted(expected) != sorted(lines):
            problems.append(f"expected.tuplets has {'; '.join(expected)}\nthe score has {'; '.join(lines) or 'nothing'}")
    elif lines:
        problems.append("the score has tuplets but expected.tuplets is missing")
    return result("5-tuplets", not problems, "\n".join(problems[:10]))


# ---------- two voices (contract 0.12, D3) ----------

SIGNS = {"flat-flat": -2, "flat": -1, "natural": 0, "sharp": 1, "double-sharp": 2}


def is_small(note) -> bool:
    """Whether a note or rest is printed at the size of a grace note (contract 0.12, D7). A rest for the
    whole bar has no `<type>` to say it, and has `<cue/>`."""
    kind = note.find("type")
    return note.find("cue") is not None if kind is None else kind.get("size") == "cue"


def check_small(fixture: Path, out: Path) -> dict:
    """What the score prints small (contract 0.12, D7): all of a chord or nothing of it, and never a grace
    note, which is small anyway. No other size is used, and only a whole bar's rest has `<cue/>`. That each
    of them has its full length is what check_reader finds. expected.small, needed when there is any, has `staff
    bar start` and the pitch, or r for a rest."""
    xml, path = out / "score.musicxml", fixture / "expected.small"
    if not xml.exists():
        return result("5-small", not path.exists(), "expected.small exists but there is no score" if path.exists() else "")
    problems, lines = [], []
    sign = {"-2": "bb", "-1": "b", "1": "#", "2": "##"}
    root, starts = page(xml), measure_starts(xml)
    for part in root.iter("part"):
        names, divisions = staff_names_of(part), int(part.findtext("measure/attributes/divisions"))
        for begin, (number, bar) in zip(starts, printed_events(part)):
            for name, events in bar.items():
                for e in events:
                    start, place = begin + Fraction(e["from"], 4 * divisions), f"{label(name, names)} {number}"
                    small = {is_small(n) for n in e["notes"]}
                    if len(small) > 1:
                        problems.append(f"{place}: only part of the chord at {start} is small")
                    if e["grace"] and True in small:
                        problems.append(f"{place}: the grace note at {start} has a size of its own")
                    for n in e["notes"]:
                        size, whole_bar = n.find("type").get("size") if n.find("type") is not None else None, n.find("rest[@measure='yes']") is not None
                        if size not in (None, "cue") or (n.find("cue") is not None and not whole_bar):
                            problems.append(f"{place}: at {start} the size {size!r}, or a <cue/> that is not a whole bar's rest")
                        if is_small(n):
                            pitch = "r" if e["rest"] else n.findtext("pitch/step") + sign.get(n.findtext("pitch/alter"), "") + n.findtext("pitch/octave")
                            lines.append(f"{place} {start} {pitch}")
    if path.exists():
        expected = [" ".join(l.split()) for l in path.read_text().splitlines() if l.strip() and not l.startswith("#")]
        if sorted(expected) != sorted(lines):
            problems.append(f"expected.small has {'; '.join(expected)}\nthe score has {'; '.join(lines) or 'nothing'}")
    elif lines:
        problems.append("the score prints small notes but expected.small is missing")
    return result("5-small", not problems, "\n".join(problems[:10]))


def printed_events(part) -> list[tuple[int, dict[str, list[dict]]]]:
    """By bar, and by staff and voice: every printed note, chord and rest, in order, with its place in the
    bar in divisions. A grace note stands at its note's place and lasts no time."""
    out = []
    for measure in part.findall("measure"):
        pos, lines = 0, {name: [] for name in staff_names_of(part)}
        for el in measure:
            length = int(el.findtext("duration") or 0)
            if el.tag == "backup":
                pos -= length
            elif el.tag == "forward":
                pos += length
            elif el.tag == "note" and el.find("chord") is not None:
                lines[line_of(part, el)][-1]["notes"].append(el)
            elif el.tag == "note":
                event = {"from": pos, "to": pos + length, "notes": [el], "rest": el.find("rest") is not None, "grace": el.find("grace") is not None}
                if el.get("print-object") != "no":
                    lines[line_of(part, el)].append(event)
                pos += length
        out.append((int(measure.get("number")), lines))
    return out


def check_stems(fixture: Path, out: Path) -> dict:
    """Where both voices of a staff print something at one time, the upper one's stems go up and the lower
    one's down; everywhere else the score leaves them to the engraver. Notes under one beam go
    together, and a grace note goes with its note. expected.stems, needed when a staff has two voices, has
    `staff bar` and the stem of each note or chord, `-` for none."""
    xml, path = out / "score.musicxml", fixture / "expected.stems"
    if not xml.exists():
        return result("5-stems", not path.exists(), "expected.stems exists but there is no score" if path.exists() else "")
    problems, lines = [], []
    for part in page(xml).iter("part"):
        names = staff_names_of(part)
        for number, bar in printed_events(part):
            for name, events in bar.items():
                partner = [e for n in names if n != name and staff_of(n) == staff_of(name) for e in bar[n] if not e["grace"]]
                crosses = lambda e: any(o["from"] < e["to"] and e["from"] < o["to"] for o in partner)
                groups, group = [], []
                for e in events:
                    if is_trill_end(e["notes"][0]) and not group and groups:
                        group = groups.pop()  # the end of a trill goes with that
                    group.append(e)
                    beamed = [o for o in group if not o["grace"]] and [o for o in group if not o["grace"]][-1]["notes"][0].findtext("beam[@number='1']") in ("begin", "continue")
                    if (not e["grace"] or is_trill_end(e["notes"][0])) and not beamed:
                        groups.append(group)
                        group = []
                for group in groups + [group]:
                    side = ("down" if name.endswith(".2") else "up") if any(map(crosses, group)) else None
                    for e in group:
                        want = None if e["rest"] or e["notes"][0].findtext("type") == "whole" else side
                        got = {n.findtext("stem") for n in e["notes"]}
                        if got != {want}:
                            problems.append(f"{label(name, names)} bar {number}: a stem at {e['from']} is {got}, the rules give {want}")
                stems = [e["notes"][0].findtext("stem") or "-" for e in events if not e["rest"] and not e["grace"]]
                if stems and f"{staff_of(name)}.2" in names:
                    lines.append(f"{label(name, names)} {number} {' '.join(stems)}")
    if path.exists():
        expected = [l.strip() for l in path.read_text().splitlines() if l.strip() and not l.startswith("#")]
        if sorted(expected) != sorted(lines):
            problems.append(f"expected.stems has {'; '.join(expected)}\nthe score has {'; '.join(lines)}")
    elif lines:
        problems.append("a staff has two voices but expected.stems is missing")
    return result("5-stems", not problems, "\n".join(problems[:10]))


def check_signs(out: Path) -> dict:
    """The page says every pitch: a reader goes through a staff from left to right, whichever voice a note
    is in, or an `8va` over it, and takes it as the last sign on its line or space in this bar says, or else the key. Two notes
    of one name that sound together and differ need a sign each, and so does the next one after them. A
    tied-on note is known already."""
    xml = out / "score.musicxml"
    if not xml.exists():
        return result("5-signs", True, "skipped: no score")
    problems, shifts = [], octave_shifts(xml)
    for part in page(xml).iter("part"):
        fifths = []
        for measure in part.findall("measure"):
            fifths.append(int(measure.findtext("attributes/key/fifths") or (fifths[-1] if fifths else 0)))
        for n, (number, bar) in zip(fifths, printed_events(part)):
            key = {step: 1 for step in "FCGDAEB"[: max(n, 0)]} | {step: -1 for step in "BEADGCF"[: max(-n, 0)]}
            for staff in dict.fromkeys(map(staff_of, bar)):
                notes = []
                for name, events in bar.items():
                    for k, e in enumerate(events if staff_of(name) == staff else []):
                        for el in e["notes"] if not e["rest"] else []:
                            place = (el.findtext("pitch/step"), int(el.findtext("pitch/octave")) - shifts.get(el, 0))
                            tied = "stop" in {t.get("type") for t in el.findall("tie")}
                            notes.append({"order": (e["from"], not e["grace"], k if e["grace"] else 0), "to": e["to"], "line": name, "grace": e["grace"], "place": place, "alter": int(el.findtext("pitch/alter") or 0), "sign": SIGNS.get(el.findtext("accidental")), "tied": tied})
                read: dict[tuple, int | None] = {}
                notes.sort(key=lambda x: x["order"])
                for x in notes:
                    if x["tied"]:
                        continue
                    at = x["order"][0]
                    beside = [o for o in notes if o["line"] != x["line"] and o["grace"] == x["grace"] and o["place"] == x["place"] and (o["order"][0] <= at < o["to"] or o["order"][0] == at)]
                    disagree = [o for o in beside if o["alter"] != x["alter"]]
                    said = x["sign"] if x["sign"] is not None else None if disagree else read.get(x["place"], key.get(x["place"][0], 0))
                    if said != x["alter"]:
                        problems.append(f"{x['line']} bar {number}: {x['place'][0]}{x['place'][1]} at {at} is {x['alter']:+d}, but the page says {'nothing clear' if said is None else f'{said:+d}'}")
                    together = [o for o in disagree if o["order"][0] == at and not o["tied"]]
                    read[x["place"]] = None if together else x["alter"]
    return result("5-signs", not problems, "\n".join(problems[:10]))


# ---------- the pedal (contract 0.12, D5) ----------

def pedal_signs(xml: Path) -> list[tuple]:
    """Every sign of the pedal: the part, the staff it prints at, the bar it is printed in, its place in
    whole notes, `ped` or `star`, and its side. A star drawn a little earlier, beside a `ped`, stands
    where the `ped` does: only an offset that says so moves the sound."""
    rows = []
    for part in page(xml).iter("part"):
        divisions, measure_start = 1, 0
        for measure in part.findall("measure"):
            pos = longest = measure_start
            for child in measure:
                if child.tag == "attributes":
                    divisions = int(child.findtext("divisions") or divisions)
                elif child.tag == "backup":
                    pos -= int(child.findtext("duration"))
                elif child.tag == "forward":
                    pos += int(child.findtext("duration"))
                elif child.tag == "note" and child.find("chord") is None:
                    pos += int(child.findtext("duration") or 0)
                elif child.tag == "direction" and child.find("direction-type/pedal") is not None:
                    pedal = child.find("direction-type/pedal")
                    name = {"start": "ped", "stop": "star"}.get(pedal.get("type"), "?")
                    if pedal.get("sign") != "yes" or pedal.get("line") != "no":
                        name = "?"
                    at = Fraction(pos + sounding_offset(child), 4 * divisions)
                    rows.append((part.get("id"), staff_of(line_of(part, child)), int(measure.get("number")), at, name, child.get("placement") or "unplaced"))
                longest = max(longest, pos)
            measure_start = longest
    return sorted(rows, key=lambda r: (r[0], r[3], r[4] == "ped"))


def pedals_of(xml: Path) -> dict[str, list[tuple[Fraction, Fraction]]]:
    """Where each part's pedal goes down and comes up, as a player reads the signs. One that no star
    lifts comes up where the piece ends."""
    out: dict[str, list[tuple[Fraction, Fraction]]] = {}
    down: dict[str, Fraction] = {}
    for part, _, _, at, name, _ in pedal_signs(xml):
        if name == "ped":
            assert part not in down, f"the pedal of {part} is pressed twice, at {down.get(part)} and {at}"
            down[part] = at
        else:
            assert part in down, f"the star at {at} has no pedal to lift"
            out.setdefault(part, []).append((down.pop(part), at))
    for part, at in down.items():
        out.setdefault(part, []).append((at, score_end(xml)))
    return out


def until_lifted(pedals: list[tuple], end: Fraction) -> Fraction:
    """Where a note stops sounding whose key comes up at `end`. A key that comes up just as the pedal
    goes down has come up before it."""
    return next((up for down, up in pedals if down < end < up), end)


def check_pedal(fixture: Path, page: Path, out: Path) -> dict:
    """expected.pedal: `staff bar start ped|star place` for every sign. expected.heard: `staff bar start
    length pitch` for every note, as long as it sounds with the pedal. The score's signs and both MIDI
    files must agree with them, and with each other. The signs are read in the folder `page`, and what they
    do in `out`, where the bars are as they are played."""
    import mido

    layer = "5-pedal"
    xml, signs_path, heard_path = out / "score.musicxml", fixture / "expected.pedal", fixture / "expected.heard"
    if not xml.exists():
        return result(layer, not signs_path.exists(), "expected.pedal exists but there is no score" if signs_path.exists() else "")
    signs = pedal_signs(page / "score.musicxml")
    show = lambda rows: "; ".join(" ".join(map(str, r)) for r in rows) or "nothing"
    rows_of = lambda path: [line.split() for line in path.read_text().splitlines() if line.strip() and not line.startswith("#")]
    if not signs_path.exists() and signs:
        return result(layer, False, "the score prints signs of the pedal but expected.pedal is missing")
    problems = []
    if signs_path.exists():
        expected = [(staff, int(bar), Fraction(start), name, place) for staff, bar, start, name, place in rows_of(signs_path)]
        if expected != [s[1:] for s in signs]:
            problems.append(f"expected {show(expected)}\ngot {show(s[1:] for s in signs)}")
    try:
        pedals = pedals_of(xml)
    except AssertionError as e:
        return result(layer, False, f"{e}")
    for name in ("score.mid", "performance.mid"):
        found: dict[str, list] = {}
        for track in mido.MidiFile(str(out / name)).tracks:
            part, now, here = None, 0, []
            for msg in track:
                now, here = now + msg.time, here if msg.time == 0 else []
                if msg.type == "track_name":
                    part = msg.name
                kind = {"note_off": 0, "note_on": 3}.get(msg.type)
                if msg.type == "control_change":
                    kind = 2 if msg.value >= 64 else 1
                    if msg.control != 64:
                        problems.append(f"{name}: controller {msg.control} is not the pedal")
                    found.setdefault(part, []).append((Fraction(now, TICKS_PER_WHOLE), kind == 2))
                if kind is not None:
                    # At one moment: old notes end, pedal up, pedal down, new notes.
                    if here and here[-1] > kind:
                        problems.append(f"{name}: at {Fraction(now, TICKS_PER_WHOLE)} the pedal and the notes are in the wrong order")
                    here.append(kind)
        wanted = {part: [(on_tick(at), down) for pair in rows for at, down in zip(pair, (True, False))] for part, rows in pedals.items()}
        if found != wanted:
            problems.append(f"{name}: the pedal goes {found}, but the signs say {wanted}")
    if heard_path.exists():
        expected = sorted((part_of(staff), Fraction(start), Fraction(length), midi_of(*parse_pitch(pitch))) for staff, _, start, length, pitch in rows_of(heard_path))
        score = [(part_of(n["staff"]), n["start"], n["length"], n.get("key", midi_of(*n["pitch"]))) for n in notes_from_musicxml(xml, modern_ornaments(fixture))]
        sound = [(n["staff"], n["start"], n["length"], n["key"]) for n in notes_from_midi(out / "score.mid")]
        for what, notes in (("score", score), ("MIDI file", sound)):
            got = sorted((part, start, until_lifted(pedals.get(part, []), start + length) - start, key) for part, start, length, key in notes)
            want = expected
            if what != "score":
                want = first_ends_first([{"staff": part, "key": key} | heard(start, length) for part, start, length, key in expected])
                want = sorted((n["staff"], n["start"], n["length"], n["key"]) for n in want)
            if want != got:
                problems.append(f"{what}, with the pedal: expected {show(want)}\ngot {show(got)}")
    return result(layer, not problems, "\n".join(problems))


def check_final_barline(out: Path) -> dict:
    """The last bar of every part ends with a thin and a thick line, and no other barline is written
    (contract 0.11, D2) but the repeat signs (0.13, D1): thick and thin before a section, at the start of
    its first bar, and thin and thick after it, at the end of its last. `check_played` says which."""
    xml = out / "score.musicxml"
    if not xml.exists():
        return result("5-barline", True, "skipped: no score")
    problems = []
    for part in ET.parse(xml).getroot().iter("part"):
        measures = part.findall("measure")
        for measure in measures:
            # `check_played` reads the brackets of the endings, which stand on a barline without changing it.
            got = [(b.get("location"), [c.get("direction") or c.text for c in b if c.tag != "ending"]) for b in measure.findall("barline")]
            got = [(where, signs) for where, signs in got if signs]
            said = {r.get("direction") for r in measure.findall("barline/repeat")}
            starts = [("left", ["heavy-light", "forward"])] if "forward" in said else []
            ends = [("right", ["light-heavy", "backward"])] if "backward" in said else [("right", ["light-heavy"])] if measure is measures[-1] else []
            if got != starts + ends or starts and measure[0].tag != "barline" or ends and measure[-1].tag != "barline":
                problems.append(f"{part.get('id')} bar {measure.get('number')}: barlines {got}, expected {starts + ends} at its two ends")
    return result("5-barline", not problems, "\n".join(problems[:10]))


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
    if "octave-shift" in xml.read_text():
        errors += [e for e in [drawn_octaves(xml, tk.getMEI())] if e]
    return result("7-render", not errors, "\n".join(errors[:10]) or f"{pages} page(s); score.svg written")


def main() -> int:
    fixture, out = Path(sys.argv[1]), Path(sys.argv[2])
    render = "--render" in sys.argv[3:]
    results = []
    xml = out / "score.musicxml"
    results.append(check_schema(xml) if xml.exists() else result("4-schema", True, "skipped: no score"))
    results.append(check_played(fixture, out))
    try:
        played = played_out(out)
    except Exception as e:  # noqa: BLE001
        results[-1] = result("5-played", False, f"the score cannot be written out in the order it is played: {e!r}")
        played = out
    results.append(check_reader(fixture, played))
    results.append(check_names(fixture, out))
    results.append(check_clefs(fixture, out))
    results.append(check_octaves(fixture, out))
    results.append(check_marks(fixture, out))
    results.append(check_wavy_lines(out))
    results.append(check_rolled_chords(out))
    results.append(check_loudness(fixture, played))
    results.append(check_performance(fixture, played))
    results.append(check_directions(fixture, out))
    results.append(check_sections(fixture, out))
    results.append(check_tempo(fixture, played))
    results.append(check_beams(fixture, out))
    results.append(check_tuplets(fixture, out))
    results.append(check_small(fixture, out))
    results.append(check_stems(fixture, out))
    results.append(check_signs(out))
    results.append(check_pedal(fixture, out, played))
    results.append(check_final_barline(out))
    results.append(check_diagnostics(fixture, out))
    if render:
        results.append(check_render(out))
    print(json.dumps(results))
    return 0 if all(r["ok"] for r in results) else 1


if __name__ == "__main__":
    sys.exit(main())
