# The `zy` command (draft, decided 2026-11-29)

zhiyin ships as one binary named `zy`. Where a package registry needs a name, the package is `zhiyin` (`zy` is taken on crates.io); the command is always `zy`.

## Commands

| Command | Does | Arrives |
| --- | --- | --- |
| `zy piece.zy [--written]` | Writes `piece.musicxml` and `piece.mid` next to the source. `piece.mid` is the performance; with `--written` it is exactly what the text says, for other music software | 0.10 |
| `zy build piece.zy` | Same as `zy piece.zy` | 0.16 |
| `zy build` (no file) | Builds the project's entry file, named in the Baofile (`main.zy` by default); every file of a project still builds alone | 0.16 |
| `zy build piece.zy --score` | MusicXML only | 0.x |
| `zy build piece.zy --sound` | MIDI only | 0.x |
| `zy build piece.zy -o <dir>` | Writes the outputs into `<dir>` | 0.x |
| `zy check piece.zy` | Prints errors, warnings and hints, each with its advice on a line below, then `piece.zy: no errors` when there are none; writes nothing | 0.11 |
| `zy --version`, `zy help [command]` | Version and help | 0.11 |
| `zy fmt`, `zy import song.musicxml` | Formatter; MusicXML import | 0.18 |
| `zy init`, `zy add`, `zy install`, `zy update`, `zy vendor`, `zy bao build`, `zy bao push` | Baos (packages) | First bao release |
| `zy render piece.zy --out dir` | Draws the score as SVG with the `verovio` program (found on the PATH): `score.svg`, then `score-2.svg` and so on for more pages. Prints the diagnostics as `zy build` does; with an error it writes nothing and exits 1; without `verovio` it says so and exits 2. SVG ids are fixed by the score, so one score gives one file | 0.4 |
| `zy render piece.zy --pdf` | PDF output | later |
| `zy play 'C4/4 D E F'` | The same for notes typed in quotes, with no file: notes alone play on one staff, and a whole piece may be typed too. An argument that names a file, or ends in `.zy`, is a file. Use single quotes, so the shell leaves `!` and `\|` alone | 0.12.1 |
| `zy play piece.zy [--soundfont f.sf2] [--out f.wav]` | Makes the sound of the performance (0.10) with a SoundFont (GeneralUser GS, fetched once with `curl` and checked by SHA-256) and plays the WAV file with the system player (`afplay`, `paplay`/`aplay`, PowerShell); with `--out` it writes the WAV and plays nothing. Exit 0 played or written, 1 the piece has errors or no music (it says "nothing to play"), 2 the sound could not be made, or `--out` names the input file | 0.5 |

## Rules

1. **One binary, subcommands.** An argument ending in `.zy` is a file, never a subcommand, so `zy piece.zy` is unambiguous.
2. **Outputs are named after the input** (`minuet.zy` → `minuet.musicxml`, `minuet.mid`) and never overwrite the source.
3. **Diagnostics** print for people by default (code, position, message, help line). `--format json` prints the same data as JSON, matching `Output::diagnostics_json()` and what the playground shows.
4. **Exit codes:** 0 compiled (warnings and hints allowed), 1 the piece has errors, 2 usage or file problems.
5. **One compiler.** Every command that compiles calls `zhiyin::compile(source)`, the same function the playground's WebAssembly build calls.
6. **Harness mode stays.** `zy build <input> --out <dir>` writes `diagnostics.json`, `score.musicxml`, `score.mid` (the written sound), `performance.mid` (0.10) and `ir.json`, and accepts `.ir.json` input. `./verify` depends on it, so it does not change without Marshall's approval.

## Installing (alpha from 0.12.1, decided by Marshall 2026-12-29)

The install script and the public pages live at zhiyin-lang.org. `install.sh` and `install.ps1` there lead to the installers of the newest GitHub Release. Homebrew and crates.io come later.

```sh
curl -fsSL https://zhiyin-lang.org/install.sh | sh    # macOS and Linux
brew install zhiyin                                  # Homebrew (later)
cargo install zhiyin                                 # from source (later)
```

Windows, in PowerShell: `powershell -ExecutionPolicy Bypass -c "irm https://zhiyin-lang.org/install.ps1 | iex"`. Prebuilt binaries cover macOS (Apple silicon, Intel), Linux (x86-64, ARM) and Windows (x86-64) and are attached to each GitHub Release, built by `dist` (formerly cargo-dist).

## Open

- Verovio is LGPL-3.0. Since 0.4 `zy render` runs the separate `verovio` program rather than building it into the binary, so zhiyin's binary does not contain Verovio; the playground serves Verovio with its own notice.
- Which SoundFont, and where `zy play` caches it.
