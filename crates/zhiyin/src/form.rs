//! Named blocks and the `form` line (contract 0.14, D3): which blocks are played, and in which order.
//! What comes out is a list of blocks as if each were typed out in its place, so nothing behind it needs to
//! know of a form.

use crate::resolve::edit_distance;
use crate::syntax::{Block, File, Form, FormItem, FormPart};
use crate::{Diagnostic, Severity, diagnostic, error};
use zy_ir::Span;

/// E0415: a form that does not fit its blocks.
fn wrong(source: &str, at: Span, message: String, help: String) -> Diagnostic {
    error(source, "E0415", at, message, Some(help))
}

/// Blocks that are printed once between repeat signs (contract 0.14, D6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Repeated {
    /// The first of them and the last, by their places in the order.
    pub first: usize,
    pub last: usize,
    /// How often they are played in all.
    pub times: u32,
    /// The word `times`.
    pub span: Span,
}

/// More blocks than any piece has; a form in brackets in brackets would soon ask for millions.
const MOST_BLOCKS: u64 = 1000;

/// Blocks as the score has them, one after the other.
#[derive(Default)]
struct Printed<'a> {
    blocks: Vec<&'a Block>,
    repeated: Vec<Repeated>,
}

impl<'a> Printed<'a> {
    fn of(items: &[FormItem], named: &impl Fn(&str) -> Option<&'a Block>) -> Self {
        let mut out = Printed::default();
        for item in items {
            let part = match &item.what {
                FormPart::Block(name, _) => Printed {
                    blocks: named(name).into_iter().collect(),
                    repeated: Vec::new(),
                },
                FormPart::Group(items, _) => Printed::of(items, named),
            };
            match item.times {
                None => out.add(&part),
                // A repeat inside a repeat cannot be printed, so it is written out.
                Some((times, _)) if part.has_signs() => (0..times).for_each(|_| out.add(&part)),
                Some((times, span)) => {
                    let first = out.blocks.len();
                    out.add(&part);
                    let last = (out.blocks.len()).saturating_sub(1);
                    out.repeated.push(Repeated {
                        first,
                        last,
                        times,
                        span,
                    });
                }
            }
        }
        out
    }

    fn add(&mut self, part: &Printed<'a>) {
        let before = self.blocks.len();
        self.blocks.extend(&part.blocks);
        self.repeated
            .extend(part.repeated.iter().map(|r| r.later(before)));
    }

    fn has_signs(&self) -> bool {
        let mut lines = self.blocks.iter().flat_map(|b| &b.lines);
        !self.repeated.is_empty() || lines.any(|l| !l.repeats.is_empty() || !l.endings.is_empty())
    }
}

impl Repeated {
    fn later(self, blocks: usize) -> Repeated {
        Repeated {
            first: self.first + blocks,
            last: self.last + blocks,
            ..self
        }
    }
}

/// How many blocks are played.
fn count(items: &[FormItem]) -> u64 {
    let of = |item: &FormItem| {
        let once = match &item.what {
            FormPart::Block(..) => 1,
            FormPart::Group(items, _) => count(items),
        };
        once.saturating_mul(item.times.map_or(1, |(n, _)| n.into()))
    };
    items.iter().map(of).fold(0, u64::saturating_add)
}

/// What `in_order` finds: the blocks as they are printed, those between repeat signs, and the hints.
type Order<'a> = (Vec<&'a Block>, Vec<Repeated>, Vec<Diagnostic>);

/// The blocks in the order they are played, and a hint for each that never is.
pub fn in_order<'a>(source: &str, file: &'a File) -> Result<Order<'a>, Vec<Diagnostic>> {
    let Some(form) = &file.form else {
        return Ok((file.blocks.iter().collect(), Vec::new(), Vec::new()));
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
    let played = Printed::of(&form.items, &named);
    let repeated = played.repeated.iter().map(|r| r.later(first.len()));
    let repeated = repeated.collect();
    // An upbeat behind another block is a mistake wherever it goes, and is reported there.
    let order = first.into_iter().chain(played.blocks);
    let order = order.chain(misplaced).collect();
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
    Ok((order, repeated, hints.collect()))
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
        } else if let Some(n) = crate::syntax::short_times(name) {
            let message = format!("`{name}` is written `times {n}`");
            let help = "such as `form verse times 2`, with the number after the name";
            diags.push(wrong(source, *at, message, help.into()));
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
    if diags.is_empty() && count(&form.items) > MOST_BLOCKS {
        diags.push(wrong(
            source,
            form.span,
            format!("this `form` plays more than {MOST_BLOCKS} blocks"),
            "make the numbers after `times` smaller".into(),
        ));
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
