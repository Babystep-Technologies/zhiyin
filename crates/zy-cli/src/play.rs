//! `zy play` (contract 0.5, Revision 1, D17): compile, make the sound with the SoundFont, write a
//! WAV file, and hand it to the system player. The piece is a file, or notes typed in quotes.

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

/// The SoundFont `zy play` falls back on (D15).
const SOUNDFONT_NAME: &str = "GeneralUser-GS.sf2";
const SOUNDFONT_SHA256: &str = "9575028c7a1f589f5770fccc8cff2734566af40cd26ed836944e9a5152688cfe";
const SOUNDFONT_URL: &str = "https://raw.githubusercontent.com/mrbumpy409/GeneralUser-GS/97049183643d5fc5a9322a69c5b09efb667c6c3a/GeneralUser-GS.sf2";

/// What the command line asked for.
pub struct Request {
    pub input: PathBuf,
    pub soundfont: Option<PathBuf>,
    pub out: Option<PathBuf>,
}

/// Reads `zy play <input | notes> [--soundfont file] [--out file.wav]`.
pub fn parse(args: &[String]) -> Option<Request> {
    let (input, mut rest) = args.split_first()?;
    let mut request = Request {
        input: PathBuf::from(input),
        soundfont: None,
        out: None,
    };
    while let Some((flag, tail)) = rest.split_first() {
        let (value, tail) = tail.split_first()?;
        match flag.as_str() {
            "--soundfont" => request.soundfont = Some(PathBuf::from(value)),
            "--out" => request.out = Some(PathBuf::from(value)),
            _ => return None,
        }
        rest = tail;
    }
    Some(request)
}

/// The piece itself, when the argument is music and not a file: `zy play 'C4/4 D E F'`.
fn typed(input: &Path) -> Option<&str> {
    let text = input.to_str()?;
    // An argument ending in `.zy` is always a file (spec/cli.md, rule 1).
    if text.ends_with(".zy") || text.ends_with(".ir.json") || input.exists() {
        return None;
    }
    let mut chars = text.chars();
    let note = matches!(chars.next(), Some('A'..='G'))
        && matches!(chars.next(), Some('0'..='9' | '#' | 'b' | '='));
    (note || text.starts_with('[') || text.contains(char::is_whitespace)).then_some(text)
}

/// Compiles typed music. Notes alone are given the staff name a piece needs; positions in the
/// messages stay those of what was typed.
fn compile_typed(text: &str) -> zhiyin::Output {
    const STAFF: &str = "melody: ";
    let output = zhiyin::compile(text);
    let starts_with_notes = output.diagnostics.first().is_some_and(|d| {
        (d.line, d.column) == (1, 1) && matches!(d.code.as_str(), "E0104" | "E0105" | "E0207")
    });
    if !starts_with_notes {
        return output;
    }
    let mut output = zhiyin::compile(&format!("{STAFF}{text}"));
    for d in &mut output.diagnostics {
        if d.line == 1 {
            d.column = d.column.saturating_sub(STAFF.len() as u32).max(1);
        }
    }
    output
}

pub fn run(request: Request) -> ExitCode {
    let output = if let Some(text) = typed(&request.input) {
        compile_typed(text)
    } else {
        match zhiyin::build_file(&request.input) {
            Ok(o) => o,
            Err(e) => {
                eprintln!("cannot read {}: {e}", request.input.display());
                return ExitCode::from(2);
            }
        }
    };
    crate::report(&output);
    if crate::has_errors(&output) {
        return ExitCode::from(1);
    }
    let Some(midi) = output.performance.as_ref() else {
        eprintln!("nothing to play: {} has no music", request.input.display());
        return ExitCode::from(1);
    };
    // Never write the sound over the file it was made from.
    if let Some(out) = &request.out {
        let same = match (
            std::fs::canonicalize(out),
            std::fs::canonicalize(&request.input),
        ) {
            (Ok(a), Ok(b)) => a == b,
            _ => out == &request.input,
        };
        if same {
            eprintln!(
                "--out {} is the file being played; name a .wav file to write",
                out.display()
            );
            return ExitCode::from(2);
        }
    }
    let font = match soundfont(request.soundfont.as_deref()) {
        Ok(found) => found,
        Err(message) => {
            eprintln!("{message}");
            return ExitCode::from(2);
        }
    };
    let audio = match zy_synth::render(&font.0, midi) {
        Ok(a) => a,
        Err(message) => {
            eprintln!(
                "`{}` cannot be used as a SoundFont ({message}); name another .sf2 file with --soundfont",
                font.1
            );
            return ExitCode::from(2);
        }
    };
    let wav = zy_synth::wav(&audio);
    if let Some(out) = request.out {
        return match std::fs::write(&out, &wav) {
            Ok(()) => {
                eprintln!("wrote {}", out.display());
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("cannot write {}: {e}", out.display());
                ExitCode::from(2)
            }
        };
    }
    let file = std::env::temp_dir().join(format!("zy-play-{}.wav", std::process::id()));
    if let Err(e) = std::fs::write(&file, &wav) {
        eprintln!("cannot write {}: {e}", file.display());
        return ExitCode::from(2);
    }
    let played = play(&file);
    if played.is_ok() {
        let _ = std::fs::remove_file(&file);
        return ExitCode::SUCCESS;
    }
    eprintln!(
        "{}; the sound is in {}, play it with any audio player",
        played.err().unwrap_or_default(),
        file.display()
    );
    ExitCode::from(2)
}

