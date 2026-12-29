//! The `zy` command.
//!
//! zy <piece.zy> [--written]
//!     Writes piece.musicxml and piece.mid beside the source. The MIDI file is the performance, or
//!     with --written exactly what is written, for other music software. Writes nothing and exits 1
//!     when there are errors.
//! zy check <piece.zy>
//!     Prints the errors, warnings and hints, and writes nothing. Exits 1 when there are errors.
//! zy help [command], zy --version
//! zy build <input.zy | input.ir.json> --out <dir>
//!     Writes score.musicxml, score.mid (as written), performance.mid, ir.json and
//!     diagnostics.json into <dir>.
//!     Exits 1 when there are errors.
//! zy play <input.zy | 'notes'> [--soundfont <file.sf2>] [--out <file.wav>]
//!     Plays a file, or notes given as the argument: zy play 'C4/4 D E F'.
//!     Makes the sound with a SoundFont and plays it, or with --out writes the WAV file only.
//!     Exits 1 when there are errors; exits 2 when the sound cannot be made.
//! zy render <input.zy> --out <dir>
//!     Draws the score with the `verovio` program: score.svg, and score-2.svg and so on for
//!     later pages. Writes nothing and exits 1 when there are errors; exits 2 when the
//!     `verovio` program is missing.

mod help;
mod mordents;
mod play;

use std::ffi::OsStr;
use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [input] if input.ends_with(".zy") => beside(PathBuf::from(input), false),
        [input, flag] if input.ends_with(".zy") && flag == "--written" => {
            beside(PathBuf::from(input), true)
        }
        [cmd, input] if cmd == "check" => check(PathBuf::from(input)),
        [flag] if flag == "--version" || flag == "-V" => {
            println!("zy {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        [cmd] if cmd == "help" || cmd == "--help" || cmd == "-h" => help(None),
        [cmd, command] if cmd == "help" => help(Some(command)),
        [cmd, input, flag, out] if cmd == "build" && flag == "--out" => {
            build(PathBuf::from(input), PathBuf::from(out))
        }
        [cmd, input, flag, out] if cmd == "render" && flag == "--out" => {
            render(PathBuf::from(input), PathBuf::from(out))
        }
        [cmd, rest @ ..] if cmd == "play" && play::parse(rest).is_some() => {
            play::run(play::parse(rest).expect("parsed"))
        }
        _ => {
            eprintln!("usage: zy <piece.zy> [--written]");
            eprintln!("       zy check <piece.zy>");
            eprintln!("       zy build <input.zy | input.ir.json> --out <dir>");
            eprintln!("       zy render <input.zy> --out <dir>");
            eprintln!(
                "       zy play <input.zy | 'notes'> [--soundfont <file.sf2>] [--out <file.wav>]"
            );
            eprintln!("       zy help [command]");
            eprintln!("       zy --version");
            ExitCode::from(2)
        }
    }
}

fn help(command: Option<&str>) -> ExitCode {
    match help::text(command) {
        Some(text) => {
            println!("{text}");
            ExitCode::SUCCESS
        }
        None => {
            eprintln!(
                "zy has no command `{}`; `zy help` lists them",
                command.unwrap_or_default()
            );
            ExitCode::from(2)
        }
    }
}

/// `zy check`: the diagnostics alone.
fn check(input: PathBuf) -> ExitCode {
    let output = match zhiyin::build_file(&input) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("cannot read {}: {e}", input.display());
            return ExitCode::from(2);
        }
    };
    report(&output);
    if has_errors(&output) {
        return ExitCode::from(1);
    }
    eprintln!("{}: no errors", input.display());
    ExitCode::SUCCESS
}

/// `zy piece.zy`: the score and the sound beside the source, named after it (contract 0.10, D4).
fn beside(input: PathBuf, written: bool) -> ExitCode {
    let output = match zhiyin::build_file(&input) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("cannot read {}: {e}", input.display());
            return ExitCode::from(2);
        }
    };
    report(&output);
    if has_errors(&output) {
        return ExitCode::from(1);
    }
    let sound = if written {
        output.midi
    } else {
        output.performance
    };
    let (Some(xml), Some(sound)) = (output.musicxml, sound) else {
        eprintln!("nothing to write: {} has no music", input.display());
        return ExitCode::from(1);
    };
    for (extension, bytes) in [("musicxml", xml.into_bytes()), ("mid", sound)] {
        let file = input.with_extension(extension);
        if let Err(e) = std::fs::write(&file, bytes) {
            eprintln!("cannot write {}: {e}", file.display());
            return ExitCode::from(2);
        }
        eprintln!("wrote {}", file.display());
    }
    ExitCode::SUCCESS
}

fn build(input: PathBuf, out: PathBuf) -> ExitCode {
    let output = match zhiyin::build_file(&input) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("cannot read {}: {e}", input.display());
            return ExitCode::from(2);
        }
    };
    if let Err(e) = write_all(&output, &out) {
        eprintln!("cannot write to {}: {e}", out.display());
        return ExitCode::from(2);
    }
    report(&output);
    if output
        .diagnostics
        .iter()
        .any(|d| d.severity == zhiyin::Severity::Error)
    {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}

