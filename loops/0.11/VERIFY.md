# Verify version 0.11 (Gate B)

For Marshall. Work through this top to bottom, about 30 minutes. Tick the boxes. **Any box left unticked means 0.11 is not done.** When everything is ticked, tell Claude in your own words that you approve 0.11; only then is the version set to 0.11.0 (which also moves the share links to `/v0.11/`).

What 0.11 is: **scores with beams and a final barline, two complete pieces, and a player.** Use your local playground, http://localhost:4174. The heading says 0.11.

## 1. The checks

- [ ] The newest **verify** run on GitHub is green

## 2. Beams and the final barline

```
melody: C5/8 D E F G/16 F E D C/4 | C5/8. D/16 E/8 r F/16 G A B C6/4
```

- [ ] The beams show the beat, and the piece ends with a thin and a thick line

## 3. One hand or both

`p` in both hands, then `f` in the right only; `sfz` in both hands, then in the right only, then in the left only.

```
part pno piano
pno.rh: p C5/2 f D | mf C5/2!sfz D!sfz | E/1
pno.lh: p C3/2 D | mf C3/2!sfz D | E/1!sfz
```

- [ ] Bar 1: one `p` between the staves, `f` above the right hand, and only the right hand gets loud
- [ ] Bar 2: one `sfz` between the staves with one `mf`, then one above the right hand
- [ ] Bar 3: `sfz` below the left hand

The eight dynamics, softest first (Q16). Each bar is louder than the one before, and all are the same piano.

```
part pno piano
pno.rh: r/1 | r | r | r | r | r | r | r
pno.lh: ppp C4/8 G E G C G E G | pp C G E G C G E G | p C G E G C G E G | mp C G E G C G E G | mf C G E G C G E G | f C G E G C G E G | ff C G E G C G E G | fff C G E G C G E G
```

- [ ] It is one instrument from `ppp` to `fff`

## 4. The two pieces

Paste the text of `tests/fixtures/066a-bach-invention-1/input.zy`, then of `tests/fixtures/067a-mozart-k545/input.zy`. Compare each with your edition; the differences we know of are in section 6 of the contract. Listen to each to the end.

- [ ] Bach, Invention No. 1: the score is right, the performance is musical
- [ ] Mozart, K. 545, first movement: the score is right, the performance is musical

## 5. The player

With the Mozart still open:

- [ ] Pause and Resume keep the place; the line follows the music, and the page scrolls along
- [ ] Click a note in the score, then a word in the source: Play starts there
- [ ] Select a few bars of one hand: only those notes sound. Escape brings the whole piece back
- [ ] The same with a rectangle in the score, also with Highlight off
- [ ] Pause in the middle, then type ` X` at the end: the button says Play, and the slider still works
- [ ] A click in the source while it plays leaves Follow on; scrolling turns it off

Paste this and select only `D~`; the D sounds for four beats. Then play it all; the line is on the last long note when it starts.

```
tempo 60
melody: C4/2 D~ | D/2 E | C5/4 acciaccatura { D5 E5 } C5/2.
```

- [ ] Both are so

## 6. The error messages

- [ ] `spec/errors.md` reads well (you approved its three changed messages in Q13, and the words for E0102 and E0303 in Q15)

## Good to know

- With the slider at its very end nothing is left to play (E10 of the evaluation); this stays as it is.
- Two voices on one staff come in 0.12, with Für Elise and the Nocturne in E flat.
