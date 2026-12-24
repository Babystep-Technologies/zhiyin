// "Try this music": tunes to play and change, in the order the arrows step through them.
// Only tunes that are free to use: traditional, by a composer who died over 100 years ago,
// or written for zhiyin. Melody and our own simple accompaniment; no lyrics.
// Every tune must compile with no problems; tests/tunes.spec.mjs checks it.

export const TUNES = [
  { name: "Canon in D", by: "Pachelbel, about 1690", shows: "Chords many pop songs borrow", text: `title "Canon in D"
key D major
tempo 72
part pno piano
pno.rh: F5/4 E D C | B4 A B C5 | D C B4 A | G F G E | D/1
pno.lh: D3/4 A2 B F | G D G A | D3 A2 B F | G D G A | D/1` },
  { name: "The Entertainer", by: "Scott Joplin, 1902", shows: "Ragtime", text: `title "The Entertainer"
tempo 152
part pno piano
pno.rh: r/2. D4/8 D# | E C5/4 E4/8 C5/4 E4/8 C5/8~ | C/2 r/8 C D D# | E C D E/4 B4/8 D5/4 | C/1
pno.lh: R | C3/4 [E3 G3 C4] Bb2 [E3 G3 C4] | A2 [F3 A3 C4] G2 [E3 G3 C4] | G2 [E3 G3 C4] G2 [F3 G3 B3] | [C3 G3]/1` },
  { name: "Aura Lee", by: "Poulton, 1861", shows: "Elvis sang it as Love Me Tender", text: `title "Aura Lee"
key G major
tempo 80
part pno piano
pno.rh: D4/4 G F G | A E A/2 | G/4 F E F | G/1
pno.lh: [G2 D3 B3]/1 | [A2 E3 C#4]/1 | [D3 A3 C4]/1 | [G2 D3 B3]/1` },
  { name: "Für Elise", by: "Beethoven, 1810", shows: "Sharps and sixteenth notes", text: `title "Für Elise"
time 3/8
tempo 66
part pno piano
pno.rh: r/4 E5/16 D# | E D# E B4 D=5 C | A4/8 r/16 C4 E A | B/8 r/16 E G# B | C5/8 r/16 E4 E5 D# | E D# E B4 D=5 C | A4/8 r/16 C4 E A | B/8 r/16 E C5 B4 | A/4.
pno.lh: R | R | A2/16 E3 A r r/8 | E2/16 E3 G# r r/8 | A2/16 E3 A r r/8 | R | A2/16 E3 A r r/8 | E2/16 E3 G# r r/8 | A2/4.` },
  { name: "When the Saints", by: "Traditional", shows: "Named chords", text: `title "When the Saints Go Marching In"
tempo 176
let home = [C3 E3 G3]
let four = [C3 F3 A3]
let five = [B2 F3 G3]
part pno piano
pno.rh: r/4 C4 E F | G/1 | r/4 C E F | G/1 | r/4 C E F | G/2 E | C E | D/1 | r/4 E E D | C/2. C/4 | E/2 G/4 G | G F/2. | r/2 E/4 F | G/2 E | C D | C/1
pno.lh: home/1 | q | q | q | q | q | q | five/1 | home/1 | q | q | four/1 | q | home/1 | home/2 five/2 | home/1` },
  { name: "Amazing Grace", by: "Traditional, 1829", shows: "Violin and cello", text: `title "Amazing Grace"
key G major
time 3/4
tempo 84
part vn violin
part vc cello
block 1..8 {
  vn: r/2 D4/4 | G/2 B/8 G | B/2 A/4 | G/2 E/4 | D/2 D/4 | G/2 B/8 G | B/2 A/4 | D5/2.
  vc: R | G2/2. | G/2. | C3/2. | G2/2. | G/2. | E/2. | D/2.
}` },
  { name: "Ode to Joy", by: "Beethoven, 1824", shows: "Piano, two hands", text: `title "Ode to Joy"
part pno piano
pno.rh: E4/4 E F G | G F E D | C C D E | E/4. D/8 D/2
pno.lh: [C3 E3 G3]/1 | [B2 D3 G3]/1 | [C3 E3 G3]/1 | [C3 E3 G3]/2 [B2 D3 G3]/2` },
  { name: "Mo Li Hua", by: "Jasmine Flower, traditional", shows: "One simple line", text: `title "Mo Li Hua"
tempo 84
melody: E4/4 E/8 G A C5 C A4 | G/4 G/8 A G/2 | E4/4 E/8 G A C5 C A4 | G/4 G/8 A G/2` },
  { name: "Four-chord pop", by: "Written for zhiyin", shows: "The loop behind many hits", text: `title "Four-chord pop"
key G major
tempo 116
let one = [G2 D3 B3]
let five = [D3 F#3 A3]
let six = [E3 G3 B3]
let four = [C3 E3 G3]
part pno piano
pno.rh: r/8 B4 D5 B4 A/4 G | A/4. F/8 D/2 | r/8 G4 A B D5/4 B4 | C5/4. B4/8 A/2
pno.lh: one/4 q q q | five/4 q q q | six/4 q q q | four/4 q q q` },
  { name: "Lo-fi loop", by: "Written for zhiyin", shows: "Jazz chords by name", text: `title "Lo-fi loop"
tempo 76
chord-symbols on
part pno piano
pno.rh: r/4 A4/8 C5 E/4 D/8 C | B4/4. D5/8 B4/2 | r/4 G4/8 B D5/4 C/8 B4 | A/2. r/4
pno.lh: [D3 m7]/1 | [G2 7]/1 | [C3 maj7]/1 | [A2 m7]/1` },
];
