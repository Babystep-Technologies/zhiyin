//! Zhiyin's public entry point.
//!
//! `compile(source)` is the whole pipeline: the command line and the
//! WebAssembly build both call it, so they cannot disagree. Until F03 adds
//! the lexer and parser, only Core IR input (`lower_ir`) produces output.

use serde::Serialize;
use zy_ir::Piece;

/// How serious a diagnostic is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Error,
    Warning,
    Hint,
}

/// One error, warning or hint, as data.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Diagnostic {
    pub code: String,
    pub severity: Severity,
    /// 1-based line and column of the start of the problem.
    pub line: u32,
    pub column: u32,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub help: Option<String>,
}

/// Everything one compile produces.
#[derive(Debug, Clone, Default)]
pub struct Output {
    /// None when errors prevent a score.
    pub musicxml: Option<String>,
    /// A Standard MIDI File, or None.
    pub midi: Option<Vec<u8>>,
    /// The Core IR, for inspection and snapshots. None when errors prevent it.
    pub ir: Option<Piece>,
    pub diagnostics: Vec<Diagnostic>,
}

impl Output {
    pub fn diagnostics_json(&self) -> String {
        serde_json::to_string_pretty(&self.diagnostics).expect("diagnostics serialise")
    }
}

/// Compiles Zhiyin source text.
pub fn compile(_source: &str) -> Output {
    Output {
        diagnostics: vec![Diagnostic {
            code: "E0000".into(),
            severity: Severity::Error,
            line: 1,
            column: 1,
            message: "the parser arrives in feature F03".into(),
            help: None,
        }],
        ..Output::default()
    }
}

/// Lowers a Core IR document (JSON) to both readings. Used by harness fixtures
/// to test the output steps on their own, independent of the parser.
pub fn lower_ir(json: &str) -> Output {
    let error = |message: String| Output {
        diagnostics: vec![Diagnostic {
            code: "E0001".into(),
            severity: Severity::Error,
            line: 1,
            column: 1,
            message,
            help: None,
        }],
        ..Output::default()
    };
    let piece = match Piece::from_json(json) {
        Ok(p) => p,
        Err(e) => return error(format!("not a Core IR document: {e}")),
    };
    if let Err(e) = piece.validate() {
        return error(e.to_string());
    }
    lower(piece)
}

/// Produces both readings from a valid piece.
pub fn lower(piece: Piece) -> Output {
    Output {
        musicxml: Some(zy_musicxml::write(&piece)),
        midi: Some(zy_midi::write(&piece)),
        ir: Some(piece),
        diagnostics: Vec::new(),
    }
}

/// Builds a fixture input by file name: `input.zy` is compiled, `input.ir.json` is lowered.
pub fn build_file(path: &std::path::Path) -> std::io::Result<Output> {
    let text = std::fs::read_to_string(path)?;
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default();
    Ok(if name.ends_with(".ir.json") {
        lower_ir(&text)
    } else {
        compile(&text)
    })
}
