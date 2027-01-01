// "Try this music": pieces to play and change, in the order the arrows step through them.
// Complete pieces, so that they show what zhiyin can do: piano, violin, cello and guitar alone,
// then two instruments together.
// Only music that is free to use: traditional, by a composer who died over 100 years ago,
// or written for zhiyin. No lyrics. Repeated sections are written once.
// Every piece must compile with no problems; tests/tunes.spec.mjs checks it.

export const TUNES = [
  { name: "Invention No. 1", by: "Bach, about 1720", shows: "Piano: two hands, ornaments", text: `title "Invention No. 1"
tempo 72
part pno piano
block 1..6 {
  pno.rh: r/16 C4 D E F D E C G4/8 C5 B4!prall C5 | D5/16 G4 A B C5 A4 B G D5/8 G F!prall G | E5/16 A G F E G F A G F E D C E D F | E5/16 D C B4 A C5 B4 D5 C B4 A G F# A G B | A4/8 D C5/8.!mordent D/16 B4 A G F# E G F# A | G4/16 B A C5 B4 D5 C E D B4/32 C5 D/16 G B4/8!prall A/16 G
  pno.lh: r/2 r/16 C3 D E F D E C | G3/8 G2 r/4 r/16 G3 A B C4 A3 B G | C4/8 B3 C4 D E G3 A B | C4/8 E3 F# G A B C4/4~ | C4/16 D3 E F# G E F# D G3/8 B2 C3 D | E3/8 F# G E B2/8. C3/16 D/8 D2
}
block 7..14 {
  pno.rh: G4/8 r r/4 r/16 G4 A B C5 A4 B G | F#4/8!prall r r/4 r/16 A4 B C5 D B4 C5 A4 | B4/8 r r/4 r/16 D5 C B4 A C5 B4 D5 | C5/8 r r/4 r/16 E5 D C B4 D5 C# E | D5/8 C# D E F A4 B C#5 | D5/8 F#4 G# A B C5 D/4~ | D5/16 E4 F# G# A F# G# E E5 D C E D C B4 D5 | C5/16 A5 G# B A E F D G#4 F5 E D C/8 B4/16 A
  pno.lh: r/16 G2 A B C3 A2 B G D3/8 G F# G | A3/16 D E F# G E F# D A3/8 D4 C D | G3/16 G4 F E D F E G F4/8 E F D | E4/16 A G F E G F A G4/8 F G E | F4/16 Bb A G F A G Bb A G F E D F E G | F4/16 E D C B3 D4 C E D C B3 A G# B A C4 | B3/8 E D4/8.!mordent E/16 C B3 A G F# A G# B | A3/16 C4 B3 D4 C E D F E/8 A3 E4 E3
}
block 15..22 {
  pno.rh: A4/16 A5 G F E G F A G/2~ | G5/16 E F G A F G E F/2~ | F5/16 G F E D F E G F/2~ | F5/16 D E F G E F D E/2~ | E5/16 C D E F D E C D E F G A F G E | F5/16 G A B C6 A5 B G C6/8 G5 E D/16 C | C5/16 Bb4 A G F A G Bb A B= C5 E4 D C5 F4 B | [E4 G4 C5]/1!fermata
  pno.lh: A3/8 A2 r/4 r/16 E4 D C B3 D4 C# E | D4/2~ D/16 A3 B C4 D B3 C4 A3 | B3/2~ B/16 D4 C B3 A C4 B3 D4 | C4/2~ C/16 G3 A Bb C4 A3 Bb G | A3/8 Bb A G F D4 C Bb3 | A3/8 F4 E D E/16 D3 E F G E F D | E3/8 C D E F/16 D E F G/8 G2 | [C2 C3]/1!fermata
}` },
  { name: "Allemande, Partita No. 2", by: "Bach, 1720", shows: "Violin: triplets, slurs, dynamics", text: `title "Allemande, from the Partita No. 2"
tempo 4=60 "Andante"
part vn violin
key D minor {
  block 1..5 {
    vn: r/2. r/8. f D4/16 | D/8. E/16 F G A B C#4 (B4 A G) (E5/8. G4/16) | F (C# D) (A3 B) D4 (F G C# A3) C4 E triplet { (A G F) (G F E) } | p F D F A triplet { (B A G) (A G F) } E G B D5 triplet { (C B4 A) (B A G) } | cresc { A F A C5 (F G A) C5 D A4 B D5 (G A B) D5 }
  }
  block 6..9 {
    vn: cresc { E5/16 B4 C5 G4 (A B C5) E4 F (A3 B) } dim { (G4 C) E G B } | p (A G F) A D5 (F4 E D) cresc { C# (E5 F G) } dim { A4 (G5 F E) } | (F!accent E D) E4 f D C B=3 A G# (B=4 C5 D) E4 (D5 C B4) | p (C5 B=4 A) B C5 (F/32 E D/16) C cresc { (B4 A G) A B (E5/32 D C/16) B4 }
  }
  block 10..13 {
    vn: (A4/16 G F G/32 A D/16) (C5 B=4 A) (G# F# E F) cresc { (G A B C5) | (D E F) (E D C B=4 A) (G#5 A B= A) (G F# E D) } | p (C D/32 E F/16 A) (B=4 C5/32 D E/16 G) (A4 B/32 C5 D/16 F) (G4 A/32 B C5/16 E) | (F4 G/32 A B=/16 D5) (E4 F#/32 G# A/16 C5) (D4 C# D) F= Bb (C5 D B4)
  }
  block 14..17 {
    vn: cresc { (F4/16 E F) B D5 (E F D) (B4 A B) D5 (F G/32 A B/16) A } | f G# (B=/32 A G/16) (F/32 E D/16) (F/32 E D/16) (B=4/32 A G#/16) (B E5 G) B E (D6!accent C/32 B5) | (C6/16 B=5/32 A G#/16) A dim { triplet { (C5 D E) (D C B=4) } } p cresc { (A/8. B/16) C#5 D (E G4) | (F D F A) } f (D5 F G# D4) [A3 E4 C#5 A5]/4..!accent f E5/16
  }
  block 18..21 {
    vn: E5/8. F/16 E D C# B=4 (A G/32 A Bb/16) A G F E F | (G F) (E D) (F5!accent A4 B) D4 (C G B) Eb5 (A4 C5) (F E) | D (A4 B D5) Eb4!accent G A B= C5 (D Eb C) triplet { (A5 G F#) (G F E=) } | dim { (F# C/32 D Eb/16 D) (C B4/32 A D5/16 C) } p (B4 C5/32 D E/16 G) (A4 B/32 C5 D/16 F=)
  }
  block 22..25 {
    vn: (G4/16 A/32 B C5/16 Eb) (F4 G/32 A B/16 D5) Eb4 (G5/32 F E/16) (C/32 B4 A/16) (C5/32 B4 A/16) (F#/32 E= | cresc { D/16) F# A C5 triplet { (Eb D C) (F# E= D) } } f (B5!accent A/32 G F/16) G triplet { (B4 C5 D) (C B4 A) } | G/8. A/16 B C5 D F4 E (C E G) B (E5/32 F G/16) B4 | f A F A C5 F (A4 G F) (C G C5) D E (B4 A G)
  }
  block 26..29 {
    vn: dim { F4/16 D F A D5 (F4 E D) (A3 E4 A) B C5 (G4 F Eb) } | p D B3 D4 F B (A G F) (E5 F/32 G F/16) E D C B4 G5 | (A4/32 G F E F/16 B3) cresc { (C4 E G A) (B A) (G F) } p A5 (E F D) | (B=4 D5 F A) G (E C# G) (D4 A C5) G F (C D Bb4)
  }
  block 30..33 {
    vn: cresc { (G4/16 B D5 F) Eb C A4 E5 (B3 F4 A) E5 D A4 B G | (E G B) D5 C A4 F# C5 (B4 A) G F= Eb (D E) G } | f (B A B) Eb5 (G F# G) B (C#5 A4/32 B= C5/16 E=) G4 (Bb/32 A G/16) (F/32 E | dim { F/16) (A/32 G F/16) (E/32 D A3/16) E4 (D5 C#) } p [D4 D5]/2!fermata
  }
}` },
  { name: "Prelude, Cello Suite No. 1", by: "Bach, about 1720", shows: "Cello: slurs, one long line", text: `title "Cello Suite No. 1, Prelude (Bach)"
tempo 72
part vc cello
key G major {
  block 1..4 {
    vc: (G2/16 D3 B3) A B D3 B3 D3 (G2 D3 B3) A B D3 B3 D3 | (G2 E3 C4) B3 C4 E3 C4 E3 (G2 E3 C4) B3 C4 E3 C4 E3 | (G2 F3 C4) B3 C4 F3 C4 F3 (G2 F3 C4) B3 C4 F3 C4 F3 | (G2 G3 B) A B G B G (G2 G3 B) A B G B F
  }
  block 5..8 {
    vc: (G2/16 E3 B) A B G F G E G F G B2 D3 C# B2 | (C#3 G A) G A G A G (C# G A) G A G A G | (F A D4) C# D A3 G A F A G A D F E D | (E2 B G3) F G B2 G3 B2 (E B G3) F G B2 G3 B2
  }
  block 9..12 {
    vc: (E2/16 C#3 D) E D C# B2 A (G3 F E) D4 C# B3 A G | (F E D) D4 A3 D4 F3 A (D E F) A G F E D | G# D (F= E F) D G# D B3 D3 (F E F) D G# D | (C E A) B C4 A3 E D (C E A) B C4 A3 F# E
  }
  block 13..16 {
    vc: (D#3/16 F D#) F A F A F (D# F D#) F A F A F | (G F E) G F G A F G F E D C B2 A G | (F C3 D) C D C D C (F2 C3 D) C D C D C | (G2 B F=3) E F B2 F3 B2 (G B F3) E F B2 F3 B2
  }
  block 17..20 {
    vc: (G2/16 C3 E) D E C E C (G2 C3 E) D E C E C | (G2 F3 C4) B3 C4 F3 C4 F3 (G2 F3 C4) B3 C4 F3 C4 F3 | (G2 D3 B3) A B G F E D C B2 A G F E D | (C#2 A2 E3) F G E F G (C#2 A2 E3) F G E F G
  }
  block 21..24 {
    vc: (C2/16 A2 D3) E F D E F (C2 A2 D3) E F D E F | (C2 A2 D3) F A C#4 D/8~ D/16!fermata A2 B C3 D E F G | A F D E F G A B C4 A3 F G A B C4 D | (Eb4 D C#) D (D C= B3) C4 C A3 F E D A2 B C3
  }
  block 25..28 {
    vc: (D2/16 A D3) F A B C4 A3 B G D C B2 G A B | (D2 G B) D3 G A B G (C#4 Bb3 A) Bb (Bb A G#) A | (A G= F) G G E C# B2 (A C#3 E) G A C#4 D C# | D A3 (F E F) A D F A2 D3 C# B2 A G F E
  }
  block 29..32 {
    vc: D2/8 (C4/16 B3 A G F E D) (C4 B3 A G F E D | C) (B3 A G F E D C B2) (A3 G F E D C B2 | A) (G3 F E) F A D A E A F A G A E A | F A D A G A E A F A D A G A E A
  }
  block 33..36 {
    vc: F3/16 A D A E A F A G A A A B A D A | A A B A C4 A3 D A B A C4 A3 D4 A3 B A | C4 A3 B A C4 A3 A A B A A A B A G A | A A G A A A F A G A F A G A E A
  }
  block 37..39 {
    vc: F3/16 A D E F= D F# D G D G# D A D Bb3 D3 | B=3 D3 C4 D3 C#4 D3 D4 D3 Eb4 D3 E=4 D3 F=4 D3 F#4 D3 | (G4 B3 D3) B3 G4 B3 G4 B3 (G4 B3 D3) B3 G4 B3 G4 B3
  }
  block 40..42 {
    vc: (G4/16 A3 D) A G4 A3 G4 A3 (G4 A3 D) A G4 A3 G4 A3 | (F4 C D3) C4 F C F C (F C D3) C4 F C F C | [G2 B3 G4]/1!fermata
  }
}` },
  { name: "La Cucaracha", by: "Traditional, Mexico", shows: "Guitar: two voices, a melody over bass and chords", text: `title "La Cucaracha (traditional, Mexico)"
time 3/4
tempo 4=116 "Allegretto"
part gt guitar
block 1..8 {
  gt.1: mf G3/8 G C4 C E E | G/4 E/2 | G/8 G A G F E | F/4 D/2 | G3/8 G B B D4 D | F/4 D/2 | G/8 A G F E D | E/4 C/8 f G3 G G
  gt.2: C3/4 [E3 G3] q | G2 [E3 G3] q | C3 [E3 G3] q | B2 [F3 G3] q | G2 [F3 G3] q | B2 [F3 G3] q | G2 [F3 G3] q | C3 [E3 G3]/8 r r/4
}
block 9..16 {
  gt.1: C4/4 E/8. G3/16 G/8. G/16 | C4/4 E/2 | C/8 B3 C4 B3 C4 C# | D/4. G3/8 G G | B/4 D4/8. G3/16 G/8. G/16 | B/4 D4/2 | G/8 A G F E D | C/2.
  gt.2: C3/4 E3 G2 | C3 [E3 G3] q | C3 [E3 G3] A2 | G2 F3 r | G2 F3 r | B2 [F3 G3] q | G2 [F3 G3] q | C3 [E3 G3] r
}
block 17..24 {
  gt.1: p G3/8 G C4 C E E | G/4 E/2 | G/8 G A G F E | F/4 D/2 | G3/8 G B B D4 D | F/4 D/2 | G/8 A G F E D | E/4 C/8!fermata f G3 G G
  gt.2: C3/8 E G E G E | G2 E3 G E G E | C E G E G E | B2 F3 G F G F | G2 F3 G F G F | B2 F3 G F G F | G2 F3 G F G F | C/4 [E3 G3]/8 r r/4
}
block 25..32 {
  gt.1: C4/4 E/8. G3/16 G/8. G/16 | C4/4 E/2 | C/8 B3 C4 B3 C4 C# | D/4. G3/8 G G | B/4 D4/8. G3/16 G/8. G/16 | B/4 D4/2 | rit { G/8 A G F E D } | C/2.!fermata
  gt.2: C3/4 E3 G2 | C3 [E3 G3] q | C3 [E3 G3] A2 | G2 F3 r | G2 F3 r | B2 [F3 G3] q | G2 [F3 G3] q | [C3 E3 G3]/2.
}` },
  { name: "Lágrima", by: "Tárrega", shows: "Guitar: two voices, repeats, D.C. al Fine", text: `title "Lágrima"
time 3/4
tempo 4=76 "Andante"
part gt guitar
key E major {
  block 1..8 {
    gt.1: |: G4/4 A B | [D3 F4]/2. | G4/4 A B | [D3 F4]/2. | E5/4 D C | B4/4 rit { C4/8 E F A | G/4 C4/8 F B2 [A=3 D4] | [G3 E4]/2 r/4 } fine :|
    gt.2: E3/8 B F B G B | _/8 B A B B2 B3 | E3/8 B F B G B | _/8 B A B B2 B3 | C4/8 E B3 E4 A3 F4 | B3/8 G4 C/2 | B3/8 E4 A#3/4 _ | E3/4 E2 r
  }
}
key E minor {
  block 9..16 {
    gt.1: |: a-tempo G4/8 (C5 B4) E [A3 D#4 F4] G | [E2 E4]/2 _/4 | [G3 B3]/8 E5 A3 C5 F3 A4 | [B2 D#4 F4]/2 B3/8 F4 | G4/4 A B | (D5/8 C) B4 A G F | rit { E/4 F B3/8 A | [G3 E4]/2 r/4 } dc-al-fine :|
    gt.2: [E2 B3]/2 B2/4 | _/8 [A3 C4] [G3 B3] [F3 A3] [E3 G3] [F3 A3] | E2/4 A3 F | _/8 (B3 C4) B3 _/4 | E3/8 B F B G B | A2/2. | E4/8 [G3 B3] F4 [A3 C4] B2 D#3 | E3/4 E2 _
  }
}` },
  { name: "Sonata in C, K. 545", by: "Mozart, 1788", shows: "Piano: a whole first movement, with its repeats", text: `title "Sonata in C, K. 545, first movement"
tempo 132
part pno piano
block 1..8 {
  pno.rh: |: p C5/2 E/4 G | B4/4. C5/16 D C/4 r | A5/2 G/4 C6 | G5 F/8!tr E/16 F E/4 r | A4/8 B/16 C5 D E F G A G F E D C B4 A | G/8 A/16 B C5 D E F G F E D C B4 A G | F/8 G/16 A B C5 D E F E D C B4 A G F | E/8 F/16 G A B C5 D E D C B4 A G F E
  pno.lh: p C4/8 G E G C G E G | D G F G C G E G | C A4 F A C4 G E G | B3 G4 D G C G E G | F/4 r r [F3 C4] | [E3 C4] r r [E3 C4] | [D3 C4] r r [D3 B3] | [C3 C4] r r [C3 E]
}
block 9..16 {
  pno.rh: cresc { D4/8 E/16 F G A B C#5 D A4 B C5 D E F G | A B C6 B5 A G F E F G A G F E D C } | f B4/8 G5 E C D G E C | D/4 [B4 D5 G] G4 r | p r/1 | D6/8 B5 G/4. A/16 B A/8 G | G/8.!tr F#/16 F/4 r/2 | D6/8 B5 G/4. A/16 B A/8 G
  pno.lh: cresc { [F3 A]/1 | F/4. G/8 A/4. F#/8 } | f G2/16 B D3 G G2 C3 E G G2 B D3 G G2 C3 E G | G2/4 G3 G2 r | p C#4/16 D C D C D C D C= D C D C D C D | B3 D4 B3 D4 B3 D4 B3 D4 B3 D4 B3 D4 B3 D4 B3 D4 | C D B3 D4 A3 D4 B3 D4 C D B3 D4 C D A3 D4 | B3 D4 B3 D4 B3 D4 B3 D4 B3 D4 B3 D4 B3 D4 B3 D4
}
block 17..25 {
  pno.rh: G5/8.!tr F#/16 F/4 r/2 | D6/4 r/16 D B5 G E/4 r/16 E G E | C6/4 r/16 C A5 F# D/4 r/16 D F D | B5/4 r/16 B G E C/4 r/16 C E C | A5/4 r/16 A F# D B4/4 r/16 G5 D B4 | cresc { A/2 B/16 C5/8. D#/16 E/8. | G#/16 A/8.~ A/8 B/32 A G A C6/8 A5 C6 A5 | B G D6/2 C/16 B5 A G | A5/1!tr trill-end { G5 A } }
  pno.lh: C4/16 D B3 D4 A3 D4 B3 D4 C D B3 D4 C D A3 D4 | r B3 D4 G B/4 r/16 C4 E G C5/4 | r/16 A3 C4 F# A/4 r/16 B3 D4 F B/4 | r/16 G3 B E4 G/4 r/16 A3 C4 E A/4 | r/16 F#3 A D4 F#/4 r/16 G3 B D4 G/4 | cresc { [C E]/8 [C E] [C E] [C E] [C E] [C E] [C E] [C E] | [C E] [C E] [C E] [C E] [C E] [C E] [C E] [C E] | D/16 B4 G B D4 B4 G B D4 B4 G B D4 B4 G B | D4/16 C5 F#4 C5 D4 C5 F4 C5 D4 C5 F4 C5 D4 C5 F4 C5 }
}
block 26..32 {
  pno.rh: f G5/4 G/16 D G B D6 B5 G B C6 A5 F# A | G/4 G4/16 D G B D5 B4 G B C5 A4 F# A | G/4 [D5 B5] [B4 G5] r :|: f G4 G5/16 D G Bb D6 B5 G B C6 A5 F# A | G/4 G4/16 D G Bb D5 B4 G B C5 A4 F# A | G/4 r r/16 G5 Bb A G F E D | C#/4 r r/16 C#6 E D C Bb5 A G
  pno.lh: f [G4 B]/4 r r [D4 A C5] | [G4 B] r r [D3 A C4] | [G3 B] [G2 G3] [G2 G3] r | f [G2 G3] r r [D4 A C5] | [G4 Bb] r r [D3 A C4] | r/16 G2 A Bb C3 D E F# G/4 r | r/16 A2 B C#3 D E F# G# A/4 r
}
block 33..41 {
  pno.rh: F5/4 D/16 A4 D5 F A F D F G E C# E | D/4 D4/16 A3 D4 F A F D F G E C# E | r D E F G A B C#5 D/4 r | r/16 B4 C5 D E F# G# A B/4 r | r/16 A E6 D C B5 A G F/4 r | r/16 G D6 C B5 A G F E/4 r | r/16 F C6 B5 A G F E D/4 r | r/16 E B A G# F E D dim { C/4 r | r/16 Bb4 D5 C B4 A G F E F G A B C5 D E }
  pno.lh: [D2 D3]/4 r r [A E4 G] | [D F] r r [A2 E3 G] | [D F] r r/16 D4 F E D C B3 A | G#/4 r r/16 G B A G F E D | C/4 r r/16 D4 A G F E D C | B3/4 r r/16 C4 G F E D C B3 | A/4 r r/16 B F4 E D C B3 A | G#/4 r dim { r/16 A C4 B3 A G= F E | D3/2 [C G Bb] }
}
block 42..48 {
  pno.rh: p F5/2 A/4 C6 | E5/4. F/16 G F/4 r | D6/2 C/4 F | C Bb5/8!tr A/16 B A/4 r | D/8 E/16 F G A Bb C6 D C B5 A G F E D | C/8 D/16 E F G A Bb C6 B5 A G F E D C | Bb4/8 C5/16 D E F G A Bb A G F E D C B4
  pno.lh: p F4/8 C5 A4 C5 F4 C5 A4 C5 | G4 C5 Bb4 C5 F4 C5 A4 C5 | F4 D5 Bb4 D5 F4 C5 A4 C5 | E4 C5 G4 C5 F4 C5 A4 C5 | Bb4/4 r r [Bb3 F4] | [A3 F4] r r [A3 F4] | [G3 F4] r r [G3 E4]
}
block 49..56 {
  pno.rh: A4/8 Bb/16 C5 D E F G A G F E D C B4 A | A5/4 r r [C5 A5] | [C5 G] r r [C G] | [C F] r r [B4 F5] | [C E] r r [C E] | cresc { D/16 D4 E F G A B C#5 D A4 B C5 D E F G | A B C6 B5 A G F E F G A G F E D C } | f B4/8 G5 E C D G E C
  pno.lh: [F3 F4]/4 r r/2 | F3/8 G/16 A Bb C4 D E F E D C B3 A G F | E/8 F/16 G A B C4 D E D C B3 A G F E | D/8 E/16 F G A B C4 D C B3 A G F E D | C/8 D/16 E F G A B C4 B3 A G F E D C | cresc { [F A]/1 | F/4. G/8 A/4. F#/8 } | f G2/16 B D3 G G2 C3 E G G2 B D3 G G2 C3 E G
}
block 57..64 {
  pno.rh: D5/4 [B4 D5 G] G4 r | p r/1 | G5/8 E C/4. D/16 E D/8 C | C/8.!tr B4/16 B/4 r/2 | G5/8 E C/4. D/16 E D/8 C | C/8.!tr B4/16 B/4 r/2 | G5/4 r/16 G E C A4/4 r/16 A C5 A4 | F5/4 r/16 F D B4 G/4 r/16 G5 B G
  pno.lh: G2/4 G3 G2 r | p F#4/16 G F G F G F G F= G F G F G F G | E G E G E G E G E G E G E G E G | F G E G D G E G F G E G F G D G | E G E G E G E G E G E G E G E G | F G E G D G E G F G E G F G D G | r E3 G C4 E/4 r/16 F3 A C4 F/4 | r/16 D3 F B D4/4 r/16 E3 G B E4/4
}
block 65..73 {
  pno.rh: E6/4 r/16 E C A5 F/4 r/16 F A F | D6/4 r/16 D B5 G E/4 r/16 C6 G5 E | D/2 cresc { C#/16 D/8. C/16 D/8. | A/2 G#/16 A/8. G/16 A/8. | G/8 A/16 B C6 D E D C B5 A G F E D C | D/1!tr trill-end { C5 D } } | f C/4 C/16 G4 C5 E G E C E F D B4 D5 | C/4 C4/16 G3 C4 E G E C E F D B3 D4 | C4/4 [E5 G C6] C5 r :|
  pno.lh: r/16 C4 E A C5/4 r/16 D4 F A D5/4 | r/16 B3 D4 G B/4 r/16 C4 E G C5/4 | r/8 [F4 A] [F A] [F A] cresc { [F A] [F A] [F A] [F A] | r [F#3 C4 Eb] [F3 C4 E] [F3 C4 E] [F3 C4 E] [F3 C4 E] [F3 C4 E] [F3 C4 E] | G3/16 E4 C E G3 E4 C E G3 E4 C E G3 E4 C E | G3 F4 B3 F4 G3 F4 B3 F4 G3 F4 B3 F4 G3 F4 B3 F4 } | f [C E]/4 r r [G3 D4 F] | [C E] r r [G2 D3 F] | [C3 E]/4 [C C4] [C2 C3] r
}` },
  { name: "Für Elise", by: "Beethoven, 1810", shows: "Piano: repeats with two endings, an upbeat, pedal, triplets, 8va", text: `title "Für Elise"
time 3/8
tempo 4=72 "Poco moto"
part pno piano
block upbeat {
  pno.rh: pp E5/16 D#
  pno.lh: pp r/8
}
block 1..9 {
  pno.rh: E5/16 D# E B4 D=5 C | A4/8 r/16 C4 E A | B/8 r/16 E G# B | C5/8 r/16 E4 E5 D# | E D# E B4 D=5 C | A4/8 r/16 C4 E A | B/8 r/16 E C5 B4 | ending 1 { A/4 :| } ending 2 { A/8 r/16 B C5 D }
  pno.lh: R | ped A2/16 E3 A r r/8 * | ped E2/16 E3 G# r r/8 * | ped A2/16 E3 A r r/8 * | R | ped A2/16 E3 A r r/8 * | ped E2/16 E3 G# r r/8 * | A2/16 E3 A r | A2 E3 A r r/8
}
block 10..16 {
  pno.rh: |: E5/8. G4/16 F5 E | D/8. F4/16 E5 D | C/8. E4/16 D5 C | B4/8 r/16 E E5 r | r E E6 r r D#5 | E/8 r/16 D# E D# | E D# E B4 D=5 C
  pno.lh: ped C3/16 G C4 r r/8 * | ped G2/16 G3 B r r/8 * | ped A2/16 E3 A r r/8 | E2/16 E3 E4 r r clef treble (E | E5) r r D# E r * | r D# E r r/8 | R
}
block 17..24 {
  pno.rh: A4/8 r/16 C4 E A | B/8 r/16 E G# B | C5/8 r/16 E4 E5 D# | E D# E B4 D=5 C | A4/8 r/16 C4 E A | B/8 r/16 E C5 B4 | ending 1 { A/8 r/16 B C5 D :| } ending 2 { A4/8 r/16 [E4 C5] [F4 C5] [E4 G4 C5] }
  pno.lh: clef bass ped A2/16 E3 A r r/8 * | ped E2/16 E3 G# r r/8 * | ped A2/16 E3 A r r/8 * | R | ped A2/16 E3 A r r/8 * | E2/16 E3 G# r r/8 | A2/16 E3 A r r/8 | A2/16 E3 A [Bb3 C4] [A3 C4] [G3 Bb3 C4]
}
block 25..31 {
  pno.rh: acciaccatura { F4 A } C5/4 F/16. E/32 | (E/8 D) Bb5/16. A/32 | (A/16 G F E D C) | Bb4/8 A appoggiatura { Bb4 } A/32 G A Bb | C5/4 D/16 D# | E/8. E/16 F A4 | C5/4 D/16. B4/32
  pno.lh: F3/16 A C4 A3 C4 A3 | F Bb D4 Bb3 D4 Bb3 | F E4 [F3 G Bb] E4 [F3 G Bb] E4 | F3 A C4 A3 C4 A3 | F A C4 A3 C4 A3 | E A C4 A3 [D3 D4] F3 | G E4 G3 F4 G3 F4
}
block 32..37 {
  pno.rh: C5/32 G G4 G5 A4 G5 B4 G5 C G D G | E G C6 B5 A G F E D G F D | C G G4 G5 A4 G5 B4 G5 C G D G | E G C6 B5 A G F E D G F D | E F E D# E B4 E5 D# E B4 E5 D# | E/8. B4/16 E5 D#
  pno.lh: clef treble [C4 E]/8 r/16 [F4 G] [E4 G] [D4 F G] | [C4 E G]/8 clef bass [F3 A] [G3 B] | clef treble C4/8 r/16 [F4 G] [E4 G] [D4 F G] | [C4 E]/8 clef bass [F3 A] [G3 B] | [G#3 B] r r | R
}
block 38..46 {
  pno.rh: E5/8. (B4/16 E5) (D# | E) (D# E) (D E) (D | E) D# E B4 D=5 C | A4/8 r/16 C4 E A | B/8 r/16 E G# B | C5/8 r/16 E4 E5 D# | E D# E B4 D=5 C | A4/8 r/16 C4 E A | B/8 r/16 E C5 B4
  pno.lh: R | R | R | A2/16 E3 A r r/8 | ped E2/16 E3 G# r r/8 * | ped A2/16 E3 A r r/8 * | R | ped A2/16 E3 A r r/8 * | ped E2/16 E3 G# r r/8 *
}
block 47..54 {
  pno.rh: A4/8 r/16 B C5 D | E/8. G4/16 F5 E | D/8. F4/16 E5 D | C/8. E4/16 D5 C | B4/8 r/16 (E E5) r | r (E E6) r r (D#5 | E) r r D# E D# | E D# E B4 D=5 C
  pno.lh: A2/16 E3 A r r/8 | ped C3/16 G C4 r r/8 * | G2/16 G3 B r r/8 | A2/16 E3 A r r/8 | ped E2/16 E3 E4 r r clef treble (E | E5) r r (D# E) r * | r (D# E) r r/8 | R
}
block 55..61 {
  pno.rh: A4/8 r/16 C4 E A | B/8 r/16 E G# B | C5/8 r/16 E4 E5 D# | E D# E B4 D=5 C | A4/8 r/16 C4 E A | B/8 r/16 E C5 B4 | A/8 r r
  pno.lh: clef bass A2/16 E3 A r r/8 | E2/16 E3 G# r r/8 | A2/16 E3 A r r/8 | R | A2/16 E3 A r r/8 | E2/16 E3 G# r r/8 | A2/16 A A A A A
}
block 62..69 {
  pno.rh: [E4 G Bb C#5]/4. | [F4 A D5]/4 [C#5 E]/16 [D5 F] | [G#4 D5 F]/4 [G#4 D5 F]/8 | [A4 C5 E]/4. | [F4 D5]/4 [E4 C5]/16 [D4 B4] | [C4 F# A]/4 [C4 A4]/8 | [C4 A4] [E4 C5] [D4 B4] | [C4 A4]/4.
  pno.lh: A2/16 A A A A A | A A A A A A | A A A A A A | A A A A A A | [D2 A] q q q q q | [D#2 A] q q q q q | [E2 A] q q q [E2 G#] q | [A1 A2] A2 A A A A
}
block 70..78 {
  pno.rh: [E4 G Bb C#5]/4. | [F4 A D5]/4 [C#5 E]/16 [D5 F] | [D5 F]/4 [D5 F]/8 | [D5 F]/4. | [G4 Eb5]/4 [F4 D5]/16 [Eb4 C5] | [D4 F Bb]/4 [D4 F A]/8 | [D4 F G#]/4 [D4 F G#]/8 | [C4 E= A]/4 r/8 | [E4 B] r r
  pno.lh: A2/16 A A A A A | A A A A A A | A A A A A A | Bb Bb Bb Bb Bb Bb | Bb Bb Bb Bb Bb Bb | Bb Bb Bb Bb Bb Bb | B= B B B B B | C3/4 r/8 | [E3 G#] r r
}
block 79..83 {
  pno.rh: pp triplet { A3/16 C4 E A C5 E D C B4 } | triplet { A C5 E A C6 E D C B5 } | 8va { triplet { A C6 E A C7 E D C B6 } } | 8va { triplet { Bb6 A G# } } triplet { 8va { G=6 } F# F= E D# D= } | triplet { C#6 C= B5 Bb A G# G= F# F= }
  pno.lh: pp ped A1/8 r [A3 C4 E] | [A3 C4 E] r [A3 C4 E] | [A3 C4 E] r [A3 C4 E] | [A3 C4 E] r r | R *
}
block 84..91 {
  pno.rh: E5/16 D# E B4 D=5 C | A4/8 r/16 C4 E A | B/8 r/16 E G# B | C5/8 r/16 E4 E5 D# | E D# E B4 D=5 C | A4/8 r/16 C4 E A | B/8 r/16 E C5 B4 | A/8 r/16 B C5 D
  pno.lh: R | ped A2/16 E3 A r r/8 * | ped E2/16 E3 G# r r/8 * | ped A2/16 E3 A r r/8 * | R | ped A2/16 E3 A r r/8 * | ped E2/16 E3 G# r r/8 * | A2/16 E3 A r r/8
}
block 92..98 {
  pno.rh: E5/8. G4/16 F5 E | D/8. F4/16 E5 D | C/8. E4/16 D5 C | B4/8 r/16 (E E5) r | r (E E6) r r (D#5 | E) r r D# E D# | E D# E B4 D=5 C
  pno.lh: ped C3/16 G C4 r r/8 * | ped G2/16 G3 B r r/8 * | ped A2/16 E3 A r r/8 * | ped E2/16 (E3 E4) r r clef treble (E | E5) r r (D# E) r * | r (D# E) r r/8 | R
}
block 99..105 {
  pno.rh: A4/8 r/16 C4 E A | B/8 r/16 E G# B | C5/8 r/16 E4 E5 D# | E D# E B4 D=5 C | A4/8 r/16 C4 E A | B/8 r/16 E C5 B4 | A/8 r
  pno.lh: clef bass ped A2/16 E3 A r r/8 * | ped E2/16 E3 G# r r/8 * | A2/16 E3 A r r/8 | R | ped A2/16 E3 A r r/8 * | ped E2/16 E3 G# r r/8 * | [A1 A2]/8 r
}` },
  { name: "Nocturne in E flat, Op. 9 No. 2", by: "Chopin, 1832", shows: "Piano: words such as poco rit., pedal, ornaments, a cadenza in small notes", text: `title "Nocturne in E flat, Op. 9 No. 2"
style romantic
time 12/8
tempo 8=132 "Andante"
part pno piano
key Eb major {
  block upbeat {
    pno.rh: "espress. dolce" Bb4/8
    pno.lh: r/8
  }
  block 1..4 {
    pno.rh: G5/4.~ G/8 (F G F/4. Eb/4) (Bb4/8 | G5/4 cresc { C/8!turn[Db B=] C6/4 } G5/8 Bb/4. Ab/4 G/8) | F/4. (G/4 D/8) Eb/4. C | f (Bb4/8 D6) (C Bb5/16 Ab G Ab) (C5 D Eb/4.) r/4 (Bb4/8
    pno.lh: ped Eb2/8' ([G3 Eb4] * [Bb3 Eb4 G4]) ped Eb3' ([Ab3 D4] * [Cb4 D4 Ab4]) ped Eb2' ([G3 Eb4] * [Bb3 Eb4 G4]) ped D2' ([G3 Eb4] * [Bb3 Eb4 G4]) | ped C2' ([G3 E=4] * [Bb3 E4 G4]) ped C3' ([G3 E4] * [C4 E4 Bb4]) ped F2' ([F3 Db4] * [Bb3 Db4 E4]) ped F2' ([F3 C4] * [Ab3 C4 F4]) | ped Bb2' ([F3 D4] * [Bb3 D4 Ab4]) ped B=2' ([G3 F4] * [D4 F4 G4]) ped C3' ([G3 Eb4] * [C4 Eb4 G4]) ped A=2' ([Gb3 Eb4] * [C4 Eb4 Gb4]) | f ped Bb2' ([F3 Eb4] * [Bb3 Eb4 Ab4]) ped Bb1' ([F3 D4] * [Bb3 Ab4]) ped Eb2' ([G3 Eb4] [Bb3 Eb4 G4]) Eb3' ([G3 Eb4] [Bb3 Eb4 G4])
  }
  block 5..8 {
    pno.rh: p G5/4. F/16) (G F!prall E= F G F/8') (Eb/4!accent~ Eb/16 F Eb!prall D Eb F | cresc { G) (B=4 C5) (Db!accent C) (F!accent E=) (Ab!accent G) (Db6 C) G5 } dim { (Bb/4. } Ab/4 G/8) | F/4.!tr trill-end { E=5 F } G/8' (G D) (Eb/4. C) | f (Bb4/8 D6') cresc { (C' Bb5/16' Ab' G' Ab' acciaccatura { Ab5 } C5 D) } Eb/4.~ Eb/8 D Eb
    pno.lh: p Eb3/8' ([G3 Eb4] * [Bb3 Eb4 G4]) ped Eb3' ([Ab3 D4] * [Cb4 D4 Ab4]) ped Eb3' ([G3 Eb4] * [Bb3 Eb4 G4]) ped D3' ([G3 Eb4] * [Bb3 Eb4 G4]) | ped C3' ([G3 E=4] [Bb3 E4 G4]) C3' ([G3 E4] * [C4 E4 Bb4]) ped F2' ([F3 Db4] * [Bb3 Db4 E4]) ped F2' ([F3 C4] * [Ab3 C4 F4]) | ped Bb2' ([F3 D4] * [Bb3 D4 Ab4]) ped B=2' ([G3 F4] * [D4 F4 G4]) ped C3' ([G3 Eb4] * [C4 Eb4 G4]) ped A=2' ([Gb3 Eb4] * [C4 Eb4 Gb4]) | f ped Bb2' ([F3 Eb4] * [Bb3 Eb4 Ab4]) ped Bb1' ([F3 D4] * [Bb3 Ab4]) ped Eb2' ([G3 Eb4] [Bb3 Eb4 G4]) Eb3' ([G3 Eb4] * [Bb3 Eb4 G4])
  }
  block 9..12 {
    pno.rh: p F5/4. dim { (G/4 F/8) } pp (F/4. C) | rit "poco ritard." { (Eb/8' Eb' Eb' Eb') (D/16 Eb F/16. Eb/32) (Eb/4. Bb4) } | tempo "Tempo I" f (Bb5/4. A=/4 G/8) [A=4 F5]/4. [Bb4 D5] | ([G4 Eb5]/4. [A=4 D5]/8' [A4 C5]' [A4 D5]') rit "poco rallent." { ([F4 Bb4]' [F#4 B=4]' [E=4 B4]' [E4 Bb4 C5]' [F=4 A4 C5]' [Ab4 D5]') }
    pno.lh: p ped Bb2/8' ([F3 D4] [Bb3 D4 F4]) Bb2' ([F3 D4] * [Bb3 D4 F4]) pp ped A=2' ([F3 C4] [C4 F4]) A2' ([F3 C4] * [C4 F4]) | ped Ab2' ([Eb3 C4] [Ab3 C4 Eb4]) Ab1' ([Eb3 Cb4] * [Ab3 Cb4 Eb4]) ped Eb2' ([G3 Eb4] [Bb3 Eb4 G4]) Eb3' ([G3 Eb4] * [Bb3 Eb4 G4]) | f ped E=2' ([E=3 Db4] * [Bb3 Db4 G4]) ped E2' ([E3 C4] * [Bb3 C4 G4]) ped F2' ([F3 Eb4] * [C4 Eb4 F4]) ped G2' ([G3 D=4] * [Bb3 D4 G4]) | ped C2' ([G3 Eb4] * [C4 Eb4 G4]) ped F2' ([F3 Eb4] * [C4 Eb4 F4]) ([Bb3 D4]' [A=3 D#4]' G#3' G=3' [F3 C4 Eb4]' [Bb3 F4]')
  }
  block 13..16 {
    pno.rh: tempo "Tempo I" p acciaccatura { G4 Bb Eb5 } G/4!sfz (A=4/16 Bb Cb5- Bb4 C#5 D G/16. F/32) F/4 (Eb/8!accent~ Eb/16 F Eb!prall D Eb F | G') cresc { (B=4 C5) (Db C) (F E=) (Ab G) (Db6 C G5) } (Bb/4. dim { Ab/4 G/8) } | p F/4.!tr trill-end { E=5 F } G/8' (G!accent D) Eb/4. C | f (Bb4/8 cresc { D6) (C#' C=/32' B=5' Bb' A=' Ab' F' D' Cb!accent) Bb4 D5 triplet { G F Eb } } Eb/4.~ Eb/8 D Eb
    pno.lh: p ped Eb2/8' ([G3 Eb4] * [Bb3 Eb4 G4]) Eb3' ([Ab3 D4] [Bb3 D4 Ab4]) Eb3' ([G3 Eb4] [Bb3 G4]) D3' ([G3 Eb4] [Bb3 Eb4 G4]) | C3' ([G3 E=4] [Bb3 E4 G4]) C3' ([G3 E4] [C4 E4 Bb4]) F2' ([F3 Db4] [Bb3 Db4 E4]) F2' ([F3 C4] [Ab3 C4 F4]) | p ped Bb2' ([F3 D4] * [Bb3 D4 Ab4]) ped B=2' ([G3 F4] * [D4 F4 G4]) ped C3' ([G3 Eb4] * [C4 Eb4 G4]) ped A=2' ([Gb3 Eb4] * [C4 Eb4 Gb4]) | f Bb2' ([F3 Eb4] [Bb3 Eb4 Ab4]) ped Bb1' * ([F3 D4] [Bb3 D4 Ab4]) ped Eb2' ([G3 Eb4] * [Bb3 G4]) Eb3' ([G3 Eb4] [Bb3 G4])
  }
  block 17..20 {
    pno.rh: p (F5/4. G/4 F/8) (F/4. C) | pp tuplet 4:3 { (Eb/8' Eb' Eb' Eb') } (Eb/8 D/16 Eb F/16. Eb/32) (Eb/4. cresc { Bb4) } | f (Bb5/4. A=/4 G/8) dim { ([A=4 F5]/4. } [Bb4 D5]) | ([G4 Eb5]/4. [A=4 D5]/8' [A4 C5]' [A4 D5]') rit "poco rall." { ([F4 Bb4]' [F#4 B=4]' [E=4 B4]' [E4 Bb4 C5]' [F=4 A4 C5]' [Ab4 D5]') }
    pno.lh: p Bb2/8' ([F3 D4] [Bb3 D4 F4]) Bb2' ([F3 D4] [Bb3 D4 F4]) A=2' ([F3 C4] [C4 F4]) A2' ([F3 C4] [C4 F4]) | pp Ab2' ([Eb3 C4] [Ab3 C4 Eb4]) ped Ab1' ([Eb3 Cb4] * [Ab3 Cb4 Eb4]) Eb2' ([G3 Eb4] [Bb3 Eb4 G4]) Eb3' ([G3 Eb4] [Bb3 Eb4 G4]) | f ped E=2' ([E=3 Db4] * [Bb3 Db4 G4]) E2' ([E3 C4] [Bb3 C4 G4]) ped F2' ([F3 Eb4] * [C4 Eb4 A=4]) ped G2' ([G3 D=4] * [Bb3 D4 Bb4]) | ped C2' ([G3 Eb4] * [C4 Eb4 G4]) F2' ([F3 Eb4] [C4 Eb4 F4]) ([Bb3 D4]' [A=3 D#4]' G#3' G=3' [F3 C4 Eb4]' [Bb3 F4]')
  }
  block 21..24 {
    pno.rh: tempo "Tempo I" p acciaccatura { G4 Bb Eb5 } G/4!sfz (A=4/16 Bb Cb5!accent Bb4 C#5 D G/16.!accent F/32) dim { (F/4 Eb/8~ } Eb/16) (F Eb!tr D cresc { Eb F | G) } (B=4 C5) (Db!accent C) (F!accent cresc { E=) (Ab!accent G) (Db6 C G5) } acciaccatura { G5 } (Bb/4. Ab/4 G/8) | F/4.!tr trill-end { E=5 F } G/8' (G D) (Eb/4. C) | f (Bb4/16' D6/8' cresc { C#/16' C=/16.' B=5/32' Bb/16' A=') Ab/32!staccatissimo (A=4 Bb B= C5 C# D triplet { G/64 F Eb } } Eb/2.!accent)
    pno.lh: p ped Eb2/8' ([G3 Eb4] * [Bb3 Eb4 G4]) Eb3' ([Ab3 D4] [Bb3 D4 Ab4]) Eb3' ([G3 Eb4] [Bb3 Eb4 G4]) D3' ([G3 Eb4] [Bb3 Eb4 G4]) | C3' ([G3 E=4] [Bb3 E4 G4]) C3' ([G3 E4] [C4 E4 Bb4]) F2' ([F3 Bb3 Db4] [Bb3 Db4 E4]) F2' ([F3 C4] [Ab3 C4 F4]) | Bb2' ([F3 D4] [Bb3 D4 Ab4]) B=2' ([G3 F4] [D4 F4 G4]) C3' ([G3 Eb4] [C4 Eb4 G4]) A=2' ([Gb3 Eb4] [C4 Eb4 Gb4]) | f Bb2' ([F3 Eb4] [Bb3 Eb4 Ab4]) ped Bb1' ([F3 D4] * [Bb3 D4 Ab4]) ped Eb2' ([G3 Eb4] * [Bb3 Eb4 G4]) Eb3' ([G3 Eb4] [Bb3 Eb4 G4])
  }
  block 25..28 {
    pno.rh: p (Eb5/4. F/8 Eb F G/2.) | pp (Eb/4.~ Eb/16 F Eb F Eb F "poco rubato" G/4) (Eb/8!turn Eb6' D' C') | "sempre" pp (Bb5/4 A=/8 Ab C5 D) (Eb F/16 Eb!prall D Eb) "dolcissimo" acciaccatura { Eb5 } G6/8' (F/16' Eb' D' C' | Cb/8- Bb5- Bbb-) (Bbb/16 Ab) (Ab G) (G/16. F/32 Eb/2.!accent)
    pno.lh: p ped Eb2/8' ([Ab3 Cb4 Eb4] [Cb4 Eb4 Ab4]) Eb3' ([Ab3 Cb4 Eb4] * [Cb4 Eb4 Ab4]) ped Eb2' ([G3 Eb4] [Bb3 Eb4 G4]) Eb3' ([G3 Eb4] * [Bb3 Eb4 G4]) | pp ped Eb2' ([Ab3 Cb4 Eb4] [Cb4 Eb4 Ab4]) Eb3' ([Ab3 Cb4 Eb4] * [Cb4 Eb4 Ab4]) ped Eb2' ([G3 Bb3 Eb4] [Bb3 Eb4 G4]) Eb3' ([G3 Eb4] * [Bb3 Eb4 G4]) | pp ped Eb3' ([F3 D4] [Bb3 Ab4]) Eb3' ([F3 D4] * [Bb3 Ab4]) ped Eb3' ([G3 Eb4] * [Bb3 G4]) ped A=2' ([F3 Eb4] * [C4 Eb4 F4]) | ped Bb2' ([F3 Eb4] * [Bb3 Eb4 Ab4]) ped Bb1' ([F3 D4] * [Bb3 D4 Ab4]) ped Eb2' ([G3 Eb4] [Bb3 Eb4 G4]) Eb3' ([G3 Eb4] * [Bb3 Eb4 G4])
  }
  block 29..30 {
    pno.rh: p (Eb5/4.~ tuplet 8:6 { Eb/16 F Eb F Eb cresc { F Eb F } } G/4.) r/4 r/8 | "con forza" Eb!staccatissimo (Ab4/16 Bb Ab!tr G Ab Cb5 Eb Ab Eb6) r/32 (F 8va { G/8 Eb) [Eb6 Eb7]/4!accent "stretto" [D6 D7]/8 [C6 C7] }
    pno.lh: p ped Ab1/8' [Eb3 Ab3 Cb4] [Ab3 Cb4 Eb4] [Cb4 Eb4 Ab4] [Ab3 Cb4 Eb4] * [Eb3 Ab3 Cb4] ped Eb2' ([G3 Eb4] [Bb3 Eb4 G4]) Eb3' ([G3 Eb4] * [Bb3 Eb4 G4]) | Ab1' [Eb3 Ab3 Cb4] [Ab3 Cb4 Eb4] [Eb3 Ab3 Cb4] [Ab3 Cb4 Eb4] [Eb3 Ab3 Cb4] ped Eb2' ([G3 Eb4] * [Bb3 Eb4 G4]) ped A=2' ([F3 Eb4] * [C=4 Eb4 F4])
  }
  block 31 {
    pno.rh: 8va { [Cb6 Cb7]/8 [Bb5 Bb6] [Bbb5 Bbb6] [Ab5 Ab6] [G5 G6] [D5 D6] [Eb5 Eb6] [Eb6 Eb7]/4.!accent [F5 F6]/8 [C=6 C=7] }
    pno.lh.1: ped Bb2/8' ([F3 Bb3 Eb4] * [Bb3 Eb4 Ab4]) ped B=2' ([G3 F4] * [D4 F4 G4]) ped C3' ([G3 Eb4] * [C4 G4]) ped A=2' [C4 Eb4] * [C4 Eb4 F4]
    pno.lh.2: _/1 _/4 F3
  }
  block 32 free {
    pno.rh: ff "senza tempo" 8va { [Cb6 Cb7]/2.!marcato _/4 [Bb5 Bb6]/2.!marcato!fermata } small { cresc { 8va { Cb7/16 Bb6 C=7 A=6 Cb7 Bb6 C=7 A6 Cb7 Bb6 C=7 A6 Cb7 Bb6 C=7 A6 Cb7 Bb6 C=7 A6 Cb7 Bb6 C=7 A6 Cb7 Bb6 C=7 A6 Cb7 Bb6 C=7 A6 } } 8va { Cb7 Bb6 C=7 A6 Cb7 Bb6 C=7 A6 Cb7 Bb6 C=7 A6 } dim { 8va { Cb7 Bb6 C=7 A6 Cb7 Bb6 D7 C=7 } rit "rallent." { 8va { Bb6 A6 Ab6 G6 F6 "smorz." (D6 Eb6 Cb6 } Bb5/8 Ab5 C5 D5) } } } *
    pno.lh: ff ped (Bb1/8 Bb2 F3 Ab3 D4 Bb3 clef treble F4 Ab4) D5/2.!fermata
  }
  block 33..34 {
    pno.rh: tempo "Tempo I" pp ([G4 Eb5]/8 Bb4 G5 [G4 Eb5] Bb4 G5 [G4 Eb5] Bb4 G5 [G4 Eb5] Bb4 G5 | ppp [G4 Eb5]/4.) [G5 Eb6] [G3 Eb4]/2.!fermata
    pno.lh.1: clef bass pp _/8 Bb3/4 _/8 Bb/4 _/8 Bb/4 _/8 Bb/4~ | ppp [Eb3 Bb3]/4. clef treble [Eb4 Bb4] clef bass [Eb2 Bb2]/2.!fermata *
    pno.lh.2: ped (Eb2/8' Bb3 Bb2 Eb3 Bb3 Bb2) (Eb2' Bb3 Bb2 Eb3 Bb3 Bb2) | _/1.
  }
}` },
  { name: "Maple Leaf Rag", by: "Joplin, 1899", shows: "Piano: ragtime with four repeated sections, two endings each, and an upbeat", text: `title "Maple Leaf Rag"
time 2/4
tempo 4=88 "Tempo di marcia"
part pno piano
key Ab major {
  block upbeat {
    pno.rh: r/8
    pno.lh: [E2 E3]/8
  }
  block 1..6 {
    pno.rh: |: f r/16 A4 [E4 E5] A4 C5 [E4 E5]/8 G4/16 | [E4 E5]/16 G4 B [E4 E5]~ [E4 E5]/4 | r/16 A4 [E4 E5] A4 C5 [E4 E5]/8 G4/16 | [E4 E5]/16 G4 B [E4 E5]~ [E4 E5]/8 r/16 [E4 E5] | r/16 A4 Cb5 [Fb4 Fb5] r [E4 E5] r [E4 E5] | r/16 A4 Cb5 [Fb4 Fb5] r [E4 E5] r/8
    pno.lh: f [A2 A3]/8 [E3 A3 C4] [E3 A3 C4] [A=2 A=3] | [B2 B3]/8 [E3 G3 D4] [E3 G3 D4] [E2 E3] | [A2 A3]/8 [E3 A3 C4] [E3 A3 C4] [A=2 A=3] | [B2 B3]/8 [E3 G3 D4] [E3 G3 D4] [E2 E3] | [Fb2 Fb3]/4 [Eb2 Eb3]/8 [E2 E3] | [Fb2 Fb3]/4 [Eb2 Eb3]/8 r
  }
  block 7 {
    pno.rh: R
    pno.lh.1: p r/16 (A2 Cb3 A3) r (A Cb4 A4)
    pno.lh.2: A1/8 r A2 r
  }
  block 8 {
    pno.rh: p r/16 (A4 Cb5 A5) r (A5 Cb6 A6)
    pno.lh: p A3/8 r A4 r
  }
  block 9..17 {
    pno.rh: mf cresc { [A5 A6]/8 [A5 A6] [A5 A6] [A5 A6]/16 [A5 A6]~ } | [A5 A6]/16 E6 F C E [A5 F6]/8 [Fb5 A5]/16~ | [Fb5 A5]/16 B5 [Fb5 Cb6] A5 B [E5 C=6]/8 A5/16 | [E5 C6]/16 A5 [E5 B5]/8 [E5 A5] r/16 [A4 A5]~ | [A4 A5]/8 [A4 A5] [A4 A5] [A4 A5]/16 [A4 A5]~ | [A4 A5]/16 E5 [A4 F5] C5 E [A4 F5]/8 [Fb4 A4]/16~ | [Fb4 A4]/16 B4 [Fb4 Cb5] A4 B [E4 C=5]/8 A4/16 | ending 1 { [E4 C5]/16 A4 [E4 B4]/8 [E4 A4] r :| } ending 2 { [E4 C5]/16 A4 [E4 B4]/8 [E4 A4] r }
    pno.lh: clef treble mf cresc { [D=4 F4 A4 B=4]/8 [D4 F4 A4 B4] [D4 F4 A4 B4] [D4 F4 A4 B4] } | [E4 A4 C5]/8 [E4 A4 C5] [E4 A4 C5] [E4 A4 C5] | [Fb4 A4 Cb5]/8 [Fb4 A4 Cb5] [E4 A4 C=5] [E4 A4 C5] | [E4 A4 C5]/8 [E4 G4 D5] [A4 C5] r | clef bass [D=3 F3 A3 B=3]/8 [D3 F3 A3 B3] [D3 F3 A3 B3] [D3 F3 A3 B3] | [E3 A3 C4]/8 [E3 A3 C4] [E3 A3 C4] [E3 A3 C4] | [Fb3 A3 Cb4]/8 [Fb3 A3 Cb4] [E3 A3 C=4] [E3 A3 C4] | [E3 A3 C4]/8 [E3 G3 D4] [A3 C4] [E2 E3] | [E3 A3 C4]/8 [E3 G3 D4] [A3 C4] [A=2 A=3]
  }
  block 18..21 {
    pno.rh: |: f "stacc." r/16 G5 [E5 E6] G5 B [D=5 D=6]/8 G5/16 | [Db5 Db6]/16 G5 B [C5 C6]~ [C5 C6] E5 [B4 B5] E5 | r/16 C5 [A4 A5] C5 E [F4 F5]/8 C5/16 | [A4 A5]/16 C5 E [F4 F5]~ [F4 F5] C5 [F4 F5]/8
    pno.lh: f [B2 B3]/8 [E3 G3 D4] [E2 E3] [E3 G3 D4] | [B2 B3]/8 [E3 G3 D4] [E2 E3] [G2 G3] | [A2 A3]/8 [E3 A3 C4] [E2 E3] [E3 A3 C4] | [A2 A3]/8 [E3 A3 C4] [A2 A3] [A=2 A=3]
  }
  block 22..25 {
    pno.rh: r/16 E5 [G4 G5] B4 D5 [F4 F5]/8 E5/16 | [G4 G5]/16 B4 D5 [F4 F5]~ [F4 F5] D5 [F4 F5]/8 | r/16 C5 [A4 A5] C5 E [F4 F5]/8 C5/16 | [A4 A5]/16 C5 E [F4 F5]~ [F4 F5] C5 [F4 F5]/8
    pno.lh: [B2 B3]/8 [E3 G3 D4] [E2 E3] [E3 G3 D4] | [B2 B3]/8 [E3 G3 D4] [B2 B3] [B=2 B=3] | [C3 C4]/8 [E3 A3 C4] [E2 E3] [E3 A3 C4] | [A2 A3]/8 [E3 A3 C4] [A2 A3] [A=2 A=3]
  }
  block 26..29 {
    pno.rh: r/16 G5 [E5 E6] G5 B [D=5 D=6]/8 G5/16 | [Db5 Db6]/16 G5 B [C5 C6]~ [C5 C6] E5 [B4 B5] E5 | r/16 C5 [A4 A5] C5 E [F4 F5]/8 C5/16 | [A4 A5]/8 [A4 A5] [G4 G5] [Gb4 Gb5]
    pno.lh: [B2 B3]/8 [E3 G3 D4] [E2 E3] [E3 G3 D4] | [B2 B3]/8 [E3 G3 D4] [E2 E3] [G2 G3] | [A2 A3]/8 [E3 A3 C4] [E2 E3] [E3 A3 C4] | [A2 A3]/8 [A2 A3] [G2 G3] [Gb2 Gb3]
  }
  block 30..34 {
    pno.rh: r/16 F4 A= C5 F C A=4 F | r/16 F4 B D5 [F4 F5]/8 [F4 B4 D5] | [D=4 F4 A4 C5]/8 r/16 [D4 F4 A4 C5] r [Db4 B4]/8 E4/16 | ending 1 { [C4 A4]/8 [E4 E5] [E4 E5] [E4 E5] :| } ending 2 { r/16 A4 C5 E [A4 A5]/8 r }
    pno.lh: [F2 F3]/8 [F2 F3] [A=2 A=3] [A2 A3] | [B2 B3]/8 [F3 B3 D4] [F3 B3 D4] [F3 B3 D4] | [B2 F3 B3]/8 [B2 F3 B3] [E2 E3] [G2 G3] | [A2 A3]/8 [E3 A3 C4] [E3 A3 C4] [A=2 A=3] | [A2 A3]/8 [A3 C4 E4] [A3 C4 E4] [E2 E3]
  }
  block 35..40 {
    pno.rh: f r/16 A4 [E4 E5] A4 C5 [E4 E5]/8 G4/16 | [E4 E5]/16 G4 B [E4 E5]~ [E4 E5]/4 | r/16 A4 [E4 E5] A4 C5 [E4 E5]/8 G4/16 | [E4 E5]/16 G4 B [E4 E5]~ [E4 E5]/8 r/16 [E4 E5] | r/16 A4 Cb5 [Fb4 Fb5] r [E4 E5] r [E4 E5] | r/16 A4 Cb5 [Fb4 Fb5] r [E4 E5] r/8
    pno.lh: f [A2 A3]/8 [E3 A3 C4] [E3 A3 C4] [A=2 A=3] | [B2 B3]/8 [E3 G3 D4] [E3 G3 D4] [E2 E3] | [A2 A3]/8 [E3 A3 C4] [E3 A3 C4] [A=2 A=3] | [B2 B3]/8 [E3 G3 D4] [E3 G3 D4] [E2 E3] | [Fb2 Fb3]/4 [Eb2 Eb3]/8 [E2 E3] | [Fb2 Fb3]/4 [Eb2 Eb3]/8 r
  }
  block 41 {
    pno.rh: R
    pno.lh.1: p r/16 (A2 Cb3 A3) r (A Cb4 A4)
    pno.lh.2: A1/8 r A2 r
  }
  block 42 {
    pno.rh: p r/16 (A4 Cb5 A5) r (A5 Cb6 A6)
    pno.lh: p A3/8 r A4 r
  }
  block 43..50 {
    pno.rh: mf cresc { [A5 A6]/8 [A5 A6] [A5 A6] [A5 A6]/16 [A5 A6]~ } | [A5 A6]/16 E6 [A5 F6] C6 E [A5 F6]/8 [Fb5 A5]/16~ | [Fb5 A5]/16 B5 [Fb5 Cb6] A5 B [E5 C=6]/8 A5/16 | [E5 C6]/16 A5 [E5 B5]/8 [E5 A5] r/16 [A4 A5]~ | [A4 A5]/8 [A4 A5] [A4 A5] [A4 A5]/16 [A4 A5]~ | [A4 A5]/16 E5 [A4 F5] C5 E [A4 F5]/8 [Fb4 A4]/16~ | [Fb4 A4]/16 B4 [Fb4 Cb5] A4 B [E4 C=5]/8 A4/16 | [E4 C5]/16 A4 [E4 B4]/8 [E4 A4] [A4 A5]
    pno.lh: clef treble mf cresc { [D=4 F4 A4 B=4]/8 [D4 F4 A4 B4] [D4 F4 A4 B4] [D4 F4 A4 B4] } | [E4 A4 C5]/8 [E4 A4 C5] [E4 A4 C5] [E4 A4 C5] | [Fb4 A4 Cb5]/8 [Fb4 A4 Cb5] [E4 A4 C=5] [E4 A4 C5] | [E4 A4 C5]/8 [E4 G4 D5] [E4 A4 C5] r | clef bass [D=3 F3 A3 B=3]/8 [D3 F3 A3 B3] [D3 F3 A3 B3] [D3 F3 A3 B3] | [E3 A3 C4]/8 [E3 A3 C4] [E3 A3 C4] [E3 A3 C4] | [Fb3 A3 Cb4]/8 [Fb3 A3 Cb4] [E3 A3 C=4] [E3 A3 C4] | [E3 A3 C4]/8 [E3 G3 D4] [A3 C4] r
  }
}
key Db major {
  block 51..54 {
    pno.rh: |: [A4 C5 E5 A5]/8. [B4 C5 E5 A5]/16~ [B4 C5 E5 A5] [C5 E5] B4/8 | [A4 C5 E5 A5]/8. [B4 C5 E5 A5]/16~ [B4 C5 E5 A5] [C5 E5] B4 [C5 E5] | A4/16 D5 B4 D5 F A4 D5 F | B4/16 D5 F A4~ A F5 B4 F5
    pno.lh: [E2 E3]/8 [A3 C4 G4] [G2 G3] [A3 C4 G4] | [F2 F3]/8 [A3 C4 G4] [E2 E3] [C2 C3] | [D2 D3]/8 [A3 D4 F4] [A2 A3] [A3 D4 F4] | [F2 F3]/8 [A3 D4 F4] [D2 D3] [D=2 D=3]
  }
  block 55..58 {
    pno.rh: [A4 C5 E5 A5]/8. [B4 C5 E5 A5]/16~ [B4 C5 E5 A5] [C5 E5] B4/8 | [A4 C5 E5 A5]/8. [B4 C5 E5 A5]/16~ [B4 C5 E5 A5] [C5 E5] B4 [C5 E5] | A4/16 D5 B4 D5 F A4 D5 F | B4/16 D5 F A4~ A F5 A=4 [E5 F5]
    pno.lh: [E2 E3]/8 [A3 C4 G4] [G2 G3] [A3 C4 G4] | [F2 F3]/8 [A3 C4 G4] [E2 E3] [C2 C3] | [D2 D3]/8 [A3 D4 F4] [A2 A3] [A3 D4 F4] | [F2 F3]/8 [A3 D4 F4] [D2 D3] [C2 C3]
  }
  block 59..62 {
    pno.rh: [B4 D=5 F5 B5]/8. [C5 D5 F5 B5]/16~ [C5 D5 F5 B5] [D5 F5] C5/8 | [B4 D=5 F5 B5]/8. [C5 D5 F5 B5]/16~ [C5 D5 F5 B5] [D5 F5] C5 [D5 F5] | r/16 E5 [B4 B5] E5 G [C5 C6]/8 E5/16 | [B4 B5]/16 E5 G [C5 C6]~ [C5 C6] E5 [B4 B5]/8
    pno.lh: [B1 B2]/8 [B3 D=4 A4] [D=2 D=3] [B3 D4 A4] | [F2 F3]/8 [B3 D=4 A4] [B2 B3] [B3 D4 A4] | [E2 E3]/8 [B3 E4 G4] [G2 G3] [B3 E4 G4] | [E2 E3]/8 [B3 E4 G4] [G2 G3] [B3 E4 G4]
  }
  block 63..67 {
    pno.rh: [D5 Fb5 D6]/8 [D5 Fb5 D6] [C5 Fb5 C6] [B4 Fb5 B5] | [A4 F=5]/16 D5 E [B4 G5]~ [B4 G5] B4 [A4 F5]/8 | [G=4 F5]/16 D5 E [Gb4 F5]~ [G4 F5] C5 [G4 E5] [F4 D5]~ | ending 1 { [F4 D5]/16 [A4 A5]/8 F5/16 [A4 A5] F5 [A4 A5] F5 :| } ending 2 { [F4 D5]/16 D5 F A [D5 D6]/8 r }
    pno.lh: G=3/16 B/8 D4/16 Fb D4 B3 G | [A2 A3]/8 [A3 D4 F=4] B2 [A3 B3 D=4] | [E3 B3 Db4]/8 [E3 B3 D4] [A3 C4] [A3 C4] | [D3 D4]/8 [A3 D4 F4] [A3 D4 F4] [D=2 D=3] | [D3 D4]/8 [A2 A3] [D2 D3] [C3 C4]
  }
}
key Ab major {
  block 68..71 {
    pno.rh: |: [A4 A5]/8 [A4 F5] [A4 A5] [A4 F5] | [F5 A5]/8 [F5 B5]/16 [F5 C6]~ [F5 C6] B5 A F | E5/16 F/8 [A4 C5]/16~ [A4 C5]/4 | r/16 E5 [A4 F5] C5 E [A4 F5]/8 C5/16
    pno.lh: [D3 D4]/8 [A3 D4 F4] [A3 D4 F4] [C3 C4] | [D3 D4]/8 [A3 D4 F4] [B2 B3] [B=2 B=3] | [C3 C4]/8 [A3 C4 E4] [A3 C4 E4] [E2 E3] | [A2 A3]/8 [E3 A3 C4] [E2 E3] [A=2 A=3]
  }
  block 72..75 {
    pno.rh: [G4 E5]/8 F5/16 [G4 B4]~ [G4 B4]/4 | r/16 D5 [G4 F5] B4 D5 [G4 F5]/8 [A4 C5]/16~ | [A4 C5]/16 E5 [A4 F5] C5 E [A4 F5]/8 [A4 C5]/16~ | [A4 C5]/16 E5 [A4 F5] C5 E [A4 F5]/8 E5/16
    pno.lh: [B2 B3]/8 [E3 G3 D4] [E2 E3] [A=2 A=3] | [B2 B3]/8 [E3 G3 D4] [E2 E3] [G2 G3] | [A2 A3]/8 [E3 A3 C4] [E2 E3] [E3 A3 C4] | [A2 A3]/8 [E3 A3 C4] [B2 B3] [C3 C4]
  }
  block 76..84 {
    pno.rh: [A4 A5]/8 [A4 F5] [A4 A5] [A4 F5] | [F5 A5]/8 [F5 B5]/16 [F5 C6]~ [F5 C6] B5 A F | A5/8 F E/16 A/8 [A4 C5]/16~ | [A4 C5]/16 E5 [A4 F5] C5 E [A4 F5]/8 [F4 A4]/16~ | [F4 A4]/16 B4 [F4 A4]/8 [Fb4 A4] [F4 B4]/16 [E4 A4]~ | [E4 A4]/16 B4 [E4 C5] A4 B [E4 C5]/8 [D=4 A4]/16~ | [D4 A4]/16 B4 [D=4 C5] A4 r [Db4 B4]/8 E4/16 | ending 1 { [C4 A4]/8 [E4 E5] [E4 E5] [E4 E5] :| } ending 2 { [C4 A4]/8 [G4 D5 E5] [A4 C5 E5 A5] }
    pno.lh: [D3 D4]/8 [A3 D4 F4] [A3 D4 F4] [C3 C4] | [D3 D4]/8 [A3 D4 F4] [B2 B3] [B=2 B=3] | [C3 C4]/8 [A3 C4 E4] [A3 C4 E4] [E2 E3] | [A2 A3]/8 [E3 A3 C4] [E2 E3] [E3 A3 C4] | [D2 D3]/8 [D2 D3] [B1 B2] [D=2 D=3] | [E2 E3]/8 [E3 A3 C4] [E2 E3] [E=2 E=3] | [F2 F3]/8 [F2 F3] [G2 G3] [G2 G3] | [A2 A3]/8 [E3 A3 C4] [B2 B3] [C3 C4] | [A2 A3]/8 [E2 E3] [A1 A2]
  }
}` },
  { name: "Clair de lune", by: "Debussy, 1905", shows: "Piano: rolled chords, from ppp to f and back, two voices", text: `title "Clair de lune"
style romantic
final-rit on
time 9/8
tempo 4.=48 "Andante très expressif"
part pno piano
key Db major {
  block 1..14 {
    pno.rh.1: pp "con sordina" r/4 ([F5 Ab5]/8~ [F5 Ab5]/4. [Db5 F5]~ | [Db5 F5]/8) ([C5 Eb5] [Db5 F5] [C5 Eb5]/2.~ | [C5 Eb5]/8) ([Bb4 Db5] [C5 Eb5] tuplet 2:3 { Db5/8 F5~ F5 Db5~ } | Db5/8 [Ab4 C5] [Bb4 Db5] [Ab4 C5~]/2. | C5/8) (Bb4 C5 Bb4 Eb5 Bb4 Ab4 Bb4 Ab4~ | Ab4/8 Gb4 Ab4 Gb4/4. F4/4.~ | F4/8) (F4 Gb4 F4 Bb4 F4 Eb4 F4 Eb4~ | Eb4/8 Db4 Eb4 Db4/4. C4/4. | r/4. [F5 Ab5]/4. [Db5 F5]~ | [Db5 F5]/8) (Eb5 F5 Eb5/2.~ | Eb5/8) ([Db4 Db5] [Eb4 Eb5] [Ab4 Db5 Ab5]/4. [F4 Db5 F5~] | F5/8) (Eb5 F5 Eb5/4. Db5~ | Db5/8) (cresc { [Db4 Db5] [Eb4 Eb5] } tuplet 2:3 { [Bb4 Bb5]/8 [Ab4 Ab5]~ [Ab4 Ab5] [F4 F5~] } | F5/8 Eb5 F5 dim { tuplet 2:3 { Eb5/8 Db5~ Db5 Bb4) } }
    pno.rh.2: _/2. _/4. | _/2. _/4. | _/4. Bb4/2.~ | Bb4/8 _/1 | Gb4/2. Gb4/4. | Eb4/2. Eb4/4. | Db4/2.~ Db4/4. | Bb3/2. Ab3/4. | _/2. _/4. | r/8 [Gb4 Bb4]/4~ [Gb4 Bb4]/2. | _/8 Ab4/4 _/2. | r/8 [Gb4 Bb4]/4~ [Gb4 Bb4]/2. | _/8 Ab4/4 F5/2. | r/8 [F4 Bb4]/4~ [F4 Bb4]/2.
    pno.lh.1: clef treble pp r/8 [F4 Ab4]/4~ [F4 Ab4]/2. | [Gb4 A=4]/2.~ [Gb4 A4]/4. | [F4 Ab4]/2.~ [F4 Ab4]/4. | [Eb4 Gb4]/2.~ [Eb4 Gb4]/4. | Eb4/2. Eb4/4. | Db4/2. C4/4. | clef bass Bb3/2.~ Bb3/4. | Ab3/2. Gb3/4. | _/4 clef treble _/8 _/2. | clef bass r/8 [Db3 Gb3 Bb3 Db4]/4~ [Db3 Gb3 Bb3 Db4]/2. | r/8 ([F3 Ab3]/4 [Db4 F4]/4. [Ab3 Db4]) | r/8 [Db3 Gb3 Bb3 Db4]/4~ [Db3 Gb3 Bb3 Db4]/2. | r/8 cresc { [F3 Cb4]/4 } [Cb4 Db4 F4]/4.~ [Cb4 Db4 F4]/8 r r | r/8 Eb4/4~ dim { tuplet 2:3 { Eb4/8 Db4~ } Db4/4. }
    pno.lh.2: _/2. _/4. | _/2. _/4. | _/2. _/4. | _/2. _/4. | Db4/2. C4/4. | Bb3/2. A=3/4. | Ab3/2. Gb3/4. | F3/2. tuplet 2:3 { Eb3/8 Ab2~ } | ped ([Db2 Ab2]/8 [F3 Ab3] [F4 Ab4]~ [F4 Ab4]/2.) | ped [Gb2 Db3]/2. _/4. | ped [F2 Db3]/2. _/4. | ped [Gb2 Db3]/2. _/4. | ped Ab2/2.~ Ab2/4. | ped Bb2/8 [F3 Bb3]/4~ [F3 Bb3]/2.
  }
  block 15..24 {
    pno.rh.1: tempo 4.=48 "Tempo rubato" pp tuplet 2:3 { r/8 ([F5 Bb5 F6]-~ } [F5 Bb5 F6]/8 [Eb5 Bb5 Eb6]- [Eb5 Bb5 Eb6]- [Eb5 Bb5 Eb6]- [Db5 Bb5 Db6]- [Db5 Bb5 Db6]- | [Db5 Bb5 Db6]/8- [C5 Gb5 Bb5 C6]- [C5 Gb5 Bb5 C6]- tuplet 2:3 { [C5 Gb5 Bb5 C6]- [Db5 Bb5 Db6]- } [Bb4 Gb5 Bb5]/4.-) | tuplet 2:3 { r/8 ([F5 Bb5 F6]-~ } [F5 Bb5 F6]/8 [Gb5 Bb5 Gb6] [F5 Bb5 F6] [Eb5 Bb5 Eb6] [F5 Bb5 F6] [Eb5 Bb5 Eb6] | [Db5 Bb5 Db6]/8 [Eb5 Bb5 Eb6] [Db5 Bb5 Db6] tuplet 2:3 { [C5 Bb5 C6] acciaccatura { Eb6 } [Db5 Bb5 Db6] } [Bb4 Gb5 Bb5]/4.~ | accel "peu à peu cresc. et animé" { cresc { tuplet 6:9 { [Bb4 Gb5 Bb5]/8) ([Gb4 Gb5] [Ab4 Eb5 Ab5] [C5 C6] [Bb4 Gb5 Bb5] [Gb4 Gb5]) } | r/8 ([Gb4 C5 Eb5 Gb5]- [Gb4 C5 Eb5 Gb5]- [Gb4 C5 Eb5 Gb5]- [Gb4 C5 Eb5 Gb5]- [Ab4 C5 Eb5 Ab5]- [Gb4 C5 Eb5 Gb5]/4.-) } | cresc { tuplet 6:9 { r/8 ([Gb4 Gb5] [Ab4 Ab5] [Db5 Db6] [Bb4 Bb5] [Gb4 Gb5]) } | r/8 ([Gb4 Bb4 Eb5 Gb5]- [Gb4 Bb4 Eb5 Gb5]- [Gb4 Bb4 Eb5 Gb5]- [Gb4 Bb4 Eb5 Gb5]- [Ab4 C5 F5 Ab5]- [Gb4 Bb4 Eb5 Gb5]/4.-) } | cresc { tuplet 6:9 { r/8 ([Gb4 Gb5] [Ab4 Ab5] [Eb5 Eb6] [Db5 Db6] [Bb4 Bb5]) } | r/8 ([Bb4 Gb5 Bb5] [Bb4 Gb5 Bb5] [Bb4 Gb5 Bb5] [Bb4 Gb5 Bb5] [C5 Ab5 C6] [Bb4 Gb5 Bb5] [Db5 Bb5 Db6] [Eb5 Bb5 Eb6]) } }
    pno.rh.2: _/2. _/4. | _/2. _/4. | _/2. _/4. | _/2. _/4. | _/2. _/4. | _/2. _/4. | _/8. Db5/4. _/8. Gb5/4. | _/2. _/4. | _/8. [Bb4 Db5]/4. _/8. [Gb5 Bb5]/4. | _/2. _/4.
    pno.lh.1: pp tuplet 2:3 { r/8 clef treble ([F4 Gb4 Bb4]-~ } [F4 Gb4 Bb4]/8 [Eb4 Gb4 Bb4]- [Eb4 Gb4 Bb4]- [Eb4 Gb4 Bb4]- [Db4 Gb4 Bb4]- [Db4 Gb4 Bb4]- | [Db4 Gb4 Bb4]/8- [C4 Gb4 Bb4]- [C4 Gb4 Bb4]- tuplet 2:3 { [C4 Gb4 Bb4]- [Db4 Gb4 Bb4]- } [Bb3 Db4 Gb4]/4.-) | clef bass tuplet 2:3 { r/8 clef treble [F4 Gb4 Bb4]~ } [F4 Gb4 Bb4]/8 [Gb4 Bb4 Eb5] [F4 Gb4 Bb4] [Eb4 Gb4 Bb4] [F4 Gb4 Bb4] [Eb4 Gb4 Bb4] | [Db4 Gb4 Bb4]/8 [Eb4 Gb4 Bb4] [Db4 Gb4 Bb4] tuplet 2:3 { [C4 Gb4 Bb4] [Db4 Gb4 Bb4] } [Bb3 Eb4 Gb4]/4. | clef bass cresc { tuplet 6:9 { r/8 (Gb3 [Ab3 C4 Eb4] C4 [Bb3 Eb4 Gb4] Gb3) } | r/8 ([Gb3 C4 Eb4] [Gb3 C4 Eb4] [Gb3 C4 Eb4] [Gb3 C4 Eb4] [Ab3 C4 Eb4] [Gb3 C4 Eb4]/4.) } | cresc { tuplet 6:9 { r/8 ([Gb3 Bb3 Db4] Ab3 Db4 [Bb3 Db4 Gb4] Gb3) } | r/8 ([Gb3 Bb3 Eb4]- [Gb3 Bb3 Eb4]- [Gb3 Bb3 Eb4]- [Gb3 Bb3 Eb4]- [Ab3 C4 F4]- [Gb3 Bb3 Eb4]/4.-) } | cresc { tuplet 6:9 { r/8 ([Gb3 Bb3 Db4] Ab3 Eb4 [Db4 Gb4 Bb4] Bb3) } | r/8 [Bb3 Db4 Gb4] [Bb3 Db4 Gb4] [Bb3 Db4 Gb4] [Bb3 Db4 Gb4] [C4 Eb4 Ab4] [Bb3 Db4 Gb4] clef treble [Db4 Gb4 Bb4] [Eb4 Gb4 Bb4] }
    pno.lh.2: ped [Eb1 Eb2]/2. _/4. | _/2. _/4. | ped [Eb1 Eb2 Bb2]/2. _/4. | _/2. _/4. | ped [Ab1 Ab2]/2. _/4. | ped [A=1 A=2]/2. _/4. | ped [Bb1 Bb2]/2. _/4. | ped [C2 C3]/2. _/4. | ped [Db2 Db3]/2. _/4. | ped [Eb2 Eb3]/2. _/4.
  }
  block 25..26 {
    pno.rh: "dim. molto" dim { 8va { [Ab5 Db6 Ab6]/2.-!arpeggio [Ab5 Db6 Ab6]/4.-!arpeggio | [Ab5 Db6 Ab6]/2.-!arpeggio } [Ab4 Eb5 Ab5]/4.!arpeggio }
    pno.lh: dim { ped ([F4 Ab4 Db5 F5]/2.-!arpeggio ped [Fb4 Ab4 Bb4 Db5 Fb5]/4.-!arpeggio | ped [Eb4 Gb4 Ab4 Db5 Eb5]/2.-!arpeggio) ped [Ab3 Eb4 Gb4 C5]/4.!arpeggio }
  }
  block 27..36 {
    pno.rh.1: tempo 4.=56 "un poco mosso" pp ([F4 Ab4]/2. [Ab4 Cb5]/4 Db5/8) | ([F4 Ab4]/2. [Ab4 Cb5]/4 Ab4/8) | cresc { ([F4 Db5]/4 [Ab4 Eb5]/8 [Db5 F5]/4. [F4 Db5]/4 [Db5 F5]/8) } | ([Eb5 G=5]/8 [Db5 F5] [Bb4 Db5] [Bb4 Db5]/4.) _/4. | p (Bb4/2. cresc { C5/4 F5/8) } | p (Bb4/2. cresc { C5/4 F5/8) } | (Gb5/4.~ tuplet 4:6 { Gb5/8 F5 D=5 Eb5 } | Bb5/2. Ab5/4.) | cresc { ([F5 Ab5]/2. [Ab5 Cb6]/4 Db6/8) | ([F5 Ab5]/2. [G#5 B=5]/4 G#5/8) }
    pno.rh.2: _/2. _/4. | _/2. _/4. | _/2. _/4. | _/4. (G=4/8 F4 Db4 Db4/8. Bb3) | _/2. _/4 Ab4/16 F4 | _/2. _/4 Ab4/16 F4 | _/4. Gb5/16 Gb4 Bb4 F5 Gb4 Bb4 D=5 Gb4 Bb4 Eb5 Gb4 Bb4 | _/2. _/4. | _/2. _/4. | _/2. _/4.
    pno.lh.1: clef bass pp (Db2/16 Ab2 Db3 F3 Ab3 Db4) (F2 C3 F3 Ab3 C4 F4) (Ab2 Fb3 Ab3 Cb4 Fb4 Ab4) | (Db2/16 Ab2 Db3 F3 Ab3 Db4) (F2 C3 F3 Ab3 C4 F4) (Ab2 Fb3 Ab3 Cb4 Ab4 Fb4) | cresc { (Db2/16 Ab2 Db3 F3 Ab3 Db4 F4 Ab4 F4 Db4 Ab3 F3 Ab3 F3 Db3 Ab2 Db3 Ab2) } | (Eb2/16 Bb2 Eb3 G=3 Bb3 Eb4 G=4 Eb4 Bb3 G=3 Eb3 Bb2 Eb2 Bb2 Eb3 G=3 Eb3 Bb2) | p (Ab2/16 Eb3 Gb3 Bb3 C4 Gb4) (Gb2 Db3 Gb3 Bb3 Db4 Gb4) cresc { (F2 C3 F3 Ab3 C4/8) } | p (Ab2/16 Eb3 Gb3 Bb3 C4 Gb4) (Gb2 Db3 Gb3 Bb3 Db4 Gb4) cresc { (F2 C3 F3 Ab3 C4/8) } | (Eb2/16 Bb2 Eb3 Gb3 Bb3 Eb4) _/2. | clef treble (D=4/16 Gb4 Bb4 Bb4 Gb5 Bb5) (Eb4 Gb4 Bb4 Bb4 Gb5 Bb5) (C4 E=4 Ab4 C5 E=5 Ab5) | clef bass cresc { (Db3/16 Ab3 Db4 F4 Ab4 Db5) (Ab3 C4 F4 Ab4 C5 F5) (Cb4 Fb4 Ab4 Cb5 Fb5 Ab5) | (Db3/16 Ab3 Db4 F4 Ab4 Db5) (Ab3 C4 F4 Ab4 C5 F5) (B=3 E=4 G#4 B=4 G#5 E=5) }
    pno.lh.2: ped Db2/4. ped F2 ped Ab2 | ped Db2/4. ped F2 ped Ab2 | ped _/2. _/4. | ped _/2. _/4. | ped Ab2/4. ped Gb2 ped F2 | ped Ab2/4. ped Gb2 ped F2 | ped Eb2/4. ped tuplet 4:6 { (Gb4/8 F4 D=4 Eb4) } | ped D=4/4. ped Eb4 ped Ab3 | ped Db3/4. ped F3 ped Ab3 | ped Db3/4. ped F3 ped G#3
  }
}
key C# minor {
  block 37..42 {
    pno.rh.1: accel "En animant" { "più cresc." cresc { (C#6/4 G#5/8) (E6/4 C#6/8) (G#6/4 E6/8) | (G#6/4. F#6/2.) | (F#6/2. A6/4 C#7/8) | (F#5/2. A5/4 C#6/8) } } | f ([C#6 E6]/8 [B5 D#6] [A5 C#6] tuplet 2:3 { [G#5 B5] [F#5 A5]~ } [F#5 A5]/8 [E5 G#5] [D#5 F#5]) | "dim." dim { ([C#5 E5]/8 [B4 D#5] [A4 C#5] [G#4 B4] [F#4 A4] [E4 G#4]~ [E4 G#4] [D#4 F#4] [C#4 E4]) }
    pno.rh.2: C#6/8. C#5/16 G#5 E5 E6/8. E5/16 C#6 G#5 G#6/8. G#5/16 E6 B5 | _/2. _/4. | _/2. _/4. | _/2. _/4. | _/2. _/4. | _/2. A3/4.
    pno.lh.1: clef treble cresc { (C#4/16 E4 G#4 B4/8.) (E4/16 G#4 B4 C#5/8.) (G#4/16 B4 C#5 E5/8.) | (G#4/16 A4 C#5 G#5 C#6 A5) (F#4/16 A4 C#5 F#5 C#6 A5) (F#4/16 A4 C#5 F#5 C#6 A5) | (F#4/16 A4 C#5 F#5 C#6 A5) (F#4/16 A4 C#5 F#5 C#6 A5) (E4/16 A4 C#5 E5 C#6 C#5) | (B3/16 D#4 F#4 F#4 C#5 A4) (A3 C#4 E4 F#4 C#5 A4) (G#3 C#4 E4 A4 E5 A5) } | f (F#3/16 C#4 E4 F#4 A4 C#5 E5 F#5 E5 C#5 A4 F#4) (E4 F#4 E4 C#4 A3 F#3) | clef bass dim { (F#2/16 C#3 E3 F#3 A3 C#4 E4 C#4 A3 F#3 E3 C#3) (F#2 C#3 F#2 C#3 F#2 C#3) }
    pno.lh.2: ped B3/4. ped C#4 ped E4 | ped G#4/4. ped F#4 ped E#4 | ped E=4/4. ped D#4 ped C#4 | ped B3/4. ped A3 ped G#3 | ped F#3/2.~ F#3/4. | ped _/2. _/4.
  }
}
key Db major {
  block 43..50 {
    pno.rh.1: tempo 4.=50 "Calmato" pp ([Db4 Eb4]/2. [Eb4 Gb4]/4 [Eb4 Gb4 Bb4]/8) | ([Db4 Eb4]/2. [Eb4 Gb4]/4 [Eb4 Gb4~ Bb4~]/8 | [Db4 Gb4 Bb4]/8) ([Ab4 C5 F5] [Gb4 Bb4 Eb5] [Gb4 Bb4]/4. [Gb4 Ab4]) | ([Db4 Gb4 Bb4]/8 [Ab4 C5 F5] [Gb4 Bb4 Eb5] [Gb4 Bb4]/4. [Gb4 Ab4]) | (Eb5/2. Gb5/4 Bb5/8) | (Eb5/2. Gb5/4 Bb5/8) | (Eb6/2.~ Eb6/4.~ | Eb6/4. Db6 Eb6)
    pno.rh.2: (Gb3/4 Ab3/8 Bb3/4 Db4/8 C4/4.) | (Gb3/4 Ab3/8 Bb3/4 Db4/8 C4/4.) | _/4. Db4/8 Bb3 Db4 Bb3 C4 Eb4 | _/4. Db4/8 Bb3 Db4 Bb3 C4 Eb4 | Eb5/16 (Eb4 Gb4 Bb4 Gb4 Eb4) r (Eb4 Gb4 Bb4 Gb4 Eb4) _/4. | Eb5/16 (Eb4 Gb4 Bb4 Gb4 Eb4) r (Eb4 Gb4 Bb4 Gb4 Eb4) _/4. | _/2. _/4. | _/2. _/4.
    pno.lh.1: pp (Ab2/16 Eb3 Ab2 Eb3 Ab2 Eb3 Ab2 Eb3 Ab2 Eb3 Ab2 Eb3 Ab2 Eb3 Ab2 Eb3 Ab2 Eb3 | Ab2/16 Eb3 Ab2 Eb3 Ab2 Eb3 Ab2 Eb3 Ab2 Eb3 Ab2 Eb3 Ab2 Eb3 Ab2 Eb3 Ab2 Eb3) | (Ab2/16 Eb2 Ab2 Eb3 Ab2 Eb3 Ab3 Eb3 Ab3 Eb4 Ab3 Eb3 Ab3 Eb3 Ab2 Eb3 Ab2 Eb2) | (Ab2/16 Eb2 Ab2 Eb3 Ab2 Eb3 Ab3 Eb3 Ab3 Eb4 Ab3 Eb3 Ab3 Eb3 Ab3 Eb3 Ab3 Eb3) | Db4/2. (C4/16 Eb4 Gb4 Bb4 C5 Eb5) | Db4/2. (C4/16 Eb4 Gb4 Bb4 C5 Eb5) | clef treble (Gb4/16 Bb4 Db5 Eb5 Gb5 Bb5) (Gb4 Bb4 Db5 Eb5 Gb5 C6) (Gb4 Bb4 Db5 Eb5 Gb5 Bb5) | (Gb4/16 A=4 Db5 Eb5 Gb5 A=5) (Gb4 A=4 Db5 Eb5 Gb5 Cb6) (Gb4 A=4 Db5 Eb5 Gb5 A=5)
    pno.lh.2: ped _/2. _/4. | ped _/2. _/4. | ped _/2. _/4. | ped _/2. _/4. | ped (Gb3/4 Ab3/8 Bb3/4 Db4/8 C4/4.) | ped (Gb3/4 Ab3/8 Bb3/4 Db4/8 C4/4.) | ped Gb4/2.~ Gb4/4. | ped Gb4/2. Gb4/4.
  }
  block 51..54 {
    pno.rh: tempo "Tempo I" ppp r/4 r/8 8va { ([F6 Ab6]/4. F6~ | F6/8 [C6 Eb6] [Db6 F6] [C6 Eb6]/2.~ | [C6 Eb6]/8) ([Bb5 Db6] [C6 Eb6] tuplet 2:3 { [Bb5 Db6] [Db6 F6]~ [Db6 F6] [Bb5 Db6]~ } | [Bb5 Db6]/8 [Ab5 C6] [Bb5 Db6] [Ab5 C6]/2.) }
    pno.lh.1: ppp (F4/16 Ab4 C5 F5 Ab5 C6) r/4 r/8 r/4 r/8 | (F4/16 A=4 C5 Eb5 F5 A=5) r/4 r/8 r/4 r/8 | (F4/16 Ab4 Bb4 Db5 F5 Ab5) r/4 r/8 r/4 r/8 | (Eb4/16 Gb4 Ab4 C5 Eb5 Gb5) r/4 r/8 r/4 r/8
    pno.lh.2: ped F4/2.- F4/4.- | ped F4/2.- F4/4.- | ped F4/2.- F4/4.- | ped Eb4/2.- Eb4/4.
  }
  block 55..65 {
    pno.rh.1: r/8 ([Gb5 Bb5] [Ab5 C6] Bb5 Eb6 Bb5 Ab5 Bb5 Ab5~ | Ab5/8) ([Eb5 Gb5] [F5 Ab5] [Eb5 Gb5]/4. [A=4 F5~] | F5/8) ([Db5 F5] [Eb5 Gb5] F5 Bb5 F5 Eb5 F5 Eb5~ | Eb5/8 [Bb4 Db5] [C5 Eb5] [Bb4 Db5]/4. [Ab4 C5]) | pp r/4 r/8 ([F5 Ab5]/4. [Db5 F5]~ | [Db5 F5]/8) (Eb5 F5 Eb5/2.~ | Eb5/8) ([Db4 Db5] [Eb4 Eb5] [Ab4 F5 Ab5]/4. [F4 Db5 F5~] | F5/8) (Eb5 F5 Eb5/4. Db5) | r/8 (Db4 Eb4 [F4 Bb4]/4. [Ab3 Db4 F4]) | r/8 (Gb4 Ab4 [Bb4 Db5]/4. [Db4 Gb4 Bb4]) | r/8 (Bb4 C5 [C5 F5]/4. [C4 Gb4 Ab4])
    pno.rh.2: _/4. Gb5/4. F5~ | F5/8 _/1 | _/4. Db5/4. Db5 | _/2. _/4. | _/2. _/4. | r/8 [Gb4 Bb4]/4~ [Gb4 Bb4]/2. | _/8 Ab4/4 _/2. | r/8 [F4 Bb4]/4~ [F4 Bb4]/2. | _/8 (Ab3/4 Db4/4.) _/4. | _/8 ([Bb3 Db4]/4 Gb4/4.) _/4. | _/8 ([C4 Gb4]/4 Ab4/4.) _/4.
    pno.lh.1: (Db4/16 Eb4 Gb4 Bb4 Db5 Eb5) r/4 r/8 [C4 Eb4 F4 Ab4 C5]/4.!arpeggio | clef bass (C3/16 Gb3 Bb3 C4 Eb4 Gb4) Bb4/4. [C4 Eb4]/4. | clef treble (Ab3/16 Bb3 Db4 F4 Ab4 Bb4) r/4 r/8 [Gb3 Bb3 Db4 Eb4]/4.!arpeggio | clef bass (F3/16 Ab3 Bb3 Db4 F4 Ab4) r/4 r/8 [Gb3 C4]/4. | pp [Db2 Ab2]/8 [F3 Ab3] clef treble [F4 Ab4]~ [F4 Ab4]/2. | clef bass r/8 [Db3 Gb3 Bb3 Db4]/4~ [Db3 Gb3 Bb3 Db4]/2. | r/8 [F3 Ab3]/4 [Db4 F4]/4. Db4 | r/8 Eb4/4~ Eb4/4. Db4 | _/2. _/4. | _/4. (Eb3 Eb4) | (tuplet 2:3 { Ab2/8 Eb3 } clef treble Ab5/4. clef bass Ab3)
    pno.lh.2: ped (Db4/2. ped C4/4.) | ped (C3/2. ped F3/4.) | ped (Ab3/2. ped Gb3/4.) | ped F3/2. ped tuplet 2:3 { Eb3/8 Ab2 } | ped _/4. Cb4/2.!accent | ped [Gb2 Db3]/2. _/4. | ped Ab2/4. Cb4/2. | ped Bb2/8 [F3 Bb3]/4~ [F3 Bb3]/2. | ped F2/2.~ F2/4. | ped Eb2/2. _/4. | ped Ab2/2. _/4.
  }
  block 66..72 {
    pno.rh.1: pp "morendo jusqu'à la fin" R | r/4 r/8 (Cb5/4. Db5) | R | r/4 r/8 (Cb6/4. Db6) | dim { (Cb6/4. Db6 Fb6) | [F6 Ab6]/2.~ [F6 Ab6]/4. } | ppp [Ab5 Db6 F6 Ab6]/2.!arpeggio r/4 r/8
    pno.rh.2: _/2. _/4. | _/4. Ab4/4. Fb4 | _/2. _/4. | _/4. Ab5/2. | Ab5/2. _/4. | _/2. _/4. | _/2. _/4.
    pno.lh.1: pp (Db2/16 Ab2 Db3 F3 Ab3 Db4) (F2 C3 F3 Ab3 C4 F4) (Db2 Ab2 Db3 F3 Ab3 Db4) | (F2/16 C3 F3 Ab3 C4 F4) (Ab2 Fb3 Ab3 Cb4 Fb4 Gb4 Ab4/4.) | (Db3/16 Ab3 Db4 F4 Ab4 Db5) (F3 C4 F4 Ab4 C5 F5) (Db3 Ab3 Db4 F4 Ab4 Db5) | (F3/16 C4 F4 Ab4 C5 F5) clef treble (Ab3 Cb4 Fb4 Ab4 Cb5 Fb5~ Fb5/4.) | dim { (Ab3/16 Cb4 Fb4 Ab4 Cb5 Fb5~ Fb5/4.) clef bass Ab2/4. | (Db2/16 Ab2 Db3 F3 Ab3 Db4 clef treble F4/8 Ab4 Db5 F5 Ab5 Db6) } | ppp [Db4 Ab4 Db5 F5]/2.!arpeggio r/4 r/8 *
    pno.lh.2: ped Db2/4. ped F2 ped Db2 | ped F2/4. ped Ab2/2. | ped Db3/4. ped F3 ped Db3 | ped F3/4. ped Ab3/2. | ped Ab3/2. _/4. | ped Db2/2. _/4. | ped _/2. _/4.
  }
}` },
  { name: "Amazing Grace", by: "Traditional, 1829", shows: "Violin and cello together", text: `title "Amazing Grace"
time 3/4
tempo 84
part vn violin
part vc cello
key G major {
  block 1..8 {
    vn: r/2 mp D4/4 | G/2 (B/8 G) | B/2 A/4 | (G/2 E/4) | D/2 D/4 | cresc { G/2 (B/8 G) | B/2 A/4 } | f D5/2.
    vc: R | mp G2/2. | G | C3 | G2 | cresc { G | E } | f D/4 (F# A)
  }
  block 9..16 {
    vn: D5/2 B4/4 | D5/2 (B4/8 G) | B/2 A/4 | (G/2 E/4) | p D/2 D/4 | G/2 (B/8 G) | rit { B/2 A/4 | G/2.!fermata }
    vc: D3/2. | (B2/4 D3 G) | (G/2 D/4) | (C/2 E/4) | p G2/2. | (E/4 G B) | D3/2. | [G2 D3]/2.!fermata
  }
}` },
];
