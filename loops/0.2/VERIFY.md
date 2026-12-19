# Verify version 0.2 (Gate B)

For Marshall. Work through this top to bottom, about 30 minutes. Tick the boxes in section 7. **Any box left unticked means 0.2 is not done.** When everything is ticked, tell Claude in your own words that you approve 0.2; only then is the version set to 0.2.0.

What 0.2 is: **key signatures and reminder signs.** `key G major` sets the key for the whole piece; `key D major { block … }` sets it for some blocks; plain letters take the key's sharps and flats; and Zhiyin adds the small bracketed "reminder" accidentals a printed score would have. The playground also no longer has a Feedback button or any email address.

Setup is the same as for 0.1 (`loops/0.1/VERIFY.md`, section 1). Every command runs from the repository root.

## 1. Run the checks

```bash
./verify
./verify --selftest      # expect: PASS: 2/2 checks
```

Expect **`PASS: 609/609 checks`** (the number may differ by a few if fixtures were added since), with every line above it `PASS`. Layer 8 now runs the playground tests **P1 to P5 and P7 to P13**; P6 (Feedback) was removed on purpose. New this version: P11 (a key shows its signature and changes the pitches), P12 (a reminder sign is drawn in parentheses), P13 (no Feedback control, no `mailto:` link and no email address in what the playground serves).

- [ ] `./verify` ends with `PASS` and `--selftest` with `PASS: 2/2`

## 2. See the scores

Layer 7 draws every score but throws the pictures away, so make your own:

```bash
cargo build -q -p zy-cli
for f in 013a-key-g-major 013c-flat-key 013d-minor 013e-scope-changes-key 014a-other-octave 014b-next-bar-key 014c-next-bar-only-once 014f-each-other-octave; do
  target/debug/zy build tests/fixtures/$f/input.zy --out target/look/$f >/dev/null &&
  .venv/bin/python -c "import verovio,sys; t=verovio.toolkit(); t.setOptions({'scale':60,'adjustPageHeight':True,'footer':'none'}); t.loadFile(sys.argv[1]); open(sys.argv[2],'w').write(t.renderToSVG(1))" target/look/$f/score.musicxml target/look/$f/score.svg
done
open target/look/*/score.svg
```

| Score | Source | Look for |
| --- | --- | --- |
| `013a-key-g-major` | `key G major` ⏎ `melody: G4/4 F A B` | One sharp in the key signature, on the F line. The F has **no** sign of its own |
| `013c-flat-key` | `key Bb major` ⏎ `melody: B4/4 A G E` | Two flats in the signature (B♭, E♭); the B and E have no sign |
| `013d-minor` | `key E minor` ⏎ `melody: D#4/4 E F G` | One sharp in the signature (F♯). The D♯ has its own sharp sign; the F has none |
| `013e-scope-changes-key` | bar 1 `C4`, then `key G major { block 2 { vn: F4/1 } }`, then block 3 `F4` | Bar 1 no signature; at bar 2 a **new one-sharp signature** appears, and the F has no sign; at bar 3 the signature is cancelled (a natural sign on the F line is fine) and the F is plain. Check the change looks tidy, including if it falls at a line break |
| `014a-other-octave` | `key G major` ⏎ `melody: F=4/4 F5 G4 F` | A natural on the first F; the second note, F5, has a **sharp in parentheses**; the last F has none |
| `014b-next-bar-key` | `key G major` ⏎ `melody: F=4/1 \| F/1` | Bar 1 natural on F. Bar 2's F has a **sharp in parentheses** |
| `014c-next-bar-only-once` | `melody: F#4/1 \| F/1 \| F/1` | Bar 1 a sharp; bar 2 a **natural in parentheses**; bar 3 **no sign** (the reminder is only once) |
| `014f-each-other-octave` | `melody: F#4/4 F5 F6 F4` | A sharp on the first note; F5 and F6 each a **natural in parentheses**; the last F4 no sign |

Judge by eye: are the parentheses drawn clearly and close to the note, and does the key-signature change (013e) look like a normal printed score?

- [ ] The key signatures, signs and parentheses look right in every row

## 3. Hear the music

`open target/verify/fixtures/<name>/score.mid` after `./verify` has run (GarageBand or QuickTime). The key **changes the sound only through the notes**; reminder signs never change pitch.

| File | What you should hear |
| --- | --- |
| `013a-key-g-major` | G, F♯, A, B: the second note is the sharp F, though no sign is written |
| `013c-flat-key` | B♭, A, G, E♭ |
| `013e-scope-changes-key` | C, then F♯ (in the G scope), then plain F |
| `014a-other-octave` | F natural, F♯ an octave up, G, F natural: the courtesy sharp is a sharp you hear |

- [ ] The pitches sound as described

## 4. Try it yourself, in the playground

```bash
cd playground && npm start
```

