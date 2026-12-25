# Questions for Marshall, version 0.10

Each question has a recommendation, and the draft contract assumes it.

## Q1 · 2026-12-25 · Gate A · what `E4` means on a guitar

Guitar music sounds an octave lower than it is printed. **Recommendation:** `E4` is the note you hear, the open top string, as for every other instrument. The clef with the small 8 puts it in the top space, where a guitarist reads it. So one melody can move from violin to guitar without changing a letter, and the homepage's "Greensleeves" already works this way.

The alternative is the note a guitarist reads, `E5` for the same string. Someone copying from a guitar book would then copy letter by letter, but `E5` would sound different on two instruments.

Some guitar music prints a plain treble clef and leaves the octave unsaid. Ours prints the 8, which says it.

## Q2 · 2026-12-25 · Gate A · are the rules on for every piece?

**Recommendation:** yes, with one line, `perform plain`, that turns them all off. A beginner then hears a played piece without asking for it, which is what the white paper plans ("built-in defaults"). The line is for hearing exactly what is written, for sending the notes to other music software, and for comparing the two.

The approved sound files do not change: today's written sound stays as a file of its own, and the performance is a second file made from it. Play, `zy play` and `zy piece.zy` use the performance.

The alternatives: off until asked for (nobody would find them), or on with no way to turn them off.

## Q3 · 2026-12-25 · Gate A · how big is the gap between plain notes?

**Recommendation:** an eighth of the note, at most 1/16 of a second. That is half of what the end of a slur gets, so a slur is now heard along its whole length and not only at its end. I found no published number for plain notes, so this one is for your ear: `minuet-plain` and `minuet-gap` (see "Listening").

## Q4 · 2026-12-25 · Gate A · how strong is "high notes louder"?

The published rule is 3 decibels an octave. **Recommendation:** about 1, one step of MIDI loudness for every two semitones. The published strength was made for one melody line. On a piano, with hands two octaves apart, it would add about 6 decibels between them, more than a whole dynamic word, on top of the softer left hand.

## Q5 · 2026-12-25 · Gate A · melody lead: louder, or also earlier?

Pianists play the melody louder, and it also sounds up to about 30 thousandths of a second early. Research puts most of that head start down to the loudness itself: a key struck harder reaches the string sooner. **Recommendation:** only the loudness, by playing the left hand 8 steps softer, half a dynamic word. It is what the white paper says ("right hand slightly louder"), and every note keeps its place, so Spotlight and the checks stay exact.

It steps aside when you write different dynamics for the two hands, and in bars where the right hand is silent. In the Invention, where both hands have the tune, the left is still a little under; `p:lh`-style dynamics set it as you like.

## Q6 · 2026-12-25 · Gate A · duration contrast at the published strength, or double?

In bar 1 of the Minuet the quarter note becomes 3 percent longer and the eighths 2 percent shorter. That is just about what listeners can notice. **Recommendation:** the published strength, because the rule should be felt and not heard, and because too much makes even eighths limp. Double is 7 and 3 percent: compare `minuet-contrast` with `minuet-contrast2`.

## Q7 · 2026-12-25 · Gate A · when does a piece slow down at its end?

**Recommendation:** in a piece of 8 bars or more, over the next-to-last bar, to three quarters of the tempo. A written *rit.* goes to two thirds, so this one is gentler. Short snippets, which is most of what people type in the playground, never slow down. If you write any tempo word or fermata in the last two bars, your ending is the one that plays. A piece meant to loop needs `perform plain`.

## Q8 · 2026-12-25 · Gate A · one version, or two?

**Recommendation:** one, as planned, in 9 features. The guitar (F73) and `ff | p` (F74) stand alone and come first. If you want the guitar live soon, it could go out alone as 0.10 and the performance as 0.11. If time runs short, the rules can be dropped from the end of the list, one at a time.

## Q9 · 2026-12-25 · Gate A · the release dry run

The plan puts a private dry run of the release pipeline (`dist`: programs and installers for macOS, Linux and Windows) at 0.10. The repository is public now, so a dry run would be visible, and it changes the workflow files rather than the language. **Recommendation:** leave it out of this contract and make it a step of its own between 0.10 and 1.0.

## Listening

A throwaway prototype of the five rules, played with our own SoundFont. The files are only on Marshall's computer, in `/tmp/spike10/wav`, not in the repository: `minuet-plain` and `minuet-all` (all rules), one file for each rule alone (`gap`, `high`, `balance`, `contrast`, `ritard`), `minuet-contrast2`, and `plain` and `all` for `greensleeves` and `invention`.
