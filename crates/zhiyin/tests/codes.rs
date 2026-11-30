//! Contract 0.1, section 6 (Q4): every error a user can cause has a code.
//!
//! The compiler's sources may not contain a temporary "arrives in feature"
//! message, and the code E0000 appears exactly once: in the internal-error
//! path, for compiler bugs. The needles are built with `concat!` so that this
//! file never matches itself (it is not scanned anyway: only `src/` is).

use std::path::Path;

fn compiler_sources() -> Vec<(String, String)> {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files: Vec<_> = std::fs::read_dir(&src)
        .expect("src exists")
        .map(|e| e.expect("readable entry").path())
        .filter(|p| p.extension().is_some_and(|x| x == "rs"))
        .collect();
    files.sort();
    files
        .into_iter()
        .map(|p| {
            let text = std::fs::read_to_string(&p).expect("readable source");
            (p.display().to_string(), text)
        })
        .collect()
}

#[test]
fn no_temporary_arrives_in_feature_messages() {
    let needle = concat!("arrives in ", "feature");
    for (path, text) in compiler_sources() {
        assert!(!text.contains(needle), "{path} still says \"{needle}\"");
    }
}

#[test]
fn e0000_is_only_the_internal_error() {
    let needle = concat!("\"E00", "00\"");
    let uses: Vec<String> = compiler_sources()
        .into_iter()
        .flat_map(|(path, text)| {
            text.lines()
                .enumerate()
                .filter(|(_, l)| l.contains(needle))
                .map(|(n, l)| format!("{path}:{}: {}", n + 1, l.trim()))
                .collect::<Vec<_>>()
        })
        .collect();
    assert_eq!(
        uses.len(),
        1,
        "E0000 must appear once, for internal errors: {uses:#?}"
    );
}
