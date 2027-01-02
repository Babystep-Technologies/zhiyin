# zhiyin — Grammar and Core IR (Draft v0.1)

Nov 18, 2026 · @Marshall

## Purpose and scope

This draft defines zhiyin precisely enough to write the lexer, parser, checker and Core IR for versions **0.1 (playground), 0.2 (pitch), 0.3 (rests) and 0.4 (ties)**: notes, rests, bars, blocks, staves, parts, key-signature scopes and accidentals. Chords (0.5) and everything later are sketched only as extensions. It turns the decisions in the white paper and the implementation plan into rules; where they leave a gap, the gap is listed as an open question rather than filled silently.

**A note on the title.** Strictly, only source text has a grammar in the everyday sense. The Core IR is data, not text, so it is defined by an *abstract grammar*: a set of data types saying which shapes are valid. This document covers both, because they are designed together.

**The four layers of a language definition.** Each layer is a different kind of rule, checked by a different part of the compiler.

| Layer | Defines | Kind of rule (CS concept) | Implemented in |
| --- | --- | --- | --- |
| Lexical grammar | What the tokens are: a note, a name, a number, `{` | Regular: describable by patterns, no nesting | Lexer, crate `zy-syntax` |
| Syntactic grammar | How tokens nest: a block holds staff lines, a line holds bars | Context-free: rules may nest inside themselves | Parser, `zy-syntax` |
| Static semantics | Rules that depend on context: bars add up, names exist, `f` means F-sharp in G major | Context-sensitive checks over the tree | Resolver and checker, `zy-sema` |
| Abstract grammar (Core IR) | The fully resolved piece, with no shorthand left | Algebraic data types and invariants | `zy-ir` |

A fifth layer, the **dynamic semantics**, says what a valid piece *means*. For zhiyin it is the two readings, score and sound, given in the section of that name. The pipeline runs left to right: text, tokens, syntax tree, checked tree, Core IR, then MusicXML and MIDI.

&#91;embedded content: compiler pipeline · four layers, two readings\]

Everything before the Core IR is about text; everything after it is about music, and the two readings never look back at the source.

**The compiler's interface (decided November 29).** The whole pipeline is one function. The command line and the playground's WebAssembly build call the same function, so they cannot disagree:

```rust
pub struct Output {
    pub musicxml: Option<String>,        // None when errors prevent a score
    pub midi: Option<Vec<u8>>,           // a Standard MIDI File, or None
    pub diagnostics: Vec<Diagnostic>,    // errors, warnings and hints, as data
}

pub fn compile(source: &str) -> Output
```

In the browser, `compile` is exported to JavaScript and returns the same three fields. The playground shows the diagnostics and keeps the last good score on screen while the text is broken.

**The WebAssembly adapter (decided November 30, Q7).** The browser build is a thin adapter crate, `zy-wasm`, outside the core: the core never depends on WebAssembly, so the language can grow without touching it. The adapter exports three plain functions (allocate, compile, free) with a small hand-written JavaScript wrapper, `zhiyin.mjs`: `load(wasm)` returns an object whose `compile(source)` gives `{ musicxml, midi, diagnostics }`. `./verify` requires its outputs to be byte-identical to `zy build` for every fixture, which also keeps the core compilable to WebAssembly (no files, threads or clock inside `compile`). **Swap condition:** switch the hand-written glue to generated glue (`wasm-bindgen`, or the WebAssembly Component Model) when the JavaScript interface grows beyond the single `compile` function, for example incremental compiling, cursor-to-note lookups or streaming. Only `zy-wasm` and `zhiyin.mjs` change; the core, the playground's use of `load` and `compile`, and the verify layer stay as they are.

**Conventions.** Pitches use scientific pitch notation: C4 is middle C. Durations are exact fractions of a whole note. Every example is provisional syntax and will change before 1.0.

## Lexical grammar

The lexer turns characters into a flat list of tokens, and it decides one thing that everything else depends on: whether a word is a note or a name. It decides **by the first character**: a capital A to G starts a note, and a lowercase letter starts a name or keyword. Note letters are written in capitals, as musicians write them (`Bb`, `F#`, `C4`).

**CS concepts.** A token's shape is a *regular language*: it can be matched by a pattern with no nesting, which is why a lexer can be a simple loop. The lexer always takes the longest run of characters that can form a token (*maximal munch*), so `C4/4.` is one token, not four. Keywords are *contextual*: `key` is special only where a statement begins, so adding a keyword in a later version never breaks a name someone already uses.

**Notation.** The rules below are written in EBNF (Extended Backus–Naur Form): `=` defines, `|` means or, `[ x ]` means optional, `{ x }` means zero or more, quoted text is literal.

```ebnf
(* a note: capital letter, accidental, octave, length, in that order *)
NOTE       = LETTER [ ACCIDENTAL ] [ OCTAVE ] [ LENGTH ] { ORNAMENT | MARK | FINGERING } [ "~" ] ;   (* at most one ornament and one finger, in any order; a `~` directly after the note ties it to the next note (0.4) *)
LETTER     = "A" | "B" | "C" | "D" | "E" | "F" | "G" ;   (* capitals only *)
ACCIDENTAL = "##" | "#" | "bb" | "b" | "=" ;      (* double sharp, sharp, double flat, flat, natural *)
OCTAVE     = digit ;                              (* 0 to 9; C4 is middle C *)
LENGTH     = "/" BASE { "." } ;                    (* at most two dots *)
BASE       = "1" | "2" | "4" | "8" | "16" | "32" | "64" ;
ORNAMENT   = "!tr" [ "[" NOTE "]" ] | "!mordent" [ "[" NOTE "]" ] | "!prall" [ "[" NOTE "]" ] | "!turn" [ "[" NOTE NOTE "]" ] ;   (* 0.8, R23; touches what is before it. The brackets, 0.12, R44: they touch the name, and a NOTE in them is a letter and an accidental *)
DYNAMIC    = ( "ppp" | "pp" | "p" | "mp" | "mf" | "f" | "ff" | "fff" ) [ ":" ( "rh" | "lh" ) ] ;   (* 0.9, R26; a word of its own *)
HAIRPIN    = ( "cresc" | "dim" ) [ ":" ( "rh" | "lh" ) ] ;   (* 0.9, R27; hairpins do not nest *)
TUPLET     = "triplet" | "tuplet" INT ":" INT ;   (* 0.12, R35; they do not nest *)
RUN        = "run" INT "/" BASE ;   (* 0.12, R36; not inside a tuplet, nor a tuplet in it *)
SMALL      = "small" ;   (* 0.12, R40; it does not nest *)
OCTAVE_LINE = "8va" | "8vb" ;   (* 0.12, R41; they do not nest *)
CLEF       = "clef" ( "treble" | "bass" ) ;   (* 0.12, R42 *)
TRILL_END  = "trill-end" "{" NOTE { NOTE } "}" ;   (* one to four notes without lengths; 0.12, R43 *)
BEND       = "rit" | "accel" ;   (* 0.9, R30; they do not nest, but one may hold a hairpin or be in one *)
MARK       = "'" | "-" | "-'" | "!accent" | "!marcato" | "!staccatissimo" | "!sfz" | "!fermata" | "!arpeggio" ;   (* 0.9, R25, two of them from 0.13, and, for "!fermata", the only one a REST takes, R31; "!arpeggio" is for a chord, 0.14, R52; touches what is before it. A "-" is a mark only where no letter or digit follows *)
FINGERING  = "^" FINGER [ "-" FINGER ] [ ":" ( "above" | "below" ) ] ;   (* 0.8, R24; touches its note *)
FINGER     = "1" | "2" | "3" | "4" | "5" ;

(* everything else *)
NAME       = lower { lower | digit } { "-" ( lower | digit ) { lower | digit } } ;   (* always starts lowercase *)
INT        = digit { digit } ;
FRACTION   = INT "/" INT ;                         (* only outside a note, e.g. time 3/4 *)
STRING     = '"' { any character except '"' or newline } '"' ;
REPEAT     = "|:" | ":|" | ":|:" ;   (* 0.13, R46; stands where a barline does. The first ":" of a line belongs to the staff's name, as in "melody: |: C5/1 :|" *)
ENDING     = "ending" INT ;   (* 0.13, R47; `ending 1`. The word may still name a chord *)
PLACE      = "segno" | "coda" ;   (* 0.13, R49; before the first note of a bar. These words and those of JUMP may still name a chord *)
JUMP       = "fine" | "to-coda" | "dc" | "ds" | "dc-al-fine" | "dc-al-coda" | "ds-al-fine" | "ds-al-coda" ;   (* 0.13, R49; before a barline or a repeat sign *)
PUNCT      = "{" | "}" | "(" | ")" | ":" | "|" | ".." | "." ;   (* "(" and ")" are a slur: 0.9, R28 *)
NEWLINE    = line feed ;
COMMENT    = "//" { any character except newline } ;
```

**Classification rule.** A word that starts with a capital A to G is a note and must fit `NOTE` entirely. A word that starts with a lowercase letter is a name, or a keyword where a statement begins. Anything else is an error. Notes and names therefore never overlap: `b`, `eb` and `dim` are always names, and in `Bb` the small b can only be the flat sign.

| Word | Token | Why |
| --- | --- | --- |
| `F` | NOTE | Letter only; octave and length are carried (static semantics) |
| `Bb4/8` | NOTE | B-flat 4, eighth note: capital B is the note, small b the flat |
| `D5/4.` | NOTE | Dotted quarter; the dot belongs to the length |
| `F=` | NOTE | F-natural |
| `bass`, `b`, `eb` | NAME | Lowercase, so always a name; even `b` can name a staff |
| `block`, `dim`, `cresc` | NAME (keyword where a statement starts) | Lowercase |
| `a-tempo` | NAME | Hyphen between letters |
| `pno.rh` | NAME `.` NAME | The dot separates part and staff |
| `1..8` | INT `..` INT | A bar range |
| `bb4` where a note is expected | Error with a fix | "Notes use capital letters: write `Bb4`" |

**Contextual keywords in 0.1–0.2:** `title`, `time`, `tempo`, `part`, `key`, `major`, `minor`, `block`, and from 0.14 `form`.

**Trivia.** Spaces, newlines and comments are *trivia*: they do not change the music, but the lexer keeps them. The parser builds a *lossless syntax tree* (the `rowan` design): the original text can be printed back exactly from it. The formatter, click-to-source and editor features all depend on that. Inside blocks, newlines are also *significant*: a newline ends a staff line.

**Lexer errors** are reported with the exact span and keep going, so one typo does not hide the rest:

```
error: notes use capital letters
  --> minuet.zy:4:11
   |
 4 |   pno.rh: bb4/4 C5 D5
   |           ^^^ write Bb4 (B-flat)

error: `H` is not a note letter
   = help: in German notation H means B; zhiyin uses A to G

error: `/3` is not a note length
   = help: lengths are 1, 2, 4, 8, 16, 32 or 64; three in the time of two is `triplet { C5/8 D E }`
```

One decision here departs from earlier examples, which used `#` for comments: `#` is the sharp sign, so comments use `//` (open question 1).

## Syntactic grammar

The parser turns tokens into a tree. In 0.1–0.2 a piece is a header followed by blocks, optionally grouped into key-signature scopes, and every choice can be made by looking at one token.

```ebnf
piece       = { NL } { header_item NL { NL } } ( { top_item { NL } } | { staff_line } ) EOF ;   (* blocks, or top-level staff lines forming one implicit block *)

header_item = "title" STRING
            | "time"  FRACTION                 (* time 3/4 *)
            | TEMPO
            | "ornaments" ( "baroque" | "modern" )   (* 0.7; R21 *)
            | "style" "romantic"   (* 0.12; R45 *)
            | "part"  NAME NAME ;              (* part pno piano: a part name and an instrument *)

TEMPO       = "tempo" ( INT | BEAT "=" INT [ STRING ] | STRING ) ;   (* tempo 100, quarter notes per minute; from 0.9 also tempo 4.=60, tempo 4=112 "Allegretto" and tempo "Andante"; R29 *)
BEAT        = "2" | "2." | "4" | "4." | "8" | "8." ;                 (* no space around the "=" *)

top_item    = key_scope | block | form ;      (* one form at most; 0.14, R53 *)
key_scope   = "key" NOTE MODE "{" { NL } { block { NL } } "}" ;   (* the NOTE is a tonic: no octave or length *)
MODE        = "major" | "minor" ;

block       = "block" ( [ range | NAME ] [ "free" ] [ "print" STRING ] | "upbeat" ) "{" { NL } { staff_line } "}" ;   (* "free": 0.12, R39; "upbeat": 0.13, R48; a NAME such as verse: 0.14, R53; "print": R54 *)
form        = "form" form_item { form_item } ;    (* form verse chorus verse; 0.14, R53 *)
form_item   = ( NAME | "(" form_item { form_item } ")" ) [ TIMES ] ;   (* 0.14, R55 *)
TIMES       = "times" INT ;                        (* times 3; also behind a ":|" that closes no ending, with a "|:" after it if a section starts there *)
range       = INT [ ".." INT ] ;                  (* block 1..8, or block 9 *)
staff_line  = staff_ref ":" [ "|:" ] section { ( "|" | REPEAT | ":|" TIMES [ "|:" ] ) section } [ "|" | ":|" [ TIMES ] ] NL { NL } ;   (* the repeat signs: 0.13, R46 *)
section     = bar | ending ending { ending } ;   (* 0.13, R47; a "|" or "|:" stands behind the last ending when more follows *)
ending      = ENDING "{" bar { "|" bar } [ "|" | ":|" ] "}" ;   (* every one but the last closes with ":|" *)
staff_ref   = NAME [ "." NAME ] [ "." ( "1" | "2" ) ] ;   (* pno.rh, or vln for a one-staff part; pno.lh.1 and pno.lh.2 are its two voices (0.12, R37) *)
bar         = { ( HAIRPIN | BEND | TUPLET | RUN | SMALL | OCTAVE_LINE ) "{" bar { "|" bar } "}" | [ CLEF ] [ TEMPO | "a-tempo" ] [ DYNAMIC ] [ STRING ] ( [ grace ] ( NOTE | chord | NAME [ LENGTH ] { ORNAMENT | MARK } [ "~" ] ) [ TRILL_END ] | REST ) | "ped" | "*" | PLACE | JUMP } ;                   (* REST: r, r/4, or R (a whole bar, alone in its bar); from 0.12 also _ and _/4, which print nothing (R37); an empty bar is still a checker error (E0403). A "(" may stand before a NOTE, chord or NAME and a ")" after one: a slur may cross any of these, so it is not a rule of its own (0.9, R28). "ped" and "*" are the pedal; "ped" has a note, chord or rest after it in its bar (0.12, R38). A TRILL_END goes with a note, chord or name that has `!tr` or is tied to one (0.12, R43). CLEF, TEMPO, DYNAMIC and STRING, the words for the player (0.13, R50), may come in any order; TEMPO, CLEF and STRING may also stand before a REST (0.9, R29). A BEND may have a STRING before its "{" (0.13, R51). A PLACE is before the first note of its bar and a JUMP behind the last (0.13, R49) *)
chord       = "[" NOTE { NOTE } "]" [ LENGTH ] { ORNAMENT | MARK } [ "~" ] ;   (* [G3 B D4]/2. ; each NOTE has no length, no ORNAMENT and no MARK, but may have its own FINGERING (0.8); 0.5 *)
grace       = "acciaccatura" "{" NOTE { NOTE } "}"        (* one to eight notes, with no ORNAMENT; 0.7, R19 *)
            | "appoggiatura" "{" NOTE "}" ;               (* 0.7, R20; no NOTE in the braces has a "~" *)
```

In `bar`, `NAME` is `q` (R14) or a name from a `let` (R17). Named chords (R16), `let` and the marks `!sym` and `!nosym` (R18) are described by their rules only.

A complete 0.2 piece, the opening of the Minuet in G with a simplified left hand:

