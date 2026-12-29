//! `zy help`: what the command can do, for people.

const COMMANDS: [(&str, &str); 4] = [
    (
        "check",
        "usage: zy check <piece.zy>

Prints the piece's errors, warnings and hints, and writes nothing.
Exits 0 when the piece has no errors, 1 when it has some, 2 when the file cannot be read.",
    ),
    (
        "play",
        "usage: zy play <piece.zy | 'notes'> [--soundfont <file.sf2>] [--out <file.wav>]

Plays a piece, or notes typed in single quotes: zy play 'C4/4 D E F'
The first time, it downloads the sounds (32 MB) and keeps them.
  --soundfont <file.sf2>  use these sounds instead
  --out <file.wav>        write a sound file, and play nothing",
    ),
    (
        "render",
        "usage: zy render <piece.zy> --out <folder>

Draws the score as SVG pictures, one for each page: score.svg, score-2.svg and so on.
It needs the program `verovio`, from https://www.verovio.org.",
    ),
    (
        "build",
        "usage: zy build <piece.zy> --out <folder>

Writes everything zhiyin makes from a piece into a folder: score.musicxml, score.mid (exactly as
written), performance.mid (as played), ir.json and diagnostics.json. This is for tests and tools;
for a score and a sound file beside the piece, use `zy <piece.zy>`.",
    ),
];

const ALL: &str = "zy: write music as text, get a score and a performance

  zy <piece.zy>              write piece.musicxml (the score) and piece.mid (the performance)
  zy <piece.zy> --written    the same, with the sound exactly as written
  zy check <piece.zy>        look for errors, and write nothing
  zy play <piece.zy>         play the piece
  zy play 'C4/4 D E F'       play notes, typed in single quotes
  zy render <piece.zy> --out <folder>
                             draw the score as SVG pictures
  zy build <piece.zy> --out <folder>
                             write every output, for tests and tools
  zy help <command>          more about one command
  zy --version               the version";

/// The help for everything, or for one command; `None` when there is no such command.
pub fn text(command: Option<&str>) -> Option<&'static str> {
    match command {
        None => Some(ALL),
        Some(name) => COMMANDS.iter().find(|c| c.0 == name).map(|c| c.1),
    }
}
