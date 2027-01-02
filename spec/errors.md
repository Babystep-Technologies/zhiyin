# Errors and hints

Every message the compiler can give has a code. This page lists all of them, each with a small text that causes it, what the compiler then says, and its advice where it has some. A code can have several messages, for different ways to make the same mistake; the page shows one.

The first line of a message has the code, the line and the column, and what is wrong. The line that starts with `help:` is the advice. `zy` prints both, and the playground shows both. An **error** stops the compiler: there is no score and no sound until it is corrected. A **hint** does not: the piece compiles, and the hint says what zhiyin did that you may not expect.

A test compiles every example here. It fails if the compiler says anything else, or if a code is missing from this page.

## Letters and words

### E0101

A note, or the bass of a named chord, is written with a small letter.

```zy
melody: bb4/4 C5 D E
```

```text
E0101: Error 1:9 notes use capital letters
help: write Bb4 (B-flat)
```

### E0102

A letter that is not a note, such as `H`, the German name of B.

```zy
melody: H4/1
```

```text
E0102: Error 1:9 `H` is not a note letter
help: in German notation H means B; zhiyin uses A to G
```

### E0103

The number after `/` is not a length, or the length has more than two dots.

```zy
melody: C4/3
```

```text
E0103: Error 1:11 `/3` is not a note length
help: lengths are 1, 2, 4, 8, 16, 32 or 64; three in the time of two is `triplet { C5/8 D E }`
```

### E0104

A word starts like a note but cannot be read as one.

```zy
melody: C4x/4
```

```text
E0104: Error 1:9 `C4x/4` is not a note
help: a note is a letter, then an accidental, an octave and a length, such as Bb4/8
```

### E0105

A character or a word that means nothing in zhiyin, or words in curly quotes: a text stands in straight ones, `"dolce"`.

```zy
melody: C4/1 %
```

```text
E0105: Error 1:14 `%` is not a note, a name or a number
help: remove it, or check it for a typo
```

### E0106

A text in quotes holds a character that cannot be printed. (`␇` in the example stands for one, U+0007.)

```zy
title "Minuet␇"
melody: C4/1
```

```text
E0106: Error 1:14 a string can't contain the control character U+0007
help: remove it
```

### E0107

A rest is written with an octave.

```zy
melody: r4
```

```text
E0107: Error 1:9 a rest has no octave
help: write `r/4`, or just `r` once a length is set
```

### E0108

`R`, a rest of a whole bar, is written with a length.

```zy
melody: R/1
```

```text
E0108: Error 1:9 `R` rests a whole bar and takes no length
help: write `R`, or `r/1` for a rest of one whole note
```

### E0109

A `~` is in a place where it cannot tie: after a space, doubled, before the end of its note, or on a rest.

```zy
melody: R~
```

```text
E0109: Error 1:10 a rest cannot be tied
help: remove the `~`
```

### E0110

A chord is opened with `[` and never closed.

```zy
melody: [C4 E4 G4
```

```text
E0110: Error 1:9 the chord opened here is not closed
help: write `]` after the last pitch, such as `G4]`
```

### E0111

A note inside a chord has a length of its own.

```zy
melody: [C4/4 E4]/4 D E F
```

```text
E0111: Error 1:10 `C4/4` has a length, but a chord has one length, after the `]`
help: write the length once, after the `]`, such as `[C4 E4]/4`
```

### E0112

A chord has nothing between its brackets.

```zy
melody: []/1
```

```text
E0112: Error 1:9 a chord needs at least one note
help: write the notes between the brackets, such as `[C4 E4 G4]`
```

### E0113

A word in a named chord is not a quality or an alteration zhiyin knows.

```zy
melody: [C4 7b9]/1
```

```text
E0113: Error 1:13 `7b9` is not a chord quality
help: write the alteration as its own word: `7 b9`
```

### E0114

A chord has a name and also lists notes.

```zy
melody: [C4 maj7 D5]/1
```

```text
E0114: Error 1:18 a named chord cannot also list notes
help: write every note, such as `[C4 E4 G4 B4 D5]`, or name them all, such as `[C4 maj9]`
```

### E0115

The bass of a named chord is missing, is not one of its notes, or has an octave, a length or a tie.

```zy
melody: [C4 maj bass D]/1
```

```text
E0115: Error 1:22 `D` is not a note of this chord
help: the bass is one of the chord's notes: C, E or G
```

### E0116