```
title "Minuet in G (opening)"
time 3/4
tempo 100
part pno piano

key G major {
  block 1..2 {
    pno.rh: D5/4 G4/8 A B C5 | D5/4 G4 G |
    pno.lh: G3/2.            | B3/2.     |
  }
}
```

**CS concept: LL(1) and recursive descent.** The grammar is *LL(1)*: reading left to right, the parser always knows which rule applies from the next token alone. `key` starts a key scope, `block` a block, a name a staff line, a note or `|` continues a bar. That allows a *recursive-descent parser*: one hand-written function per rule, each calling the others, with no parser generator. It is the simplest parser to write and gives the best error messages, which is why rust-analyzer and most modern compilers use one.

```rust
fn block(p: &mut Parser) {
    let m = p.start();               // open a BLOCK node in the tree
    p.expect(T![block]);
    range(p);
    p.expect(T!['{']);
    p.skip_newlines();
    while p.at(NAME) { staff_line(p); }
    p.expect(T!['}']);
    m.complete(p, BLOCK);            // close it
}
```

**CS concept: concrete and abstract syntax.** The parser builds a *concrete syntax tree* that holds every token, including trivia. A typed layer over it (`Block`, `StaffLine`, `Note`) gives the rest of the compiler an *abstract* view without the punctuation, while the full text stays available for the formatter and editor.

**CS concept: error recovery.** The playground compiles on every keystroke, so most of the text it sees is half-typed. The parser therefore never stops at the first error. It wraps the broken part in an `ERROR` node and resumes at the next *synchronising token*: a newline inside a block, or `}` at block level. The rest of the piece still produces a score. This is called *panic-mode recovery*.

**What the grammar deliberately does not check.** Whether bars add up, whether `pno.rh` exists, whether a block's range matches its bar count, and what `f` means. Those depend on context and belong to the static semantics, next.

## Static semantics

The resolver and checker walk the tree and enforce the rules that a context-free grammar cannot express. A piece that passes them is guaranteed to produce a valid Core IR; a piece that fails gets a precise error and no output for the affected staff.

**CS concept: attribute grammars.** Most rules here are values flowing through the tree. *Inherited attributes* flow down and left to right: the key in force, the carried octave and length, the accidentals already written in this bar. *Synthesized attributes* flow up: a bar's total length is computed from its notes and compared with the time signature. Thinking of each rule as "which way does the information flow" is how compilers keep context rules organised.

**CS concept: symbol tables and scope.** Part names are entered in a *symbol table* when declared, and every staff reference is looked up in it. A key scope is a *lexical scope*: its meaning comes from the braces that enclose the text, never from what ran before.

