//! The `zy` command.
//!
//! zy build <input.zy | input.ir.json> --out <dir>
//!     Writes score.musicxml, score.mid, ir.json and diagnostics.json into <dir>.
//!     Exits 1 when there are errors.

use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [cmd, input, flag, out] if cmd == "build" && flag == "--out" => {
            build(PathBuf::from(input), PathBuf::from(out))
        }
        _ => {
            eprintln!("usage: zy build <input.zy | input.ir.json> --out <dir>");
            ExitCode::from(2)
        }
    }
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
    for d in &output.diagnostics {
        eprintln!(
            "{}: {:?} {}:{} {}",
            d.code, d.severity, d.line, d.column, d.message
        );
    }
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

fn write_all(output: &zhiyin::Output, out: &std::path::Path) -> std::io::Result<()> {
    std::fs::create_dir_all(out)?;
    for name in ["score.musicxml", "score.mid", "ir.json"] {
        let _ = std::fs::remove_file(out.join(name));
    }
    std::fs::write(out.join("diagnostics.json"), output.diagnostics_json())?;
    if let Some(xml) = &output.musicxml {
        std::fs::write(out.join("score.musicxml"), xml)?;
    }
    if let Some(midi) = &output.midi {
        std::fs::write(out.join("score.mid"), midi)?;
    }
    if let Some(ir) = &output.ir {
        std::fs::write(out.join("ir.json"), ir.to_json())?;
    }
    Ok(())
}
