// "What's new" (F15): each version's new syntax, with one example to try.
// Every example must compile with no diagnostics; browser test P7 checks it.

export const WHATS_NEW = [
  {
    version: "0.1",
    summary: "The first playground: notes, bars, parts and blocks.",
    items: [
      { topic: "notes", name: "Notes", text: "A capital letter A to G, an octave and a length. C4 is middle C; /4 is a quarter note.", example: "melody: C4/4 D E F" },
      { topic: "accidentals", name: "Accidentals", text: "# sharp, ## double sharp, b flat, bb double flat, = natural.", example: "melody: F#4/4 Bb Ebb C##" },
      { topic: "barline-rule", name: "Accidentals last to the barline", text: "A written sign holds for the same letter and octave until the bar ends.", example: "melody: F#4/4 F G F= | F/1" },
      { topic: "octaves", name: "Octaves", text: "Octaves 0 to 9; each starts on C.", example: "melody: C3/2 C5" },
      { topic: "lengths", name: "Lengths", text: "/1 whole, /2 half, /4 quarter, down to /64.", example: "melody: C4/2 D/8 E F/4" },
      { topic: "dots", name: "Dots", text: "A dot adds half the length; two dots are allowed.", example: "melody: C4/4. D/8 E/2" },
      { topic: "carrying", name: "Carrying", text: "A note without an octave or length keeps the previous note's. The first note of a line states both.", example: "melody: G4/8 A B C5 D E F# G" },
      { topic: "bars", name: "Bars", text: "| ends a bar, and every bar must add up to the time signature.", example: "melody: C4/2 D | E/1" },
      { topic: "title", name: "title", text: "The piece's title, printed above the score.", example: 'title "Ode to Joy"\nmelody: E4/4 E F G' },
      { topic: "time", name: "time", text: "The time signature; 4/4 if you leave it out.", example: "time 3/4\nmelody: C4/4 D E | F/2." },
      { topic: "tempo", name: "tempo", text: "Quarter notes per minute; 120 if you leave it out.", example: "tempo 90\nmelody: C4/4 E G C5" },
      { topic: "part", name: "part", text: "A name and an instrument: violin, flute or cello. Without a part line, the piece has one staff, melody.", example: "part vc cello\nvc: C3/2 G" },
      { topic: "blocks", name: "Blocks", text: "Bars written together for every part, with an optional bar range. Every part has a line in every block.", example: "part vn violin\npart vc cello\nblock 1..2 {\n  vn: G4/2 A | B/1\n  vc: G2/1 | D3/1\n}" },
      { topic: "comments", name: "Comments", text: "// starts a comment that runs to the end of the line.", example: "// the first phrase\nmelody: C4/4 D E F" },
    ],
  },
];