| # | Rule | Error when broken |
| --- | --- | --- |
| R1 | Each part is declared once, with a known instrument. With no `part` line at all, the piece has one default part, `melody`, with one treble staff, so a first piece can be one line: `melody: C4/4 D E F`. The instrument table is small: `piano` (from 0.5) has two staves, `rh` (treble clef) and `lh` (bass clef), written `pno.rh:` and `pno.lh:` for a part named `pno`; `violin`, `flute` and `cello` have one staff, and so does `guitar` (0.10), a nylon-string guitar. Its `E4` is the note you hear, as for every instrument; its clef, a treble clef with a small 8 below, prints it an octave higher, where guitarists read it | Unknown instrument; duplicate part |
| R2 | A staff reference names a declared staff: `pno.rh` for a piano, the bare part name for a one-staff part | Unknown staff, with the nearest correct name suggested |
| R3 | Header defaults: `time 4/4` and `tempo 120` when omitted | None; the defaults are shown as hints in the editor |
| R4 | Blocks cover bars 1, 2, 3… in order with no gap or overlap; a written range must match, and each staff line has as many bars as its block. An upbeat before them has no number, and a bar that a repeat sign cuts counts once (0.13, R48) | "Block 2 starts at bar 4; the previous block ended at bar 2" |
| R5 | Every staff of every part appears exactly once in every block | Duplicate staff line; a block with no line at all. A staff left out of a block (but not of every block) rests: one whole-bar rest per bar, with the hint H0302 (0.3) |
| R6 | Each bar's written lengths add up exactly to the time signature, but in a free bar (0.12, R39) | "Bar 2 of pno.rh lasts 5/8; 3/4 needs 1/8 more" |
| R7 | The first note of every staff line states its octave, and the first event states its length (a rest before the first note may give the length); later notes and rests may carry them | "The first note of a staff line needs an octave", "needs a length", or "an octave and a length"; "the first rest of a staff line needs a length" |
| R8 | Key scopes do not nest, and a key's tonic has no octave or length (`key G major`, `key F# minor`) | Nested key scope; `key G4 major` |
| R9 | Every pitch fits MIDI's range: at most G9 (key 127). MIDI's lowest key is C−1 (0), and the lowest pitch zhiyin can write, Cbb0, is key 10, so among written pitches only the top can be exceeded. A named chord's `bass` moves notes down, and one that would go below octave 0 is E0505 at the chord (0.7). Once transposing instruments or octave marks arrive, the check applies to the sounding pitch | "A9 is above the highest MIDI note, G9" (E0501) |
| R10 | A `~` is written directly after a note and ties it to the next note on the line, after any number of `\|`; the two must be the same pitch, a plain letter after a tie keeps the tied note's alteration (A4), a rest cannot be tied, and the next note may be the first one of the same staff, or of the same voice, in the next block (0.4; over blocks 0.14). With a `form` every place where two blocks meet is checked, so a block that ends with a `~` cannot be the last one | `C4/2 ~ C/2` (E0109); `C4/2~~` (E0109); `r~` (E0109); a `~` with no note after it (E0313); `C4/2~ D/2` (E0503) |
| R14 | `q` inside a bar repeats the last chord written on the same line: the same sounding pitches, with the length written after it (`q/4`) or carried (the running length). Signs follow the usual rules at the new position; one that a tie carries into the `q` does not last for later notes (A4). `q` with no chord before it on the line is an error (E0317); nothing carries across lines | `q` first on a line; `q` after only single notes |
| R13 | **The running octave.** A pitch written without an octave takes the octave of the pitch written before it on the line, in a chord as well as outside one: the last pitch written in a chord sets the running octave for what follows. The running octave (with its partner, the running length) is *carrying* (R7); it starts fresh on every line and a rest never changes it. A chord is `[` pitches `]` with an optional length touching the `]`: `[G3 B D4]/2.`; a pitch in a chord has no length of its own. The chord's pitches are stored low to high. The carried-octave hint (H0301) looks from the previous note, or chord's last pitch, to the chord's first pitch only | A length inside a chord (E0111, 0.5) |
| R15 | Ties with chords (0.5). `~` right after a pitch inside a chord ties that pitch; `~` after the chord's length (or after `q`) ties every pitch. A tie goes to the same pitch of the very next event, a chord or a note: a note may be tied to a chord that has its pitch, and a chord pitch to a note. Every tied pitch must be in the next event (E0503); a plain letter in the next event with a tied pitch's letter and octave keeps that pitch's alteration and prints no sign (A4); a tie with nothing to join (a rest, `R`, or the end of the line) is E0313 | `[C4~ E4]` then `[D4 E4]`; `[C4 E4]/2~ r/2` |
| R16 | Named chords (0.6). Inside brackets, a root with its octave, then a quality, then alterations, then optionally `bass` and a note: `[C4 maj7]`, `[G3 7 b9]`, `[C4 maj7 bass E]`. Nineteen qualities (`maj m dim aug sus2 sus4 6 m6 7 maj7 m7 m7b5 dim7 9 maj9 m9 11 13 add9`); alterations `b5 #5 b9 #9 #11 b13 no3 no5`, applied left to right (a degree is replaced if present, else added; `no3` and `no5` remove). Notes are spelled by interval, letter by letter, and a name is absolute: the key never changes it. `bass X` moves the chord note X and every note above it in the stack down one octave; the root as bass changes nothing. The root's octave carries as a note's (R13) and is the running octave afterwards; a chord name gives no leap hint. Errors: E0113 (a word that is not a quality or alteration; a long form such as `major7` is answered with `maj7`), E0114 (a note listed beside a name), E0115 (a bass that is not a chord note, or `bass` with no note) | `[C4 maj7]` is C4 E4 G4 B4; `[C4 maj7 D5]` is E0114 The bass is the lowest note of the chord (settled at Gate B): the bass note and the notes above it move down an octave, and a ninth, eleventh or thirteenth goes down until it is below the root (`[C4 9 bass D]` is D3 C4 E4 G4 B-flat4). The bass is a letter and its sign only; an octave, length or tie after it is E0115. The signs of a chord name's notes do not last to the barline: a plain `E4` after `[C4 m]` is E natural, and the score prints the natural. |
| R17 | `let` (0.6). `let NAME = [chord]` names one chord, listed or named, with no length or tie of its own: at the top of the file, or at the start of a key scope before its blocks, never in a block (E0118). The name is lowercase and is not a word of the language, `q`, `r`, `bass` or a part. In a bar, `NAME`, `NAME/2.` or `NAME~` plays the chord with that length (carried like a chord's); `q` repeats it. Plain letters in the brackets take the signature of the scope where the `let` is written (none at the top), so a name means what it meant where it was written; a name is visible only in its own scope (a name written at the top, everywhere). After a use, the running octave is the octave of the last pitch written in the definition (a named chord: its root). A name defined twice in a scope, or in a scope and at the top, is E0316; used outside its scope, E0319; a lowercase word that is not defined is E0206 as before | `let dom = [D4 F A C5]` in `key G major { }`, then `dom/2.` |
| R18 | Printing names (0.6). `chord-symbols on` (a header line; `off` is the default) prints the name of every chord written with a name, above its first beat; `!sym` after a chord (or a use of a `let` name) prints that one, `!nosym` hides it. The mark comes after the chord's length and its `~`, best with a space, `[C4 maj7]/2~ !sym`; the space may be left out (0.8), but `!sym~` is E0109 and `!sym/2` is E0116. A `q` prints nothing. The text is the root, the quality and the alterations as written (`G7b9`), and `/` and the bass if there is one (`Cmaj7/E`). Any other value is E0117; a mark that does not follow a named chord is E0116 | `chord-symbols on` |
| R19 | Acciaccaturas (0.7). In a bar, `acciaccatura { D4 }` or `acciaccatura { C5 B4 }` writes one to eight short grace notes before the note, chord, named chord, `q` or `let` name that follows in the same bar; `acciaccatura` is special only before `{`, so a `let` may still use the word as a name, and the braces close on the same line. The braces hold pitches only; each may have the length `/8`, `/16` or `/32`, else one grace is an eighth and a group sixteenths. Grace pitches carry the octave like notes (R13); lengths never carry into or out of the braces. A grace pitch is a written pitch for accidentals (A1 to A4). Grace notes add nothing to the bar's length. Sound, on the beat: each sounds 1/16 of a second at the tempo, one after another from the main note's start, never more than half of the main note's first written piece (rounded down to whole ticks); the main note sounds that much later and shorter. Score: a lone acciaccatura is slashed; a group is beamed with no slash, and a beam that neither neighbour shares is a short hook. Errors: E0212 (no braces, a `{` not closed on its line, `grace` when no `let` gives it, a spelling one or two letters away, capitals), E0213 (empty braces, or something that is not a pitch, or a tie, inside), E0214 (a length other than `/8`, `/16`, `/32`), E0215 (more than eight notes: a longer run is a small cadenza, for `run` in 0.12), E0320 (no note after it in its bar), E0321 (a tie over grace notes) | `C4/4 acciaccatura { D4 } C4/4` |
| R20 | Appoggiaturas (0.7). `appoggiatura { D5 }` writes one long grace note, in the same places and with the same rules for octaves, accidentals and the bar's length as R19. It may have any length shorter than the note it leans on, `appoggiatura { F5/16 } E5/8.`; without one it is half of that note's first written piece, or two thirds when that piece has exactly one dot (so before a quarter it is an eighth, before a dotted quarter a quarter). It is printed at that length, small and without a slash, and sounds that length on the beat, whatever the tempo; the main note, or the whole main chord, keeps the rest. Errors: those of R19, with E0214 for a length not shorter than the note, E0215 (more than one pitch), E0322 (no length written, before a note whose share would be shorter than a 64th) | `appoggiatura { D5 } C5/4` |
| R21 | `ornaments` (0.7). A header line, `ornaments baroque` (the default) or `ornaments modern`, says when acciaccaturas sound. `baroque`: on the beat, as R19. `modern`: just before it. The grace notes have the same lengths but end where their main note starts, and the event before them on the staff (a note, a chord or a rest) is that much shorter; together they never take more than half of what that event sounds. With no event before them, or one with so little time left that they would round to nothing, they are played on the beat. The score, and appoggiaturas (R20), are the same in both. From 0.8 it also chooses a trill's first note (R23). Any other value is E0119, a second `ornaments` line is E0203, and `ornaments` cannot name a chord (E0118) | `ornaments modern` |
| R22 | Reserved words (0.7). The dynamic words `ppp pp p mp mf f ff fff` name neither a chord (E0118) nor a part (E0323); in a bar they are dynamics (0.9, R26), and with a `!` they are E0120. `F` is still the note. `^` is for fingering (R24) and nothing else; an accent is `!accent` (R25) | `let f = [C4 E4]`; `part mf flute` |
| R23 | Ornaments (0.8). `!tr`, `!mordent`, `!prall` or `!turn` right after a note and its length, with no space, prints one sign above it and plays several notes in its place, on the beat. **Mordent and prall:** the note, its neighbour, the note; `!mordent` takes the note below, `!prall` the one above. The first two sound 1/16 of a second each at the tempo, together at most half of what the note sounds (rounded down to whole ticks), and the last keeps the rest. **Turn:** the note above, the note, the one below, the note; the first three 1/12 of a second each, or all four equal when the note is too short for that. **Trill:** the note and the one above in alternation, in equal notes that fill the note, no more than 12 a second, ending on the main note. With `ornaments baroque` it starts on the note above (an even number of notes, at least 4), with `ornaments modern` on the main note (an odd number, at least 3); the style changes no other ornament. Lengths are whole ticks, rounded down, the last note taking what is left. A chord, a named chord, `q` or a `let` name may have one too, for its highest note; the others are held. The marks go after the length and before the `~`; one ornament per note; never carried, and `q` repeats a chord without it. On a tied note it is written on the first note and worked out over the whole tied sound; a note held by a tie cannot start one. A trill on a tied note prints its sign and a wavy line to the last note of the tie (0.13), on the side of the sign; there is nothing to write, and a trill on one note has no line. Into endings the line goes to the end of the tie in the first of them. It is worked out after grace notes have taken their time. **Neighbours:** the next letter up or down at the pitch a plain letter would have if it were written there (A1 to A4: the key, then the signs in force in the bar), as a player reads it off the page, so the signs of a named chord count too, although they do not last for plain letters (R16): in `[C4 m]/2 D4/2!prall` the prall goes to E-flat; where that is not at least a semitone away, it is altered until it is one (`E#5!prall` in C major goes to F-sharp). `!sym` and `!nosym` may touch their chord as well. Errors: E0120 (a space before the mark, or a misspelling such as `!trill`), E0216 (on a rest, inside a chord, a second one, or before the length), E0109 (after the `~`), E0324 (on a note held by a tie), E0501 and E0505 (a neighbour above G9 or below C0), E0506 (a neighbour the chord already holds; for a trill, also one that a chord it is tied into holds, as in `[C4 G4~]/2!tr [G4 A4]/2`) | `G4/4!mordent` in G major is G4 F#4 G4 |
| R24 | Fingering (0.8). `^` and a finger, `^1` (the thumb) to `^5`, right after a note and its length, prints that number with the note; it comes before or after an ornament and before the `~`. `^4-5` changes finger while the note is held; with a trill, `!tr^2-3` names its two fingers. The number prints above the right hand and above a one-staff part, and below the left hand; `:above` or `:below` right after it chooses the side. A tied note is fingered on its first note, and the number prints there; a grace note may have one, `acciaccatura { D5^4 }`. A hyphen after a finger is always a finger change. Fingers are never carried, never required and never change the sound. They are for the piano, and for a piece with no `part` line, which plays as one. In a chord each note has its own, inside the brackets and before its `~`; any of them may be left out, and `q` repeats the chord without them. A named chord, a chord named with `let` (where it is defined and where it is used) and `q` take none. Errors: E0217 (not a finger, `^` alone, a change to the same finger, a second one, a wrong side, a space before it, before the length, on a rest, on a note held by a tie, after a chord's `]`, or on a named chord, a `let` name or `q`), E0109 (after the `~`), E0325 (another instrument; not scheduled yet) | `A5/2^3`, `G4/2^4-5`, `C5/1^3:below`, `[C4^1 E^3 G^5]/2` |
| R25 | Marks on one note (0.9). Right after a note and its length, with no space: `'` staccato (a dot), `-` tenuto (a line), `-'` portato (dot and line), `!accent`, `!sfz`; and from 0.13 `!marcato` (a wedge, a stronger accent) and `!staccatissimo` (a small stroke, a shorter staccato). A note may have several, in any order with an ornament and a finger, all before the `~`; at most one of staccato, staccatissimo, tenuto and portato, at most one of accent and marcato, and each once. A `-` right after a finger number is a finger change (R24), so write the finger last. They work on a chord (after the `]`), a named chord, `q` and a `let` name; never carried, and `q` repeats a chord without them. **Sound:** staccato sounds half of the note and portato three quarters, in whole ticks, rounded down; tenuto sounds in full and 8 louder, `!accent` 16 louder, `!sfz` 32 louder, in MIDI loudness, never above 127 (a plain note is 80). Staccatissimo sounds a quarter of the note, under a slur too. `!marcato` is 24 louder and sounds three quarters of the note, unless another mark says how long it is: a tenuto or a fermata holds it in full, a staccato or a staccatissimo makes it shorter still. As the last note of a voice in a free bar (R39) it stops there too, and does not ring on to the barline. What follows does not move. An ornament fills the shortened note, and all its notes have the note's loudness; grace notes stay plain. **Ties:** accent, `!sfz` and tenuto belong to the start of a sound and go on the first note of a tie; staccato, staccatissimo and portato belong to its end, go on the last, and shorten only that last written piece. A marcato goes on the first note, as an accent does, and shortens the last written piece. `-` on the first note and `'` or `-'` on the last of one tie is E0216 (Q11 of 0.9). A note cut at the barline (R11) prints its marks the same way. In the score no side is written: the engraver puts the signs at the note head; `sfz` is below the staff. In a piano (0.11) it is placed as a dynamic is (R26): in both hands at one moment it prints once, between the staves; the right hand's own prints above its staff, the left hand's own below. Where a dynamic is printed at the same place, on the same side, the two are written side by side, the dynamic first. Errors: E0120 (a space before the mark, a misspelling such as `!acent`, or a word for a sign such as `!staccato`), E0216 (on a rest, inside a chord, twice, or before the length), E0109 (after the `~`), E0213 (on a grace note), E0118 (in a `let`), E0324 and E0326 (on the wrong note of a tie) | `C5/4'`; `C5/4-!accent^3`; `C5/2!accent~ C5/8'` lasts 9/16 |
| R26 | Dynamics (0.9). `ppp pp p mp mf f ff fff`, a word of its own in the bar, before the note, chord, rest or grace notes it starts on. It lasts until the next one, through barlines, blocks and key changes. The MIDI loudness is 30, 40, 52, 66, 80, 96, 112, 127, to which the marks of R25 add; before the first dynamic a part plays at `mf`. **Whose it is (changed in 0.11):** the hand's that writes it. In a piano, `p` on the right hand's line leaves the left hand as it was; for both hands it is written in both lines. (`p:rh` on the right hand's line and `p:lh` on the left hand's, needed before 0.11, still work and mean the same as `p` there.) `rh` and `lh` are not reserved words. **Score:** below the staff. In a piano: the same dynamic in both hands at one moment prints once, between the staves; one hand's own prints above the right hand's staff or below the left hand's, and so do two different ones at one moment. Errors: E0219 (nothing after it in its bar, unless it is where a hairpin ends; a second one in the same place; inside a chord or grace braces, or between grace notes and their note; `:rh` or `:lh` on a part with one staff or on the other hand's line; a length or tie on it; before a note that a tie holds, which does not start there), E0120 (`!p`) | `p C5/4 D f E F`; `pno.rh: p:rh C5/1` |
| R27 | Hairpins (0.9). `cresc { … }` and `dim { … }` around the notes, barlines too, closed on the same line of text. Each note's loudness goes evenly with its place, rounded down, from the dynamic in force to the one that starts where the hairpin ends; that may stand right after the `}`, before a barline (`} pp \|`) or at the end of the line (`dim { C5/4 D E F } pp`), where no note need follow (Q14 of 0.9); at the end of the piece both are drawn inside the last bar. If there is none, or it goes the other way, the hairpin ends one word further (`f` after `mf`), stays there, and a written dynamic then starts suddenly. **Two dynamics after it (0.10):** with a barline or the end of the block between them, `cresc { … } ff \| p`, it arrives at the first and the second starts suddenly. The first must lie the way the hairpin goes. **Whose it is:** as R26: the hand's that writes it, and each hand follows its own, from its own dynamic. The same hairpin in both hands, with the same two ends, prints once. **Score:** placed like the dynamics; it ends before a barline it reaches, and with two dynamics after it, it and the first are drawn earlier by three quarters of the last note, at least an eighth and at most a dotted eighth, but always inside the hairpin. A tied note may stand at either end; notes held through it do not change. `cresc` and `dim` are special only here, so a chord may still have the name. Errors: E0220 (no braces, not closed on its line, empty, inside another, between grace notes and their note, or misspelled such as `decresc`), E0219 (a dynamic inside the braces; a wrong hand; the first of two dynamics the wrong way) | `p cresc { C5/4 D E F } \| f G5/1` is 52, 63, 74, 85, 96 |
| R28 | Slurs (0.9). `(` before the first note and `)` after the last, over barlines and blocks: it may close on a later line of the same staff. Two notes or more; it starts and ends on a note or chord, on tied notes the first of the tie and the last, and may hold rests, grace notes, dynamics and hairpins, which it may overlap in any way. One slur at a time on a staff. `)` comes after all the marks of its note. Beside a block with a name, where no slur goes on (R53), one may end on the last note of the block although that is tied into the next, `D5/2.~)`: it is drawn to where the tie ends (0.14). **Sound:** the notes inside last until the next, as they do without a slur; the last one ends early by a quarter of its last written length, at most 1/8 of a second (measured back from its end, over every change of tempo and hold on the way), unless it has a staccato, portato or tenuto, which then decides. In a slur of exactly two notes the second is 8 softer; tied notes count as one. A staccato under a slur sounds as portato. **Score:** no side is written; each hand of a piano numbers its own slurs. Errors: E0218, E0120 (a mark after the `)`), E0109 (a `~` after it) | `(E5/4 D)`: the D sounds 3/16, at 72; `(C5/2 D \| E5/1)` |
| R29 | Tempo (0.9). **In the header:** `tempo 112` counts quarter notes a minute and prints nothing. `tempo 4=112` prints the beat and the number, `tempo 4=112 "Allegretto"` the word too; the beat is `2`, `4` or `8`, dotted or not, so `tempo 4.=60` is 90 quarters. `tempo "Andante"` prints the word and plays at its usual number, which the hint H0203 says: Largo 50, Larghetto 63, Adagio 70, Andante 92, Moderato 108, Allegretto 116, Allegro 138, Vivace 160, Presto 184; the first word decides, in capitals or not, and an unknown one plays at 120. A word beside a plain number (`tempo 112 "Allegretto"`) is an error, because the beat would be unsaid. Every tempo is 4 to 999 quarters a minute. **Inside the piece:** the same words in a bar, before the note, rest or grace notes they start on; there `tempo 60` prints too. A new tempo is for everyone and is written once, on any staff; it lasts until the next one. It may stand before a note that a tie holds. At the very start of the piece it is the piece's own tempo, so it cannot stand beside a header `tempo`. **Sound:** grace notes played before the beat keep the tempo before it; those on the beat, and ornaments, take the new one. **Score:** above the top staff, whichever staff it is written on. Errors: E0202 and E0205 (the header line's shape and range), E0203 (a second header line), E0221 (in a bar: no number, a wrong shape, nothing after it in the bar, a second one in one place, inside a chord, after the grace notes, with `:rh`), E0205 (out of range), E0327 (two staves at one moment) | `tempo 4=112 "Allegretto"`; `C5/2 tempo 60 D` |
| R30 | *Rit.*, *accel.* and *a tempo* (0.9). `rit { … }` and `accel { … }` are written like a hairpin: around the notes, barlines too, closed on the same line of text. The tempo slows to two thirds of what it was, or rises to four thirds. A `tempo` that stands where the braces end is where it arrives instead, if it is slower for a `rit` and faster for an `accel`; else the usual end is reached and the new tempo starts suddenly. Then the piece stays at the tempo it arrived at. That `tempo`, or an `a-tempo`, may stand before the barline after the `}`, as a dynamic may after a hairpin: `rit { … } a-tempo \| C5/1`. `a-tempo`, before a note, goes back to the last tempo written with `tempo`, or to 120. They are for everyone, as in R29, and take no hand. They may hold a hairpin or be inside one, but not each other, and hold no `tempo` or `a-tempo`; one may start right on a new tempo (`tempo 60 rit { … }`), and may hold rests or start the piece. `a-tempo` may stand before a note that a tie holds, but not at the start of the piece. **Sound:** the curve that Friberg and Sundberg measured in final ritardandi, with q = 3 (section "sound reading"). Grace notes and ornaments take their speed from the tempo where they start, to a hundredth of a quarter a minute, as does the tempo it arrives at; never below 4 or above 999. **Score:** *rit.*, *accel.* and *a tempo* in italics above the top staff, with no dashed line. `rit`, `accel` are special only here, so a chord may have the name; `a-tempo` names neither a chord (E0118) nor a part (E0323). Errors: E0220 (as for a hairpin; a hand; one inside another; misspelled, such as `rit.` or `rall`), E0219 (`a-tempo` with nothing after it in its bar, inside the braces, inside a chord, after the grace notes, at the start, with a hand, or misspelled), E0221 (a `tempo` inside the braces), E0327 (two staves) | `C5/4 D E F \| rit { E5/4 D C5 B4 } \| a-tempo C5/1` lasts 6.368 seconds |
| R31 | Fermata (0.9). `!fermata` right after a note, chord, named chord, `q`, `let` name or rest (`r/2!fermata`, `R!fermata`), after its length, in any order with the other marks. On tied notes it goes on the last. **Sound:** the written note under it lasts twice as long, but at most 2 seconds longer. Everyone waits: the extra time falls after the last note that starts, on any staff, while the held note sounds, so a moving left hand plays on in time and then waits too. Fermatas that end together make one hold, as long as the longest. Grace notes, ornaments and the lift of a slur keep their usual speed: a trill goes on until the end of the hold, and a grace note before the held note is as quick as ever. The hold is a slower stretch of the tempo track, to a ten-thousandth, so places in ticks do not change. A MIDI file cannot say a quarter note longer than 16.78 seconds, so when the last note under the fermata is very short (about a 32nd or shorter) the wait is what that allows. **Score:** a `<fermata>`, whose side the engraver chooses, on each staff that writes one. Errors: E0326 (on a note that is tied on), E0216 (twice, inside a chord, or before the length), E0120 (a space before it, or misspelled) | `C5/2 D!fermata \| E5/1`: the D lasts 2 seconds |
| R32 | `final-rit` (0.10). A header line: with `final-rit on` the performance slows down at the end of the piece, the final ritard described below; `final-rit off` is the default, and the tempo stays the same to the end. The writer's own `rit`, `tempo` and fermatas are the same with both, and so are the other rules of the performance. Nothing is printed. Any other value is E0121, a second `final-rit` line is E0203, and `final-rit` cannot name a chord (E0118) | `final-rit on` |
| R33 | Beams (0.11). There is nothing to write. Notes shorter than a quarter, next to each other on one staff and in one bar, are joined when they start in the same beat; a rest, a quarter or a longer note ends the beam, and a note alone keeps its flag. Each written piece of a tied note counts, a chord counts as one, and grace notes neither break a beam nor join it. **The beat** is a quarter in `/1`, `/2` and `/4`. In `/8` and shorter units it is three units when the number above is a multiple of 3, else two, and an odd one over goes to the last beat: 5/8 is 2 + 3. **Eighths:** in 2/4, 4/4 and every `/2`, neighbouring beats join within each half note if nothing in them, notes or rests, is dotted or shorter than an eighth; in 3/4 they join across the whole bar, but only beats of two eighths, so that `C/4. D/8 E F` does not look like 6/8. **Lines:** a sixteenth has a second line, a 32nd a third, a 64th a fourth; where neither neighbour has it, it is a short hook, forward on the beam's first note and backward on any other. Only the score has beams: the Core IR and the sound do not change | `C4/8 D E F G F E D` in 4/4 has two beams of four |
| R34 | The final barline (0.11). There is nothing to write. The last bar of the piece ends with a thin and a thick line, on every part; every other barline is a plain one | the end of any piece |
| R35 | Tuplets (0.12). `triplet { … }` around the notes is three in the time of two, and `tuplet 5:4 { … }` five in the time of four: the numbers go from 2 to 64 and differ. The lengths inside are the printed ones, and carry in and out as usual. **Groups:** notes of one written length make as many groups as they fill, so `triplet { A3/16 C4 E A C5 E }` is two triplets; with other lengths the braces are one group, `triplet { G5/4 F/8 }`. A group lasts as long as three notes of one length (or as many as the first number says), or a multiple; else it is E0405. It stays inside one bar, and only groups of one written length may go on after a barline in the same braces. Rests, chords, ties, marks, ornaments, slurs, dynamics, hairpins, tempos and grace notes work inside, and a hairpin or slur may start there and end later; braces close in the order they opened. `R` and another tuplet cannot stand inside (E0222). **Score:** each group has a beam of its own, its number, the first of the two, and a bracket when no one beam joins all of its notes and rests. **Sound:** each length times the second number, divided by the first, exact; an appoggiatura shares the tuplet of its note. The words are special only before a `{` or a number, so a chord may still have one as its name | `triplet { C5/8 D }`; `tuplet 5 { … }` |
| R36 | Runs (0.12). `run 3/8 { … }`: 2 to 64 notes share the written length evenly, whatever their number. A chord counts as one; there are no rests, and no note has a length of its own (E0223). The running length waits outside: the next note takes the one from before the run, or needs its own (E0301). The octave goes in and out as usual. A run stays inside one bar, and what works inside a tuplet works here, but neither stands inside the other. **Score:** the notes have the plain length with which they would take at least the length of the run and less than twice it, so eleven in `3/4` are eighths. When they fit exactly, they print no number; else they are a tuplet with the number of the notes. Where the length of the run is not a whole number of those plain notes, dotted notes that fit exactly are printed instead: two in `3/8` are dotted eighths. If the length would have to be shorter than a 64th or longer than a whole note, it is E0223. **Sound:** each note lasts the length of the run divided by their number, exact | `run 1/2 { C5/8 D }` |
| R37 | Two voices on a staff (0.12). One line for each: `pno.lh.1:` is the upper voice and `pno.lh.2:` the lower; for a part with one staff, `melody.1:` and `melody.2:`. A block has the plain line or both numbered ones (E0328), each once (E0310); two voices at most. **Each line reads by itself:** its own running octave and length, `q`, ties, slurs, tuplets and marks, and a sign written on one does not reach the other (A5). Dynamics and hairpins are for both voices and stand on line 1 (E0219). **Hidden rests:** `_` is silent and prints nothing; its length works as that of `r`. It can carry a dynamic (`p _/4`), but no fermata (E0216) and no tie. It is only for a numbered line (E0329), and the two voices may not both have it at one moment (E0406). **Score:** where both voices have a note or a printed rest, stems point up for line 1 and down for line 2; fingers and ornaments of line 2, and its fermatas, turned over, stand below the staff. Where one has `_`, the other prints as if it were alone, and a bar in which one has only `_` prints as a bar with one voice. **Sound:** both voices are equally loud. A key that both strike at one moment, or both hands of a piano, sounds once, as long as the longer note | `melody.1: G5/2 F` ⏎ `melody.2: C5/4 D E F`; `pno.lh.1: _/8 G3 C4 _`; `melody.1:` alone (E0328) |
| R38 | Pedal (0.12). `ped` presses the sustain pedal and `*` lifts it, as the two printed signs do. Each is a word of its own, before the note, chord or rest where it happens; `*` may also stand before a barline or at the end of the line. Inside a tuplet, a hairpin or a slur they work the same, and take no part in carrying. Before grace notes, `ped` stands before their word (E0224). A `ped` while the pedal is down is a change: up and down again at one moment. The pedal is for the whole piano, so either hand and either voice may write it, across barlines and blocks: all lines are read together in time. Two of the same sign at one moment, or a `*` while the pedal is up, is an error (E0331), and so is `ped` for a part that is not a piano (E0330). **Score:** Ped. and the star stand below the left hand, whoever writes them. The star of a change is drawn a little before the next Ped., by at most an eighth, and one at a barline before that barline. A pedal still down at the end of the piece comes up there, without a star. **Sound:** every note of the part goes on sounding until the pedal comes up. | `pno.lh: ped C3/4 E G * C4`; `ped C3/2 ped G2/2 *`; `C3/4 E * G C` (E0331) |
| R39 | Free bars (0.12). `block 32 free { … }`: each bar of the block is as long as what is in it, whatever the time signature says, so R6 does not hold there. The lines may differ: the bar is as long as the longest, and one in which every line rests is as long as the time signature says. `free` comes after the bar numbers (E0209) and may stand alone, `block free {`; it is a word only there. The last note of a shorter line **sounds until the barline**, unless it has a staccato or portato dot; it is printed as long as it is written, with nothing after it. A tie over the barline needs a note that reaches it (E0407). `R` is a rest for the whole bar, however long. A hidden rest `_` may stand on a line with no other voice, and two voices may both have one. A `*` at the end of a shorter line lifts the pedal where that line ends, which is before the barline. **Score:** no sign says that a bar is free. Beams go on past the time signature's length as if another bar began there. The next block goes on as usual, and the performance (0.10) treats a free bar as any other, as long as it is | `block 1 free {` ⏎ `melody: C5/4 D E F G A` ⏎ `}`; `melody.2: G4/2~ \| G4/4` under five quarters (E0407) |
| R40 | Small notes (0.12). `small { … }` prints the notes, chords and rests inside at the size of grace notes. They keep their full length, unlike grace notes, and count in the bar as usual. It takes no hand, and does not stand inside another `small` (E0225). Octave and length go in and out as usual, and it may go on over barlines. Rests, ties, marks, slurs, dynamics, tempos, grace notes and the pedal work inside, and so do hairpins, `rit`, tuplets and runs, or `small` stands inside one of them; braces close in the order they opened, and a slur may start inside and end later. It starts before a note's grace notes, not between them and the note. The word is special only before a `{`, so a chord may still have it as its name. **Score:** a small note and a usual one have no beam together. **Sound:** nothing changes | `C5/2 small { D/8 E F G }`; `small C5/4 D` (E0225) |
| R41 | Lines for an octave (0.12). `8va { … }` prints the notes inside an octave lower, under a dashed line with an 8, and `8vb { … }` an octave higher, over one. The text always names the notes that sound, so nothing else changes in it, and the sound does not change at all. The braces close on their line and nest with those of a hairpin, `rit`, a tuplet, a run or `small`, but not in another `8va` or `8vb` (E0226). They need a note, and stand before its grace notes, not between them and the note. A tie does not go into or out of them (E0226). They are for a staff with one voice in this block (E0332). **Score:** the line goes from the first note to the last one; a rest at either end is not under it. Two of the same kind with no note or rest between them print as one line, over barlines and from block to block. A sign holds for its place on the page, so C7 under an `8va` shares it with C6 | `C6/4 8va { D7 E } C6`; `8va C6/4 D` (E0226); `melody.1: 8va { G6/1 }` (E0332) |
| R42 | Clefs (0.12). `clef treble` or `clef bass`, before a note, chord or rest, holds on that staff until the next one, also over barlines and blocks. The notes in the text do not change. It stands in any order with a dynamic, a tempo or `ped`, and before grace notes; once at one place, and with something after it in its bar (E0227). It takes no hand and no braces. Where a staff has two voices, it is for both and stands on line 1. A guitar keeps its one clef (E0333). **Score:** at the start of a bar it is drawn before the barline; the clef the staff has already is not drawn again; one at the start of the piece takes the place of the instrument's | `pno.lh: C3/4 clef treble E5 D clef bass C3`; `clef tenor C4/1` (E0227) |
| R43 | The end of a trill (0.12). `trill-end { E5 F }`, right after a note, chord, named chord, `q` or `let` name with `!tr`, writes the one to four small notes that end the trill (a *Nachschlag*). On tied notes it goes after the last one, where the trill ends; a note that a barline cuts is written with its tie. A `)` may stand before it or after it. The notes have no length. The octave goes in and out as it does for grace notes, a sign written on one lasts to the barline, and one may have a finger. Errors: E0228, and E0506 for a note the chord holds. **Sound:** they are as fast as the trill and inside the time of its note, so that the next note is on time: the trill and its end are equal notes, no more than 12 a second together, and the trill itself keeps at least the 4 or 3 notes of R23. A note after them that comes with grace notes before the beat makes room for those as usual. **Score:** sixteenths at the size of grace notes, after their note, two or more under a beam. A new clef cannot follow them inside a bar, where our engraver would draw it before them (E0227); at a barline it is drawn behind that | `F5/2!tr trill-end { E5 F } G/2`; `F5/2 trill-end { E5 F }` (E0228) |
| R44 | Ornaments with accidentals of their own (0.12). Brackets right after the name of an ornament name the notes it goes to: `!turn[Db B=]` the one above and then the one below, `!tr[Eb]` and `!prall[Eb]` the one above, `!mordent[B=]` the one below. Each is a letter with an accidental or without, and must be the next letter up or down from the note, or from a chord's highest note, and at least a semitone away on that side. **With an accidental** it is that pitch, whatever the key and the bar say, and the sign always prints, over the ornament for the note above and under it for the one below. **Without one** it is the pitch R23 gives, and prints only what R23 does. The accidentals are for the ornament alone: a later D in the bar is not flat. A turn names both its notes, a letter without a sign for the one that needs none. Everything else is as in R23; an ornament is never carried, so its brackets are not either. A chord after an ornament needs a space before its `[`. Where the chord holds only what could be the ornament's signs, with no octave and no length, the hint H0101 says so. Errors: E0229 for what is wrong in the brackets, and those of R23. Our engraver, Verovio 6.4.1, leaves out these signs at a mordent and a prall when it reads MusicXML, where they are; the playground and `zy render` add them | `C5/4!turn[Db B=]`; `D5/2!tr[E]`; `C5/1!tr[Eb]` (E0229) |
| R45 | `style` (0.12). A header line: with `style romantic` the performance grows into a much louder dynamic and plays a cadenza as one gesture, both described below. The score and the written sound stay the same, and without the line so does the performance. `romantic` is the only style so far. Any other value is E0119, a second `style` line is E0203, and `style` cannot name a chord (E0118); a part may still have the name | `style romantic` |
| R46 | Repeat signs (0.13). `\|:` starts a repeated section, `:\|` ends it, and `:\|:` ends one and starts the next. They stand in place of a `\|`. The section is played twice, or as often as a `times` says (0.14, R55). The first `:\|` of a piece with no `\|:` before it goes back to the beginning; after that every `:\|` needs its `\|:`, and sections do not nest (E0408). A `:\|` at the end of a block and a `\|:` at the start of the next are one double sign. They are for everyone: one line of a block may write them and the others a plain `\|`; where two lines write signs, they write the same (E0409). A tie before `:\|` goes into the first note of the section and into the bar behind the sign (E0503). Hairpins, slurs, `rit`, `accel`, `small`, `8va` and tuplets do not go over a sign (E0410, and E0222 for a tuplet), and a pedal that is down at a `:\|` comes up there. **Score:** the signs, on every staff. **Sound:** the order played, below | `melody: \|: C5/4 D E F :\| G/1`; `melody: C5/1 :\| D :\|` (E0408) |
| R47 | Endings (0.13). `ending 1 { … :\| } ending 2 { … }` closes a repeated section in a different way each time: the section is played once for each ending, and each time with the next one. An ending holds whole bars, on one line. There are two or more, in order from 1, each but the last closes with `:\|`, and the section has at least one bar before them (E0411). Like the signs, they are for everyone, and one line of a block may write them (E0409). Every bar has its own number, in the order of the text. Octave, length and `q` carry in the order of the text too. A tie before the first ending goes into every ending, so each starts with that pitch (E0503, E0313); a tie before `:\|` goes into the first note of the section. Hairpins, slurs, `rit`, `accel`, `small`, `8va` and tuplets do not go into or out of an ending, nor does the pedal go into one (E0410). A dynamic after a hairpin at the end of an ending that goes back is where that hairpin arrives, and nothing more; a tempo there is an error (E0219, E0221). **Score:** a numbered bracket over the bars on every staff, closed at its end, but the last one open. **Sound:** a later ending starts as if it followed the bar before the first: with its dynamic, its tempo and its pedal | `melody: \|: C5/1 \| ending 1 { D/1 :\| } ending 2 { E/1 }`; `… ending 1 { D/1 }` (E0411) |
| R48 | The upbeat, and short bars (0.13). `block upbeat { … }` is the first block of the piece. It holds one bar that is shorter than the time signature, and has no number: the next bar is bar 1, as editions count (E0412). A repeat sign may stand inside a bar, as in `C5/8 r/16 :\|: B4/16 C5 D`: the two parts are one bar with one number, and a range counts it once, also where the parts are the end of one block and the start of the next. An accidental holds only until the sign. Where one hand writes a sign inside a bar, the other writes the same sign or `\|` there (E0303). So a bar beside a repeat sign may be short, but wherever two bars meet in the order played, a short one and what follows it fill the time signature: the end of a section is as much shorter as the upbeat it goes back to is long (E0413). The last bar of the piece is full, or shorter by the length of the upbeat of the piece or of its last section. Any other bar is full (E0401). A tie does not go out of the upbeat's block (E0313). The beat is where the barline is, so an upbeat, and the part of a bar behind a sign, are counted from the end of their bar: in 3/4 an upbeat of three eighths has beams over the last two. **Score:** the signs stand where they are written; an upbeat and the second part of a bar have no number. **Sound:** what is heard between two barlines is one bar | `time 3/4` ⏎ `block upbeat { melody: G4/4 }` ⏎ `block 1..2 { melody: C5/2. \| E/2 :\| }`; `… E/2. :\|` (E0413) |
| R49 | Jumps (0.13). `segno` and `coda` stand before the first note of a bar. `fine`, `to-coda`, `dc`, `ds`, `dc-al-fine`, `dc-al-coda`, `ds-al-fine` and `ds-al-coda` stand right before a barline or a repeat sign, and work at the end of that bar. They are for every staff and may be written on one line, or at the same places on several (E0409). Each may still name a chord. The *D.C.* goes back to the beginning, the *D.S.* to the `segno`. If it stands at a `:\|` or at the end of the last ending, it waits for the last time through. After it, no repeat is taken again and only the last ending is played. `fine` and `to-coda` do nothing until then: the music ends at `fine`, or goes from `to-coda` to the `coda` and on to the end. A plain `dc` or `ds` does the same if the piece has a `fine` or a coda, and else plays on past itself. What was not played before the jump is played with its repeats. A piece has one jump that goes back and one of each other word, each with the ones it needs; the coda starts right behind the jump, and no bar is left that is never played (E0414). A slur, hairpin, `rit`, `accel`, `small`, `8va` or `8vb` does not go over any of these places (E0410). The pedal may go over `segno` and `fine`; it comes up at the *D.C.* or *D.S.*, and is up at `to-coda`. A tie at the *D.C.* or *D.S.* goes into the bar the music goes back to, one at `to-coda` into the next bar and into the coda, and none goes over the `fine` (E0503). The bar with the *D.C.* or *D.S.* may be short by an upbeat it goes back to, like one before a `:\|` (R48). **Score:** the signs and words stand once, above the first staff; the words are in italics and end at the barline: *Fine*, *To Coda*, *D.C. al Fine* | `C5/1 \| D fine \| E \| F dc-al-fine` plays 1 2 3 4 1 2; `C5/1 \| D to-coda \| E dc-al-coda \| coda F` plays 1 2 3 1 2 4; `C5/1 \| D dc-al-fine` (E0414) |
| R50 | Words for the player (0.13). A text in quotes, `"dolce" C5/4`, stands before a note, chord or rest, in any order with a dynamic, a clef or a tempo there, and before the grace notes. It may stand before a note that a tie holds. It prints as written and changes nothing in the sound, whatever it says: `"rit." C5/4` does not slow down, and `"Fine"` does not end the piece. One exception to the order: a text right behind a `tempo` is the tempo's own word (R29), so words for the player stand before it, `"dolce" tempo 60 C5/4`, and `tempo 60 "dolce"` is an error (E0221). One text at a place; none in a chord or in the braces of grace notes; with two voices it goes on the line of the upper one, as a dynamic does (R37). **Score:** in italics below a single staff; between the two of a piano, the right hand's words under its staff and the left hand's over its own, and once when both have the same at one place. Beside a dynamic on the same side they stand on its line, in the order they are written in, *p dolce* for `p "dolce"` and *sempre pp* for `"sempre" pp`, if there is room before the next dynamic or hairpin (three letters to a note), and else under it. Errors: E0230 | `p "dolce" C5/4 D E F` |
| R51 | Tempo words (0.13). `rit "poco rit." { … }` prints those words in place of *rit.*, and `accel "string." { … }` in place of *accel.* With `poco` among them the tempo changes half as much as usual, by a sixth, and with `molto` half as much again, by a half; *poco a poco* is little by little, and changes it as usual. Where a `tempo` stands at the end, R30 decides as before. In a bar, `tempo "Più mosso"` is a fifth faster than the tempo before it and `tempo "Meno mosso"` a fifth slower, rounded to a whole number, which the hint H0203 says; other words may stand around them, capitals and accents do not matter, and a number of your own goes before them, `tempo 4=112 "Più mosso"`. The tempo before is the last one set with `tempo`, the one that `a-tempo` goes back to, so a *rit.* in between does not count; with repeats it is the one that is heard there the first time (R46), and each pass has the same. `tempo "Tempo I"`, or `"Tempo primo"`, is the tempo the piece started at. At the start of the piece these words have nothing before them and play at 120, like an unknown one (R29). Errors: E0220 (words with no `{` after them, empty or in two texts, `poco rit {`, or on a `cresc` or `dim`), E0221 (a tempo word without its quotes) | `rit "poco rit." { D/4 E F G }`; `tempo "Più mosso" D/1` |
| R52 | Rolled chords (0.14). `!arpeggio` right after a chord and its length, `[C4 E G]/2!arpeggio`, prints a wavy line before the chord, and its notes enter one after another from the lowest to the highest. It works on a listed chord, a named chord, a `let` name and `q`; `q` repeats a chord without it. It stands in any order with the other marks, before the `~`, on the first chord of a tie. **Sound:** the lowest note is on the beat, and each next one 1/16 of a second later at the tempo; all of them enter in the first half of what sounds of the chord, closer together where there is less time, in whole ticks, rounded down. They end together, where the chord would end. Grace notes before it come first. With `ornaments modern` the highest note is on the beat and the others just before it, as acciaccaturas are (R21): the event before gives the time, at most half of what it sounds, and grace notes come before the lowest. Where nothing can give it, or after an appoggiatura, the chord begins on the beat. A note that a tie holds into the chord is not struck again. All notes have the loudness of the chord. Two hands, or two voices, that roll at one moment begin together, and each has its own line. Errors: E0120 (a misspelling, or `!arp`), E0216 (on a single note or a rest, inside the brackets, twice, or with a trill, mordent, prall or turn), E0324 (on a chord held by a tie) | `[C4 maj7]/1!arpeggio`; `[C4 E G]/2.-!arpeggio~` |
| R53 | Named blocks and `form` (0.14). `block verse { … }` has a name in place of bar numbers: one word in small letters, with digits and `-`, and not `free`, `upbeat` or `pickup`. `free` goes after it. One line outside the blocks and key scopes, `form verse chorus verse`, gives the order the blocks are played in, above or below them. A form means exactly what its blocks mean typed out in that order: the bars are numbered as they are printed, a block keeps the key of the scope it is written in, and the dynamic, the tempo and the clef go on from whatever came before. With a form every block has a name and no name is used twice; an upbeat comes first and is not named in it; one that is never played gives the hint H0402. Without a form the blocks are played in the order written. A slur and a repeated section begin and end in the same named block (E0218, E0408), but a slur may end on a note tied into the next one (R28), and the first block may repeat from the beginning of the piece, with its upbeat. A pedal that is down at the end of a named block comes up there, unless the piece ends with it. `segno`, `coda`, `fine` and the *D.C.* and *D.S.* do not go together with a form. A message names the block and counts its bars from 1, and a mistake in a block that is played several times is reported once. `form` is a word of zhiyin only at the start of a line: a part or a `let` may have that name | `form verse chrous` (E0415); `block 1..8 verse {` (E0209) |
| R54 | Section names (0.14). `block chorus print "Chorus" { … }` prints *Chorus* in a box over the first bar of the block, above the first staff and from the barline on, each time the block is played. Without `print` nothing is printed; the name of a block is for the text only. The `print` comes last before the `{`, after the name or the bar numbers and after `free`, and takes one text in quotes, which is not empty. It changes nothing in the sound. An upbeat takes none | `block chorus print Chorus {` (E0209) |
| R55 | `times` (0.14). **In a `form`:** `verse times 2` plays the block before it that often in all, and prints it once between repeat signs; `verse verse` prints its bars twice. For several blocks, brackets: `(verse chorus) times 2`; brackets without a number change nothing. Where what is repeated has repeat signs already, of its own or from a `times` inside the brackets, the score has it written out that often, because a repeat does not stand in a repeat. **In the music:** `:\| times 3` closes a section that is played three times, and a new section may start right behind it, `:\| times 3 \|:`. It is part of the sign: where two lines write signs, they write the same number (E0409). A section with endings takes none, because the endings say how often (E0411). The number goes from 2 to 99, and a form plays at most 1000 blocks. **Score:** the signs, and from three times on *3×* above the first staff at the sign. **Sound:** the order played, as for any repeat, so the dynamic and the tempo at the start are again those the place had the first time. No block is called `times`; a `let` may be | `form verse times` (E0415); `melody: \|: C5/1 :\| times 1` (E0408) |
| R12 | A part whose instrument has two staves (the piano) is written with one line per staff, `pno.rh:` and `pno.lh:`; a bare `pno:` or an unknown staff is an error. A staff left out of a block rests, as in R5. In the score the two staves are one part (a grand staff); in the sound they are one track | `pno:` alone; `pno.ll:` |
| R11 | A note that is the last in its bar and runs past the barline, but not past the whole of the next bar, is split at the barline and tied, each side written with the fewest notes that add up exactly; the held part counts first in the next bar, and the hint H0401 says how to write the tie. A note in the last bar of a line, one that would pass two barlines, a rest, or a note that starts at or after the barline is a bar-length error as before (0.4) | `time 3/4` ⏎ `C4/4 D/2. \| E/2` (H0401); `C4/1. \| D/2` in 2/4 (E0402) |

