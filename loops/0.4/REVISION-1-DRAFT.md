# Draft revision 1 of the 0.4 contract: `zy render`

**Status: draft, waiting for Marshall.** Nothing here changes the approved contract until Marshall approves this draft in his own words. On approval the text below is merged into `CONTRACT.md` (section 2 scope, section 3 out of scope, section 4 decisions, section 5 features, section 6 fixtures) with `approved-by: Marshall`, and F36 is added to `features.json`.

**Why.** Marshall, 2026-12-19: `zy render` belongs in 0.4, as the implementation plan's row 7 says ("zy render (SVG, PDF)"). The approved contract left it out (T9, option A) because it needs a dependency.

## Decisions needed

| # | Decision | Proposal |
| --- | --- | --- |
| R1 | What `zy render` does | `zy render <input.zy> --out <dir>` compiles the file and writes the score as pictures: `score.svg` (one file per page, `score-2.svg` and so on) and, if R3 allows, `score.pdf`. Errors are printed as `zy build` prints them and nothing is written |
| R2 | How the score is drawn | **A (proposed): call Verovio, the engraver the playground and `./verify` layer 7 already use.** B: write a drawing routine of our own (weeks of work, and not what the plan asks for) |
| R3 | How Verovio is reached, a **new dependency** | **A (proposed): the `verovio` command-line program, found on the PATH.** No new Cargo dependency, nothing bundled; `zy render` says "install Verovio to use render" when it is missing. SVG only; PDF later. B: link Verovio into `zy` as a Rust crate (the build then needs a C++ compiler and is slower; PDF still needs more). C: SVG now through A, PDF in a later version |
| R4 | How it is verified | Layer 7 already draws every fixture with Verovio. A new check runs `zy render` on a few fixtures, confirms the SVG exists, is well-formed XML and draws the expected number of notes and ties, and that two runs give identical files (determinism). A missing Verovio makes layer 7's new check fail, never skip |
| R5 | Playground | No change |

## Feature

| id | Feature | Fixtures | Depends on |
| --- | --- | --- | --- |
| F36 | `zy render`: SVG from a `.zy` file, the new layer-7 check | `025a-render-ties` (`021a` input), `025b-render-error` (an error input writes nothing) | F35 |

Placed last, after the playground feature F35, so the approved features are not delayed.

## What I need from Marshall

Approve, or change, R1 to R5. In particular **R3**: a command-line program on the PATH is the smallest step (and works the same way `./verify` already depends on Verovio), but it makes `zy render` unavailable to someone without Verovio installed. Bundling it is a bigger change.
