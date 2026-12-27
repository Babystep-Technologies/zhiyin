//! Contract 0.11, D6: `spec/errors.md` has every code the compiler can give, and each example there
//! gives exactly the message printed below it.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// No text can cause these: a bug in the compiler, and a Core IR document that is not valid.
const NOT_FROM_A_TEXT: [&str; 2] = ["E0000", "E0001"];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// One `### E0101` section: its code and the insides of its ```` ``` ```` fences, in order.
struct Section {
    code: String,
    fences: Vec<(String, String)>,
}

fn sections() -> Vec<Section> {
    let text = std::fs::read_to_string(root().join("spec/errors.md")).expect("spec/errors.md");
    let mut out: Vec<Section> = Vec::new();
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        if let Some(code) = line.strip_prefix("### ") {
            out.push(Section {
                code: code.to_string(),
                fences: Vec::new(),
            });
        } else if let Some(kind) = line.strip_prefix("```") {
            let inside: Vec<&str> = lines.by_ref().take_while(|l| *l != "```").collect();
            let section = out.last_mut().expect("an example belongs to a code");
            section.fences.push((kind.into(), inside.join("\n") + "\n"));
        }
    }
    out
}

/// Every code written as a string in the compiler's sources.
fn codes_of_the_compiler() -> BTreeSet<String> {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut codes = BTreeSet::new();
    for file in std::fs::read_dir(src).expect("src exists") {
        let text = std::fs::read_to_string(file.expect("an entry").path()).expect("a source");
        codes.extend(text.split('"').filter(|s| is_code(s)).map(String::from));
    }
    codes
}

fn is_code(s: &str) -> bool {
    s.len() == 5 && s.starts_with(['E', 'H']) && s[1..].bytes().all(|b| b.is_ascii_digit())
}

#[test]
fn every_code_is_there_once() {
    let listed: Vec<String> = sections().into_iter().map(|s| s.code).collect();
    let set: BTreeSet<String> = listed.iter().cloned().collect();
    assert_eq!(listed.len(), set.len(), "a code is there twice: {listed:?}");
    assert_eq!(set, codes_of_the_compiler());
}

#[test]
fn every_example_gives_its_message() {
    for Section { code, fences } in sections() {
        if NOT_FROM_A_TEXT.contains(&code.as_str()) {
            assert!(fences.is_empty(), "{code} has no example");
            continue;
        }
        let [(zy, source), (text, message)] = &fences[..] else {
            panic!("{code} needs an example and its message");
        };
        assert_eq!((zy.as_str(), text.as_str()), ("zy", "text"), "{code}");
        // A character that cannot be printed is shown by its picture.
        let out = zhiyin::compile(&source.replace('\u{2407}', "\u{7}"));
        let got: String = out
            .diagnostics
            .iter()
            .map(|d| {
                let help = d.help.as_ref().map(|h| format!("help: {h}\n"));
                let (line, column) = (d.line, d.column);
                let head = format!(
                    "{}: {:?} {line}:{column} {}\n",
                    d.code, d.severity, d.message
                );
                head + &help.unwrap_or_default()
            })
            .collect();
        assert_eq!(&got, message, "the example of {code}");
        assert!(got.starts_with(&code), "{code} shows another code");
        let compiles = out.musicxml.is_some();
        assert_eq!(
            compiles,
            code.starts_with('H'),
            "{code}: only a hint compiles"
        );
    }
}