**What a part is.** A *part* is the music of one player on one instrument. It has one or more staves (a piano part has two), and the score lists parts in the order they are declared. This is the meaning the word has in notation: in MusicXML a `<part>` holds one player's music, with several staves where the instrument needs them, and an orchestral "violin I part" is the music one section plays. Other tools use different words for the same idea or a neighbouring one:

| Where | Term | Relation to a zhiyin part |
| --- | --- | --- |
| MusicXML | `part` (`score-part`) | The same: one zhiyin part becomes one MusicXML part |
| Orchestral and printed music | part | The same; a "printed part" is the sheet given to that player |
| MIDI files and DAWs (Logic, Ableton, Pro Tools) | track | One zhiyin part becomes one MIDI track; MusicXML notes that parts often correspond to MIDI tracks |
| Dorico | player, holding instruments | A Dorico player can switch instruments (flute to piccolo). zhiyin has no instrument changes within a part until a later version |
| Sibelius, MuseScore | instrument, staff | One instrument entry, with its staves |

Inside a part, a *staff* is one five-line system (`pno.rh`), and from 0.12 a *voice* is one independent line on a staff.

**Carrying (R7).** Within one staff line, a note without an octave takes the octave *number* of the note before it, and a note without a length takes its whole length, dots included (in `D5/4. E`, the `E` is also a dotted quarter). Both reset at the start of every staff line, so a line can be moved or pasted without changing. One consequence surprises people: in `B4/8 C`, the `C` is C4, a seventh *below*, because the octave number changes between B and C. The checker therefore gives a hint, not an error, when a carried octave produces a leap larger than a fifth (open question 3).

