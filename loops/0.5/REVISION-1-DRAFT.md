# Contract 0.5, Revision 1 (draft): the sound

**Status:** draft of 2026-12-20, waiting for Marshall. When he approves it, it is merged into `CONTRACT.md` (section 4 gets D14 to D20, section 5 gets the exact F44 and F45, section 6 gets the fixtures and tests below) and F44 starts. Nothing here is built.

Marshall decided on 2026-12-20: the sound comes from a SoundFont file (D12); RustySynth is the one new dependency; GeneralUser GS 2.0.3 is the SoundFont and the playground downloads it on first Play; `zy play` writes a WAV file and hands it to the system player, with no audio library; the listening tests go into `./verify`. The spike is `loops/0.5/SPIKE.md`.

## Decisions to approve

| # | Decision | Proposal |
| --- | --- | --- |
| D14 | The synthesizer | A new crate `zy-synth` is the only place that uses `rustysynth` 1.3.8 (MIT, no dependencies of its own). It offers one function: MIDI bytes and SoundFont bytes in, left and right samples out, at 44,100 Hz, plus a WAV writer (16-bit stereo, written by hand). `zy-cli` and a WebAssembly build of `zy-synth` use it. The crate is pure and deterministic: same inputs, same samples |
| D15 | The SoundFont | **GeneralUser GS 2.0.3**, 32,319,396 bytes, SHA-256 `9575028c7a1f589f5770fccc8cff2734566af40cd26ed836944e9a5152688cfe`, taken from the author's repository at commit `97049183643d5fc5a9322a69c5b09efb667c6c3a`. It is not in git. `tools/fetch_soundfont.py` downloads it into `~/.cache/zhiyin/GeneralUser-GS.sf2`, checks the SHA-256 and refuses a file that does not match. `./verify` and CI run it first. The playground's published site serves our own copy (`/sounds/GeneralUser-GS.sf2`), never the author's link, as his licence asks. A note of the licence and its sample-origin caveat goes in the playground footer and in `NOTICE` |
| D16 | The sound of the piece | MIDI to samples exactly as the file says: each part's own General MIDI program (piano 1, violin 41, flute 74, cello 43, the melody part 1), velocity as written. The audio is as long as the score plus **1.0 second** of release tail. Same file, same samples |
| D17 | `zy play` | `zy play piece.zy [--soundfont file.sf2] [--out file.wav]`. It compiles; if the piece has errors it prints them as `zy build` does and exits 1, with no sound. Otherwise it renders and writes a WAV (16-bit, stereo, 44,100 Hz). With `--out` it stops there and plays nothing (this is what tests use). Without `--out` it writes a temporary WAV and plays it with the system player (`afplay` on macOS, `paplay` or `aplay` on Linux, PowerShell `SoundPlayer` on Windows), waits for it to finish and deletes it; if no player is found it says so and keeps the file, naming it. The SoundFont is taken, in order, from `--soundfont`, the environment variable `ZHIYIN_SOUNDFONT`, then the cache of D15; if the cache has none, `zy play` downloads it with the `curl` program, checks the SHA-256 (hashing is written in the crate, no dependency) and says it is doing so. Exit codes: 0 played or written, 1 the piece has errors, 2 the sound could not be made (no SoundFont, bad file, no `curl`, no player) with a message that says how to fix it |
| D18 | The playground's sound | **The simple tone is removed.** The first Play loads the WebAssembly synthesizer and the SoundFont (shown as a "loading sounds" state on the Play button, with the size), renders the whole piece to an audio buffer, and plays that buffer. Press again to stop. The browser keeps the SoundFont, so later Plays do not wait. Play still starts 0.05 s after the click and stops itself 50 ms after the file's end plus the lead-in (P20's timing is unchanged), so the browser cuts the 1.0 s release tail that the WAV file keeps. If loading fails, the panel says so and Play stays usable to retry |
| D19 | The listening check in `./verify` | A new layer **5b, sound**. For every fixture with `expected.notes`, `zy play --out` writes a WAV; the check reads it (Python's `wave` module) and takes the loudness (RMS of the left channel) in these windows: for each expected note, the window from 50 ms to 150 ms after its start (cut at the note's end) must be **at least 0.003**; for each expected rest at least 400 ms long, if no expected note of any staff sounds in the rest's span, the window from 300 ms to 400 ms after the rest's start must be **below 0.002**. A fixture that gives a different answer is a bug in the sound, not in the check. If the floors fail on a real fixture, I stop and ask; I do not move them. `./verify --selftest` gains two cases: a WAV of silence against a fixture with notes must fail, and a loud WAV against a fixture with a rest must fail |
| D20 | One sound in two places | A check in layer 10: three fixtures (`026a`, `027a`, `029b`) are rendered by `zy play --out` and by the WebAssembly build of `zy-synth` in Node; the two WAV files must be **byte for byte equal**. P4 (below) is the only approved browser test that changes |

## Changed approved expectations

| What | Before | After |
| --- | --- | --- |
| Browser test **P4** (contract 0.1) | Play schedules four oscillators at 60, 62, 64, 65 Hz-equivalent, 0.5 s apart | **P4** keeps its number and its source (`melody: C4/4 D E F`) and now checks the sound: Play creates one audio source with a buffer of 44,100 Hz, as long as 2.0 s plus the 1.0 s tail, starting 0.05 s after the click; the buffer's loudness is at least 0.003 in the window 50 to 150 ms after each of 0, 0.5, 1.0 and 1.5 s. No oscillator is created |
| `playground/src/playback.mjs` | Simple tone | Rendered buffer (D18) |
| `tools/verify.py` | Required browser tests P1 to P5 and P7 to P26 | P1 to P5 and P7 to P29; layers 5b and 10 as in D19 and D20; the SoundFont fetch before layer 1 |
| P7 | requires the 0.5 topics `piano`, `chord`, `chord-q`, `chord-tie` | also requires `sound` |

## Features

| ID | Feature | Fixtures and tests | Depends on |
| --- | --- | --- | --- |
| F44 | The synthesizer and `zy play`, then the listening check (D14 to D17, D19, D20 without the browser): `zy-synth`, `tools/fetch_soundfont.py`, `zy play`, layer 5b, the layer-10 equality check, the selftest cases | `032a` to `032d`, layer 5b over every fixture with notes | F43 and Marshall's answer |
| F45 | SoundFont playback in the playground (D18): the loading state, the buffer player, P4 changed, P27 to P29, the "What's new" `sound` item, the footer notice | P4, P27, P28, P29 | F44 |

(This swaps the order of the outline: the command-line sound comes first, because the browser build and the listening check both stand on the same crate.)

## Expected results

### `zy play` fixtures (checked by a new layer, `7b-zy-play`, with an `expected.play` file)

`expected.play` lines: `args <extra arguments>` (optional), `status N`, and either `nothing` (no WAV written) or `wav 44100 2 16` and `seconds S` (frames divided by 44,100, within 1 frame). The check runs `zy play <input> --out <file>` twice, requires the two WAV files to be byte for byte equal, and checks the header.

| Fixture | Input | Expected |
| --- | --- | --- |
| 032a-play-wav | `melody: C4/4 D E F` | `status 0`, `wav 44100 2 16`, `seconds 3.0` (2.0 s of score and 1.0 s of tail) |
| 032b-play-piano | `part pno piano` ⏎ `pno.rh: C5/1` ⏎ `pno.lh: C3/1` | `status 0`, `wav 44100 2 16`, `seconds 3.0` (a whole note is 2.0 s) |
| 032c-play-errors | `melody: C4/4 D E` (E0401) | `status 1`, `nothing`; the diagnostics are printed as `zy build` prints them |
| 032d-play-no-sound | `melody: C4/1` with `args --soundfont /no/such/file.sf2` | `status 2`, `nothing`; the message names the file and says "not found" and how to fetch one |

### Browser tests

| # | Steps | Expected |
| --- | --- | --- |
| P4 (changed) | Type `melody: C4/4 D E F`, press Play | One buffer source starts 0.05 s after the click; its buffer has 44,100 Hz and 3.0 s; the loudness in 100 ms windows starting 50 ms after 0, 0.5, 1.0 and 1.5 s is at least 0.003 each; no oscillator was created |
| P27 | Type `melody: C4/4 r D E`; read the rendered sound through `window.zhiyinPlayground.renderSound(source)` (returns the samples after loading the sounds) | Loudness is at least 0.003 at 0.05 to 0.15 s, 1.05 to 1.15 s and 1.55 to 1.65 s, and **below 0.002** at 0.8 to 0.9 s (inside the rest) |
| P28 | Slow the SoundFont download by 400 ms; press Play; then Stop; press Play again | During the first wait `#play` has `data-state="loading"` and its text names the download size; then `playing`; Stop returns to `idle`; the second Play never shows `loading` and the SoundFont was requested **once** in all |
| P29 | Render `part vn violin` ⏎ `vn: C4/1` and `part pno piano` ⏎ `pno.rh: C4/1` ⏎ `pno.lh: R` with `renderSound` | Both are at least 0.003 loud at 0.05 to 0.15 s and the two sample arrays are **not** equal (each instrument has its own sound) |

### "What's new" (F45)

A fifth item in the 0.5 entry: topic `sound`, name "Sound", text "Play now sounds like the instrument: piano, violin, flute or cello. The first Play downloads the sounds once (32 MB). On the command line, `zy play` does the same.", example `part vn violin\npart vc cello\nblock 1 {\n  vn: G4/4 A B C5\n  vc: C3/2 G2\n}`.

## Done means

F44 and F45 pass `./verify` with evidence (the new layers, P27 to P29, P4 changed, layer 10's equality check, the selftest cases); the SoundFont fetch works on a clean machine and in CI; `NOTICE` and the playground footer carry the SoundFont licence note; the spec's `zy play` row and the CLI page say what D17 says.

## What I need from Marshall

Approval of this revision. After that I merge it into `CONTRACT.md` in a commit marked `approved-by: Marshall`.
