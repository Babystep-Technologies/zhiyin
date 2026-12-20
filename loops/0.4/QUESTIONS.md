# Questions for Marshall, version 0.4

## Q1 · 2026-12-19 · F33 · answered

Two expected results in section 6 of the contract cannot be produced as written. I built the split and checked it against `024a`, `024b`, `024d` and `024e`, which match exactly. I left `024c` and `024f` out, because their expectations look wrong. F33 stays `"passes": false` until you answer.

**1. `024f-split-carries-sign`: the help line disagrees with T12.** The contract's help is `write the tie yourself, such as `F#/2~ F#/4~ | F#/4``, with the note "three-quarters in bar 1 is a half and a quarter". T12 says each side is written "with the fewest notes that add up exactly". Three quarters is **one** note, a dotted half, so the compiler gives `F#/2.~ | F#/4`. (The other help lines, `D/2~ D/8~ | D/4.` for 5/8 and 3/8, agree with both readings, because 5/8 needs two notes.)

- **A (recommended).** Fewest notes, as T12 says: the help is `write the tie yourself, such as `F#/2.~ | F#/4``. The printed score has a dotted half tied to a quarter. I change only the `024f` help text.
- **B.** A half tied to a quarter, as the example says. That needs a rule that is not "fewest notes", for example "never use a dotted note for the part before the barline", and it would make the score show two tied notes where one dotted note is the usual spelling.

**2. `024c-split-then-short`: the position is not on any line.** The contract says E0401 "at 3:9", but the input has two lines (`time 3/4` ⏎ `melody: C4/4 D/2. | E/4`), so line 3 does not exist. The compiler reports it at the first note written in bar 2, the E, which is **2:21**. The message and help match the contract: "bar 2 of melody lasts 1/2; 3/4 needs 1/4 more", help "add a quarter note of silence, such as `r/4`".

- **A (recommended).** 2:21, the first note of the short bar, as every E0401 since 0.1 is reported at the first note of its bar. Only the position in the `024c` expectation changes.
- **B.** 2:9, the start of the line, as the contract's column suggests.

**What I did meanwhile.** Both fixtures are not created yet. Everything else for F33 is built and passes `./verify`. I will add the two fixtures once you answer, then record F33.

**Answer (2026-12-19, Marshall in the conversation).** "2. Choose A. 3. Choose A." So `024f` has the help `F#/2.~ | F#/4` and `024c` reports E0401 at 2:21. The contract's section 6 is corrected in both places, quoting this answer.

## Q2 · 2026-12-19 · `zy render` · answered

Marshall: "Revise the contract yes" (about adding `zy render` to 0.4). The draft revision is in `loops/0.4/REVISION-1-DRAFT.md`. It changes the approved contract, so it waits for his approval of the draft.

**Answer (2026-12-19, Marshall in the conversation).** "approve the render revision". R1 to R5 are merged into the contract as Revision 1, with feature F36 and fixtures `025a` and `025b`. Open for F36: whether the `verovio` program can be installed (R3 says so).

## Q3 · 2026-12-19 · F36 · answered

**Question.** R3 says `zy render` calls the `verovio` command-line program. I checked before writing any code. The program can be had on this Mac (`brew info verovio` shows stable 6.4.1, the same version `./verify` pins for Python; I have **not** installed it). The CI cannot get it as things stand: `.github/workflows/verify.yml` installs only the Python package (`pip install -r tools/requirements.txt`), which has no command, and the new layer-7 check must fail, never skip, when the program is missing (R4). Changing a workflow is a protected change that needs your approval, and I do not know that Ubuntu's package list has a `verovio` program (it may need building from source in CI, which is slow). So F36 cannot be green in CI without a decision.

**Options.**
- **A (recommended).** Keep R3. I install `verovio` with Homebrew here (you confirm), and a workflow step installs or builds it in CI, which I would draft for your approval. The CI job that already runs `./verify --no-render` stays as it is. Cost: one CI step, and a slower first CI run if it must be built.
- **B.** `zy render` runs a small Python script in `tools/` that uses the pinned `verovio` package, which CI already has. Nothing new to install in CI, but `zy render` then needs Python and the `.venv`, which is wrong for a command people install on their own.
- **C.** Link Verovio into `zy` as a Rust crate (the old option B of R3). Works everywhere, adds a C++ build to every machine and to CI, and is the largest change.
- **D.** Leave `zy render` out of 0.4 again and do it in 0.5.

**What I did meanwhile.** Nothing for F36 yet. F30 to F35 are done; F36 is the only feature left in 0.4.

**Answer (2026-12-19, Marshall in the conversation).** "Choose A". Verovio 6.4.1 is built from source into `~/.local` here (Homebrew would not install it: no bottle for this Mac, and the Command Line Tools are too old). The CI step is drafted in `loops/0.4/CI-VEROVIO-DRAFT.md` and waits for his approval.