**Carrying is syntactic sugar (decided November 22).** *Syntactic sugar* is a shorthand that adds no meaning: it exists only to save typing, and the compiler rewrites it into the full form (it *desugars* it) before anything else happens. Carried octaves and carried lengths are sugar. The resolver fills them in, and the Core IR always holds every note with its octave and length written out. Two consequences: the formatter can switch a passage between the short form and the fully explicit form without changing the music, and no output step ever needs to know that carrying exists.

**Pitch resolution.** This turns a written letter into a spelled pitch, following the decisions in the white paper: the key signature applies to plain letters, and a written accidental lasts until the barline, for the same letter in the same octave.

```rust
// for each staff line, for each bar:
let mut in_bar: HashMap<(Letter, Octave), Alter> = HashMap::new();   // reset at every barline
for note in bar {
    let alter = match note.written_accidental {
        Some(a) => { in_bar.insert((note.letter, note.octave), a); a }  // F= sets natural for this bar
        None    => in_bar.get(&(note.letter, note.octave)).copied()
                         .unwrap_or_else(|| key.alter_for(note.letter)), // else the key signature
    };
    emit(Pitch { letter: note.letter, alter, octave: note.octave });
}
```

Outside any key scope there is no signature, so plain letters are naturals. A tie also carries an accidental across the barline for the tied note only (0.4).

**Accidental rules.** One rule, read in two directions: the resolver uses it to turn what is written into a pitch, and the engraver uses it to decide which signs to print. It follows modern engraving practice, standard since the early nineteenth century.

| # | Rule |
| --- | --- |
| A1 | A plain letter takes its alteration from the key signature: in G major, `F` is F-sharp |
| A2 | A written accidental (`#`, `##`, `b`, `bb`, `=`) applies to that note and to every later note of the same letter and octave on the same staff until the barline, unless another accidental replaces it: in G major, `F=/8 G A F` is F-natural twice, and `F=/8 F#` returns to F-sharp |
| A3 | It does not apply in another octave or on another staff: a natural on the right hand's F4 leaves F5, and the left hand's F3, as F-sharp |
| A4 | The barline cancels it, except that a tie carries it into the next bar for the tied note only: the joined note keeps the tied note's alteration, prints no sign, and starts no new alteration for later notes (0.4) A sign written on the joined note itself (`F#4/2 F#/2~ \| F#/4 F/4`) starts no alteration for later notes: they read the key again, as T4 says |
| A5 | From 0.12, a sign written on the line of one voice does not reach the other voice of the staff: each line reads by itself (R37). On the page a sign holds for the whole staff, so the engraver prints every sign its reader needs, below |

**Printing accidentals.** The engraving step prints a sign wherever a note's pitch differs from what A1–A4 would give a plain letter at that point, so a reader of the score always arrives at the same pitch as the compiler:

1. **Required signs.** In G major an F-natural always gets a printed natural the first time it occurs in a bar, because F is sharp by default; an F-sharp needs no sign. The worked example below shows both.
2. **No repeated signs.** A later note in the same bar, same letter and octave, gets no sign when it keeps the alteration already in force.
3. **Courtesy signs** (reminders, in brackets or plain): in the bar after an alteration, on the first note of that letter and octave; on the same letter in another octave within the bar; and after a tie that carried an alteration across the barline. Publishers differ here, so these are defaults that a later version may let the author switch off.
4. **Two voices on a staff** (0.12) are read together, from left to right, whichever line a note comes from: a note gets a sign when the one last printed at its place, in either voice, says something else. Where both voices strike a letter and octave at one moment with different alterations, both print their sign, and so does the next note there. When a sign of one voice would change how the neighbour note of an ornament in the other is read, a small sign stands at the ornament.

In MusicXML a printed sign is an explicit `<accidental>` element; the pitch itself is always given in full by `<step>`, `<alter>` and `<octave>`.

**Diagnostics are data.** Every error has a stable code, a source span, a message and an optional help line, so the playground, the command line and an AI agent all read the same structure. The codes are grouped by layer: `E01xx` lexical, `E02xx` syntactic, `E03xx` names and structure, `E04xx` bar lengths, `E05xx` pitch.

### Codes added in 0.3 and 0.4

| Code | Kind | Meaning | Since |
| --- | --- | --- | --- |
| E0107 | error | a rest has no octave (`r4/4`) | 0.3 |
| E0108 | error | `R` takes no length (`R/1`) | 0.3 |
| E0404 | error | `R` must be alone in its bar | 0.3 |
| H0302 | hint | a block has no line for a staff, so that staff rests | 0.3 |
| E0109 | error | a `~` in the wrong place: after a space, doubled, leading the next note, inside its note, on a rest or `R`, or after `!sym` (0.8); read as the tie meant, so no second error follows | 0.4 |
| E0317 | error | `q` with no chord before it on the line | 0.5 |
| E0113 | error | a word in a chord name that is not a quality or an alteration; `bass` with no quality before it, an alteration joined to the quality (`7b9`) or a capital (`Maj7`) is answered with what to write (0.7) | 0.6 |
| E0114 | error | a named chord that also lists a note | 0.6 |
| E0115 | error | a bass that is not a note of the chord, `bass` with no note, or a bass written with an octave, length or tie | 0.6 |
| E0116 | error | `!sym` or `!nosym` after something that is not a named chord, a second one on the same chord (0.7), or one before the chord's length (0.8) | 0.6 |
| E0117 | error | `chord-symbols` with a value other than `on` or `off` | 0.6 |
| E0118 | error | a `let` that is in the wrong place or the wrong shape: in a block, after the music, no brackets, a length, a tie or (0.8) an ornament or (0.9) a mark, a reserved name (from 0.7 also a dynamic word, from 0.9 `a-tempo`) | 0.6 |
| E0119 | error | `ornaments` with a value other than `baroque` or `modern`, or (0.12) `style` with one other than `romantic` | 0.7 |
| E0120 | error | an ornament or (0.9) another mark with a space before it, or a `!` word that is not a mark (`!trill`, `!acent`) | 0.8 |
| E0121 | error | `final-rit` with a value other than `on` or `off`, or a word after it | 0.10 |
| E0316 | error | a name defined twice | 0.6 |
| E0319 | error | a name used outside the key scope it was defined in | 0.6 |
| E0212 | error | grace notes written wrongly: no braces, a `{` not closed on its line, the word `grace`, or a near-miss spelling of `acciaccatura` or `appoggiatura` | 0.7 |
| E0213 | error | empty grace braces, or a rest, chord, name, mark or tie inside them | 0.7 |
| E0214 | error | a grace note length that is not allowed: an acciaccatura other than `/8`, `/16` or `/32`, or an appoggiatura not shorter than its note | 0.7 |
| E0215 | error | too many grace notes: an appoggiatura with more than one pitch, or an acciaccatura with more than eight | 0.7 |
| E0216 | error | an ornament or (0.9) another mark than a fermata on a rest, any of them inside a chord, or one written before the end of the length or the octave (`C5/4'.`); a second ornament, the same mark twice, two of staccato, staccatissimo, tenuto and portato, or an accent with a marcato, on one note; `!arpeggio` on a single note, twice, or on a chord with an ornament (0.14) | 0.8 |
| E0217 | error | a finger that is not `^1` to `^5`, a change to the same finger, a second one, a wrong side, a finger with a space before it or before the length, or on something that takes none | 0.8 |
| E0218 | error | a slur never closed, closed twice, inside another, or on one note; one that starts or ends on a rest, on grace notes or on the wrong note of a tie, inside a chord's brackets or grace braces; a `(` after its first note (`C5/4( D)`), or a `(` or `)` with no note beside it in its bar | 0.9 |
| E0219 | error | a dynamic with no note after it in the bar and no hairpin that ends there, or before a note held by a tie; two in one place; one inside a chord or grace braces, or after the grace notes; a `:rh` or `:lh` that is not its line's hand; one inside a hairpin; an `a-tempo` in a wrong place (R30) or misspelled | 0.9 |
| E0220 | error | `cresc`, `dim`, `rit` or `accel` without braces, not closed on its line, empty, inside one of its own kind, inside a chord or grace braces, `rit` or `accel` with a hand, between grace notes and their note, or misspelled | 0.9 |
| E0221 | error | a `tempo` in a bar that is written wrongly: no number, a beat that is not one, a word without quotes, a `:`, a capital, a hand; with no note or rest after it in the bar; two in one place; inside a chord or after the grace notes; or at the start of a piece whose header has a tempo; or inside a `rit` or `accel` | 0.9 |
| E0320 | error | grace notes with no note, chord, `q` or name after them in their bar | 0.7 |
| E0321 | error | a tie that would pass over grace notes | 0.7 |
| E0322 | error | an appoggiatura without a length before a note too short to lean on (a 64th) | 0.7 |
| E0323 | error | a part named with a dynamic word or (0.9) `a-tempo` | 0.7 |
| E0324 | error | an ornament, or (0.9) an accent, a marcato, `!sfz` or tenuto, on a note held by a tie, or (0.14) `!arpeggio` on a chord held by one | 0.8 |
| E0325 | error | a finger for an instrument other than the piano | 0.8 |
| E0326 | error | staccato, staccatissimo, portato or a fermata on a note that is tied on | 0.9 |
| E0327 | error | two staves that change the tempo at the same moment, or one that does during the `rit` or `accel` of another | 0.9 |
| E0314 | error | a line names a two-staff part without a staff (`pno:` for a piano) | 0.5 |
| E0315 | error | a line names a staff the part does not have (`pno.ll:`) | 0.5 |
| E0313 | error | a tie with no note to join: the piece ends, a rest or `R` follows, or the next block has no line for that staff or voice | 0.4 |
| E0503 | error | the joined note is not the same pitch, or is spelled differently (`C#` then `Db`) | 0.4 |
| E0505 | error | a chord name's `bass` would put a note below C0 | 0.7 |
| E0408 | error | a repeat sign without its partner, inside another section, or with no bar beside it; (0.14) a section that goes from a named block into another, or a `times` behind a sign that is written wrongly | 0.13 |
| E0409 | error | two lines of a block with repeat signs, endings or jumps at different places | 0.13 |
| E0410 | error | a hairpin, slur, `rit`, `accel`, `small`, `8va` or `8vb` over a repeat sign or a jump, or into or out of an ending; the pedal down where the endings start or at the `to-coda` | 0.13 |
| E0411 | error | an ending without its number or braces, out of order, alone, not closed with `:\|`, or not of whole bars; (0.14) a `times` in one | 0.13 |
| E0412 | error | an upbeat that is not the first block, has a number, is as long as a bar, or is written in another way | 0.13 |
| E0413 | error | two bars that meet at a repeat sign or a jump, in the order played, and do not fill the time signature together | 0.13 |
| E0414 | error | a `segno`, `coda`, `fine`, `dc-al-fine` or another jump at the wrong place in its bar, twice, misspelled, without what it needs or of no use, or a bar that is then never played | 0.13 |
| E0415 | error | a `form` that is empty, written twice, in a block or a key scope, or with something else than names; that names a block that is not there, or the upbeat; or that stands beside a block without a name, two blocks with one name, or a jump; a `times` or brackets in it that are written wrongly | 0.14 |
| E0230 | error | words for the player with no note after them in the bar, two texts at one place, in a chord or grace braces, after the grace notes, with a hand, on the lower of two voices, empty, not closed, or without their quotes | 0.13 |
| E0506 | error | an ornament whose neighbour note the chord already holds, or that a chord a trill is tied into holds | 0.8 |
| H0401 | hint | the last note of a bar ran past the barline and was split and tied into the next bar | 0.4 |
| H0402 | hint | a block that the `form` never plays | 0.14 |
| H0101 | hint | an ornament with a space before its brackets, `!turn [Db B=]`: they are a chord of their own | 0.12 |
| H0203 | hint | a tempo word without a number, and the number it plays at | 0.9 |