/// Plays a WAV file with the first system player found, and waits for it to finish.
fn play(file: &Path) -> Result<(), String> {
    let players: Vec<(&str, Vec<String>)> = if cfg!(target_os = "macos") {
        vec![("afplay", vec![file.display().to_string()])]
    } else if cfg!(target_os = "windows") {
        vec![(
            "powershell",
            vec![
                "-NoProfile".into(),
                "-Command".into(),
                format!(
                    "(New-Object Media.SoundPlayer '{}').PlaySync()",
                    file.display()
                ),
            ],
        )]
    } else {
        vec![
            ("paplay", vec![file.display().to_string()]),
            ("aplay", vec!["-q".into(), file.display().to_string()]),
        ]
    };
    for (program, args) in &players {
        match Command::new(program).args(args).status() {
            Ok(status) if status.success() => return Ok(()),
            Ok(status) => return Err(format!("`{program}` stopped with {status}")),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => return Err(format!("cannot run `{program}`: {e}")),
        }
    }
    Err("no audio player was found (looked for afplay, paplay, aplay and PowerShell)".into())
}

/// The SoundFont's bytes: `--soundfont`, else `ZHIYIN_SOUNDFONT`, else the cache, downloaded on
/// first use (D17).
/// Returns the bytes and the file's name for messages.
fn soundfont(flag: Option<&Path>) -> Result<(Vec<u8>, String), String> {
    let named = flag
        .map(Path::to_path_buf)
        .or_else(|| std::env::var_os("ZHIYIN_SOUNDFONT").map(PathBuf::from));
    if let Some(path) = named {
        if path.as_os_str().is_empty() {
            return Err(
                "the sound file name is empty; name a .sf2 file with --soundfont".to_string(),
            );
        }
        if path.is_dir() {
            return Err(format!(
                "`{}` is a folder, not a file; name the .sf2 file with --soundfont",
                path.display()
            ));
        }
        let bytes = std::fs::read(&path).map_err(|_| {
            format!(
                "the sound file `{}` was not found; name a SoundFont with --soundfont, or leave \
                 it out and `zy play` fetches {SOUNDFONT_NAME} for you",
                path.display()
            )
        })?;
        // A SoundFont is a RIFF file of type `sfbk`.
        if bytes.len() < 12 || &bytes[..4] != b"RIFF" || &bytes[8..12] != b"sfbk" {
            return Err(format!(
                "`{}` is not a SoundFont; name a .sf2 file with --soundfont",
                path.display()
            ));
        }
        return Ok((bytes, path.display().to_string()));
    }
    let path = cache_path()?;
    if let Ok(bytes) = std::fs::read(&path) {
        // The copy kept from the first download must still be that file (D17).
        if zy_synth::sha256_hex(&bytes) != SOUNDFONT_SHA256 {
            return Err(format!(
                "the kept sound file `{}` is not the file zhiyin expects (it may be damaged); delete it and run again to fetch a fresh copy, or pass one with --soundfont",
                path.display()
            ));
        }
        return Ok((bytes, path.display().to_string()));
    }
    eprintln!(
        "fetching {SOUNDFONT_NAME} (32 MB) once, to {}",
        path.display()
    );
    let dir = path.parent().ok_or("no folder to keep the sound file in")?;
    std::fs::create_dir_all(dir).map_err(|e| format!("cannot make {}: {e}", dir.display()))?;
    let part = path.with_extension("part");
    let status = Command::new("curl")
        .args([
            "--fail",
            "--location",
            "--silent",
            "--show-error",
            "--output",
        ])
        .arg(&part)
        .arg(SOUNDFONT_URL)
        .status()
        .map_err(|_| {
            format!(
                "the sound file is not installed and `curl` is not available to fetch it; \
                 download {SOUNDFONT_NAME} yourself and pass it with --soundfont"
            )
        })?;
    if !status.success() {
        let _ = std::fs::remove_file(&part);
        return Err(format!(
            "could not download {SOUNDFONT_NAME}; check your connection, or pass a SoundFont with --soundfont"
        ));
    }
    let bytes = std::fs::read(&part).map_err(|e| format!("cannot read the download: {e}"))?;
    if zy_synth::sha256_hex(&bytes) != SOUNDFONT_SHA256 {
        let _ = std::fs::remove_file(&part);
        return Err(format!(
            "the downloaded {SOUNDFONT_NAME} is not the file zhiyin expects, so it was thrown away"
        ));
    }
    std::fs::rename(&part, &path).map_err(|e| format!("cannot keep the download: {e}"))?;
    Ok((bytes, path.display().to_string()))
}

/// Where the SoundFont is kept: `$XDG_CACHE_HOME/zhiyin`, else `~/.cache/zhiyin`.
fn cache_path() -> Result<PathBuf, String> {
    let base = std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME")
                .or_else(|| std::env::var_os("USERPROFILE"))
                .map(|h| PathBuf::from(h).join(".cache"))
        })
        .ok_or("cannot tell where to keep the sound file; pass one with --soundfont")?;
    Ok(base.join("zhiyin").join(SOUNDFONT_NAME))
}