`!sym` or `!nosym` is not right after a named chord and its length, or is there twice.

```zy
melody: [C4 E4 G4]/1 !nosym
```

```text
E0116: Error 1:22 `!nosym` marks a named chord, and nothing before it is one
help: write the chord with a name, such as `[C4 maj]/1 !nosym`, or remove the mark
```

### E0117

`chord-symbols` has a value other than `on` or `off`.

```zy
chord-symbols maybe
melody: C4/1
```

```text
E0117: Error 1:15 `chord-symbols` is `on` or `off`
help: write `chord-symbols on`
```

### E0118

A `let` is in the wrong place, is not a chord in brackets, or takes a name that is reserved.

```zy
let x = C4
melody: C4/1
```

```text
E0118: Error 1:9 a `let` names one chord, written in brackets
help: write `let x = [C4 E4 G4]`
```

### E0119

`ornaments` has a value other than `baroque` or `modern`, or `style` another than `romantic`, or more than one.

```zy
ornaments classical
melody: C4/1
```

```text
E0119: Error 1:11 `classical` is not an ornaments style
help: `ornaments baroque` or `ornaments modern`
```

For `style` it says `` `classical` is not a style ``, with the help "the one style so far is `style romantic`", and for a second word "`style` takes one word".

### E0120

A mark has a space before it, or a word after `!` is not a mark.

```zy
melody: C4/1 '
```