## Core IR

The Core IR is the piece with every shorthand resolved: no carried octaves, no key-relative letters, no blocks. Both outputs are produced from it alone, so anything the score or the sound needs must be here, and nothing that only the source text needs may be.

**CS concept: abstract grammar as algebraic data types.** A Rust `struct` says "all of these together" (a *product type*); an `enum` says "exactly one of these" (a *sum type*). Together they form an abstract grammar: the set of values the compiler can build is exactly the set of valid shapes. The design aim is to *make illegal states unrepresentable*: if a shape is wrong for music, the types should not allow it at all.

```rust
pub struct Piece {
    pub title: Option<String>,
    pub tempo: Ratio,                    // quarter notes per minute, exact: `tempo 8=75` is 75/2; a whole one is a plain number in the JSON
    pub tempo_mark: Option<TempoMark>,   // 0.9, R29; what the score prints for it
    pub tempo_changes: Vec<TempoChange>, // 0.9, R29; left out of the JSON when empty (invariant 19)
    pub ornaments: OrnamentStyle,        // Baroque (the default, left out of the JSON) or Modern; 0.7
    pub final_rit: bool,                 // true with `final-rit on`; false, the default, is left out of the JSON; 0.10, R32
    pub style: Option<Style>,            // 0.12, R45: `Romantic`; left out of the JSON when there is none
    pub parts: Vec<Part>,
}

pub struct TempoMark { pub word: Option<String>, pub metronome: Option<Metronome> }   // 0.9
pub struct Metronome { pub beat: Duration, pub per_minute: u32 }
pub struct TempoChange { pub at: Ratio, pub kind: TempoKind }
pub enum TempoKind { Tempo { tempo: Ratio, mark: TempoMark }, Rit { to: Ratio, words: Option<BendWords> }, Accel { to: Ratio, words: Option<BendWords> }, ATempo }   // R29, R30; where a `Rit` arrives is worked out, not stored; `words` since 0.13, left out of the JSON when there are none
pub struct BendWords { pub text: String, pub amount: Amount }   // 0.13, R51: Poco, Usual or Molto

pub struct Part {
    pub id: PartId,
    pub instrument: Instrument,
    pub staves: Vec<Staff>,
    pub pedals: Vec<Pedal>,              // 0.12, R38; left out of the JSON when empty (invariant 22)
}

pub struct Pedal { pub down: Ratio, pub up: Option<Ratio> }   // 0.12; `up` is None when nothing lifts it before the end of the piece

pub struct Staff {
    pub id: StaffId,                     // "pno.rh"
    pub clef: Clef,                      // from the instrument table in 0.1–0.2
    pub bars: Vec<Bar>,                  // laid over the events, not containing them
    pub keys: Vec<KeySpan>,              // the key-signature timeline, used for printing
    pub dynamics: Vec<Dynamic>,          // 0.9, R26; left out of the JSON when empty (invariant 16)
    pub hairpins: Vec<Hairpin>,          // 0.9, R27; left out of the JSON when empty (invariant 17)
    pub words: Vec<Words>,               // 0.13, R50; left out of the JSON when empty (invariant 31)
    pub slurs: Vec<Slur>,                // 0.9, R28; left out of the JSON when empty (invariant 18)
    pub clefs: Vec<ClefChange>,          // 0.12, R42; left out of the JSON when empty (invariant 25)
    pub octaves: Vec<OctaveLine>,        // 0.12, R41; left out of the JSON when empty (invariant 24)
    pub voices: Vec<Voice>,              // one, or two since 0.12: the upper one first (R37)
}

pub struct ClefChange { pub at: Ratio, pub clef: Clef }                       // 0.12; Treble or Bass
pub struct OctaveLine { pub from: Ratio, pub to: Ratio, pub sounds: Octave }   // 0.12; Up for `8va`, Down for `8vb`; pitches are the ones that sound

pub struct Dynamic { pub at: Ratio, pub level: Level, pub one_hand: bool }   // 0.9; Level is Ppp to Fff; `one_hand` is true for every one on a piano (0.11), and left out of the JSON when false

pub struct Hairpin { pub from: Ratio, pub to: Ratio, pub kind: HairpinKind, pub one_hand: bool }   // 0.9; Cresc or Dim

pub struct Words { pub at: Ratio, pub text: String, pub before_dynamic: bool }   // 0.13; for the player, not for the sound; `before_dynamic`: written before the dynamic at its place, left out when false

pub struct Slur { pub first: EventId, pub last: EventId }   // 0.9; the notes or chords it starts and ends on

pub struct Bar { pub number: u32, pub start: Ratio, pub length: Ratio, pub time: TimeSig, pub offset: Ratio, pub free: bool, pub repeat_start: bool, pub repeat_end: bool, pub times: Option<u32>, pub ending: Option<u32>, pub section: Option<String>, pub segno: bool, pub coda: bool, pub jump: Option<Jump> }   // `free`: 0.12, R39; the repeat signs before and after it: 0.13, R46, and the ending it is in, R47 (invariants 27 and 28); and the signs at its start and the words at its end that jump, R49 (invariant 30); and the name of the section that begins with it: 0.14, R54 (invariant 32); left out of the JSON when false or none. `Jump` is `Fine`, `ToCoda`, `Dc`, `Ds`, `DcAlFine`, `DcAlCoda`, `DsAlFine` or `DsAlCoda`, in the JSON as in the text. `offset`: how far into its bar it starts, for an upbeat, which has the number 0, and for the part of a bar behind a sign, which has the number of the part before it: 0.13, R48; left out when 0
pub struct TimeSig { pub beats: u8, pub unit: u8 }  // a pair, not a fraction: 3/4 and 6/8 differ
pub struct KeySpan { pub from_bar: u32, pub key: Option<Key> }  // None = no signature. `from_bar` is the place of the bar in the list, from 1: its number, unless there is an upbeat or a bar in two parts
pub struct Key { pub tonic: (Letter, Alter), pub mode: Mode }

pub struct Voice {
    pub events: Vec<Event>,              // sorted by position
    pub tuplets: Vec<Tuplet>,            // 0.12, R35; left out of the JSON when empty (invariant 20)
    pub small: Vec<Passage>,             // 0.12, R40; left out of the JSON when empty (invariant 23)
    pub trill_ends: Vec<TrillEnd>,       // 0.12, R43; left out of the JSON when empty (invariant 26)
}

pub struct Passage { pub from: Ratio, pub to: Ratio }   // 0.12: what is printed small

pub struct TrillEnd { pub after: EventId, pub notes: Vec<EndNote> }   // 0.12: `after` is the event the trill ends on
pub struct EndNote { pub id: EventId, pub pitch: Pitch, pub finger: Option<Finger>, pub src: Span }

pub struct Tuplet { pub from: Ratio, pub to: Ratio, pub ratio: TupletRatio, pub number: Option<u8> }   // 0.12: one group, with one printed number: `number` where it is not the ratio's (three quarters in 5/8: 6 and 5, and a 3; R36)
pub struct TupletRatio { pub notes: u8, pub time: u8 }                         // 3 and 2 for a triplet

pub struct Event {
    pub id: EventId,                     // opaque; positional in 0.x
    pub at: Position,
    pub kind: EventKind,
    pub src: Span,                       // where in the source it came from: errors, click-to-source
}

pub struct Position { pub time: Ratio, pub order: i16 }   // order < 0 is reserved for grace notes

pub enum EventKind {
    Note { pitch: Pitch, written: Duration, tied: Vec<Duration>, ornament: Option<Ornament>, finger: Option<Finger>, marks: Vec<Mark> },  // 0.4: `written` is the first piece, `tied` the pieces tied on after it (empty if untied); the sound is one note as long as all of them. Chords extend this enum
    Chord { notes: Vec<ChordNote>, written: Duration, name: Option<ChordName>, ornament: Option<Ornament>, marks: Vec<Mark> },  // 0.5; the name since 0.6; the ornament (on the highest note) since 0.8
    Grace { pitch: Pitch, written: Duration, long: bool, finger: Option<Finger> },  // 0.7: one grace note; `long` is an appoggiatura (invariant 12)
    Rest { length: Ratio, written: Option<Duration>, style: RestStyle, marks: Vec<Mark> },  // `marks` since 0.9: only a Fermata; 0.3: Normal (written length, dots print) or FullBar (no written length; fills its bar); 0.12: Hidden (prints nothing; without a written length it fills its bar; invariant 21)
}

pub enum Mark { Staccato, Tenuto, Portato, Accent, Sforzando, Marcato, Staccatissimo, Fermata, Arpeggio }   // 0.9, Marcato and Staccatissimo 0.13, Arpeggio 0.14 (R52): how a note is played (R25, invariant 15); left out of the JSON when there is none

pub struct Finger {                    // 0.8: a printed finger number; the sound reading ignores it. On a Note, a Grace, or each ChordNote (its own `finger`)
    pub first: u8,                     // 1, the thumb, to 5 (invariant 14)
    pub change: Option<u8>,            // the finger it changes to, or a trill's second finger
    pub place: Option<Place>,          // Above or Below when the text says so, else the staff's usual side
}

pub struct Ornament {                  // 0.8: one printed sign; only the sound reading plays its notes
    pub sign: Sign,                    // Trill, Mordent, Prall or Turn
    pub above: Option<Pitch>,          // the neighbour notes the sign needs, already worked out (R23, invariant 13)
    pub below: Option<Pitch>,
    pub above_signed: bool,            // 0.12, R44: the text names it with an accidental, so that prints; left out of the JSON when false
    pub below_signed: bool,
}

pub struct ChordName {                 // 0.6: on a Chord written with a name; in the JSON only when it prints
    pub root: PitchClass,              // a letter and an alteration
    pub quality: String,               // one of the nineteen qualities of R16: "7"
    pub text: String,                  // the quality and the alterations as printed: "7b9"
    pub bass: Option<PitchClass>,
    pub print: bool,
}

pub struct Pitch { pub letter: Letter, pub alter: Alter, pub octave: i8 }  // fully spelled
pub struct Alter(i8);                      // -2..=2, checked when built
pub struct Duration { pub base: Base, pub dots: u8, pub tuplet: Option<TupletRatio> }   // Base: 1, 2, 4 … 64; the ratio since 0.12, left out of the JSON when there is none
```

**Decisions encoded in the types.**

| Type choice | Why |
| --- | --- |
| `Ratio` (exact fractions) for all score time | Metrical time without rounding; triplets later stay exact |
| `Pitch` stores letter, alteration and octave, never a MIDI number | Spelling is meaning: F-sharp and G-flat print differently |
| `TimeSig` is a pair | 3/4 and 6/8 are equal as numbers but different meters |
| `Bar` is a separate list, not a container of events | Events are identified by time; bars are laid over them, so free bars and pickups fit later |
| `Position` has an `order` field from the start | Grace notes (0.7) need two events at one time, ordered |
| `Alter` is a *newtype* that can only be built in range | A triple sharp cannot exist, so no later step has to handle one |
| `Event.src` | Diagnostics and click-to-source always know their source |

**Invariants** are properties every valid Core IR value has. Some are enforced by the types; the rest are checked once, when the IR is built, by a single `validate()` function that the tests also call:

