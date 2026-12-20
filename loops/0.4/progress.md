# Progress log, version 0.4

## 2026-12-19 Contract drafted

- `CONTRACT.md` drafted (decisions T1 to T11, features F30 to F34), waiting for Marshall's Gate A. `features.json` is a draft (`"status": "draft"`). Nothing is built.
- Carried in from 0.3: E08 (MIDI ends with the score, T8). Left out on purpose: `zy render` (T9, needs Marshall's decision) and the marketing site.

## 2026-12-19 Contract revised: the automatic split

- Marshall asked for the automatic split in 0.4 ("yes let's include in the 0.4"): a note that runs past its bar is split at the barline and tied (decision T12, fixtures `024a` to `024f`, hint `H0401`, browser test P21). Features are now F30 to F35 (the MIDI end is F34 and the playground F35). Still a draft.
- Ties across blocks were not asked for and stay out of scope (an open question in the conversation).

## 2026-12-19 Draft revision approved; ties across blocks decided

- Marshall approved committing the revised draft ("I approve your action"). That approves the draft revision only, not 0.4: Gate A is still to come.
- Ties across blocks stay out of 0.4. The rule to design with `form` in 1.2 (Marshall: "this sounds good to me"): a tie is checked at each join in the order the music is played. Recorded in section 3 of the contract.

## 2026-12-19 Gate A: contract approved

- Marshall approved the 0.4 contract ("approve 0.4"), with decisions T1 to T12 and the expected results of section 6. `zy render` stays out of 0.4 (T9, option A); ties across blocks wait for `form` (1.2); the automatic split (T12) is in. `features.json` is now `"status": "approved"`: F30 to F35, all `"passes": false`.
- Next: F30, ties within a bar.

## 2026-12-19 F30: ties within a bar

- **Changed:** `~` right after a note (`C4/2~`) ties it to the next note of the same pitch; chains work. Core IR: `Note { pitch, written, tied }`, `tied` left out of the JSON when empty (every existing IR snapshot unchanged); invariants 2 and 8 as in the contract; `as_note_pieces()` and a summed `length()`. MusicXML: one `<note>` per piece with `<tie>` and `<tied>`, divisions computed over pieces, no accidental on a continuing piece. MIDI: one note of the total length. `tools/oracle.py` joins music21 notes linked by a tie (T6). Spec: the `EventKind` sketch and invariants 2 and 8.
- **Evidence:** `./verify` PASS 792/792 and `--selftest` PASS 4/4 at ecf7dd5. Every new snapshot was read: 021a sounds D at 960 for 2880 ticks; 021c one C of 3840; 021d C for 2400 then D at 2400 for 1440; 021i one C at 960 for 1920 with two rests. The IR snapshots hold `tied` only where a tie was written (021c: a quarter, then a quarter and a half). A mutation check (MIDI cut to the first piece) made verify fail.
- **Surprises:** (1) `011-E0208` already passed with `melody: [C4]/1` at 1:9, as the contract expected. (2) The MusicXML divisions had to be computed from each written piece, not from the note's total, or an eighth tied to an eighth would not be a whole number of divisions.
- **Interim behaviour (changed in F32):** a tied note followed by a note of a different pitch is not joined and gives no error yet; a `~` at a line's end or before a rest is dropped. A doubled `~` reads as a malformed note until `E0109` arrives.
- **Next:** F31, ties across a barline and accidentals through ties.

## 2026-12-19 F31: ties across a barline and accidentals through ties

- **Changed:** a note right after a `~` on the same letter and octave keeps the tied note's alteration, whether carried by the key, a written sign or an earlier tie, and does not enter the bar's signs (A4). MusicXML: a continuing piece prints no sign; a tied-over note that sounds away from the key counts as altered at the barline, so the next plain note of that letter and octave gets the reminder, also after a tie chain over several bars. Spec A4 and its prose.
- **Evidence:** `./verify` PASS 816/816 and `--selftest` PASS 4/4 at 1888970. Every new snapshot was read: 021b sounds D at 960 for 2880 ticks and E, F at 3840 and 4800; 021e and 021f sound one F-sharp (66) and one F (65) of 7680 ticks, with the sign in bar 1 only; 021g prints a sharp in bar 1, no sign on bar 2's tied piece and a natural in parentheses on bar 2's second F. I also tried a three-bar chain (`F#4/1~ | F/1~ | F/1 | F/1`: sign in bar 1 only, a parenthesised natural on the fourth bar's F) and a key sharp (`key G major`, `F4/1~ | F/1`: both F-sharp, no signs).
- **Surprises:** `021b` and the reminder in `021g` already worked after F30; only the carried alteration (021e to 021g) needed new code.
- **Next:** F32, the tie errors `E0109`, `E0313`, `E0503`.
