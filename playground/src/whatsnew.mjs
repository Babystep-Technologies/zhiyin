// "What's new" (F15, F21): each version's new syntax, newest first, with one example to try.
// Every example must compile with no errors (a hint is allowed); browser test P7 checks it.

export const WHATS_NEW = [
  {
    version: "0.13",
    summary: "Scores as they are printed: repeats, first and second endings, an upbeat, D.C. al Fine, and words such as dolce.",
    items: [
      { topic: "repeat", name: "Repeat signs", text: "|: and :| go where a barline goes, and the bars between them are played twice. :|: ends one repeat and starts the next. Without a |: the music goes back to the beginning.", example: "melody: |: C5/4 D E F :|: G/4 F E D :|" },
      { topic: "ending", name: "First and second endings", text: "ending 1 { } and ending 2 { } hold the bars under the numbered brackets. Every ending but the last closes with :|.", example: "melody: |: C5/4 D E G | ending 1 { F/2 D :| } ending 2 { D/2 C }" },
      { topic: "upbeat", name: "Upbeat", text: "block upbeat { } at the start holds a bar that is not full. It has no number, so the next bar is bar 1. The last bar may be shorter by the same length. In the middle of a bar, a repeat sign may split it in two.", example: "time 3/4\nblock upbeat {\n  melody: G4/4\n}\nblock 1..4 {\n  melody: C5/4 D E | G/2 E/4 | D/4 E D | C/2\n}" },
      { topic: "da-capo", name: "D.C. al Fine", text: "dc-al-fine at the end of a bar goes back to the beginning, and the piece ends at fine. After the jump, repeats are not taken again.", example: "melody: C5/4 D E C | G/2 C fine | A4/4 G F E | D/1 dc-al-fine" },
      { topic: "coda", name: "Segno and coda", text: "segno and coda go before the first note of a bar. ds-al-coda goes back to the segno, and from to-coda the music goes on at the coda. There are also dc, ds, dc-al-coda and ds-al-fine.", example: "melody: C5/4 D E F | segno G/4 A G E to-coda | F/4 E D/2 ds-al-coda | coda C/1" },
      { topic: "words", name: "Words for the player", text: "Words in quotes before a note print in italics, such as \"dolce\" or \"cantabile\". Beside a dynamic they print in the order you write them. The sound stays the same.", example: "melody: p \"dolce\" C5/4 D E G | \"cantabile\" A/2 G" },
      { topic: "tempo-words", name: "Tempo words", text: "rit \"poco rit.\" { } prints your own words. poco slows down less than a plain rit, molto more. tempo \"Tempo I\" goes back to the first tempo; \"Più mosso\" is faster and \"Meno mosso\" slower.", example: "tempo 4=100 \"Andante\"\nmelody: C5/4 D E F | rit \"poco rit.\" { G/4 F E D } | tempo 4=120 \"Più mosso\" C/4 D E F | tempo \"Tempo I\" C/1" },
      { topic: "long-trill", name: "The line of a long trill", text: "A trill on a tied note prints a wavy line to the end of the tie. There is nothing more to write.", example: "melody: D5/1!tr~ | D/2 C" },
      { topic: "marcato", name: "Marcato and staccatissimo", text: "!marcato is a stronger accent, and !staccatissimo is shorter than a staccato. They touch the note.", example: "melody: C5/4!marcato E G/2!marcato | C5/8!staccatissimo D!staccatissimo E!staccatissimo F!staccatissimo G/2" },
    ],
  },
  {
    version: "0.12",
    summary: "Whole pieces: two voices on a staff, triplets, runs, the pedal, and a cadenza in free time.",
    items: [
      { topic: "triplet", name: "Triplets", text: "triplet { } fits three notes in the time of two. For other groups write the numbers: tuplet 5:4 { } is five in the time of four.", example: "melody: triplet { C5/8 D E } F/4 tuplet 5:4 { G/16 A G F E } D/4" },
      { topic: "run", name: "Runs", text: "run 1/2 { } spreads any number of notes evenly over a length, here a half note. zhiyin chooses the note values and the number to print.", example: "melody: run 1/2 { C5 D E F G A B } C6/2" },
      { topic: "voices", name: "Two voices on a staff", text: "Write .1 for the upper voice and .2 for the lower one. Their stems point up and down. _ is a hidden rest: time that passes with nothing printed.", example: "melody.1: G5/2 F | E/1\nmelody.2: _/4 C5 D B4 | C5/1" },
      { topic: "pedal", name: "Pedal", text: "ped puts the right pedal down and * lifts it. A new ped changes it. It holds the notes of both hands.", example: "part pno piano\npno.rh: E5/2 G | E/1\npno.lh: ped C3/8 G C4 E ped G2 D3 G B | ped C3/1 *" },
      { topic: "free", name: "Free bars", text: "free after a block's number makes its bars as long as their notes, for a cadenza.", example: "block 1 free {\n  melody: C5/4 D E F G A\n}\nblock 2 {\n  melody: G5/1\n}" },
      { topic: "small", name: "Small notes", text: "small { } prints notes in the small size of a cadenza. They keep their full length.", example: "melody: C5/2 small { D/8 E F G } | C5/1" },
      { topic: "8va", name: "8va and 8vb", text: "Write the pitch you hear. 8va { } prints it an octave lower with a dashed line over it, so high notes are easy to read; 8vb { } does the same for low ones.", example: "melody: C6/4 8va { D7 E F } | C6/1" },
      { topic: "clef", name: "Changes of clef", text: "clef treble and clef bass change the clef from the next note on.", example: "part pno piano\npno.rh: G5/1 | E5/1\npno.lh: C3/4 clef treble E5 D clef bass C3 | C/1" },
      { topic: "trill-end", name: "The end of a trill", text: "trill-end { } after a trilled note adds the small notes that lead out of it, at the speed of the trill.", example: "melody: F5/2!tr trill-end { E5 F } G/2" },
      { topic: "ornament-signs", name: "Ornaments with signs", text: "Brackets after an ornament give its neighbour notes signs of their own: !tr[Eb], !turn[Db B=].", example: "melody: D5/2!tr[Eb] C/2!turn[Db B=]" },
      { topic: "romantic", name: "A Romantic performance", text: "style romantic at the top of the file plays the music more freely: it grows into a louder place, and a cadenza hurries and slows down. The score stays the same.", example: "style romantic\npart pno piano\npno.rh: p C5/8 D E F G A B C6 | f D6/1\npno.lh: p C3/2 G2 | f G2/1" },
    ],
  },
  {
    version: "0.11",
    summary: "Scores now have beams and a final barline, as in print.",
    items: [
      { topic: "beams", name: "Beams", text: "Eighths and shorter notes are joined, beat by beat. There is nothing to write.", example: "melody: C5/8 D E F G/16 F E D C/4" },
    ],
  },
  {
    version: "0.10",
    summary: "Every piece is now played with small gaps and a softer left hand, and can end more slowly. And there is a guitar.",
    items: [
      { topic: "guitar", name: "Guitar", text: "A nylon-string guitar. Write the note you hear; the 8 under the clef puts it where guitarists read it.", example: "part gt guitar\ngt: [E2 B2 E3 G3 B3 E4]/2 G4/4 A | B4/1" },
      { topic: "sudden", name: "Suddenly soft", text: "A hairpin can arrive at one dynamic and the next bar can start with another.", example: "melody: p cresc { C5/4 D E F } ff | p G5/1" },
      { topic: "final-rit", name: "A slower ending", text: "final-rit on at the top of the file makes a piece slow down a little at its end, as players often do. Without it the tempo stays the same.", example: "final-rit on\nmelody: C5/4 D E C | C5/4 D E C | E5/4 F G/2 | E5/4 F G/2 | G5/8 A G F E/4 C | G5/8 A G F E/4 C | C5/4 G4 C5/2 | C5/4 G4 C5/2" },
    ],
  },
  {
    version: "0.9",
    summary: "Expression: loud and soft, joined and short, faster and slower.",
    items: [
      { topic: "dynamics", name: "Loud and soft", text: "p is soft and f is loud. A dynamic goes before a note and lasts until the next one. On a piano it is for the hand you write it in; write it in both for both.", example: "melody: p C5/4 D E F | f G5/1" },
      { topic: "hairpin", name: "Growing and fading", text: "cresc { } gets louder note by note, dim { } softer, up to the dynamic that follows.", example: "melody: p cresc { C5/4 D E F } | f G5/2 dim { F5/4 E } | p D5/1" },
      { topic: "slur", name: "Slur", text: "( ) joins notes in one breath. The last one lifts a little early.", example: "melody: (E5/4 D) (C5 B4) | (C5/8 D E F G5/2)" },
      { topic: "articulation", name: "Short, held, stressed", text: "' is staccato, - is tenuto, -' is portato and !accent stresses one note. They touch the note.", example: "melody: C5/4' D' E- F- | G5/4-' A-' G5/2!accent" },
      { topic: "tempo-change", name: "Slower and faster", text: "rit { } slows down, accel { } speeds up, and a-tempo returns to the main tempo.", example: "melody: C5/4 D E F | rit { E5/4 D C5 B4 } | a-tempo C5/1" },
      { topic: "fermata", name: "Fermata", text: "!fermata holds a note about twice as long, and everyone waits.", example: "melody: C5/4 E G5/2!fermata | C5/1" },
    ],
  },
  {
    version: "0.8",
    summary: "Ornaments and fingering: the signs a keyboard player reads.",
    items: [
      { topic: "trill", name: "Trill", text: "!tr right after a note is a trill: the note and the one above it, in quick alternation. It starts on the upper note; ornaments modern at the top starts it on the main note.", example: "key G major\nmelody: B4/2!tr A4/4 G4/4" },
      { topic: "mordent", name: "Mordent and prall", text: "!mordent dips to the note below and back; !prall goes to the note above and back. The neighbour comes from the key.", example: "key G major\nmelody: G4/2!mordent B4/2!prall" },
      { topic: "turn", name: "Turn", text: "!turn plays the note above, the note, the note below, and the note.", example: "melody: C5/2!turn G4/2" },
      { topic: "fingering", name: "Fingering", text: "^3 after a note prints a finger number: above the right hand, below the left. In a chord each note has its own, and ^4-5 changes finger. The sound stays the same.", example: "part pno piano\npno.rh: C5/4^1 D^2 E^3 F^1\npno.lh: [C3^5 G^1]/1" },
    ],
  },
  {
    version: "0.7",
    summary: "Grace notes: small notes that decorate a melody.",
    items: [
      { topic: "acciaccatura", name: "Acciaccatura", text: "acciaccatura { D4 } before a note adds a small, slashed grace note, played as quickly as possible. Put several in the braces for a group. They add nothing to the bar.", example: "melody: C4/4 acciaccatura { D4 } C4/4 acciaccatura { F4 E4 } D4/2" },
      { topic: "appoggiatura", name: "Appoggiatura", text: "appoggiatura { D5 } is a small note without a slash that takes half of the note after it (two thirds if that note is dotted). Give it a length, appoggiatura { F5/16 }, to copy an edition exactly.", example: "time 6/8\npart vn violin\nkey Bb major {\n  block 1 {\n    vn: appoggiatura { F5/16 } E5/8. D/16 C/8 G4 B A\n  }\n}" },
      { topic: "ornaments", name: "Grace timing", text: "Short grace notes are played on the beat. Write ornaments modern at the top to play them just before the beat instead.", example: "ornaments modern\nmelody: C4/4 acciaccatura { D4 } C4/4 E4/2" },
    ],
  },
  {
    version: "0.6",
    summary: "Named chords, and names for your own chords.",
    items: [
      { topic: "named-chord", name: "Chords by name", text: "Write a root, then a quality, inside brackets: [C4 maj7] is C E G B. Add alterations ([G3 7 b9]) or a bass note ([C4 maj7 bass E]). A chord name is absolute: the key never changes it.", example: "melody: [D4 m7]/2 [G3 7]/2 | [C4 maj7]/1" },
      { topic: "let", name: "Name a chord", text: "let dom = [D4 F A C5] gives a chord a name; write dom/2. to use it. A name written inside a key belongs to that key.", example: "let tri = [C4 E4 G4]\nmelody: tri/2 tri/2" },
      { topic: "chord-symbols", name: "Print the names", text: "chord-symbols on prints every named chord's name above the staff; !sym and !nosym choose one. Sound is the same.", example: "chord-symbols on\nmelody: [C4 maj7]/2 [A3 m7]/2" },
    ],
  },
  {
    version: "0.5",
    summary: "The piano, and chords: notes struck together.",
    items: [
      { topic: "piano", name: "Piano", text: "part pno piano gives two staves, pno.rh for the right hand and pno.lh for the left, drawn as one grand staff and played as one instrument. A hand you leave out of a block rests, with a hint.", example: "part pno piano\npno.rh: C5/2 E5\npno.lh: C3/1" },
      { topic: "chord", name: "Chords", text: "Notes in square brackets sound together, with one length written after the bracket. A pitch without an octave takes the octave of the pitch before it, in the chord or outside it: the running octave.", example: "melody: [C4 E4 G4]/2 [D4 F4 A4]/2" },
      { topic: "chord-q", name: "q repeats the chord", text: "q plays the last chord of the line again. Write a length after it (q/4) or let the running length carry.", example: "melody: [C4 E4 G4]/4 q q q" },
      { topic: "chord-tie", name: "Ties with chords", text: "~ after a pitch inside the chord ties that pitch to the same pitch of the next chord (or note); ~ after the chord's length ties every pitch. A note can be tied to a chord that has its pitch.", example: "melody: [C4~ E4]/2 [C4 F4]/2" },
      { topic: "sound", name: "Sound", text: "Play now sounds like the instrument: piano, violin, flute or cello. The first Play downloads the sounds once (32 MB). On the command line, zy play does the same.", example: "part vn violin\npart vc cello\nblock 1 {\n  vn: G4/4 A B C5\n  vc: C3/2 G2\n}" },
    ],
  },
  {
    version: "0.4",
    summary: "Ties: one sound held across notes and barlines.",
    items: [
      { topic: "tie", name: "Tie", text: "~ right after a note ties it to the next note of the same pitch: one sound, drawn as two notes joined by a curve. Chains work: C4/4~ C/4~ C/2.", example: "melody: C4/2~ C/2" },
      { topic: "tie-barline", name: "A tie across a barline", text: "The next note may start the next bar. The first note keeps sounding.", example: "time 3/4\nmelody: C4/4 D/2~ | D/4 E F" },
      { topic: "tie-sign", name: "A sign through a tie", text: "A tie carries its sharp or flat into the next bar, so the tied note prints no sign. The next plain note of that letter gets a reminder.", example: "melody: F#4/1~ | F/1" },
      { topic: "tie-auto", name: "A note that runs past the barline", text: "If the last note of a bar is too long, zhiyin splits it at the barline and ties it, and a hint shows how to write the tie yourself.", example: "time 3/4\nmelody: C4/4 D/2. | E/2" },
    ],
  },
  {
    version: "0.3",
    summary: "Rests: silence you write, and silence the compiler fills in.",
    items: [
      { topic: "rest", name: "Rests", text: "r is a rest. It takes the running length, or write one: r/4 or r/8. A rest never changes the octave, so the next note carries on from the last one.", example: "melody: C4/4 r D E" },
      { topic: "bar-rest", name: "Whole-bar rest", text: "R is a whole bar of silence in any time signature. It stands alone in its bar and takes no length.", example: "time 3/4\nmelody: C4/4 D E | R | F/2." },
      { topic: "left-out", name: "A staff left out", text: "If a block has no line for a staff, that staff rests for the block and a hint tells you. Write the staff with R to rest on purpose.", example: "part vn violin\npart vc cello\nblock 1 {\n  vn: C4/1\n}" },
    ],
  },
  {
    version: "0.2",
    summary: "Key signatures, and the reminder signs that go with them.",
    items: [
      { topic: "key", name: "key", text: "The key of the whole piece, major or minor. Plain letters take its sharps and flats: in D major an F is F-sharp. A sign you write still lasts to the barline.", example: "key D major\nmelody: D4/4 E F G | A/1" },
      { topic: "key-scope", name: "Key scopes", text: "Put blocks in braces after a key to change the key for just those blocks; the earlier key comes back after the closing brace. Scopes do not nest.", example: "part vn violin\nblock 1 {\n  vn: C4/1\n}\nkey G major {\n  block 2 {\n    vn: F4/1\n  }\n}" },
      { topic: "courtesy", name: "Reminder signs", text: "A sign in parentheses reminds the player of a note's pitch: in the bar after a note was altered, and on the same letter in another octave. You never write one; zhiyin adds it.", example: "melody: F#4/1 | F/1" },
    ],
  },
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
      { topic: "part", name: "part", text: "A name and an instrument: violin, flute, cello or piano. Without a part line, the piece has one staff, melody.", example: "part vc cello\nvc: C3/2 G" },
      { topic: "blocks", name: "Blocks", text: "Bars written together for every part, with an optional bar range. A part left out of a block rests for it, with a hint.", example: "part vn violin\npart vc cello\nblock 1..2 {\n  vn: G4/2 A | B/1\n  vc: G2/1 | D3/1\n}" },
      { topic: "comments", name: "Comments", text: "// starts a comment that runs to the end of the line.", example: "// the first phrase\nmelody: C4/4 D E F" },
    ],
  },
];