1. A staff has one voice or two (0.12). Events in a voice are sorted by position and do not overlap.
2. Every written piece lies inside one bar; a note reaches the next bar only through a tie (changed in 0.4).
3. A bar's events fill it exactly, in each voice. In a free bar a voice may end earlier, but has something, and ties nothing on from there (0.12).
4. Bars are contiguous: each starts where the previous one ends, and is as long as its time signature says. A free bar is as long as its longest voice (0.12). A bar may be shorter where invariant 29 allows it, and `offset` and length together are at most the time signature. Bars are numbered from 1, but one with an `offset` has the number of the bar before it, or 0 if it is the first (0.13).
5. Event ids are unique within the piece.
6. Key spans are in increasing bar order, each starts within the staff's bars, and each key needs at most 7 sharps or flats (added in 0.2).
7. A full-bar rest is the only event in its bar and is exactly as long as the bar (added in 0.3). Rests obey invariants 1 to 5 like notes.
8. A tied note is one event in its voice: its pieces follow each other with no gap, each is a supported length and each lies inside one bar (added in 0.4).
9. A chord has at least one note, its pitches rise strictly from low to high by MIDI key, and no two have the same letter and octave (added in 0.5). A chord lies inside one bar.
10. A note or chord note whose `tie_next` is set is followed, with no gap, by an event (a note or a chord) that has the same pitch (letter, alteration and octave), and the last event ties to nothing (added in 0.5).
11. A chord's `name`, if it has one, is a name the score can print: its `quality` is one of the nineteen (R16), its `text` starts with that quality, and the alterations of its root and bass are -2 to 2 (0.7). It has a `bass` only when the chord's lowest note has that letter and alteration (added in 0.6). The name is left out of the JSON unless it prints.
12. A grace note (`Grace { pitch, written, long }`) sits at its main note's time with an order below zero: on each staff, every grace note is followed directly by the grace notes of the same time with orders up to -1, then by one note or chord of order 0 at that time; every other event has order 0; an appoggiatura stands alone at order -1. Grace notes add nothing to a bar's length (added in 0.7).
13. An ornament has exactly the neighbour notes its sign needs (above for a trill and a prall, below for a mordent, both for a turn), each on the next letter and at least a semitone away on the right side, and none of them a note of its own chord. It decorates a note, or a chord's highest note, that is struck and not held by a tie from the event before; and no chord that a trill is tied into holds its upper note (0.8). `above_signed` and `below_signed` are set only for a neighbour it has (0.12).
14. Fingers are 1 to 5, and a finger change is to another finger (0.8).
15. Each mark is at most once on an event, with at most one of staccato, staccatissimo, tenuto and portato, and one of accent and marcato. An accent, a marcato, `sfz` or tenuto is on an event that is struck: not a note, or a chord all of whose notes, held by a tie from before. A staccato, staccatissimo, portato or fermata is on an event that ties nothing on. A rest has no mark but a fermata (0.9). An arpeggio is on a chord of two notes or more that is struck and has no ornament (0.14).
16. A staff's `dynamics` are in order, one at a time, each at a time where an event of that staff's first voice starts or a hairpin of it ends; `one_hand` only on a part with two staves (0.9).
17. A staff's `hairpins` are in order, each longer than nothing, inside the staff, and do not overlap; `one_hand` only on a part with two staves (0.9). `arrives` lies the way the hairpin goes, and only where a dynamic of the staff starts at the hairpin's end (0.10).
18. A slur's `first` and `last` are two different notes or chords of its staff, in order, and both in one voice; the slurs of a voice are in order and do not overlap (0.9, 0.12).
19. `tempo_changes` are in order, do not overlap, and lie inside the piece; a `Rit` or `Accel` is longer than nothing and may start with the piece or on another change, the others come after the start; every tempo is 4 to 999 quarter notes a minute (0.9).
20. A voice's `tuplets` are in order, do not overlap, and each lies inside one bar. The written pieces that start inside one end inside it, fill it, and have its ratio; every other piece has none. The two numbers of a ratio go from 2 to 64 and differ. A length, in invariants 1 to 3 too, is the printed one times `time / notes` (0.12). A grace note's `written` has the ratio of its main note.
21. A hidden rest is on a staff with two voices, or in a free bar. Its written length, if it has one, is its length; without one it is a full-bar rest (invariant 7) (0.12).
22. Only a part with two staves has `pedals`. They are in order, lie inside the piece, are longer than nothing and do not overlap; one may start where the one before ends, a change. Only the last may lack its `up` (0.12).
23. A voice's `small` passages are in order, are not empty and do not overlap. Each starts where a written note or rest starts, and ends where one ends (0.12).
24. A staff's `octaves` are in order, are not empty and do not overlap. Each starts where a written note or rest of the first voice starts, ends where one ends, and no tie goes on over either place, unless the next line of the same kind goes on there. Meanwhile a second voice has only hidden rests (0.12).
25. A staff's `clefs` are in order, one at a place, each where a written note or rest of the first voice starts. They are `Treble` or `Bass`, and a guitar has none (0.12).
26. A voice's `trill_ends` are in order, each after a note or chord on which a trill sounds and from which it is not tied on. Each has one to four notes with ids of their own among those of the events, and none of them is held in that chord (0.12).
27. Every staff has the same repeat signs. Each `repeat_end` has one `repeat_start` since the `repeat_end` before it, except the first, which may have none; no `repeat_start` is without its end. No hairpin, slur, tempo bend, small passage, octave line or time the pedal is down goes on over a sign, but the pedal over a `repeat_start`. What is tied over a `repeat_end` is also in the first event of the section (0.13).
28. Every staff has the same endings. The endings of a section are two or more, right after each other and numbered from 1, after at least one bar of the section that is in none. The last bar of each but the last has `repeat_end`, and no other bar in them has a sign. What is tied over the start of the first is also in the first event of every other; nothing else, the pedal included, goes on into an ending (0.13).
29. Wherever two bars meet in the order played, the first ends where the second begins: its `offset` and length together are the `offset` of the second, or the time signature where that is 0. The last bar ends at its time signature, or before it by the length of the upbeat of the piece or of its last section. Free bars are left out (0.13).
30. Every staff has the same `segno`, `coda` and `jump`. A piece has at most one jump that goes back, one `segno`, one `coda`, one `Fine` and one `ToCoda`, and the last four only with the first. `Ds…` has a `segno`, at or before its own bar and in no ending, and `Dc…` has none. `…AlFine` has a `Fine`, `…AlCoda` a `ToCoda` and a `coda`, and a plain one either or neither. The jump is not inside a repeated section, but may be at its end. The `Fine` or `ToCoda` is in a bar that is played after the jump and before its bar comes again, and no note is tied over the `Fine`; the `coda` is the bar right behind the jump; every bar is played (0.13). For what goes over them, a jump and the places it goes to are like the repeat signs and endings of 27 and 28.
31. A staff's `words` are in order, one text at a place, each where a written note or rest of the first voice starts, and none is empty (0.13).
32. Every staff has the same `section` at the same bars, and none is empty (0.14).
33. A bar's `times` is 3 or more, and only a bar with `repeat_end` that is in no ending has one; every staff has the same (0.14).

**CS concept: immutability and pure functions.** Once built, a Core IR value is never changed; every transformation returns a new value. This is the coding rule taken from the study of Overtone and Leipzig, and it makes the two output steps independent and safe to test.

## Worked example

Two bars on one staff, chosen to exercise carrying, the key signature and the barline rule for accidentals. The notes are invented.

```
time 3/4
tempo 100
part vln violin

key G major {
  block 1..2 {
    vln: G4/4 F A | F=/8 G A F G4/4 |
  }
}
```

**1. Tokens** (bar 2 only): `NOTE(F=/8)` `NOTE(G)` `NOTE(A)` `NOTE(F)` `NOTE(G4/4)` `PIPE` `NEWLINE`.

**2. Syntax tree** (trivia omitted):

```
PIECE
  HEADER_ITEM   time 3/4
  HEADER_ITEM   tempo 100
  HEADER_ITEM   part vln violin
  KEY_SCOPE     G major
    BLOCK       1..2
      STAFF_LINE  vln
        BAR       G4/4 F A
        BAR       F=/8 G A F G4/4
```

**3. Static semantics.** `vln` resolves to the violin's one staff. Each bar sums to 3/4. Carrying fills in octave 4 and the lengths. Pitch resolution gives F-sharp in bar 1 from the key, and F-natural twice in bar 2: once written, once from the barline rule.

**4. Core IR and both outputs.** Time is in fractions of a whole note. MIDI ticks use 480 per quarter note, so a whole note is 1,920 ticks.

| Event | Time | Pitch | Length | Printed accidental | MIDI note | Start tick |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 0 | G4 | 1/4 | none | 67 | 0 |
| 2 | 1/4 | F-sharp 4 | 1/4 | none: in the key | 66 | 480 |
| 3 | 1/2 | A4 | 1/4 | none | 69 | 960 |
| 4 | 3/4 | F4 | 1/8 | natural | 65 | 1,440 |
| 5 | 7/8 | G4 | 1/8 | none | 67 | 1,680 |
| 6 | 1 | A4 | 1/8 | none | 69 | 1,920 |
| 7 | 9/8 | F4 | 1/8 | none: natural still in force | 65 | 2,160 |
| 8 | 5/4 | G4 | 1/4 | none | 67 | 2,400 |

The Core IR stores only the spelled pitch. The *Printed accidental* column is not stored: the engraving step works it out from the key and the earlier notes of the bar, with the same rule the resolver used.

**5. MusicXML** for events 2, 4 and 7, with 2 divisions per quarter note:

```xml
<attributes>
  <divisions>2</divisions>
  <key><fifths>1</fifths><mode>major</mode></key>
  <time><beats>3</beats><beat-type>4</beat-type></time>
  <clef><sign>G</sign><line>2</line></clef>
</attributes>
<!-- event 2: sounds F-sharp, no sign printed -->
<note><pitch><step>F</step><alter>1</alter><octave>4</octave></pitch>
  <duration>2</duration><type>quarter</type></note>
<!-- event 4: F-natural, natural sign printed -->
<note><pitch><step>F</step><octave>4</octave></pitch>
  <duration>1</duration><type>eighth</type><accidental>natural</accidental></note>
<!-- event 7: F-natural, no sign: the natural lasts the bar -->
<note><pitch><step>F</step><octave>4</octave></pitch>
  <duration>1</duration><type>eighth</type></note>
```

**6. MIDI.** A tempo event of 600,000 microseconds per quarter note (100 per minute), then a note-on and note-off pair for each event at the ticks above. The quarter note lasts 0.6 seconds, so event 4 sounds at 1.8 seconds.

## The two readings

A valid Core IR has two meanings, a score and a sound, defined as two functions from the Core IR. Defining them as functions, rather than as whatever the code happens to do, is what lets the paper state and test that they agree.

**CS concept: denotational semantics.** A *denotational* definition gives a program's meaning as a mathematical object, built from the meanings of its parts. zhiyin has two such meaning functions, one into scores and one into sound. The research claim of the white paper is that they can be designed together so that they always agree where they overlap.

**The sound reading in 0.1–0.2.** Each note becomes a key number, an onset and a length in seconds, with a fixed loudness (velocity 80) that dynamics change (R26) and marks add to (R25). With time t in whole notes and tempo T in quarter notes per minute:

```latex
\text{seconds}(t) = t \cdot 4 \cdot \frac{60}{T}
```

```latex
\text{key}(\text{letter}, \text{alter}, \text{octave}) = 12 \cdot (\text{octave} + 1) + \text{step}(\text{letter}) + \text{alter}
```

From 0.9 the tempo may change (R29). With changes at times t₁ < t₂ < … to tempos T₁, T₂, …, and T₀ from t₀ = 0, the seconds at t in the stretch that begins at tₖ add up the stretches before it:

```latex
\text{seconds}(t) = \sum_{i<k} (t_{i+1} - t_i) \cdot \frac{240}{T_i} + (t - t_k) \cdot \frac{240}{T_k}
```

Places in ticks do not change; the MIDI file has one tempo event for each change.

In a *rit.* or *accel.* (R30) of length L that goes from tempo T to wT, let x be the place in it from 0 to 1. The tempo and the seconds since it began are

```latex
T(x) = T \cdot \left(1 + (w^3 - 1)\,x\right)^{1/3}, \qquad \text{seconds}(x) = \frac{240\,L}{T} \cdot \frac{3}{2\,(w^3 - 1)} \left( \left(1 + (w^3 - 1)\,x\right)^{2/3} - 1 \right)
```

The MIDI file has one steady tempo for every thirty-second note of it, the exact average of the curve there, so both readings meet at every thirty-second. From 0.12 a new one starts at every note between two of them too, such as a triplet's, so they meet at every note.

In the key number, step is C 0, D 2, E 4, F 5, G 7, A 9, B 11. So F-sharp 4 is 12 × 5 + 5 + 1 = 66, and G9 is 127, the highest MIDI note.

**MIDI ticks.** A MIDI file counts time in ticks per quarter note (PPQ). Exact fractions only survive if every event lands on a whole tick. With lengths down to a double-dotted 64th note, the smallest step is 1/256 of a whole note, which 480 ticks per quarter cannot hold exactly. The proposed default is **960** ticks per quarter (3,840 per whole note): every plain length lands on a whole tick, and so do triplets and quintuplets. The notes of some other tuplets (0.12), such as seven in the time of four, start between two ticks: each place is rounded down to a whole tick, and a note lasts from the tick of its start to that of its end, so no gap or overlap comes of it. The Core IR and the score stay exact. The worked example above uses 480 only for readability.

**The score reading in 0.1–0.2.** A *lowering* to MusicXML: each `Duration` becomes a note type and dots, each `Pitch` a step, alteration and octave, each `KeySpan` a key signature given as a count of sharps or flats, each `Staff` its clef. MusicXML's `divisions` (units per quarter note) is computed from the shortest length used. Printed accidentals are computed here, not stored.

**Where the file ends (0.4).** The MIDI file ends where the score ends: the end-of-track of every track is at the end of the last bar, so a rest at the end of a piece is heard as silence (`C4/4 D E r` lasts 2.0 seconds at 120, not 1.5). A tied note is one note-on and one note-off, as long as all its pieces. The text dump of the file ends with a line `end <ticks>`.

**The pedal (0.12).** A `Pedal` becomes the usual pedal message, controller 64, 127 for down and 0 for up, on the part's track, in both MIDI files. The notes keep the lengths of their keys: whoever plays the file holds them until the pedal comes up. At one moment the order is: old notes end, pedal up, pedal down, new notes. In the text dump each is a line, `pedal pno down 0 up 2880`. `rustysynth` looks at the pedal once in every 64 samples, and would miss a change at one moment, so the sound file has the pedal down again 128 samples later, 3 thousandths of a second. The MIDI file is not changed.

**Free bars (0.12).** A note that ends before its free bar does, with nothing after it in its voice, sounds until the barline, in both MIDI files; with a staccato or portato dot it does not. What shortens it, the gap or the end of a slur, is measured by its written length and taken from the new end. In MusicXML it keeps its written `<duration>`, and a `<forward>` fills the rest of the bar for that voice. A MIDI file has no barlines, so a program that draws some may put them elsewhere after a free bar.

**Two sounds (0.10).** The sound reading above gives the **written** sound, `score.mid`: exactly what the text says. From 0.10 there is a second MIDI file, the **performance**, `performance.mid`: the same notes as a player gives them. Play in the playground, `zy play` and `zy piece.zy` use the performance. `Output` holds both, as `midi` and `performance`. The performance is on for every piece, except the final ritard, which `final-rit on` asks for (R32); the writer decides by what is written, because a rule steps aside for the marks named with it.

**The gap (0.10).** In the performance a plain note stops early by a quarter of its last written length, and by at most 1/8 of a second, as much as the end of a slur (R28):

```latex
\text{gap} = \min\left(\tfrac{1}{4} \cdot \text{last written length},\ \tfrac{1}{8}\ \text{s}\right)
```

A slurred note stays joined to the next, a tenuto note keeps its full length, and staccato, portato and the end of a slur keep the lengths they have in the written sound. A note under a fermata and a grace note have no gap. An accented note has one. On a tie only the end is shortened, and an ornament fills the shortened note. When grace notes take part of a note's time, the gap is a quarter of what they leave.

**High loud (0.10).** In the performance a note is one step of MIDI loudness louder for every two semitones above C4, and one softer for every two below, rounded toward C4:

```latex
\text{loudness} = \text{written} + \text{trunc}\left(\tfrac{\text{key} - 60}{2}\right)
```

So at `mf` (80), C5 is played at 86 and C3 at 74. The written loudness has its dynamics, hairpins, marks and slurs in it already. Grace notes and the notes of an ornament each follow their own pitch. The rules together never take a note below 30 or above 127, and a note already written softer than 30 keeps its loudness.

**The left hand under the melody (0.10).** In the performance a piano's left hand plays 8 steps softer, half a dynamic word, in every bar in which the right hand has a note of its own or one tied over. A left-hand note belongs to the bar it is printed in, with its grace notes and its ornament. Where the two hands have different dynamics or are in different hairpins (`p` in one hand only, or `f` in one hand and `p` in the other), the writer has set the balance and the rule steps aside, until both have the same again. Other instruments are left alone.

**Duration contrast (0.10).** In the performance long notes get a little longer and short ones a little shorter, and every bar keeps its length. All staves are read together: a bar is cut wherever a note starts, on any staff, and at its two ends. By how long a piece of the bar lasts, it changes by

| Lasts (ms) | 30 | 200 | 400 | 600 |
| --- | --- | --- | --- | --- |
| Changes by (ms) | 0 | -16.5 | -10.5 | 0 |

with straight lines between and no change outside. Then all pieces are stretched evenly, so that the bar lasts as long as before. The numbers are rule DDC 1 of Friberg, "Generative Rules for Music Performance" (1991). It is the tempo that bends, so the hands stay together and every note keeps its place in the bar. A bar of even notes does not change. A bar with a `rit`, an `accel`, a fermata or a new tempo after its start is left alone. The playground's Spotlight follows these tempos.

**Final ritard (0.10).** With `final-rit on` at the top of the file (R32), the performance of a piece of two bars or more slows down over the bar before the last one, from its tempo to exactly three quarters of it, along the curve of a `rit` (R30), and the last bar stays there. A piece of one bar keeps its tempo. The writer's own ending comes first: the rule does nothing if a `tempo`, `rit`, `accel`, `a-tempo` or fermata stands in the last two bars, on any staff, or a `rit` or `accel` ends just where they begin, or later. A `tempo` at the very start is the tempo of the piece, so in a piece of two bars it does not count. One that ends earlier changes nothing. A MIDI file cannot be slower than about 4 quarter notes a minute, so at `tempo 4` and `tempo 5` the piece cannot reach three quarters. There is no duration contrast in those two bars. Nothing is printed.

