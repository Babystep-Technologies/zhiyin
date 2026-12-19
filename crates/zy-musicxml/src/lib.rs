//! The score reading: lowers a Core IR `Piece` to MusicXML 4.0 (partwise).
//!
//! Printed accidentals are decided here, not stored in the IR, by the same rule
//! the resolver used (A1–A4): a sign is printed where a note's alteration differs
//! from the one in force for its letter and octave in this bar (P1), and not
//! repeated while it stays in force (P2). Courtesy signs (K5, 0.2) are printed in
//! parentheses: a bar's first note after a bar that ended altered, and the same
//! letter in another octave after it was altered in the bar.

use num_integer::Integer;
use std::collections::{HashMap, HashSet};
use std::fmt::Write;
use zy_ir::{Clef, Letter, Mode, Piece, RestStyle, Time, midi_channel};

/// Lowers a piece to a MusicXML 4.0 document.
pub fn write(piece: &Piece) -> String {
    let mut out = String::new();
    out.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"no\"?>\n");
    out.push_str("<!DOCTYPE score-partwise PUBLIC \"-//Recordare//DTD MusicXML 4.0 Partwise//EN\" \"http://www.musicxml.org/dtds/partwise.dtd\">\n");
    out.push_str("<score-partwise version=\"4.0\">\n");
    if let Some(title) = &piece.title {
        let _ = writeln!(
            out,
            "  <work><work-title>{}</work-title></work>",
            escape(title)
        );
    }
    out.push_str("  <part-list>\n");
    for (i, part) in piece.parts.iter().enumerate() {
        let channel = midi_channel(i);
        let _ = writeln!(out, "    <score-part id=\"{}\">", escape(&part.id));
        let _ = writeln!(
            out,
            "      <part-name>{}</part-name>",
            escape(&part.instrument.name)
        );
        let _ = writeln!(
            out,
            "      <score-instrument id=\"{}-I1\"><instrument-name>{}</instrument-name></score-instrument>",
            escape(&part.id),
            escape(&part.instrument.name)
        );
        let _ = writeln!(
            out,
            "      <midi-instrument id=\"{}-I1\"><midi-channel>{}</midi-channel><midi-program>{}</midi-program></midi-instrument>",
            escape(&part.id),
            channel + 1,
            part.instrument.midi_program
        );
        out.push_str("    </score-part>\n");
    }
    out.push_str("  </part-list>\n");

    let divisions = divisions(piece);
    for part in &piece.parts {
        // One staff per part until two-staff instruments arrive in 0.5.
        let staff = &part.staves[0];
        let _ = writeln!(out, "  <part id=\"{}\">", escape(&part.id));
        let events = &staff.voices[0].events;
        let mut prev_time_sig = None;
        // Letters and octaves that ended the previous bar altered away from their
        // key, which earns a courtesy sign in the next bar (C1).
        let mut ended_altered: HashSet<(Letter, i8)> = HashSet::new();
        for bar in &staff.bars {
            let _ = writeln!(out, "    <measure number=\"{}\">", bar.number);
            // The key in force: the last span that starts at or before this bar.
            let key = staff
                .keys
                .iter()
                .rfind(|k| k.from_bar <= bar.number)
                .and_then(|k| k.key);
            let key_starts = staff.keys.iter().any(|k| k.from_bar == bar.number);
            if bar.number == 1 || prev_time_sig != Some(bar.time) || key_starts {
                out.push_str("      <attributes>\n");
                if bar.number == 1 {
                    let _ = writeln!(out, "        <divisions>{divisions}</divisions>");
                }
                if bar.number == 1 || key_starts {
                    // No key means C major, with no signature.
                    let (fifths, mode) = key.map_or((0, "major"), |k| {
                        (
                            k.fifths(),
                            if k.mode == Mode::Minor {
                                "minor"
                            } else {
                                "major"
                            },
                        )
                    });
                    let _ = writeln!(
                        out,
                        "        <key><fifths>{fifths}</fifths><mode>{mode}</mode></key>"
                    );
                }
                if bar.number == 1 || prev_time_sig != Some(bar.time) {
                    let _ = writeln!(
                        out,
                        "        <time><beats>{}</beats><beat-type>{}</beat-type></time>",
                        bar.time.beats, bar.time.unit
                    );
                }
                if bar.number == 1 {
                    let (sign, line) = match staff.clef {
                        Clef::Treble => ("G", 2),
                        Clef::Bass => ("F", 4),
                    };
                    let _ = writeln!(
                        out,
                        "        <clef><sign>{sign}</sign><line>{line}</line></clef>"
                    );
                }
                out.push_str("      </attributes>\n");
                prev_time_sig = Some(bar.time);
            }
            if bar.number == 1 {
                let _ = writeln!(out, "      <sound tempo=\"{}\"/>", piece.tempo);
            }
            let end = bar.start + bar.length;
            // Alteration in force per letter and octave; the barline resets it (A4).
            // A plain letter starts with the key's alteration (A1).
            let mut in_force: HashMap<(Letter, i8), i8> = HashMap::new();
            for event in events
                .iter()
                .filter(|e| e.at.time >= bar.start && e.at.time < end)
            {
                if let Some((pitch, written)) = event.kind.as_note() {
                    out.push_str("      <note>\n");
                    out.push_str("        <pitch>");
                    let _ = write!(out, "<step>{}</step>", pitch.letter.as_str());
                    if pitch.alter != 0 {
                        let _ = write!(out, "<alter>{}</alter>", pitch.alter);
                    }
                    let _ = writeln!(out, "<octave>{}</octave></pitch>", pitch.octave);
                    let _ = writeln!(
                        out,
                        "        <duration>{}</duration>",
                        ticks(written.value(), divisions)
                    );
                    out.push_str("        <voice>1</voice>\n");
                    let _ = writeln!(out, "        <type>{}</type>", type_name(written.base));
                    for _ in 0..written.dots {
                        out.push_str("        <dot/>\n");
                    }
                    let at = (pitch.letter, pitch.octave);
                    let from_key = key.map_or(0, |k| k.alter_for(pitch.letter));
                    let first_here = !in_force.contains_key(&at);
                    // C2: an earlier note of this letter, in another octave, was altered.
                    let other_octave_altered = in_force.iter().any(|(&(l, o), &a)| {
                        l == pitch.letter && o != pitch.octave && a != from_key
                    });
                    let current = in_force.insert(at, pitch.alter);
                    let sign = accidental_name(pitch.alter);
                    if current.unwrap_or(from_key) != pitch.alter {
                        // Required: the pitch differs from what a plain letter gives here.
                        let _ = writeln!(out, "        <accidental>{sign}</accidental>");
                    } else if first_here && (ended_altered.contains(&at) || other_octave_altered) {
                        // K5: a reminder, in parentheses.
                        let _ = writeln!(
                            out,
                            "        <accidental parentheses=\"yes\">{sign}</accidental>"
                        );
                    }
                    out.push_str("      </note>\n");
                } else if let Some((length, style, written)) = event.kind.as_rest() {
                    // Silence: no pitch, and no accidental state to update (L7).
                    out.push_str("      <note>\n");
                    out.push_str(match style {
                        RestStyle::FullBar => "        <rest measure=\"yes\"/>\n",
                        RestStyle::Normal => "        <rest/>\n",
                    });
                    let _ = writeln!(
                        out,
                        "        <duration>{}</duration>",
                        ticks(length, divisions)
                    );
                    out.push_str("        <voice>1</voice>\n");
                    if let Some(w) = written {
                        let _ = writeln!(out, "        <type>{}</type>", type_name(w.base));
                        for _ in 0..w.dots {
                            out.push_str("        <dot/>\n");
                        }
                    }
                    out.push_str("      </note>\n");
                }
            }
            ended_altered = in_force
                .iter()
                .filter(|&(&(l, _), &a)| a != key.map_or(0, |k| k.alter_for(l)))
                .map(|(&at, _)| at)
                .collect();
            out.push_str("    </measure>\n");
        }
        out.push_str("  </part>\n");
    }
    out.push_str("</score-partwise>\n");
    out
}

/// Divisions per quarter note: the smallest number that makes every length a whole number.
fn divisions(piece: &Piece) -> i64 {
    let mut d = 1i64;
    for part in &piece.parts {
        for staff in &part.staves {
            for voice in &staff.voices {
                for event in &voice.events {
                    let quarters = event.kind.length() * 4;
                    d = d.lcm(quarters.denom());
                }
            }
        }
    }
    d
}

fn ticks(length: Time, divisions: i64) -> i64 {
    let t = length * 4 * divisions;
    debug_assert!(t.is_integer());
    t.to_integer()
}

fn type_name(base: u8) -> &'static str {
    match base {
        1 => "whole",
        2 => "half",
        4 => "quarter",
        8 => "eighth",
        16 => "16th",
        32 => "32nd",
        _ => "64th",
    }
}

fn accidental_name(alter: i8) -> &'static str {
    match alter {
        -2 => "flat-flat",
        -1 => "flat",
        1 => "sharp",
        2 => "double-sharp",
        _ => "natural",
    }
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
