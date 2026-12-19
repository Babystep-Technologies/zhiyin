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
