# The pieces of 0.14

Draft texts for F122 and F129. They move into section 6 of the contract at Gate A.

## 094a, Debussy, *Clair de lune*

Read from the first edition, E. Fromont, Paris, 1905, and compared with the Mutopia encoding (public domain): both have the wavy line at the same chords. Twelve chords get `!arpeggio`, and nothing else changes.

| Bar | Right hand | Left hand |
| --- | --- | --- |
| 25, 26 | both chords of each bar | both chords of each bar |
| 55 | | `[C4 Eb4 F4 Ab4 C5]/4.!arpeggio` |
| 57 | | `[Gb3 Bb3 Db4 Eb4]/4.!arpeggio` |
| 72 | `[Ab5 Db6 F6 Ab6]/2.!arpeggio` | `[Db4 Ab4 Db5 F5]/2.!arpeggio` |

Bars 25 and 26:

```
pno.rh: "dim. molto" dim { 8va { [Ab5 Db6 Ab6]/2.-!arpeggio [Ab5 Db6 Ab6]/4.-!arpeggio | [Ab5 Db6 Ab6]/2.-!arpeggio } [Ab4 Eb5 Ab5]/4.!arpeggio }
pno.lh: dim { ped ([F4 Ab4 Db5 F5]/2.-!arpeggio ped [Fb4 Ab4 Bb4 Db5 Fb5]/4.-!arpeggio | ped [Eb4 Gb4 Ab4 Db5 Eb5]/2.-!arpeggio) ped [Ab3 Eb4 Gb4 C5]/4.!arpeggio }
```

## 099a, Satie, *Gymnopédie No. 1*

**Source:** the original edition, in the scan at Wikimedia Commons (public domain, dated Paris, 1888), which prints all 78 bars. Every note was compared with the Mutopia encoding (public domain): there is no difference. Bars 40 to 69 have the same notes as bars 1 to 30, so they are written once, as `theme`. The first ending closes on D major and the second on D minor.

