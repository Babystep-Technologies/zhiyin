# Questions for Marshall (0.2)

Newest first. Each question: date, feature, the question, what is blocked, and the answer once given.

## Q3 · 2026-12-19 · F22 · answered

**Question.** Contract test P13 says every file the playground serves for its version contains no email address, defined as letters, `@`, letters, a dot, letters. Verovio's `verovio-module.mjs`, which we serve unmodified (a licence condition), contains six strings that match that pattern but are not addresses:

```
att.beaming.vis@beam.rend    att.endings@ending.rend     att.mensural.vis@mensur.form
att.rehearsal@reh.enclose    att.tuplet.vis@num.format   rend@glyph.auth
```

(They are attribute names from MEI, the music-notation format Verovio reads.) Every file we write is clean once the Feedback code is gone. So P13 as written would fail whatever we do. How should P13 treat Verovio's files?

**Options.**

- **A (recommended).** P13 scans the files Zhiyin writes (the page, our scripts, the style sheet, the compiler's JavaScript adapter) and also Verovio's `NOTICE.txt`, but not Verovio's two JavaScript files, which are third-party and unmodified. Anything we add to the playground stays covered.
- **B.** P13 scans every file, with an allowed list of exactly these six strings. This covers Verovio too, but breaks when Verovio is upgraded and its strings change.
- **C.** P13 scans every file, and we modify Verovio's script to rename the strings. This breaks the "served unmodified" licence note; not recommended.

**What is blocked.** Only F22's P13. The rest of F22 (removing the button and the code, deleting P6, trimming P8) does not depend on the answer.

**Answer (2026-12-19, Marshall in the conversation).** "A: scan our files + Verovio NOTICE". Contract P13 now says so.

## Q2 · 2026-12-19 · new feature F22 · answered

**Question.** You asked for the playground to carry no email address and no feedback button, and to put that in the loop. Do you approve this addition to the 0.2 contract?

**Where the email is today.** `playground/src/index.html` (the Feedback link), `playground/src/app.mjs` (`FEEDBACK_TO`, and the code that fills the email body), and the browser tests P6 and P8 of the approved 0.1 contract. It is also in the **live** `/v0.1/` on `playground.zhiyin-lang.org` and on the old bucket address, because 0.1 shipped with the button.

**Proposed feature F22: no Feedback, no email** (depends on F20; built after F21).

- Remove the Feedback link, its code and the email address from `playground/src/`.
- **Changes to approved 0.1 tests** (they live in `playground/tests/`, which is protected):
  - **P6** ("Press Feedback: an email opens …") is deleted.
  - **P8** ("Feedback always links the text on screen; after Share the address bar follows edits") keeps only its second half: after Share, the address bar follows later edits.
  - P5 and P7 are unchanged.
- **New test P13:** open the playground. There is no element `#feedback` and no link starting `mailto:`; and every file the page serves for its version (the HTML, the scripts, the style sheet, the text files) contains no `mailto:` and no `@` between letters, such as an email address.
- `loops/0.2/VERIFY.md` will not mention Feedback.
- The 0.1 contract, its `VERIFY.md` and its progress notes are history and stay as written.

**The live `/v0.1/`.** Its published files still contain the email until they are replaced. Options:

- **A (recommended).** Take `/v0.1/` offline now (delete its files from the site and the archive bucket). `/v0.2/` replaces it when 0.2 ships, and nothing is lost: the tag `v0.1.0` can rebuild it. The root page would point to nothing until 0.2 ships; that is fine while there are no testers.
- **B.** Publish a patch version of 0.1 without the button (tag `v0.1.1`). This needs the same test changes and a second release, to keep a version nobody uses.
- **C.** Leave it until 0.2 ships.

**Git history.** The address is also in earlier commits and in the tag `v0.1.0` of the private repository. Your git commits already carry it as the author address, so I would not rewrite history for it; tell me if you want that anyway.

**Answer (2026-12-19, Marshall in the conversation).** Approved F22 as written ("Approve F22 as written"), and for the live `/v0.1/`: "A: take it offline now". The contract and `features.json` now include F22; the harness's list of required browser tests changes with it (see the contract).

## Q1 · 2026-12-03 · hosting · answered

**Question.** How should the playground be hosted on Google Cloud, with what login, and who sets it up?

**Answer (2026-12-03, Marshall in the conversation).** No login: "the project is not well known, a public URL is fine". Testers' accounts: "it doesn't matter". Setup: "I will set it up, keep it out of the actual development plan of Zhiyin, just tell me what to do." So deploy is no longer a 0.2 feature (the draft's F22 and decisions K7 and K8 are removed), and the notes for Marshall are in the `Babystep-Technologies/zhiyin-lang.org` repository (`ops/deploy-gcp.md`). This replaces the invite-only login decided on 2026-11-29.

## Q4 · 2026-12-19 · F23 · answered

**Context.** The independent evaluation (`EVALUATION.md`) found no blocker. Marshall chose to fix its four minor findings, E01 to E04, as a new feature F23 before Gate B. Notes E05 to E07 (courtesy-sign edge cases) stay as documented behaviour; the stale comment (E08) is fixed in passing. F23 adds approved expected results, so the contract and `features.json` change: **please approve the table below, or edit it.**

**Proposed F23 (depends on F19, F18; fixtures `016-*`).** Each fixture has exactly the one diagnostic shown and no output. Existing 015 fixtures do not change.

| Fixture | Source | Code | Position | Message | Help |
| --- | --- | --- | --- | --- | --- |
| 016-E0211-oneline | `key G major { block 1 { melody: F4/1 } }` | E0211 | 1:15 | inside a key scope, write blocks | put the blocks on their own lines, such as `block 1 {` |
| 016-E0210-extra | `key G major major` ⏎ `melody: C4/1` | E0210 | 1:13 | `key` takes one tonic and one mode | write `key G major` |
| 016-E0210-lower | `key g major` ⏎ `melody: C4/1` | E0210 | 1:5 | a key's tonic is a capital letter A to G | write `key G major` |
| 016-E0210-mode-case | `key G Major` ⏎ `melody: C4/1` | E0210 | 1:7 | `Major` is not a mode | write major or minor, in lower case |
| 016-E0211-brace-line | `key G major` ⏎ `{` ⏎ `  block 1 {` ⏎ `    melody: F4/1` ⏎ `  }` ⏎ `}` | E0211 | 2:1 | a key scope's `{` goes at the end of the `key` line | write `key G major {` |
| 016-IR-keyspan | an `.ir.json` with an 8-sharp key | IR error | (IR path) | a key signature has at most 7 sharps or flats | (as for E0502) |

(Marshall dropped `016-E0210-natural` on 2026-12-19: `key G= major` keeps its current E0210 message and gets no fixture. Positions are my best reading of the evaluation's observed output; the implementer confirms each against the code and asks if one disagrees. `key G ♯ major` keeps its current E0210 message; Unicode accidentals stay out of scope.)

**New IR invariants for `validate` (this changes a Core IR invariant, so it needs Marshall's approval):** a staff's key spans are ordered by `from_bar`, each `from_bar` is within the staff's bars, and a key's signature has at most 7 sharps or flats (`|fifths| <= 7`, tonic alteration -1, 0 or 1). `compile(source)` is unchanged.

**What is blocked.** All of F23. F18 to F22 stand and pass.

**Answer (2026-12-19, Marshall in the conversation).** "Yes I approve the table" (with `016-E0210-natural` dropped), and "Approve the IR rules". The contract now has F23, the 016 table with the IR fixture's exact message, and the three key-span invariants; the spec's invariant list gains item 6.