**The order played (0.13).** The score has each bar once; the sound has it as often as it is played. One pure function, `play_order`, gives the bars in the order they sound, each with its pass: a bar with `repeat_end` is followed by the section again, as often as its `times` says (0.14, R55), and then by the next bar. With endings, the section up to the first is played once for each, and each time the next ending follows it. After the last pass of the bar with a *D.C.* or *D.S.*, the bars from the beginning or the segno follow once each, with the last endings alone, up to the *Fine*, where the piece ends, or up to the *To Coda* or the jump itself, and then the bars behind the jump with their repeats. Everything that sounds uses it: `score.mid`, `performance.mid`, `zy play` and the playground. The sound of a piece is that of the same piece written out in this order (`unfold`), with three things to carry over where the music goes back. The dynamic and the tempo are the ones the place had the first time, not the ones the section ended with, and the same holds for the key, the time signature and the clef. A note tied into the first note of the section is one sound with it. The pedal is up. A later ending carries over what the bar before the first ending leaves, the ties included, and the coda what the bar with *To Coda* leaves. What is heard between two barlines is one bar: the end of a section and the upbeat it goes back to, or the two parts of a bar with a sign inside it. The bars of the sound are counted from 0 when the piece has an upbeat.

**The romantic style (0.12).** With `style romantic` at the top of the file (R45) the performance adds two rules. The numbers are ours, chosen by ear for Chopin.

*Leading in.* Where a dynamic is two words or more louder than the one before it, by *R*, the notes of the half bar before it grow toward it. At the share *x* of that stretch, from 0 to 1, a note is louder by

```latex
\lfloor 0.85 \cdot R \cdot x \rfloor
```

before its marks count. The stretch is half of the bar that ends at the dynamic, or that it stands in, and starts no earlier than the dynamic or the end of the hairpin before it. A hairpin that ends at the dynamic and is as long as the stretch or longer is the writer's own way, and a dynamic after `cresc { … } ff |` stays sudden; a shorter hairpin is replaced. Where both hands of a piano get the same dynamic, *R* is 8 smaller for the left hand, which then plays 16 softer than written, not 8, to the end of the bar in which the dynamic starts.

*A cadenza.* Eight or more small notes in a row in a free bar, in one voice, are one gesture. A rest among them does not count, and what a tie holds is one note. With *d* the loudness of the dynamic they start on, theirs goes evenly from 22 + 0.33 *d* to 28 + 0.55 *d* at the top, where the last `cresc` among them ends (or halfway), and to 33 + 0.14 *d* at the end, rounded down, in place of the dynamics and hairpins there. Of each four that are sixteenths or shorter the second and fourth are 3 *d* / 28 softer and the third *d* / 16, rounded down (12 and 7 at `ff`); marks add, and high notes are louder as everywhere else; nothing is softer than 30. Up to the end, or to the first `rit` in them, the speed is

```latex
1 + 0.8 \cdot \sin^2(90° \cdot u)
```

times what it was, with *u* going evenly from 0 to 1 at the top (halfway, if the top is not before the `rit`) and back, in one tempo for each thirty-second note, taken at its middle. With a `tempo`, `accel`, `a-tempo` or fermata before that place the speed stays as written. When two lines have a cadenza at the same time, the one that starts first says how fast.

**The agreement property.** Both readings must agree on which notes exist, when they start, how long they last and what pitch they sound. Drawn as a diagram, the two paths from a Core IR value to "a list of sounding notes" must give the same answer: directly through the sound reading, or through the score and a MusicXML reader. In CS terms this is a *commuting diagram*. It is also check 3 of the implementation plan: music21 reads zhiyin's MusicXML, and its notes are compared with the MIDI dump and the hand-written expected list. Every fixture runs it.

## How it extends

Each later version should add rules and types without changing the meaning of anything already written. Before 1.0 that is a goal, not a promise; from 1.0 it becomes the compatibility rule.

**Principles that keep extension additive.**

1. **Contextual keywords.** New keywords are special only at the start of a statement, so a piece that already uses `ornaments` as a part name keeps working now that `ornaments modern` exists. The eight dynamic words are the exception: they are reserved (R22).
2. **One general form for new marks.** A mark on one note, beyond the commonest few, is written `!name` (`!tr`, `!accent`, `!arpeggio`). Adding a mark adds a name, never new punctuation, so the lexer does not change. Two things are not `!` marks (decided December 22): fingering is `^` and a number, and dynamics are plain words. See "Fingering, dynamics and marks" below.
3. **Sum types that grow.** New kinds of event are new variants of `EventKind`, marked `#[non_exhaustive]` in Rust so that code outside the core must already handle "a kind I don't know".
4. **Room reserved in advance.** `Position.order`, the separate `Bar` list and the per-staff key timeline exist before the features that need them, so grace notes, free bars and transposing instruments add data rather than reshape it.
5. **Clear errors for the future.** A construct from a later version gets a specific message ("chords arrive in 0.5"), not a generic syntax error.
6. **From 1.0, a version line.** `zhiyin 1.0` at the top of a file says which rules apply. Changes that would alter the meaning of old files wait for a new *edition*, the mechanism Rust uses.

**Planned extensions.**

| Version | Grammar adds | Core IR adds |
| --- | --- | --- |
| 0.3 Rests | `r` and `R` as events (the hidden rest `_` came with voices, 0.12); an omitted staff becomes full-bar rests, with a hint | `EventKind::Rest { length, written, style }`, `RestStyle::{Normal, FullBar}`, and `Hidden` since 0.12 |
| 0.4 Ties | `~` after a note | `tied: Vec<Duration>` on a note: one sounding note, several written pieces (`written` is the first); accidentals carried through ties |
| 0.5 Piano and chords | `part pno piano` with `pno.rh:` and `pno.lh:`; `[G3 B D4]/2.`, `q`; ties per pitch; sound from a SoundFont (`let` moves to 0.6) | A `Chord` event with per-pitch ties; a part with two staves |
| 0.6 Named chords | \[C4 maj7 bass E\] (absolute roots, short quality names, alterations such as b9); the header line chord-symbols on; the marks !sym and !nosym | An optional written chord name on the chord, used only to print it; an interval speller that stacks chord tones by letter name |
| 0.7 Grace notes | `acciaccatura { … }` (short) and `appoggiatura { … }` (long) | `EventKind::Grace`, `Position.order` below zero; the `ornaments` setting |
| 0.8 Ornaments and piano fingering | `!tr`, `!mordent`, `!prall`, `!turn`; `^1` to `^5` | `Ornament` on a note or chord, with its neighbour notes worked out; the sound reading expands it. Fingering per pitch, which the sound reading ignores |
| 0.9 Expression | Slurs `( )`, dynamics as plain words (`p`, `mf`, `f`), `cresc { }`, articulations (`!accent`, `!sfz`), tempo words | `Mark`, `Direction` (a position and a scope) and `Span` (two ends); a tempo map instead of one tempo |
| 0.12 | `run 3/8 { }`, `block 32 free`, two voices, tuplets | Bars whose length differs from the time signature; several voices per staff |
| 0.13 | Repeat signs, endings, the upbeat, *D.C.* and *D.S.*; words such as *dolce* and *Più mosso* | The order the bars are played in; upbeats and short bars |
| 0.14 | Named phrases, `form`, `times`, `transpose` by interval | Phrase values; the laws of the composition algebra as property tests |
| 0.16 and later | Several parts and projects of several files (import piano), chord symbols, Roman numerals and Nashville numbers, drum staff, swing, lyrics | A harmony layer, unpitched events, a groove layer over the time map |

**Fingering, dynamics and marks (decided December 22).** Each form has one job:

| Written | Meaning | Applies to | Arrives |
| --- | --- | --- | --- |
| `^3` | Fingering | This note | 0.8 |
| `!tr`, `!turn`, `!accent`, `!marcato`, `!sfz` | How to play the note | This note | 0.8 ornaments, 0.9 the rest, 0.13 `!marcato` and `!staccatissimo` |
| `p`, `mf`, `f` | Dynamics | Everything from here on | 0.9 |

```
pno.rh: p A5/2^3 G/4 C6!tr
pno.lh: C4/8 A F^2 A C G E G
```

```ebnf
fingering = "^" FINGER [ "-" FINGER ] [ ":" ( "above" | "below" ) ] ;   (* touches its note, no space *)
FINGER    = "1" | "2" | "3" | "4" | "5" ;                                (* piano; other instruments come later *)
dynamic   = "ppp" | "pp" | "p" | "mp" | "mf" | "f" | "ff" | "fff" ;      (* stands alone in a bar, before the note it starts on *)
```

- **Fingering is optional.** The composer marks chosen notes; the compiler never adds or asks for any. It is never carried to the next note.
- **Placement.** The right hand's numbers print above the staff and the left hand's below, close to their notes. `^3:below` or `^2:above` overrides one.
- **Chords.** Each pitch has its own: `[C4^1 E^3 G^5]/2`.
- **Two fingers.** `G4/2^4-5` changes finger on a held note. With a trill, `D5/2!tr^2-3` names the two alternating fingers.
- **Score only.** Fingering never changes the sound. A finger the instrument does not have, such as `^6` on the piano, is an error.
- **Reserved words.** From 0.7, the eight dynamic words cannot name a chord or a part, so that no piece broke when dynamics arrived in 0.9. `!p` says that a dynamic is written without `!` (R22). `f F5/4` is "loud, then the note F": the capital is the note.
- **The accent moves.** The white paper's provisional `C5^` becomes `C5!accent`, so `^` only ever means a finger. Staccato `'` and tenuto `-` stay provisional.
- **Not scheduled yet.** Guitar, strings and brass need more: open strings, plucking fingers, string numbers, bowing, valves. Their spelling is not decided.

Settled at Gate A of 0.8: `^` and `!name` come in either order, and `~` last; a hyphen right after a finger number is always a finger change, so a tenuto `-` cannot be written there; Verovio draws finger changes and trill fingers from MusicXML when they are one text, `4-5`.

**Imports (decided November 22, arriving with baos in 0.17).** Imports come first in a file, Python style, and bao names are always qualified:

```ebnf
piece       = { import_line } { NL } { header_item NL { NL } } ( { top_item { NL } } | { staff_line } ) EOF ;
import_line = "import" NAME [ "as" NAME ] NL                       (* import lofi-kit as lk *)
            | "from" NAME "import" alias { "," alias } NL ;      (* from lofi-kit import boom-bap *)
alias       = NAME [ "as" NAME ] ;
qualified   = NAME "." NAME ;                                      (* lk.drums *)
```

An import anywhere but the top is an error. Names brought in with `from … import` enter the file's symbol table directly, so a clash with a part, a `let` name or another import is an error; there is no `import *`, because a bao that adds a name later must never change a piece that did not ask for it. The dot means two things, part and staff (`pno.rh`) or bao and name (`lk.drums`); the resolver tells them apart through the symbol table, and a name used as both is an error.

**Local files (decided December 4, arriving in 0.16).** The same `import_line` also loads files of the same project: `import piano` reads `piano.zy` from the project root (the folder holding the Baofile), and `from drums import groove-a` takes one name from `drums.zy`. A NAME is looked up among the project's files and the Baofile's baos; one that matches both is an error asking for a rename. Files share named phrases, `let` values and part declarations; a phrase keeps the key scope it was written in. An import loop is an error that names the files in it. Every file is also a complete piece, and the project's entry (`main.zy` by default) is named in the Baofile.

**Root and relative imports (decided December 4).** `import` and `from` look in the project root, then the Baofile's baos; `import_relative` and `from_relative` look in the importing file's folder. Subfolders are slash paths without the `.zy` extension, the last segment is the bound name, and `..` is allowed only in relative paths and never above the project root.

```ebnf
import_line = "import" path [ "as" NAME ] NL                        (* import parts/piano *)
            | "import_relative" rel_path [ "as" NAME ] NL         (* import_relative common *)
            | "from" path "import" alias { "," alias } NL           (* from parts/drums import fill *)
            | "from_relative" rel_path "import" alias { "," alias } NL ;
path        = NAME { "/" NAME } ;                                   (* from the project root, or a bao *)
rel_path    = { ".." "/" } NAME { "/" NAME } ;                      (* from this file's folder *)
alias       = NAME [ "as" NAME ] ;
```

Inside an import line `/` separates folders; it means a length only after a note, and an import line holds none. Two imports binding the same last segment are an error asking for `as`.

**CS concept: expression grammars and precedence.** From 0.14, operations make the grammar grow *expressions*: `verse then (chorus with bass) times 2`. An expression grammar needs *precedence* (which operator binds tighter) and *associativity* (how `a then b then c` groups). The usual tool is a *Pratt parser*, a small extension of recursive descent. Because `then` is associative and `with` is not commutative for the score, these choices are design questions, not only parsing ones; the white paper's composition laws should decide them.

## Open questions

Questions 1 to 5 must be settled before iteration 1; the rest can wait for the version named.

**Decided (November 22).**

- **Q1:** comments start with `//`.
- **Q2:** a newline ends a staff line.
- **Q4:** the first note of every staff line must state its octave and its length.
- **Q5:** bar ranges on blocks are optional. Unnamed blocks are numbered in order, and a range that is written is checked. This also prepares for named blocks and `form` in 0.14: a named block can be played several times, so it cannot own fixed bar numbers, and its bars are numbered from the form instead.

* **Q3:** a carried octave keeps the same octave number. In `A4/8 B C`, the `C` is C4; the checker hints when a carried octave makes a leap larger than a fifth.

All questions needed before iteration 2 are now settled.

| # | Question | Options | Recommendation | Needed by |
| --- | --- | --- | --- | --- |
| 1 | Comment syntax, since `#` is the sharp sign | `//`; `#` only after a space; `%` | `//`: no clash, and familiar to programmers | Iteration 1 |
| 2 | Do newlines end staff lines? | Newline-terminated; free layout with `pno.rh:` as the only separator | Newline-terminated: keeps the grammar LL(1), the carry reset obvious and diffs readable. A long line could continue on the next if that line starts with \` | \` |
| 3 | Carried octave: the same number, or the nearest note? | Same octave number, plus a hint on leaps over a fifth; nearest note, as LilyPond's relative mode does | Same number: simple and predictable for people and AI, at the cost of `B4 C` meaning C4 | Iteration 2 |
| 4 | Must the first note of a staff line state octave and length? | Required; defaults (octave 4, quarter note) | Required: a missing octave is more often a mistake than a choice | Iteration 2 |
| 5 | Are bar ranges on blocks required? | Required; optional and checked when present | Optional: the checker can number blocks itself, and ranges are a convenience | Iteration 2 |
| 6 | Spelling of the natural sign and double accidentals | `=` or `n`; `##` or `x`; Unicode ♯ ♭ ♮ accepted as aliases | `=` and `##` as written in this draft; aliases later. To be tested with the playground testers | 0.2 |
| 7 | Courtesy accidentals | Always computed; user control per note | Computed by rule in 0.2 (in the next bar, and in another octave in the same bar); a per-note override later | 0.2 |
| 8 | Header defaults (`time 4/4`, `tempo 120`) | Defaults; required | Defaults, shown as hints, so a first piece in the playground is one line | 0.1 |
| 9 | Order of staff lines in a block | Fixed, as declared; free, with the formatter sorting | Free in the source; the score always follows declaration order | 0.1 |
| 10 | Can a silent staff be omitted from a block? | Error; full-bar rests implied | Error until 0.3, then full-bar rests, with a hint (settled in 0.3: H0302; a block with no line at all stays an error) | 0.3 |
| 11 | Clef changes, such as a left hand that climbs high | Automatic; written `clef` directive | A written directive in a later version; fixed by instrument until then (settled in 0.12: R42) | After 0.5 |
| 12 | MIDI resolution | 480 or 960 ticks per quarter; computed per piece | 960 fixed: exact for every planned length | 0.1 |
| 13 | What an event id is derived from | Position; content; stored identifiers | Positional behind an opaque type in 0.x; durable ids before timing files in 0.19 | Before 0.19 |
| 14 | Do lyrics, chords and drums need changes to the lexer? | New tokens; reuse names and `!name` | Unknown until designed; noted so that no 0.x choice blocks them | 0.16 |