```
title "Gymnopédie No. 1"
style romantic
final-rit on
time 3/4
tempo 4=72 "Lent et douloureux"
part pno piano
key D major {
  block theme {
    pno.rh.1: pp R | R | R | R | pp r/4 cresc { (F#5 A5 | G5 F#5 C#5 | B4 C#5 } dim { D5 | A4/2.) } | f F#4/2.~ | F#4~ | F#4~ | F#4 | pp r/4 cresc { (F#5 A5 | G5 F#5 C#5 | B4 C#5 D5 } | dim { A4/2. | C#5 | F#5 } | E4~ | E4~ | E4) | p (A4/4 cresc { B4 C=5 | E5 D5 B4 | D5 C=5 B4 } | dim { D5/2.~ } | D5/2) cresc { (D5/4 | E5 F=5 G5 | A5 C=5 D5 } | dim { E5 D5 B4 | D5/2.~) }
    pno.rh.2: r/4 [D4 F#4]/2 | r/4 [C#4 F#4]/2 | r/4 [D4 F#4]/2 | r/4 [C#4 F#4]/2 | r/4 [D4 F#4]/2 | r/4 [C#4 F#4]/2 | r/4 [D4 F#4]/2 | r/4 [C#4 F#4]/2 | r/4 [D4 F#4]/2 | r/4 [C#4 F#4]/2 | r/4 [D4 F#4]/2 | r/4 [C#4 F#4]/2 | r/4 [D4 F#4]/2 | r/4 [C#4 F#4]/2 | r/4 [D4 F#4]/2 | r/4 [C#4 F#4]/2 | r/4 [C#4 F#4]/2 | r/4 [D4 F#4]/2 | _/2. | r/4 [D4 G4]/2 | r/4 D4/2 | r/4 [C=4 E4]/2 | r/4 E4/2 | r/4 E4/2 | _/4 D4/2 | _/4 D4/2 | r/4 [C=4 F=4]/2 | r/4 [C=4 E4]/2 | r/4 E4/2 | r/4 D4/2
    pno.lh.1: pp _/4 B3/2 | _/4 A3/2 | _/4 B3/2 | _/4 A3/2 | _/4 B3/2 | _/4 A3/2 | _/4 B3/2 | _/4 A3/2 | f _/4 B3/2 | _/4 A3/2 | _/4 B3/2 | _/4 A3/2 | pp _/4 B3/2 | _/4 A3/2 | _/4 B3/2 | _/4 A3/2 | _/4 A3/2 | _/4 B3/2 | r/4 [G3 B3]/2 | _/4 B3/2 | _/4 [F=3 A3]/2 | p _/4 A3/2 | _/4 [G3 B3]/2 | _/4 [D3 G3 B3]/2 | r/4 [C=3 E3 A3]/2 | r/4 [C=3 F#3 A3]/2 | _/4 A3/2 | _/4 A3/2 | _/4 [D3 G3 B3]/2 | _/4 [C=3 E3 A3]/2
    pno.lh.2: ped G2/2. | ped D2/2. | ped G2/2. | ped D2/2. | ped G2/2. | ped D2/2. | ped G2/2. | ped D2/2. | ped G2/2. | ped D2/2. | ped G2/2. | ped D2/2. | ped G2/2. | ped D2/2. | ped G2/2. | ped D2/2. | ped F#2/2. | ped B1/2. | ped E2/2. | ped E2/2. | ped D2/2. | ped A1/2. | ped D2/2. | ped D2/2. | ped D2/2. | ped D2/2. | ped D2/2. | ped D2/2. | ped D2/2. | ped D2/2.
  }
  block major-end {
    pno.rh.1: D5/2 cresc { (D5/4 | G5/2. | F#5 } | B4/4 A4 B4 | C#5 D5 E5 | C#5 dim { D5 E5 | F#4/2. } | [C=4 E4 A4 C=5]) | [D4 F#4 A4 D5]
    pno.rh.2: r/4 D4/2 | r/4 [E4 G4]/2 | r/4 [C#4 F#4]/2 | r/4 [D4 F#4]/2 | r/4 [C#4 E4 A4]/2 | r/4 [C#4 F#4 A4]/2 | r/4 D4 [D4 G4] | _/2. | _/2.
    pno.lh.1: _/4 [C=3 F#3 A3]/2 | _/4 B3/2 | _/4 A3/2 | _/4 B3/2 | _/2. | _/4 A3/2 | r/4 [B2 A3] [E3 B3] | _/2. | _/2.
    pno.lh.2: ped D2/2. | ped E2/2. | ped F#2/2. | ped B1/2. | ped E2/2. | ped E2/2. | ped E2/2. | ped [A2 G3]/2. | ped [D2 A2 D3]/2.
  }
  block minor-end {
    pno.rh.1: D5/2 cresc { (D5/4 | G5/2. | F=5 } | B4/4 C=5 F=5 | E5 D5 C=5 | E5 D5 C=5 | dim { F=4/2. | [C=4 E4 A4 C=5] } | [D4 F=4 A4 D5])
    pno.rh.2: r/4 D4/2 | r/4 [E4 G4]/2 | r/4 [D4 F=4 A4]/2 | r/4 [C=4 F=4]/2 | r/4 [C=4 E4 A4]/2 | r/4 [C=4 F=4 A4]/2 | r/4 D4 [D4 G4] | _/2. | _/2.
    pno.lh.1: _/4 [C=3 F#3 A3]/2 | _/4 B3/2 | _/4 A3/2 | _/4 A3/2 | _/2. | _/4 A3/2 | r/4 [B2 A3] [E3 B3] | _/2. | _/2.
    pno.lh.2: ped D2/2. | ped E2/2. | ped E2/2. | ped E2/2. | ped E2/2. | ped E2/2. | ped E2/2. | ped [A2 G3]/2. | ped [D2 A2 D3]/2.
  }
}
form theme major-end theme minor-end
```

Typed out in full, with the slurs over the two joins closed in the next bar (Q10), the same text compiles with 0.13 without errors or hints, and lasts 3 minutes 16 seconds.

**Where our score differs from the print:**

- The print gives the two halves slightly different slurs and hairpins. Ours are the same in both. The first slur ends at bar 8, as the second half has it. The long slur of bar 13 ends with the tied E, at bar 21, because a slur ends on the last note of a tie; the print ends it at bar 19, and in the second half at bar 59. The hairpins are those of the first half.
- The `f` of bars 9 and 48, the `pp` of bar 40 and the `p` of bar 61 stand before the second beat in the print. Ours are on the first beat, where the print has the same signs elsewhere.
- In the print, one stem joins the notes of a chord on both staves. Ours has a stem on each staff.
- In bars 37 and 76 the left hand has three lines. The two upper ones are written as chords.
- Ours are the tempo number, 72, the pedal in every bar (the print has none), and the slower end, `final-rit on`.
