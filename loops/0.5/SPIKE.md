# Sound spike (F43)

Question: can the sound come from a SoundFont and RustySynth, in the browser and on the command line, and how will it be tested? Date: 2026-12-20. No product code changed; the spike lived in a scratch crate outside the repository.

## What I tried

1. **RustySynth 1.3.8** (MIT, no dependencies of its own) built to WebAssembly (`wasm32-unknown-unknown`, `opt-level = "s"`, LTO): **176 KB**.
2. Ran that `.wasm` in Node with the SoundFont below and the MIDI files `zy build` writes. It rendered the 2.5 s piano fixture `026a` in **46 ms** and needed **66 MiB** of memory (the SoundFont is held in memory). The same code built natively rendered the same 2.5 s in 24 ms. The two give **identical** loudness values, window by window.
3. Rendered `017a-rest` (`melody: C4/4 r D E`, 120 bpm) and read the loudness (RMS) in 100 ms windows. The first note sounds at 0.014 and dies away; the rest (0.5 s to 1.0 s) falls to 0.000 by 0.9 s; the D at 1.0 s comes back at 0.014. Silence in a rest and sound at a note can be measured this way.
4. Rendered `019a-omitted-staff` (violin and a silent cello): the violin's loudness is steady at about 0.03, a different level and shape from the piano, so each instrument's General MIDI program is being used.

## The SoundFont

| | |
| --- | --- |
| Candidate | **GeneralUser GS 2.0.3**, by S. Christian Collins |
| Size | 32,319,396 bytes (32 MB) |
| SHA-256 | `9575028c7a1f589f5770fccc8cff2734566af40cd26ed836944e9a5152688cfe` |
| Licence (its `LICENSE.txt`, v2.0) | Free to use "without restriction", and to use in software projects and to modify. Two conditions to respect: do not link to the author's download files, host our own copy; and the author cannot be 100% sure of the origin of every sample (he knows of no complaint since 2000). That sample-origin note is the one risk |
| Where it lives | Not in the git repository (32 MB). It is fetched and checked against the SHA-256: by the playground build into our own site, by `zy play` on first use into the user's data folder, and by CI with a cache |
| What I did not check | A smaller SoundFont for faster page loads. Candidates exist (about 6 MB) but I have not read their licences, so I do not propose one |

## What `zy play` needs

- **No audio-output crate is required.** The lightest route is the one `zy render` takes: `zy play` renders the piece to a WAV file with RustySynth and hands it to the system player (`afplay` on macOS, `aplay` or `paplay` on Linux, PowerShell's `SoundPlayer` on Windows), and says so, with a clear message, if none is found. `zy play --out file.wav` writes the WAV and plays nothing; that is also what tests use.
- The alternative is a real-time audio library (`cpal` 0.18 is the usual one). It needs system audio headers on Linux (a problem for CI) and is a larger new dependency. I do not recommend it for 0.5.
- The only new Rust dependency is therefore `rustysynth` (MIT, no dependencies), in `zy-cli` and `zy-wasm`. A WAV file is simple enough to write by hand.

## How a test hears the sound without a person

Render the MIDI with the SoundFont to samples, then measure the loudness in windows. Rule used for the proposal: for each note, the window starting 50 ms after its start must be above a floor (0.003); for each rest, the window 300 ms after the rest begins must be below a floor (0.002), allowing for the release tail. Both checks work on the spike's numbers (notes 0.010 to 0.015; rests 0.000 to 0.001 after 0.3 s). The test needs the SoundFont file, so CI downloads it, checks the SHA-256 and caches it. In the browser the same check runs through the WebAssembly renderer.

## Verdict

**RustySynth works as WebAssembly and natively, with the SoundFont, at a cost that is fine for a piece of a few minutes (a 3-minute piece renders in a few seconds, once, before the first Play).** Nothing found stops F44 and F45. The open points are decisions for you (QUESTIONS Q3), not failures.

## What the playground does today and what changes (F44)

Today `playback.mjs` plays the MIDI file as simple tones. F44 replaces that with: render the file with the SoundFont (WebAssembly) into an audio buffer, then play the buffer; Stop still works; the simple tone is removed. First Play downloads the SoundFont (32 MB, cached by the browser) and shows a "loading sounds" state. This is not built: it needs your answers below and an approved Revision 1.
