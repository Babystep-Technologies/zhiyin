//! Named blocks and the `form` line (contract 0.14, D3): which blocks are played, and in which order.
//! What comes out is a list of blocks as if each were typed out in its place, so nothing behind it needs to
//! know of a form.

use crate::resolve::edit_distance;
use crate::syntax::{Block, File, Form};
use crate::{Diagnostic, Severity, diagnostic, error};
use zy_ir::Span;

/// E0415: a form that does not fit its blocks.
fn wrong(source: &str, at: Span, message: String, help: String) -> Diagnostic {
    error(source, "E0415", at, message, Some(help))
}

/// The blocks in the order they are played, and a hint for each that never is.
pub fn in_order<'a>(
    source: &str,
    file: &'a File,
) -> Result<(Vec<&'a Block>, Vec<Diagnostic>), Vec<Diagnostic>> {
    let Some(form) = &file.form else {
        return Ok((file.blocks.iter().collect(), Vec::new()));
    };
    let diags = mistakes(source, file, form);
    if !diags.is_empty() {
        return Err(diags);
    }
    let (upbeats, blocks): (Vec<&Block>, Vec<&Block>) = file.blocks.iter().partition(|b| b.upbeat);
    let (first, misplaced): (Vec<&Block>, Vec<&Block>) = upbeats
        .into_iter()
        .partition(|b| b.keyword_span == file.blocks[0].keyword_span);
    let named = |name: &str| blocks.iter().copied().find(|b| b.is_called(name));
    let played = form.names.iter().filter_map(|(name, _)| named(name));
    // An upbeat behind another block is a mistake wherever it goes, and is reported there.
    let order = first.into_iter().chain(played).chain(misplaced).collect();
    let never = blocks.iter().filter_map(|b| b.name.as_ref());
    let never = never.filter(|(name, _)| form.names.iter().all(|(n, _)| n != name));
    let hints = never.map(|(name, at)| {
        diagnostic(
            source,
            Severity::Hint,
            "H0402",
            *at,
            format!("the `form` never plays `{name}`"),
            Some(format!(
                "write `{name}` in the `form`, or take the block out"
            )),
        )
    });
    Ok((order, hints.collect()))
}

fn mistakes(source: &str, file: &File, form: &Form) -> Vec<Diagnostic> {
    if file.blocks.is_empty() {
        return vec![wrong(
            source,
            form.span,
            "a `form` puts blocks in order, and this piece has none".into(),
            "write the music in blocks with names, such as `block verse {`".into(),
        )];
    }
    let mut diags = Vec::new();
    let mut names: Vec<&str> = Vec::new();
    for block in file.blocks.iter().filter(|b| !b.upbeat) {
        match &block.name {
            None => diags.push(wrong(
                source,
                block.keyword_span,
                "with a `form`, every block has a name".into(),
                "such as `block verse {`, without bar numbers".into(),
            )),
            Some((name, at)) if names.contains(&name.as_str()) => {
                let other = (2..).map(|n| format!("{name}-{n}"));
                let mut other = other.filter(|o| !file.blocks.iter().any(|b| b.is_called(o)));
                let other = other.next().unwrap_or_default();
                diags.push(wrong(
                    source,
                    *at,
                    format!("there is a block called `{name}` already"),
                    format!("call this one something else, such as `{other}`"),
                ));
            }
            Some((name, _)) => names.push(name),
        }
    }
    // A block without a name may be the one that is missing here.
    let all_named = file.blocks.iter().all(|b| b.upbeat || b.name.is_some());
    let mut missing: Vec<&str> = Vec::new();
    for (name, at) in &form.names {
        if names.contains(&name.as_str()) || missing.contains(&name.as_str()) {
            continue;
        }
        missing.push(name);
        if name == "upbeat" {
            diags.push(wrong(
                source,
                *at,
                "the upbeat comes first by itself, so the `form` does not name it".into(),
                "take `upbeat` out".into(),
            ));
        } else if all_named {
            let lower = name.to_ascii_lowercase();
            // In a short name, two letters that differ make it another one.
            let near = |n: &&&str| {
                let most = if n.len().min(name.len()) < 4 { 1 } else { 2 };
                let differ = edit_distance(&lower, n);
                differ <= most && differ < n.len().min(name.len())
            };
            let nearest = names.iter().filter(near);
            let nearest = nearest.min_by_key(|n| edit_distance(&lower, n));
            let help = match nearest {
                Some(n) => format!("did you mean `{n}`?"),
                None => {
                    format!("write `block {lower} {{` and its music, or take `{name}` out")
                }
            };
            let message = format!("there is no block called `{name}`");
            diags.push(wrong(source, *at, message, help));
        }
    }
    // Each of them says where the music goes, and a piece with a *D.S.* has two or more: one mistake.
    let jumps = file.blocks.iter().flat_map(|b| &b.lines);
    if let Some(jump) = jumps.flat_map(|l| &l.jumps).min_by_key(|j| j.span.start) {
        let word = jump.word.as_str();
        diags.push(wrong(
            source,
            jump.span,
            format!("`{word}` does not go together with a `form`: both say what is played next"),
            "take it out, and write the order in the `form`".into(),
        ));
    }
    diags
}
