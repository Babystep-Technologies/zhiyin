//! The browser build of `compile` (decided November 30, Q7).
//!
//! A thin adapter outside the core: plain WebAssembly exports, wrapped by the
//! hand-written `zhiyin.mjs`. The source goes in as UTF-8 bytes; the result
//! comes back as one JSON document (`musicxml`, `diagnostics`, and whether there
//! is a MIDI file) plus the MIDI bytes. `./verify` layer 10 requires every
//! output to be byte-identical to `zy build`.
//!
//! Protocol, as used by `zhiyin.mjs`:
//! 1. `zy_alloc(len)` returns a buffer; JavaScript writes the source into it.
//! 2. `zy_compile(ptr, len)` compiles it and keeps the result.
//! 3. `zy_free(ptr, len)` releases the source buffer.
//! 4. `zy_result_json_ptr/len` and `zy_result_midi_ptr/len` locate the result,
//!    which stays valid until the next `zy_compile`.
//!
//! Swap condition (spec): when the JavaScript interface grows beyond `compile`,
//! replace this crate and `zhiyin.mjs` with generated glue.

use std::cell::RefCell;

thread_local! {
    /// The last result: the JSON document and the MIDI bytes, if any.
    static RESULT: RefCell<(Vec<u8>, Vec<u8>)> = const { RefCell::new((Vec::new(), Vec::new())) };
}

/// Compiles `source` into the JSON document and the MIDI bytes the wrapper reads.
/// `midi` in the JSON says whether a MIDI file exists, since an empty buffer is ambiguous.
/// Serialised from the diagnostics themselves (not through `serde_json::Value`, which
/// sorts keys), so each diagnostic keeps the field order of `diagnostics.json`.
pub fn compile_to_parts(source: &str) -> (Vec<u8>, Option<Vec<u8>>) {
    #[derive(serde::Serialize)]
    struct Result<'a> {
        musicxml: &'a Option<String>,
        midi: bool,
        diagnostics: &'a [zhiyin::Diagnostic],
    }
    let out = zhiyin::compile(source);
    let json = serde_json::to_vec(&Result {
        musicxml: &out.musicxml,
        midi: out.midi.is_some(),
        diagnostics: &out.diagnostics,
    })
    .expect("the result always serialises");
    (json, out.midi)
}

/// Returns a buffer of `len` bytes for the caller to fill.
#[unsafe(no_mangle)]
pub extern "C" fn zy_alloc(len: usize) -> *mut u8 {
    let mut buffer = Vec::<u8>::with_capacity(len);
    let ptr = buffer.as_mut_ptr();
    std::mem::forget(buffer);
    ptr
}

/// Releases a buffer from `zy_alloc`.
///
/// # Safety
/// `ptr` must come from `zy_alloc(len)` with the same `len`, and not be freed twice.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn zy_free(ptr: *mut u8, len: usize) {
    drop(unsafe { Vec::from_raw_parts(ptr, 0, len) });
}

/// Compiles the UTF-8 source at `ptr..ptr+len` and keeps the result.
///
/// # Safety
/// `ptr..ptr+len` must be readable memory, such as a buffer from `zy_alloc`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn zy_compile(ptr: *const u8, len: usize) {
    let bytes = unsafe { std::slice::from_raw_parts(ptr, len) };
    let source = String::from_utf8_lossy(bytes);
    let (json, midi) = compile_to_parts(&source);
    RESULT.with(|r| *r.borrow_mut() = (json, midi.unwrap_or_default()));
}

#[unsafe(no_mangle)]
pub extern "C" fn zy_result_json_ptr() -> *const u8 {
    RESULT.with(|r| r.borrow().0.as_ptr())
}

#[unsafe(no_mangle)]
pub extern "C" fn zy_result_json_len() -> usize {
    RESULT.with(|r| r.borrow().0.len())
}

#[unsafe(no_mangle)]
pub extern "C" fn zy_result_midi_ptr() -> *const u8 {
    RESULT.with(|r| r.borrow().1.as_ptr())
}

#[unsafe(no_mangle)]
pub extern "C" fn zy_result_midi_len() -> usize {
    RESULT.with(|r| r.borrow().1.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn result_carries_all_three_fields() {
        let (json, midi) = compile_to_parts("melody: C4/1\n");
        let v: serde_json::Value = serde_json::from_slice(&json).unwrap();
        assert!(v["musicxml"].as_str().unwrap().contains("<score-partwise"));
        assert_eq!(v["midi"], true);
        assert_eq!(v["diagnostics"], serde_json::json!([]));
        assert_eq!(midi, zhiyin::compile("melody: C4/1\n").midi);
    }

    #[test]
    fn errors_give_no_score_and_their_diagnostics() {
        let (json, midi) = compile_to_parts("melody: C4/3\n");
        let v: serde_json::Value = serde_json::from_slice(&json).unwrap();
        assert!(v["musicxml"].is_null());
        assert_eq!(v["midi"], false);
        assert_eq!(v["diagnostics"][0]["code"], "E0103");
        assert!(midi.is_none());
    }

    #[test]
    fn the_exports_round_trip_on_the_host() {
        let source = "melody: C4/4 D E F\n";
        let ptr = zy_alloc(source.len());
        unsafe {
            std::ptr::copy_nonoverlapping(source.as_ptr(), ptr, source.len());
            zy_compile(ptr, source.len());
            zy_free(ptr, source.len());
        }
        let json =
            unsafe { std::slice::from_raw_parts(zy_result_json_ptr(), zy_result_json_len()) };
        assert_eq!(json, compile_to_parts(source).0.as_slice());
        assert!(zy_result_midi_len() > 0);
    }
}