Open http://127.0.0.1:4173/ in Chrome (it redirects to `/v0.1/` until the version is set to 0.2.0; the heading also still says 0.1 for that reason). Stop the server with Ctrl+C. Paste each text into the editor and compare with "Expect".

**A. Should work**

```
key D major
melody: D4/4 E F G | A/1
```
Expect: two sharps in the signature; the F in bar 1 is F♯ with no sign. Play: D E F♯ G, then A.

```
part vn violin
block 1 {
  vn: C4/1
}
key G major {
  block 2 {
    vn: F4/1
  }
}
```
Expect: the signature changes at bar 2; the F is sharp. (This is a What's new example.)

```
melody: F#4/1 | F/1
```
Expect: a sharp in bar 1, a **natural in parentheses** in bar 2.

Then press **What's new**: a "0.2" section sits above 0.1 with three entries (key, key scopes, reminder signs); press **Try it** on each and the example loads and draws. Check: **no Feedback button anywhere**, and view the page source (⌥⌘U) and search for `mailto` and `@`: none belongs to a person.

**B. Mistakes: each should explain itself**

| Paste | Expect |
| --- | --- |
| `key G` ⏎ `melody: C4/1` | **E0210** 1:1 "`key` needs a tonic and a mode" |
| `key G dorian` ⏎ `melody: C4/1` | **E0210** 1:7 "`dorian` is not a mode" |
| `key g major` ⏎ `melody: C4/1` | **E0210** 1:5 "a key's tonic is a capital letter A to G" |
| `key G Major` ⏎ `melody: C4/1` | **E0210** 1:7 "`Major` is not a mode", help "write major or minor, in lower case" |
| `key G major major` ⏎ `melody: C4/1` | **E0210** 1:13 "`key` takes one tonic and one mode" |
| `key G# major` ⏎ `melody: C4/1` | **E0502** 1:5 "G# major would need 8 sharps…", help "Ab major sounds the same and needs 4 flats" |
| `key G major` ⏎ `key D major` ⏎ `melody: C4/1` | **E0203** 2:1 "the key is already set" |
| `melody: C4/1` ⏎ `key G major` | **E0201** 2:1 "header lines come before the music" |
| `key G major {` ⏎ `  melody: C4/1` ⏎ `}` | **E0211** 2:3 "inside a key scope, write blocks" |
| `key G major { block 1 { melody: F4/1 } }` | **one** E0211 at 1:15, not two |
| `key G major` ⏎ `{` ⏎ `  block 1 {` ⏎ `    melody: F4/1` ⏎ `  }` ⏎ `}` | **one** E0211 at 2:1 "a key scope's `{` goes at the end of the `key` line" |
| a `key` scope inside a `key` scope | **E0312** "key scopes do not nest" |

For every one, the red panel shows the code, line, column and a message, and the last good score stays on screen, dimmed. **Judge the wording:** would these messages help you fix the mistake? Tell Claude which ones read badly; the plan is to make error messages friendlier as the language grows.

**C. The share link:** press Share, open the link in a private window: same text, same score. Edit after Share: the address bar follows your edit.

## 5. What the independent evaluator found

`loops/0.2/EVALUATION.md`: no blocker or major finding; four minor findings (E01 to E04) were fixed in F23. Five notes were **not** changed and are yours to accept or turn into work for 0.3:

- **E05:** a reminder natural can appear on the first bar after a key change, because the previous bar ended altered.
- **E06:** a `key C major { … }` scope in a piece with no key prints a C-major signature (blank), which is harmless.
- **E07:** a sign you write that equals the key's own, after an altered bar, still prints in parentheses.
- **E09:** harness gaps (the layer-5 reader cannot tell a reminder sign from a required one, so only the snapshots check them; P13 does not scan the compiled `.wasm` file; `playground/src` is not a protected path).

- [ ] I accept E05, E06, E07 and E09 as they are (or I have told Claude to change them)

## 6. Things outside the language

- The playground is **not deployed**: the 0.1 deploy was taken offline because it carried an email address. The next deploy happens only when you tag a version, after this Gate.
- The Verovio (LGPL) notice is served in the build; confirming it is part of your own deploy task.
- Git history still holds the old address in commits you authored and in the old Feedback code; this cannot be fixed without rewriting history.

## 7. Gate B checklist

- [ ] `./verify` and `--selftest` pass (section 1)
- [ ] Scores look right (section 2)
- [ ] Pitches sound right (section 3)
- [ ] Playground scenarios behave as described, no Feedback, no address (section 4)
- [ ] Error messages are acceptable, or I have said which to reword (section 4B)
- [ ] The evaluator's open notes are accepted (section 5)

When every box is ticked, say in the conversation that you approve 0.2. Claude then sets the version to 0.2.0, runs `./verify` again, commits and pushes. A `v0.2.0` tag (which triggers your deploy) is made only if you ask for it.