```text
E0120: Error 1:14 `'` goes right after its note, with no space
help: `C4/1'`
```

### E0121

`final-rit` has no value, or one other than `on` or `off`.

```zy
final-rit
melody: C4/1
```

```text
E0121: Error 1:1 `final-rit` is `on` or `off`
help: `final-rit on` slows down at the end of the piece
```

## How things are written

### E0201

A header line, such as `tempo`, comes after the music.

```zy
melody: C4/1
tempo 90
```

```text
E0201: Error 2:1 header lines come before the music
help: move this line above the first staff line
```

### E0202

A header line is not complete, or is written wrongly.

```zy
part vc
vc: C3/1
```

```text
E0202: Error 1:1 `part` needs a name and an instrument
help: such as `part vc cello`
```

### E0203

A header line is there twice.

```zy
tempo 90
tempo 100
melody: C4/1
```

```text
E0203: Error 2:1 the tempo is already set
help: to change it later, write it in a bar: `tempo 100 C4/4`
```

### E0204

The time signature is not one zhiyin can count.

```zy
time 3/5
melody: C4/1
```

```text
E0204: Error 1:6 `3/5` is not a time signature
help: write 1 to 64 beats of 1, 2, 4, 8, 16, 32 or 64
```

### E0205

The tempo is too slow or too fast.

```zy
tempo 3
melody: C4/1
```

```text
E0205: Error 1:7 tempo 3 is out of range
help: write 4 to 999 quarter notes per minute
```

### E0206

A word in the music is not a note, and no `let` defines it.

```zy
melody: dom/2
```

```text
E0206: Error 1:9 `dom` is not a note or a name made with `let`
help: write a note, such as `D4/2`, or define `dom` with `let` first
```

### E0207

A line starts with something that cannot start a line, or a `}` closes nothing.

```zy
C4/4 D E F
```

```text
E0207: Error 1:1 a line starts with a header item, `block` or a staff name
help: such as `melody: C4/4 D E F`
```

### E0209

A block is written wrongly: its bar numbers or its name, its braces, or a line inside it.

```zy
block 1 {
  C4/1
}
```

```text
E0209: Error 2:3 inside a block, each line is a staff line
help: such as `melody: C4/1`
```

### E0210

A key is written wrongly: it needs a tonic, a capital letter with at most one sign, and `major` or `minor`.

```zy
key G
melody: C4/1
```

```text
E0210: Error 1:1 `key` needs a tonic and a mode
help: such as `key G major` or `key E minor`
```

### E0211

A key scope is written wrongly: its braces, or something other than blocks and `let` lines inside it.

```zy
key G major {
  melody: C4/1
}
```

```text
E0211: Error 2:3 inside a key scope, write blocks
help: put the line in a block, such as `block 1 {`
```

### E0212

Grace notes are written wrongly: the word, or its braces.

```zy
melody: grace C4/1
```

```text
E0212: Error 1:9 `grace` is not a word of zhiyin
help: write `acciaccatura { … }` for a short grace note or `appoggiatura { … }` for a long one
```

### E0213

The braces of grace notes are empty, or hold something other than notes.

```zy
melody: acciaccatura { } C4/1
```

```text
E0213: Error 1:9 `acciaccatura { }` needs at least one note
```

### E0214

A grace note has a length it cannot have.

```zy
melody: acciaccatura { D4/4 } C4/1
```

```text
E0214: Error 1:26 `/4` is not a grace note length
help: use `/8`, `/16` or `/32`
```

### E0215

Too many grace notes: an appoggiatura has one, an acciaccatura at most eight.

```zy
melody: appoggiatura { D4 E4 } C4/1
```

```text
E0215: Error 1:27 an appoggiatura is one note
```

### E0216

A mark is on something that cannot have it, is in the wrong place on its note, or clashes with another mark there.

```zy
melody: r/1!tr
```

```text
E0216: Error 1:12 a rest cannot have an ornament
```

### E0217

A finger is not `^1` to `^5`, or is in a place that takes none.

```zy
melody: C4/1^6
```

```text
E0217: Error 1:13 `^6` is not a finger
help: the piano uses `^1` (thumb) to `^5`
```

### E0218

A slur is not closed, not opened, inside another slur, on a single note, or starts or ends where it cannot.

```zy
melody: (C4/1)
```

```text
E0218: Error 1:9 a slur needs two notes or more
```

### E0219

A dynamic, or `a-tempo`, is in a place where it cannot be.

```zy
melody: C4/1 p
```

```text
E0219: Error 1:14 `p` has no note after it in this bar
help: a dynamic goes before the note it starts on: `p C4/1`
```

### E0220

`cresc`, `dim`, `rit` or `accel` is written wrongly: its braces, or where they stand.

```zy
melody: rit C5/1
```

```text
E0220: Error 1:9 `rit` needs braces around its notes
help: such as `rit { C5/4 D E F }`
```

### E0221

A `tempo` inside a bar is written wrongly, or is in a place where it cannot be.

```zy
melody: C4/2 tempo D4/2
```

```text
E0221: Error 1:14 `tempo` needs a number
help: such as `tempo 60` or `tempo 4=60`
```

### E0222

A `triplet { }` or a `tuplet 5:4 { }` is written wrongly, or is in a place where it cannot be.

```zy
melody: triplet C5/8 D E F/4 G/2
```

```text
E0222: Error 1:9 `triplet` needs braces around its notes
help: such as `triplet { C5/8 D E }`
```

### E0223

A `run 3/8 { }` is written wrongly, or its notes cannot be printed: they share the length of the run, so they have none of their own.

```zy
melody: run 1/2 { C5/8 D E } C/2
```

```text
E0223: Error 1:19 a note in a run has no length of its own
help: `run 1/2` is the length of all its notes together
```

### E0224

`ped` or `*`, the pedal, is written wrongly or stands in the wrong place.

```zy
part pno piano
pno.rh: r/1
pno.lh: ped C3/4 E G* C4
```

```text
E0224: Error 3:20 `*` is a word of its own
help: write a space on each side of it, such as `ped C3/4 E G *`
```

### E0225

`small { }`, notes printed at the size of grace notes, is written wrongly or stands in the wrong place.

```zy
melody: C5/2 small D/8 E F G
```

```text
E0225: Error 1:14 `small` needs braces around its notes
help: such as `small { C5/8 D E F }`
```

### E0226

`8va { }` or `8vb { }`, notes printed an octave away, is written wrongly or stands in the wrong place.

```zy
melody: C6/2 8va { D7 E7
```

```text
E0226: Error 1:18 this `{` is not closed on its line
```

### E0227

A clef is written wrongly or stands in the wrong place.

```zy
melody: clef tenor C4/1
```

```text
E0227: Error 1:9 `tenor` is not a clef of zhiyin
help: write `clef treble` or `clef bass`
```

### E0228

`trill-end { }`, the small notes that end a trill, is written wrongly or has no trill before it.

```zy
melody: F5/2 trill-end { E5 F } G/2
```

```text
E0228: Error 1:14 there is no trill before this `trill-end`
help: such as `F5/2!tr trill-end { E5 F }`
```

### E0229

The brackets after an ornament, which name the notes it goes to, are written wrongly or name a note that is not next to it.

```zy
melody: C5/2!prall[Eb] D/2
```

```text
E0229: Error 1:20 the note above C5 is a D, not `Eb`
help: such as `!prall[D]`
```

### E0230

Words for the player, such as *dolce*, are written wrongly, or are in a place where they cannot be.

```zy
melody: C5/2 dolce D/2
```

```text
E0230: Error 1:14 words for the player go in quotes
help: such as `"dolce" C5/1`
```

## Names and structure

### E0301

The first note or rest of a staff line has nothing to carry on from, so it needs its octave and its length.

```zy
melody: C4 D E F
```

```text
E0301: Error 1:9 the first note of a staff line needs a length
help: write the length after the octave, such as `C4/4`
```

### E0303

The bars do not match: the lines have different numbers of bars, or the bar numbers of the block are wrong. Or one line has a repeat sign inside a bar and another has that bar in one piece.

```zy
block 1..3 {
  melody: C4/1
}
```

```text
E0303: Error 1:7 block 1..3 has 3 bars; melody has 1
help: write `block 1` to match melody, or give melody 3 bars
```

### E0304

The blocks leave out a bar, or go back over one.

```zy
block 2 {
  melody: C4/1
}
```

```text
E0304: Error 1:7 this block starts at bar 2; the piece starts at bar 1
help: start this block at bar 1
```

### E0305

A part has an instrument zhiyin does not know.

```zy
part vc tuba
vc: C3/1
```

```text
E0305: Error 1:9 `tuba` is not an instrument zhiyin knows
help: use violin, flute, cello, guitar or piano
```

### E0306

Two parts have the same name.

```zy
part vc cello
part vc cello
vc: C3/1
```

```text
E0306: Error 2:6 part `vc` is already declared
help: give the part another name
```

### E0307

A line names a staff that no `part` line declares.

```zy
cello: C3/4 D E F
```

```text
E0307: Error 1:1 there is no staff `cello`
help: with no `part` line, the piece has one staff, `melody`
```

### E0308

A line names a hand of an instrument that has one staff, or a voice with one number too many (`melody.1.2`).

```zy
part vc cello
vc.lh: C3/1
```

```text
E0308: Error 2:1 cello has one staff, so there is no `vc.lh`
help: write `vc:`
```

### E0309

A block has no staff line in it.

```zy
block 1 {
}
```

```text
E0309: Error 1:1 block 1 has no lines
help: give the block a line, such as `melody: R`
```

### E0310

A staff has two lines in one block.

```zy
melody: C4/1
melody: D4/1
```

```text
E0310: Error 2:1 melody already has a line in this block
help: write the staff once and put all its bars on one line, separated by `|`
```

### E0311

A piece mixes blocks with staff lines outside them.

```zy
melody: C4/1
block 2 {
  melody: D4/1
}
```

```text
E0311: Error 2:1 a piece uses blocks or top-level staff lines, not both
help: put the first staff line in a block too
```

### E0312

A key scope is inside another.

```zy
key G major {
  key D major {
    block 1 {
      melody: C4/1
    }
  }
}
```

```text
E0312: Error 2:3 key scopes do not nest
help: close the outer scope first
```

### E0313

A tie has no note after it to join.

```zy
melody: C4/2~ r/2
```

```text
E0313: Error 1:13 the tie after `C4/2` has no note to join
help: remove the `~`, or write the note it joins
```

### E0314

A line of the piano does not say which hand it is for.

```zy
part pno piano
pno: C4/1
```

```text
E0314: Error 2:1 `pno` is a piano with two staves, so its line names one of them
help: write `pno.rh:` for the right hand or `pno.lh:` for the left
```

### E0315

A line names a staff that its instrument does not have.

```zy
part pno piano
pno.rh: C4/1
pno.ll: C3/1
```

```text
E0315: Error 3:1 `pno.ll` is not a staff of the piano
help: use `pno.rh` or `pno.lh`
```

### E0316

Two `let` lines define the same name.

```zy
let tri = [C4 E4 G4]
let tri = [D4 F4 A4]
melody: tri/1
```

```text
E0316: Error 2:5 `tri` is already defined
help: choose another name; line 1 defines `tri`
```

### E0317

`q` has no chord before it on its line.

```zy
melody: q/1
```

```text
E0317: Error 1:9 `q` repeats the chord before it, and there is none
help: write the chord first, such as `[C4 E4 G4]/1`
```

### E0319

A name is used outside the key scope that defines it.

```zy
key G major {
  let dom = [D4 F A C5]
  block 1 {
    melody: dom/1
  }
}
key C major {
  block 2 {
    melody: dom/1
  }
}
```

```text
E0319: Error 9:13 `dom` is defined in `key G major`, not here
help: define it inside `key C major`, or outside any key with every accidental written
```

### E0320

Grace notes have no note after them in their bar.

```zy
melody: acciaccatura { D4 } r/1
```

```text
E0320: Error 1:9 grace notes need a note after them in the bar
help: a rest cannot have grace notes
```

### E0321

A tie passes over grace notes.

```zy
melody: C4/2~ acciaccatura { D4 } C4/2
```

```text
E0321: Error 1:13 a tie cannot pass over grace notes
help: put the grace notes before the first note of the tie, or remove the `~`
```

### E0322

The note after an appoggiatura is too short to give it time.

```zy
time 1/64
melody: appoggiatura { D5 } C5/64
```

```text
E0322: Error 2:9 a 64th note is too short to lean on
```

### E0323

A part has the name of a dynamic, or `a-tempo`.

```zy
part mf flute
mf: C4/1
```

```text
E0323: Error 1:6 `mf` is a dynamic, so it cannot name a part
help: choose another name, such as `fl`
```

### E0324

A mark that belongs to the start of a sound is on a note that a tie holds.

```zy
melody: C4/2~ C4/2!tr
```

```text
E0324: Error 1:19 this note is held by a tie, so it cannot start an ornament
help: write it on the first note of the tie
```

### E0325

A finger is written for an instrument other than the piano.

```zy
part vn violin
vn: C4/1^3
```

```text
E0325: Error 2:9 fingering for the violin comes in a later version
help: `^` works for the piano
```

### E0326

A mark that belongs to the end of a sound is on a note that is tied on.

```zy
melody: C4/2'~ C4/2
```

```text
E0326: Error 1:13 this note is tied on, so it cannot be staccato
help: write `'` on the last note of the tie
```

### E0327

Two staves change the tempo at the same time.

```zy
part pno piano
pno.rh: C5/2 tempo 60 D
pno.lh: C3/2 tempo 60 D
```

```text
E0327: Error 3:14 `pno.rh` already changes the tempo here
help: the tempo is for everyone, so write it once
```

### E0328

A staff has a numbered line for a voice without the other one, both ways of writing it in one block, or a third voice.

```zy
melody.1: G5/2 F
```

```text
E0328: Error 1:1 `melody.1` needs a line for the other voice, `melody.2`
help: write both, or `melody:` where there is one voice
```

### E0329

A hidden rest is on a line that has no other voice beside it.

```zy
melody: C5/4 _ E/2
```

```text
E0329: Error 1:14 `_` is for a staff with two voices
help: write `r` for a rest the score draws
```

### E0330

Only a piano has the pedal that `ped` presses.

```zy
melody: ped C4/2 E *
```

```text
E0330: Error 1:9 `ped` is for a piano
help: declare one, `part pno piano`, and write its lines `pno.rh:` and `pno.lh:`
```

### E0331

A `*` has no pedal to lift, or both hands write the same sign at one moment.

```zy
part pno piano
pno.rh: r/1
pno.lh: C3/4 E * G C4
```

```text
E0331: Error 3:16 the pedal is up here, so `*` has nothing to lift
help: `ped` before an earlier note presses it
```

### E0332

An `8va` or `8vb` is on a staff with two voices.

```zy
melody.1: 8va { G6/1 }
melody.2: C5/1
```

```text
E0332: Error 1:11 `8va` is for a staff with one voice
help: write this block with one line, `melody:`, or leave it out
```

### E0333

A guitar's clef does not change.

```zy
part gt guitar
gt: clef bass C3/1
```

```text
E0333: Error 2:5 a guitar has one clef, so it cannot change
help: leave it out
```

## Bars

### E0401

A bar is too short. Where the first bar and the last are, and fill one bar together, the first is most likely an upbeat, and the help shows how to write one.

```zy
melody: C4/4 D E
```

```text
E0401: Error 1:9 bar 1 of melody lasts 3/4; 4/4 needs 1/4 more
help: add a quarter note of silence, such as `r/4`
```

### E0402

A bar is too long, and the note that crosses the barline cannot be split for you.

```zy
melody: C4/2. D/2
```

```text
E0402: Error 1:15 bar 1 of melody lasts 5/4; 4/4 is 1/4 shorter
help: shorten the bar by a quarter note, or end it earlier with `|`
```

### E0403

A bar has nothing in it. Two `:|` in a row have such a bar between them.

```zy
melody: C4/1 | | D4/1
```

```text
E0403: Error 1:16 bar 2 of melody is empty
help: write `R` for a bar of silence
```

### E0404

`R` shares its bar with something else.

```zy
melody: C4/4 R D E
```

```text
E0404: Error 1:14 `R` must be alone in its bar
help: give it a bar of its own with `|`, or write a rest of one length, such as `r/4`
```

### E0405

The notes of a tuplet do not add up: a triplet is three notes of one length, or as long as three.

```zy
melody: triplet { C5/8 D } E/4 F/2
```

```text
E0405: Error 1:26 this triplet needs an eighth note more
help: add a note, or a rest such as `r/8`
```

### E0406

Both voices of a staff have a hidden rest at the same moment, so nothing would be printed there.

```zy
melody.1: _/2 G5
melody.2: _/4 D5 E/2
```

```text
E0406: Error 2:11 both voices of `melody` have `_` here, so bar 1 has a hole in it
help: write a rest the score draws, such as `r/4`, in one of them
```

### E0407

In a free bar, a line that is shorter than the bar ends with a tie, which cannot reach the next bar.

```zy
block 1..2 free {
  melody.1: C5/4 D E F G | C5/1
  melody.2: G4/2~ | G4/4 A
}
```

```text
E0407: Error 3:17 `melody.2` ends before free bar 1 does, so this tie does not reach the barline
help: leave the `~` out: the note sounds until the barline anyway; or write it longer
```

### E0408

A repeat sign has no partner: a `|:` with no `:|` after it or with another `|:` before that, a second `:|` with no `|:` since the first, or a sign with no bar beside it. The first `:|` needs none: it goes back to the beginning.

```zy
melody: |: C5/1 | D
```

```text
E0408: Error 1:9 this repeated section is never closed
help: write `:|` after its last bar
```

### E0409

Two lines of a block write repeat signs or endings at different places. One line may write them for all.

```zy
part pno piano
pno.rh: C5/1 | D :| E
pno.lh: C3/1 :| D | E
```

```text
E0409: Error 3:14 pno.lh has `:|` after bar 1, but pno.rh does not
help: write the repeat signs on one line, or at the same places on both
```

### E0410

A hairpin, a slur, `rit`, `accel`, `small`, `8va` or `8vb` goes over a repeat sign or the place of a jump (`segno`, `coda`, `fine`, `to-coda`, `dc`, `ds` and the others), or into or out of an ending; or the pedal is still down where the endings start, or at the `to-coda`.

```zy
melody: |: C5/2 cresc { D :| E } F
```

```text
E0410: Error 1:17 this `cresc` goes over the repeat sign after bar 1
help: end it before the sign, and start another behind it
```

### E0411

An ending is not written as `ending 1 { … :| } ending 2 { … }`. It has a number, braces, and whole bars; the endings follow each other from 1, there are two or more, and each but the last closes with `:|`. The section has a bar before the first one, and no other repeat sign stands inside an ending.

```zy
melody: |: C5/1 | ending 1 { D/1 } ending 2 { E/1 }
```

```text
E0411: Error 1:19 `ending 1` does not go back
help: every ending but the last closes with `:|`, before its `}`
```

### E0412

An upbeat is not written as `block upbeat { … }`, the first block of the piece, with one bar that is shorter than the time signature. It has no number, and the bar behind it is bar 1.

```zy
time 3/4

block pickup {
  melody: G4/4
}
block 1 {
  melody: C5/2.
}
```

```text
E0412: Error 3:7 a pickup is called `upbeat` here
help: write `block upbeat {`; the bar behind it is bar 1
```

### E0413

Two bars that meet at a repeat sign do not fill the time signature together. A bar beside a repeat sign may be short, but only by as much as what is heard right behind it: an upbeat, or the other part of the bar.

```zy
time 3/4

block upbeat {
  melody: G4/4
}
block 1..2 {
  melody: C5/2. | E/2. :|
}
```

```text
E0413: Error 7:24 on the repeat, bar 2 and the upbeat make one bar, and it is a quarter note too long
help: shorten bar 2 by a quarter note
```

### E0414

A word that says where the music goes, such as `segno`, `fine` or `dc-al-fine`, is misspelled, stands at the wrong place, or does not fit the others. `segno` and `coda` go before the first note of a bar, the others before its barline. A piece goes back once, and what it needs for that is there: a `fine` for *al Fine*, a `to-coda` and a `coda` for *al Coda*, a `segno` for *D.S.*

```zy
melody: C5/1 | D | E dc-al-fine
```

```text
E0414: Error 1:22 there is no `fine` for this `dc-al-fine`
help: write `fine` at the end of the bar where the piece ends
```

### E0415

The `form` line does not fit the blocks. It stands once, outside the blocks, and gives their names in the order they are played. Every block has a name then, and no two have the same. The upbeat is not in it, and `segno`, `fine` and the other words that say where the music goes do not go together with it.

```zy
block verse {
  melody: C5/1
}
block chorus {
  melody: G5/1
}
form verse chrous verse
```

```text
E0415: Error 7:12 there is no block called `chrous`
help: did you mean `chorus`?
```

## Pitches

### E0501

A note, or one that an ornament plays, is higher than the highest one MIDI has.

```zy
melody: A9/1
```

```text
E0501: Error 1:9 A9 is above the highest MIDI note, G9
help: write a lower octave, such as `A8`
```

### E0502

A key would need more than seven sharps or flats.

```zy
key G# major
melody: C4/1
```

```text
E0502: Error 1:5 G# major would need 8 sharps; a key signature has at most 7
help: Ab major sounds the same and needs 4 flats
```

### E0503

A tie joins two notes that are not the same. One before a `:|` also goes into the bar the music goes back to.

```zy
melody: C4/2~ D/2
```

```text
E0503: Error 1:15 `D4` is not the same pitch as the `C4` it is tied to
help: tie notes of one pitch, or remove the `~` to play two notes
```

### E0504

A chord has two notes on one line or space, one note twice, or two names for one key.

```zy
melody: [F#4 F=4]/1
```

```text
E0504: Error 1:14 `F=4` is on the same line or space as the `F#4` in this chord
help: a chord holds one note on each line or space; remove one
```

### E0505

A chord name or an ornament would play a note below the lowest one.

```zy
melody: C0/1!mordent
```

```text
E0505: Error 1:13 the lower note of `!mordent` is below C0, the lowest pitch
```

### E0506

An ornament would play a note that its chord already holds.

```zy
melody: [E4 F4]/1!mordent
```

```text
E0506: Error 1:18 `!mordent` needs E4, which the chord already holds
```

## Hints

### H0101

An ornament with a space before its brackets: they are then a chord of their own.

```zy
melody: C5/2!turn [Db B=]
```

```text
H0101: Hint 1:19 this is a chord, not the signs of the `!turn`
help: for the signs, take out the space: `!turn[Db B=]`
```

### H0203

A tempo has a word but no number, and plays at the usual speed for that word.

```zy
tempo "Andante"
melody: C5/1
```

```text
H0203: Hint 1:7 `Andante` has no number, so it plays at 92 quarter notes a minute
help: `tempo 4=92 "Andante"`
```

### H0301

The carried octave makes a large leap where a small step may be meant.

```zy
melody: B4/2 C
```

```text
H0301: Hint 1:14 the carried octave makes C4, a seventh below B4
help: write C5 for the step up
```

### H0302

A block has no line for one of the staves, which then rests.

```zy
part pno piano
block 1 {
  pno.lh: C3/1
}
```

```text
H0302: Hint 2:1 block 1 has no line for pno.rh, so pno.rh rests
help: write `pno.rh: R` to rest on purpose
```

### H0401

The last note of a bar runs past the barline, and is split and tied for you.

```zy
melody: C4/4. D/1 | E/2 F/8
```

```text
H0401: Hint 1:15 `D/1` runs past the end of bar 1, so it is split and tied into bar 2
help: write the tie yourself, such as `D/2~ D/8~ | D/4.`
```

### H0402

The `form` never plays a block, so it is not heard or printed.

```zy
block verse {
  melody: C5/1
}
block bridge {
  melody: D5/1
}
form verse verse
```

```text
H0402: Hint 4:7 the `form` never plays `bridge`
help: write `bridge` in the `form`, or take the block out
```

## Not from a text

### E0000

The compiler contradicts itself: the message starts with `internal error:`. No text should cause it, so there is no example. Please report it with the text that did.

### E0001

A Core IR document, given to the compiler in place of a text, is not a valid one. Only zhiyin's own tests do that.