/// `zy render`: compile, then let Verovio draw the MusicXML as SVG pages.
fn render(input: PathBuf, out: PathBuf) -> ExitCode {
    let output = match zhiyin::build_file(&input) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("cannot read {}: {e}", input.display());
            return ExitCode::from(2);
        }
    };
    report(&output);
    let Some(xml) = output.musicxml.as_ref().filter(|_| !has_errors(&output)) else {
        // Nothing is drawn, and an older picture would be mistaken for this one's.
        remove_pages(&out);
        return ExitCode::from(1);
    };
    let work = std::env::temp_dir().join(format!("zy-render-{}", std::process::id()));
    let result = draw(xml, &work, &out);
    let _ = std::fs::remove_dir_all(&work);
    match result {
        Ok(pages) => {
            eprintln!(
                "drew {pages} {} in {}",
                if pages == 1 { "page" } else { "pages" },
                out.display()
            );
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(2)
        }
    }
}

/// Runs the `verovio` program on the score `source`.
fn verovio(source: &std::path::Path, args: &[&OsStr]) -> Result<(), String> {
    let run = std::process::Command::new("verovio")
        .arg(source)
        .args(args)
        .output();
    let run = match run {
        Ok(run) => run,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Err("zy render needs the `verovio` program, and it is not installed; get it from https://www.verovio.org and put it on your PATH".to_string());
        }
        Err(e) => return Err(format!("cannot run `verovio`: {e}")),
    };
    if !run.status.success() {
        return Err(format!(
            "`verovio` failed: {}",
            String::from_utf8_lossy(&run.stderr).trim()
        ));
    }
    Ok(())
}

/// Runs `verovio` on the MusicXML in a scratch folder, then moves the pages into `out`.
fn draw(xml: &str, work: &std::path::Path, out: &std::path::Path) -> Result<usize, String> {
    let io = |e: std::io::Error| format!("cannot write to {}: {e}", out.display());
    std::fs::create_dir_all(work).map_err(io)?;
    let source = work.join("score.musicxml");
    std::fs::write(&source, xml).map_err(io)?;
    // The ids in the SVG come from the score, not from chance: one score, one file.
    let svg = work.join("score.svg");
    let pages: [&OsStr; 4] = [
        "--all-pages".as_ref(),
        "--xml-id-checksum".as_ref(),
        "--outfile".as_ref(),
        svg.as_ref(),
    ];
    if let Some(signs) = mordents::missing_signs(xml) {
        let mei = work.join("score.mei");
        let as_mei = ["--output-to", "mei", "--xml-id-checksum", "--outfile"].map(OsStr::new);
        verovio(&source, &[&as_mei[..], &[mei.as_ref()]].concat())?;
        let read = std::fs::read_to_string(&mei).map_err(io)?;
        std::fs::write(&mei, mordents::with_signs(&read, &signs)).map_err(io)?;
        verovio(&mei, &pages)?;
    } else {
        verovio(&source, &pages)?;
    }
    // One page is score.svg; several are score_001.svg, score_002.svg, and so on.
    let mut pages: Vec<PathBuf> = std::fs::read_dir(work)
        .map_err(io)?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "svg"))
        .collect();
    pages.sort();
    if pages.is_empty() {
        return Err("`verovio` drew no pages".to_string());
    }
    std::fs::create_dir_all(out).map_err(io)?;
    remove_pages(out);
    for (i, page) in pages.iter().enumerate() {
        let name = if i == 0 {
            "score.svg".to_string()
        } else {
            format!("score-{}.svg", i + 1)
        };
        std::fs::copy(page, out.join(name)).map_err(io)?;
    }
    Ok(pages.len())
}

/// Removes the pages an earlier `zy render` left in `out`: `score.svg` and `score-<n>.svg`.
fn remove_pages(out: &std::path::Path) {
    let Ok(entries) = std::fs::read_dir(out) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let numbered = name
            .strip_prefix("score-")
            .and_then(|r| r.strip_suffix(".svg"))
            .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
        if name == "score.svg" || numbered {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

fn has_errors(output: &zhiyin::Output) -> bool {
    output
        .diagnostics
        .iter()
        .any(|d| d.severity == zhiyin::Severity::Error)
}

/// Every message, each with its advice on a line of its own (contract 0.11, Q13).
fn report(output: &zhiyin::Output) {
    for d in &output.diagnostics {
        eprintln!(
            "{}: {:?} {}:{} {}",
            d.code, d.severity, d.line, d.column, d.message
        );
        if let Some(help) = &d.help {
            eprintln!("  help: {help}");
        }
    }
}

fn write_all(output: &zhiyin::Output, out: &std::path::Path) -> std::io::Result<()> {
    std::fs::create_dir_all(out)?;
    for name in ["score.musicxml", "score.mid", "performance.mid", "ir.json"] {
        let _ = std::fs::remove_file(out.join(name));
    }
    std::fs::write(out.join("diagnostics.json"), output.diagnostics_json())?;
    if let Some(xml) = &output.musicxml {
        std::fs::write(out.join("score.musicxml"), xml)?;
    }
    if let Some(midi) = &output.midi {
        std::fs::write(out.join("score.mid"), midi)?;
    }
    if let Some(performance) = &output.performance {
        std::fs::write(out.join("performance.mid"), performance)?;
    }
    if let Some(ir) = &output.ir {
        std::fs::write(out.join("ir.json"), ir.to_json())?;
    }
    Ok(())
}
