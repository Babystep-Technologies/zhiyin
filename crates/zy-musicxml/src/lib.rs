//! The score reading: lowers a Core IR `Piece` to MusicXML 4.0 (partwise).
//!
//! Printed accidentals are decided here, not stored in the IR, by the same rule
//! the resolver used (A1–A4): a sign is printed where a note's alteration differs
//! from the one in force for its letter and octave in this bar (P1), and not
//! repeated while it stays in force (P2). Courtesy signs (K5, 0.2) are printed in
//! parentheses: a bar's first note after a bar that ended altered, and the same
//! letter in another octave after it was altered in the bar.

mod beams;
mod voices;

use beams::{Beams, beam_bars, beam_group, mark_tuplets};
use num_integer::Integer;
use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
use std::fmt::Write;
use voices::{print_signs, share_staff};
use zy_ir::{
    Bar, ChordName, Clef, ClefChange, Duration, Dynamic, Event, EventKind, Finger, Hairpin,
    HairpinKind, Jump, Mark, Mode, Octave, Ornament, Part, Piece, Pitch, PitchClass, Place,
    RestStyle, Sign, Slur, Staff, TempoKind, TempoMark, Time, Voice, Words, is_a_join,
    later_endings, midi_channel,
};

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
    let mut tempos = printed_tempos(piece);
    for part in &piece.parts {
        // A piano has two staves in one part (R12); every staff has the same bars and keys.
        let staff = &part.staves[0];
        let multi = part.staves.len() > 1;
        let _ = writeln!(out, "  <part id=\"{}\">", escape(&part.id));
        // By staff, then by voice.
        let all_slots: Vec<Vec<Vec<Placed>>> = part
            .staves
            .iter()
            .enumerate()
            .map(|(si, s)| {
                let voices = s.voices.iter().enumerate().map(|(vi, voice)| {
                    let mut placed = slots(voice, &s.bars, &s.slurs, voice_number(part, si, vi));
                    for p in &mut placed {
                        let is_grace = matches!(p.what, Slot::Grace { .. });
                        p.is_small = !is_grace && voice.small.iter().any(|s| s.contains(p.at));
                        let line = s.octaves.iter().filter(|_| vi == 0);
                        let mut over = line.filter(|l| l.from <= p.at && p.at < l.to);
                        p.octave = over.next().map(|l| l.sounds);
                    }
                    beam_bars(&s.bars, &voice.tuplets, &mut placed);
                    mark_tuplets(&voice.tuplets, &mut placed);
                    placed
                });
                let mut voices = voices.collect::<Vec<_>>();
                share_staff(&mut voices);
                print_signs(s, &mut voices);
                voices
            })
            .collect();
        // Each staff's clefs, and its lines for an octave, still to print.
        let (first_clefs, clefs): (Vec<Clef>, Vec<Vec<ClefChange>>) =
            part.staves.iter().map(Staff::printed_clefs).unzip();
        let mut clefs: Vec<VecDeque<ClefChange>> = clefs.into_iter().map(Into::into).collect();
        let staves = part.staves.iter().zip(&all_slots).enumerate();
        let mut octaves: Vec<VecDeque<OctaveSign>> = staves
            .map(|(si, (staff, slots))| octave_signs(staff, &slots[0], multi.then_some(si)))
            .collect();
        // Each staff's dynamics and hairpins still to print, first ones last.
        let (mut directions, joined) = printed_directions(part, divisions);
        let mut lower = for_lower_voices(part, &mut directions);
        let mut pedals = printed_pedals(part);
        let mut prev_time_sig = None;
        for (n, bar) in staff.bars.iter().enumerate() {
            let next = staff.bars.get(n + 1);
            let is_next = |k: Option<u32>| next.is_some_and(|b| b.ending == k);
            // The bracket of an ending: its first bar and its last, on which it stays open if the music
            // goes on (contract 0.13, D2).
            let ending = |kind: &str| {
                let number = bar.ending.unwrap_or_default();
                format!("<ending number=\"{number}\" type=\"{kind}\"/>")
            };
            let ending_starts = bar.ending.is_some()
                && !(n.checked_sub(1)).is_some_and(|b| staff.bars[b].ending == bar.ending);
            let ending_stops = bar.ending.is_some() && !is_next(bar.ending);
            // The upbeat, and the rest of a bar that a sign cuts, are not counted (contract 0.13, D3).
            let implicit = match bar.offset > Time::from_integer(0) {
                true => " implicit=\"yes\"",
                false => "",
            };
            let number = bar.number;
            let _ = writeln!(out, "    <measure number=\"{number}\"{implicit}>");
            if bar.repeat_start {
                out.push_str("      <barline location=\"left\"><bar-style>heavy-light</bar-style><repeat direction=\"forward\"/></barline>\n");
            }
            if ending_starts {
                let start = ending("start");
                let _ = writeln!(out, "      <barline location=\"left\">{start}</barline>");
            }
            // The key in force: the last span that starts at or before this bar.
            let key = staff
                .keys
                .iter()
                .rfind(|k| k.from_bar as usize <= n + 1)
                .and_then(|k| k.key);
            let key_starts = staff.keys.iter().any(|k| k.from_bar as usize == n + 1);
            let clef_starts = clefs.iter().flatten().any(|c| c.at == bar.start);
            if n == 0 || prev_time_sig != Some(bar.time) || key_starts || clef_starts {
                out.push_str("      <attributes>\n");
                if n == 0 {
                    let _ = writeln!(out, "        <divisions>{divisions}</divisions>");
                }
                if n == 0 || key_starts {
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
                if n == 0 || prev_time_sig != Some(bar.time) {
                    let _ = writeln!(
                        out,
                        "        <time><beats>{}</beats><beat-type>{}</beat-type></time>",
                        bar.time.beats, bar.time.unit
                    );
                }
                if n == 0 && multi {
                    let _ = writeln!(out, "        <staves>{}</staves>", part.staves.len());
                }
                if n == 0 {
                    for (si, clef) in first_clefs.iter().enumerate() {
                        out.push_str(&clef_xml(*clef, multi.then_some(si), false));
                    }
                }
                // A new clef that comes with the bar: engravers draw it before the barline.
                for (si, clefs) in clefs.iter_mut().enumerate() {
                    while let Some(c) = clefs.pop_front_if(|c| c.at <= bar.start) {
                        // The small notes that end a trill would be drawn after it: then it goes behind the barline.
                        let voices = &part.staves[si].voices;
                        let behind = voices.iter().any(|v| v.trill_ends_at(bar.start));
                        out.push_str(&clef_xml(c.clef, multi.then_some(si), behind));
                    }
                }
                out.push_str("      </attributes>\n");
                prev_time_sig = Some(bar.time);
            }
            if n == 0 {
                let _ = writeln!(out, "      <sound tempo=\"{}\"/>", decimal(piece.tempo));
            }
            // Where the music goes is said once, above the first staff (contract 0.13, D4).
            let is_first = std::ptr::eq(part, &piece.parts[0]);
            // The box starts at the barline: in the middle over it, it can lie on a dynamic.
            if let Some(name) = bar.section.as_ref().filter(|_| is_first) {
                let staff = if multi { "<staff>1</staff>" } else { "" };
                let _ = writeln!(
                    out,
                    "      <direction placement=\"above\"><direction-type><rehearsal enclosure=\"square\" halign=\"left\">{}</rehearsal></direction-type>{staff}</direction>",
                    escape(name)
                );
            }
            if is_first && bar.segno {
                out.push_str(&jump_xml("<segno/>", "segno=\"segno\"", multi));
            }
            if is_first && bar.coda {
                out.push_str(&jump_xml("<coda/>", "coda=\"coda\"", multi));
            }
            // What each voice has in this bar. One that is hidden all bar is not written, unless it
            // carries the staff's dynamics or nothing else is there.
            let end = bar.start + bar.length;
            let mut written: Vec<(usize, usize)> = Vec::new();
            for (si, voices) in all_slots.iter().enumerate() {
                let shows = |(vi, slots): (usize, &Vec<Placed>)| {
                    let mut here = slots.iter().filter(|s| s.at >= bar.start && s.at < end);
                    let here_too = |at: Time| at >= bar.start && at < end;
                    let carries = || {
                        directions[si].iter().any(|d| here_too(d.0))
                            || clefs[si].iter().any(|c| here_too(c.at))
                    };
                    (here.any(|s| !s.is_hidden()) || vi == 0 && carries()).then_some((si, vi))
                };
                let before = written.len();
                written.extend(voices.iter().enumerate().filter_map(shows));
                if written.len() == before {
                    written.push((si, 0));
                }
            }
            // The pedal's signs of this bar, by the voice they are written with: one that has a note or
            // rest starting there, of the last staff if it can be, or the last staff's first one.
            let mut signs: Vec<VecDeque<PedalSign>> =
                written.iter().map(|_| VecDeque::new()).collect();
            while let Some(sign) = pedals.pop_front_if(|p| p.at < end || p.closes(end)) {
                let starts = |&(si, vi): &(usize, usize)| {
                    all_slots[si][vi].iter().any(|s| s.at == sign.at) && !sign.closes(end)
                };
                let last = |&(si, _): &(usize, usize)| si + 1 == part.staves.len();
                let host = (written.iter().position(|w| last(w) && starts(w)))
                    .or_else(|| written.iter().position(starts))
                    .or_else(|| written.iter().position(last));
                signs[host.unwrap_or(0)].push_back(sign);
            }
            for (nth, &(si, vi)) in written.iter().enumerate() {
                if nth > 0 {
                    let _ = writeln!(
                        out,
                        "      <backup><duration>{}</duration></backup>",
                        ticks_from(bar.start, bar.length, divisions)
                    );
                }
                let slots = &all_slots[si][vi];
                let voice_no = voice_number(part, si, vi);
                let staff_tag = if multi {
                    format!("        <staff>{}</staff>\n", si + 1)
                } else {
                    String::new()
                };
                let in_bar = || slots.iter().filter(|e| e.at >= bar.start && e.at < end);
                // Where this voice ends: in a free bar perhaps before the bar does.
                let filled = in_bar().map(|e| e.at + e.length()).max().unwrap_or(end);
                for slot in in_bar() {
                    // Before the grace notes at this place, and all that is above or below it.
                    while vi == 0
                        && let Some(c) = clefs[si].pop_front_if(|c| c.at <= slot.at)
                    {
                        let clef = clef_xml(c.clef, multi.then_some(si), false);
                        let _ = write!(out, "      <attributes>\n{clef}      </attributes>\n");
                    }
                    while vi == 0
                        && let Some(sign) = octaves[si].pop_front_if(|o| o.at <= slot.at)
                    {
                        out.push_str(&sign.xml);
                    }
                    // Before the grace notes, which are at their main note's time.
                    // A tempo may change while the top staff holds a note: it stands before that
                    // note, with the way to its place.
                    let next = in_bar().map(|e| e.at).find(|at| *at > slot.at);
                    while let Some(tempo) = tempos.pop_front_if(|t| t.at < next.unwrap_or(end)) {
                        out.push_str(&tempo.direction(ticks(tempo.at - slot.at, divisions)));
                    }
                    while let Some(sign) =
                        signs[nth].pop_front_if(|p| p.at < next.unwrap_or(filled))
                    {
                        out.push_str(&sign.direction(slot.at, divisions, part.staves.len()));
                    }
                    // A dynamic that shares its sign with an `sfz` waits for the note itself.
                    let is_grace = matches!(slot.what, Slot::Grace { .. });
                    while let Some((_, _, direction)) = directions[si].pop_if(|(at, order, _)| {
                        *at < slot.at || *at == slot.at && !(is_grace && *order >= Order::WithSfz)
                    }) {
                        out.push_str(&direction);
                    }
                    if let Some(harmony) = &slot.harmony {
                        out.push_str(harmony);
                    }
                    if let Slot::Note {
                        pitch,
                        written,
                        tie_start,
                        tie_stop,
                        chord,
                        ornament,
                        finger,
                        marks,
                    } = slot.what
                    {
                        let marks = Printed {
                            tuplet: slot.tuplet,
                            ..marks
                        };
                        let in_time = time_modification(written);
                        if let Some(direction) = lower.remove(&(si, vi, slot.at)) {
                            out.push_str(&direction);
                        }
                        if marks.sfz && !joined[si].contains(&(vi, slot.at)) {
                            let staff = if multi {
                                format!("<staff>{}</staff>", si + 1)
                            } else {
                                String::new()
                            };
                            let mut places = sfz_places(part, slot.at).into_iter();
                            let place = places.find(|p| p.0 == si).map_or("below", |p| p.1);
                            let voice = sfz_voice(part, si, slot.at);
                            let _ = writeln!(
                                out,
                                "      <direction placement=\"{place}\"><direction-type><dynamics><sfz/></dynamics></direction-type>{voice}{staff}</direction>"
                            );
                        }
                        out.push_str("      <note>\n");
                        if chord {
                            out.push_str("        <chord/>\n");
                        }
                        out.push_str("        <pitch>");
                        let _ = write!(out, "<step>{}</step>", pitch.letter.as_str());
                        if pitch.alter != 0 {
                            let _ = write!(out, "<alter>{}</alter>", pitch.alter);
                        }
                        let _ = writeln!(out, "<octave>{}</octave></pitch>", pitch.octave);
                        let _ = writeln!(
                            out,
                            "        <duration>{}</duration>",
                            ticks_from(slot.at, written.value(), divisions)
                        );
                        if tie_stop {
                            out.push_str("        <tie type=\"stop\"/>\n");
                        }
                        if tie_start {
                            out.push_str("        <tie type=\"start\"/>\n");
                        }
                        let _ = writeln!(out, "        <voice>{voice_no}</voice>");
                        out.push_str(&type_xml(written, slot.is_small));
                        for _ in 0..written.dots {
                            out.push_str("        <dot/>\n");
                        }
                        out.push_str(&slot.sign);
                        out.push_str(&in_time);
                        write_stem(&mut out, slot.stem, written);
                        out.push_str(&staff_tag);
                        write_beams(&mut out, &slot.beams);
                        write_notations(
                            &mut out,
                            (tie_start, tie_stop),
                            ornament.map(|o| (o, slot.small)),
                            finger,
                            slot.side(si),
                            slot.stem,
                            marks,
                        );
                        out.push_str("      </note>\n");
                    } else if let Slot::Grace {
                        pitch,
                        written,
                        slash,
                        finger,
                        ends_trill,
                    } = slot.what
                    {
                        // A grace note (contract 0.7, D8): no duration; its sign follows the
                        // usual rules, in written order (D4). One that ends a trill takes its time
                        // from that note (0.12, D10); how much is for the sound, so 20% only says so.
                        out.push_str("      <note>\n");
                        out.push_str(match (slash, ends_trill) {
                            (true, _) => "        <grace slash=\"yes\"/>\n",
                            (_, true) => "        <grace steal-time-previous=\"20\"/>\n",
                            _ => "        <grace/>\n",
                        });
                        out.push_str("        <pitch>");
                        let _ = write!(out, "<step>{}</step>", pitch.letter.as_str());
                        if pitch.alter != 0 {
                            let _ = write!(out, "<alter>{}</alter>", pitch.alter);
                        }
                        let _ = writeln!(out, "<octave>{}</octave></pitch>", pitch.octave);
                        let _ = writeln!(out, "        <voice>{voice_no}</voice>");
                        out.push_str(&type_xml(written, false));
                        for _ in 0..written.dots {
                            out.push_str("        <dot/>\n");
                        }
                        out.push_str(&slot.sign);
                        write_stem(&mut out, slot.stem, written);
                        out.push_str(&staff_tag);
                        write_beams(&mut out, &slot.beams);
                        write_notations(
                            &mut out,
                            (false, false),
                            None,
                            finger,
                            slot.side(si),
                            slot.stem,
                            Printed::default(),
                        );
                        out.push_str("      </note>\n");
                    } else if let Slot::Rest {
                        length,
                        style,
                        written,
                        fermata: has_fermata,
                    } = slot.what
                    {
                        // Silence: no pitch, and no accidental state to update (L7).
                        out.push_str(match style {
                            RestStyle::Hidden => "      <note print-object=\"no\">\n",
                            _ => "      <note>\n",
                        });
                        // Without a `<type>`, only this can say that it is small.
                        if slot.is_small && written.is_none() {
                            out.push_str("        <cue/>\n");
                        }
                        out.push_str(match style {
                            RestStyle::FullBar => "        <rest measure=\"yes\"/>\n",
                            _ => "        <rest/>\n",
                        });
                        let _ = writeln!(
                            out,
                            "        <duration>{}</duration>",
                            ticks_from(slot.at, length, divisions)
                        );
                        let _ = writeln!(out, "        <voice>{voice_no}</voice>");
                        if let Some(w) = written {
                            out.push_str(&type_xml(w, slot.is_small));
                            for _ in 0..w.dots {
                                out.push_str("        <dot/>\n");
                            }
                            out.push_str(&time_modification(w));
                        }
                        out.push_str(&staff_tag);
                        let mut notations = slot.tuplet.xml();
                        if has_fermata {
                            notations.push_str(fermata(slot.stem));
                        }
                        if !notations.is_empty() {
                            let _ = writeln!(out, "        <notations>{notations}</notations>");
                        }
                        out.push_str("      </note>\n");
                    }
                }
                while vi == 0
                    && let Some(sign) = octaves[si].pop_front_if(|o| o.ends && o.at <= end)
                {
                    out.push_str(&sign.xml);
                }
                if filled < end {
                    while let Some(sign) = signs[nth].pop_front_if(|p| p.at < end) {
                        out.push_str(&sign.direction(filled, divisions, part.staves.len()));
                    }
                    while let Some((_, _, direction)) = directions[si].pop_if(|d| d.0 < end) {
                        out.push_str(&direction);
                    }
                    // The rest of the bar is empty for this voice (contract 0.12, D6).
                    let staff = staff_tag.trim();
                    let rest = ticks_from(filled, end - filled, divisions);
                    let _ = writeln!(
                        out,
                        "      <forward><duration>{rest}</duration><voice>{voice_no}</voice>{staff}</forward>"
                    );
                }
                // A star at a barline prints before it.
                for sign in &signs[nth] {
                    out.push_str(&sign.direction(end, divisions, part.staves.len()));
                }
                // A hairpin that ends with the bar stops before the barline, with the dynamic it
                // arrives at if another follows, and in the last bar so does the only one.
                let is_last_bar = n + 1 == staff.bars.len();
                while let Some((_, _, direction)) = directions[si].pop_if(|(at, order, _)| {
                    *at <= end && (*order <= Order::Arrival || is_last_bar)
                }) {
                    out.push_str(&direction);
                }
            }
            // Verovio and most printed music leave the number of times to the words. The space keeps them off a
            // high last note, which they would touch.
            if let Some(times) = bar.times.filter(|_| is_first) {
                let staff = if multi { "<staff>1</staff>" } else { "" };
                let _ = writeln!(
                    out,
                    "      <direction placement=\"above\"><direction-type><words font-style=\"italic\" justify=\"right\" halign=\"right\">\u{a0}{times}×</words></direction-type>{staff}</direction>"
                );
            }
            if let Some(jump) = bar.jump.filter(|_| is_first) {
                let (words, sound) = jump_words(jump);
                // They end at the barline: past it, they would seem to belong to the next bar.
                let words = format!(
                    "<words font-style=\"italic\" justify=\"right\" halign=\"right\">{words}</words>"
                );
                out.push_str(&jump_xml(&words, sound, multi));
            }
            // The piece ends with a thin and a thick line, on every part (contract 0.11, D2).
            let back = match bar.times {
                Some(times) => format!("<repeat direction=\"backward\" times=\"{times}\"/>"),
                None if bar.repeat_end => "<repeat direction=\"backward\"/>".into(),
                None => String::new(),
            };
            let stop = match ending_stops {
                true if bar.repeat_end => ending("stop"),
                true => ending("discontinue"),
                false => String::new(),
            };
            let style = match bar.repeat_end || next.is_none() {
                true => "<bar-style>light-heavy</bar-style>",
                false => "",
            };
            if !style.is_empty() || ending_stops {
                let _ = writeln!(
                    out,
                    "      <barline location=\"right\">{style}{stop}{back}</barline>"
                );
            }
            out.push_str("    </measure>\n");
        }
        out.push_str("  </part>\n");
    }
    out.push_str("</score-partwise>\n");
    out
}

/// A sign or words above the first staff that say where the music goes, and the same for a player.
fn jump_xml(what: &str, sound: &str, multi: bool) -> String {
    let staff = if multi { "<staff>1</staff>" } else { "" };
    format!(
        "      <direction placement=\"above\"><direction-type>{what}</direction-type>{staff}<sound {sound}/></direction>\n"
    )
}

/// How a jump is printed, and what it tells a player.
fn jump_words(jump: Jump) -> (&'static str, &'static str) {
    let back = match jump.to_segno() {
        true => "dalsegno=\"segno\"",
        false => "dacapo=\"yes\"",
    };
    match jump {
        Jump::Fine => ("Fine", "fine=\"yes\""),
        Jump::ToCoda => ("To Coda", "tocoda=\"coda\""),
        Jump::Dc => ("D.C.", back),
        Jump::Ds => ("D.S.", back),
        Jump::DcAlFine => ("D.C. al Fine", back),
        Jump::DcAlCoda => ("D.C. al Coda", back),
        Jump::DsAlFine => ("D.S. al Fine", back),
        Jump::DsAlCoda => ("D.S. al Coda", back),
    }
}

/// A `<clef>`, with the number of its staff where the part has two. At a barline, engravers draw it before
/// that, unless it goes `behind`.
fn clef_xml(clef: Clef, staff: Option<usize>, behind: bool) -> String {
    let (sign, line, octave) = match clef {
        Clef::Treble => ("G", 2, ""),
        Clef::Bass => ("F", 4, ""),
        Clef::TrebleOctaveDown => ("G", 2, "<clef-octave-change>-1</clef-octave-change>"),
    };
    let number = staff.map_or(String::new(), |si| format!(" number=\"{}\"", si + 1));
    let side = if behind { " after-barline=\"yes\"" } else { "" };
    format!("        <clef{number}{side}><sign>{sign}</sign><line>{line}</line>{octave}</clef>\n")
}

/// Where the dashed line of an `8va` starts or ends (contract 0.12, D8).
struct OctaveSign {
    at: Time,
    ends: bool,
    xml: String,
}

/// The lines of a staff, each from its first note to the end of its last: a rest at either end has none.
fn octave_signs(staff: &Staff, slots: &[Placed], number: Option<usize>) -> VecDeque<OctaveSign> {
    let tag = number.map_or(String::new(), |si| format!("<staff>{}</staff>", si + 1));
    let line_no = number.unwrap_or(0) + 1;
    let sign = |at: Time, ends: bool, sounds: Octave| {
        // MusicXML says where the printed notes go: down, so that they sound higher.
        let (place, way) = match sounds {
            Octave::Up => ("above", "down"),
            Octave::Down => ("below", "up"),
        };
        let kind = if ends { "stop" } else { way };
        let xml = format!(
            "      <direction placement=\"{place}\"><direction-type><octave-shift type=\"{kind}\" size=\"8\" number=\"{line_no}\"/></direction-type>{tag}</direction>\n"
        );
        OctaveSign { at, ends, xml }
    };
    let lines = staff.joined_octaves().into_iter().flat_map(|line| {
        let under = |p: &&Placed| line.from <= p.at && p.at < line.to;
        let notes = || slots.iter().filter(under).filter(|p| !p.is_rest());
        let from = notes().next().map_or(line.from, |p| p.at);
        let lasting = notes().rfind(|p| !p.ends_trill());
        let to = lasting.map_or(line.to, |p| p.at + p.length());
        [sign(from, false, line.sounds), sign(to, true, line.sounds)]
    });
    lines.collect()
}

/// The number of a voice in the file: every staff's first voice, then their second ones.
fn voice_number(part: &Part, staff: usize, voice: usize) -> usize {
    voice * part.staves.len() + staff + 1
}

/// A chord name as MusicXML (contract 0.6, D12): the root, the kind with the text the score
/// prints, and the bass if there is one. No `<degree>`: the alterations are in the text.
fn harmony_xml(name: &ChordName) -> String {
    let step = |tag: &str, p: PitchClass| {
        let alter = if p.alter != 0 {
            format!("<{tag}-alter>{}</{tag}-alter>", p.alter)
        } else {
            String::new()
        };
        format!("<{tag}-step>{}</{tag}-step>{alter}", p.letter.as_str())
    };
    let kind = match name.quality.as_str() {
        "maj" | "add9" => "major",
        "m" => "minor",
        "dim" => "diminished",
        "aug" => "augmented",
        "sus2" => "suspended-second",
        "sus4" => "suspended-fourth",
        "6" => "major-sixth",
        "m6" => "minor-sixth",
        "7" => "dominant",
        "maj7" => "major-seventh",
        "m7" => "minor-seventh",
        "m7b5" => "half-diminished",
        "dim7" => "diminished-seventh",
        "9" => "dominant-ninth",
        "maj9" => "major-ninth",
        "m9" => "minor-ninth",
        "11" => "dominant-11th",
        _ => "dominant-13th",
    };
    let bass = name.bass.map_or(String::new(), |b| {
        format!("<bass>{}</bass>", step("bass", b))
    });
    format!(
        "      <harmony><root>{}</root><kind text=\"{}\">{kind}</kind>{bass}</harmony>\n",
        step("root", name.root),
        name.text
    )
}

/// One printed note or rest, at the time it starts. A tied note becomes one slot per written
/// piece, in order, so each can fall in its own bar.
struct Placed {
    at: Time,
    what: Slot,
    /// A chord name to print above this note: a `<harmony>` element, ready to write.
    harmony: Option<String>,
    /// What each of its beams does; nothing for a note alone, a rest or a chord's later notes.
    beams: Beams,
    tuplet: TupletSign,
    /// The `<accidental>` it prints, ready to write.
    sign: String,
    /// The small signs of its ornament.
    small: SmallSigns,
    /// The side its stem is on, where two voices share the staff.
    stem: Option<Stem>,
    /// Printed at the size of a grace note (contract 0.12, D7).
    is_small: bool,
    /// Under an `8va` or over an `8vb` (contract 0.12, D8).
    octave: Option<Octave>,
}

/// The alterations of the notes above and below an ornament that the page would not say without a sign
/// of their own: another voice has changed that line of the staff (contract 0.12, D3).
type SmallSigns = [Option<i8>; 2];

/// A stem's direction, and the side on which everything of that voice is drawn (contract 0.12, D3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stem {
    Up,
    Down,
}

impl Stem {
    fn as_str(self) -> &'static str {
        match self {
            Stem::Up => "up",
            Stem::Down => "down",
        }
    }
}

impl Placed {
    fn new(at: Time, what: Slot) -> Placed {
        Placed {
            at,
            what,
            harmony: None,
            beams: Beams::default(),
            tuplet: TupletSign::default(),
            sign: String::new(),
            small: SmallSigns::default(),
            stem: None,
            is_small: false,
            octave: None,
        }
    }

    fn is_rest(&self) -> bool {
        matches!(self.what, Slot::Rest { .. })
    }

    fn is_hidden(&self) -> bool {
        let hidden = RestStyle::Hidden;
        matches!(self.what, Slot::Rest { style, .. } if style == hidden)
    }

    /// Where its finger number goes, and its sign and fermata when it shares the staff: above the
    /// right hand and below the left (0.8, D8), but outside the two voices of one staff.
    fn side(&self, staff: usize) -> Place {
        match self.stem {
            Some(Stem::Up) => Place::Above,
            Some(Stem::Down) => Place::Below,
            None if staff > 0 => Place::Below,
            None => Place::Above,
        }
    }
}

/// Whether a tuplet starts or ends at a written note or rest, and whether it prints a bracket too
/// or its number alone (contract 0.12, D1).
#[derive(Clone, Copy, Default)]
struct TupletSign {
    start: bool,
    stop: bool,
    bracket: bool,
    /// The number, where it is not the ratio's.
    number: Option<u8>,
}

impl TupletSign {
    fn xml(self) -> String {
        let mut out = String::new();
        if self.start {
            let bracket = if self.bracket { "yes" } else { "no" };
            let _ = write!(
                out,
                "<tuplet type=\"start\" bracket=\"{bracket}\" show-number=\"actual\""
            );
            out.push_str(&match self.number {
                None => "/>".into(),
                Some(n) => format!(
                    "><tuplet-actual><tuplet-number>{n}</tuplet-number></tuplet-actual></tuplet>"
                ),
            });
        }
        if self.stop {
            out.push_str("<tuplet type=\"stop\"/>");
        }
        out
    }
}

/// What makes a printed length shorter or longer in a tuplet; nothing outside one.
fn time_modification(written: Duration) -> String {
    written.tuplet.map_or(String::new(), |t| {
        format!(
            "        <time-modification><actual-notes>{}</actual-notes><normal-notes>{}</normal-notes></time-modification>\n",
            t.notes, t.time
        )
    })
}

#[derive(Clone, Copy)]
enum Slot {
    Note {
        pitch: Pitch,
        written: Duration,
        tie_start: bool,
        tie_stop: bool,
        /// A later note of a chord: it starts with `<chord/>`.
        chord: bool,
        ornament: Option<Ornament>,
        finger: Option<Finger>,
        marks: Printed,
    },
    Rest {
        length: Time,
        style: RestStyle,
        written: Option<Duration>,
        fermata: bool,
    },
    /// A grace note, drawn small before its note (contract 0.7, D8), or after the note whose trill it
    /// ends (contract 0.12, D10).
    Grace {
        pitch: Pitch,
        written: Duration,
        slash: bool,
        finger: Option<Finger>,
        ends_trill: bool,
    },
}

/// One `<direction>` to print: where it is, in which order at one place, and its XML.
type Direction = (Time, Order, String);

/// The order of directions at one place: a hairpin ends, the new dynamic stands, the next begins.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Order {
    HairpinEnd,
    /// The dynamic it arrives at, when another starts there.
    Arrival,
    Dynamic,
    /// A dynamic and the `sfz` of the same note, side by side.
    WithSfz,
    /// Words for the player that are not beside a dynamic.
    Words,
    HairpinStart,
}

/// One tempo to print: where it is, and its `<direction>` up to the place of an `<offset>` and from
/// there on.
struct PrintedTempo {
    at: Time,
    xml: [String; 2],
}

impl PrintedTempo {
    /// The `<direction>`, `later` divisions after where it stands in the file. A reader starts the
    /// new tempo there too.
    fn direction(&self, later: i64) -> String {
        let [before, after] = &self.xml;
        match later {
            0 => format!("{before}{after}"),
            _ => format!("{before}<offset sound=\"yes\">{later}</offset>{after}"),
        }
    }
}

/// Every tempo the score prints, and where each `rit` and `accel` ends, in order: above the top staff,
/// whoever wrote it, because it is for everyone (contract 0.9, D10, D11, D14).
fn printed_tempos(piece: &Piece) -> VecDeque<PrintedTempo> {
    let multi = piece.parts.first().is_some_and(|p| p.staves.len() > 1);
    let staff = if multi { "<staff>1</staff>" } else { "" };
    let direction = |at: Time, what: &str, sound: Option<Time>| {
        let sound = sound.map_or(String::new(), |tempo| {
            format!("<sound tempo=\"{}\"/>", decimal(tempo))
        });
        PrintedTempo {
            at,
            xml: [
                format!("      <direction placement=\"above\">{what}"),
                format!("{staff}{sound}</direction>\n"),
            ],
        }
    };
    let word = |at: Time, word: &str, sound: Option<Time>| {
        let what = format!(
            "<direction-type><words font-style=\"italic\" font-weight=\"normal\">{word}</words></direction-type>"
        );
        direction(at, &what, sound)
    };
    let print = |at: Time, mark: &TempoMark, sound: Option<Time>| {
        let mut what = String::new();
        if let Some(word) = &mark.word {
            let word = escape(word);
            // Engravers put the number right after the word.
            let space = if mark.metronome.is_some() { " " } else { "" };
            let _ = write!(
                what,
                "<direction-type><words font-weight=\"bold\">{word}{space}</words></direction-type>"
            );
        }
        if let Some(m) = &mark.metronome {
            let dots = "<beat-unit-dot/>".repeat(m.beat.dots.into());
            let _ = write!(
                what,
                "<direction-type><metronome><beat-unit>{}</beat-unit>{dots}<per-minute>{}</per-minute></metronome></direction-type>",
                type_name(m.beat.base),
                m.per_minute
            );
        }
        direction(at, &what, sound)
    };
    // The first bar says how fast it sounds whether anything prints or not.
    let first = piece
        .tempo_mark
        .iter()
        .map(|mark| print(Time::from_integer(0), mark, None));
    let mut out: VecDeque<PrintedTempo> = first.collect();
    let changes = &piece.tempo_changes;
    // How fast it is at a place when it is played the first time.
    let sound = piece.unfold();
    let sound_at = |at: Time| sound.tempo_at(piece.first_heard(at));
    for (i, change) in changes.iter().enumerate() {
        let (to, what) = match &change.kind {
            TempoKind::Tempo { tempo, mark } => {
                out.push_back(print(change.at, mark, Some(*tempo)));
                continue;
            }
            // The score is of the piece as written, which has none.
            TempoKind::Again { .. } => continue,
            TempoKind::ATempo => {
                let tempo = sound_at(change.at);
                out.push_back(word(change.at, "a tempo", Some(tempo)));
                continue;
            }
            TempoKind::Rit { to, words } => (*to, (words, "rit.")),
            TempoKind::Accel { to, words } => (*to, (words, "accel.")),
        };
        let what = what.0.as_ref().map_or(what.1.into(), |w| escape(&w.text));
        out.push_back(word(change.at, &what, None));
        // Where it ends, the score says how fast it goes on, which prints nothing; unless the
        // piece ends there too, or a new tempo that says it.
        let said = changes.get(i + 1).is_some_and(|next| {
            next.at == to && matches!(next.kind, TempoKind::Tempo { .. } | TempoKind::ATempo)
        });
        if !said && to < piece.length() {
            // Where the music goes back there, it is heard after another bar than this one, or a later pass.
            let tempo = decimal(sound_at(to));
            out.push_back(PrintedTempo {
                at: to,
                xml: [
                    format!("      <sound tempo=\"{tempo}\">"),
                    "</sound>\n".into(),
                ],
            });
        }
    }
    out
}

/// A tempo as MusicXML writes one: `60`, `37.5`. Halves and quarters are all a beat can give.
fn decimal(tempo: Time) -> String {
    let hundredths = (tempo * 100).round().to_integer();
    match (hundredths / 100, hundredths % 100) {
        (whole, 0) => whole.to_string(),
        (whole, rest) if rest % 10 == 0 => format!("{whole}.{}", rest / 10),
        (whole, rest) => format!("{whole}.{rest:02}"),
    }
}

/// How much earlier the last hairpin's end and the dynamic after it are drawn, when a part ends with
/// one (Q14): after the last barline there is no staff to draw it on. A sixteenth note, or half of a
/// very short hairpin.
fn closing_offset(part: &Part) -> Option<Time> {
    let end = part.staves[0].bars.last().map(|b| b.start + b.length)?;
    let mut dynamics = part.staves.iter().flat_map(|s| &s.dynamics);
    dynamics.any(|d| d.at == end).then(|| {
        let hairpins = part.staves.iter().flat_map(|s| &s.hairpins);
        hairpins
            .filter(|h| h.to == end)
            .map(|h| (h.to - h.from) / 2)
            .fold(Time::new(1, 16), Time::min)
    })
}

/// How much earlier a hairpin's end and the dynamic it arrives at are drawn, when another dynamic
/// starts there: otherwise the two print on top of each other (contract 0.10, D3). Three quarters of
/// the last written note, at least an eighth (Q19) and at most a dotted eighth, but always inside the
/// hairpin.
fn arrival_offset(staff: &Staff, h: &Hairpin) -> Option<Time> {
    h.arrives?;
    let mut events = staff.voices.first()?.events.iter();
    let last = events.rfind(|e| e.at.time < h.to && e.kind.as_grace().is_none())?;
    let length = match last.kind.as_note_pieces() {
        Some((_, pieces)) => pieces[pieces.len() - 1].value(),
        None => last.kind.length(),
    };
    let earlier = (length * 3 / 4).clamp(Time::new(1, 8), Time::new(3, 16));
    Some(earlier.min((h.to - h.from) * 3 / 4))
}

/// Of the voices of a staff with a note at `at`, those whose note is `!sfz`, and those whose is not.
fn sfz_voices(staff: &Staff, at: Time) -> (Vec<usize>, Vec<usize>) {
    let mut found: Vec<(usize, &Event)> = Vec::new();
    for (n, voice) in staff.voices.iter().enumerate() {
        let is_note = |e: &&Event| e.kind.as_grace().is_none() && e.kind.as_rest().is_none();
        let mut here = voice.events.iter().filter(|e| e.at.time == at);
        found.extend(here.find(is_note).map(|e| (n, e)));
    }
    let (with, without): (Vec<_>, Vec<_>) = found
        .into_iter()
        .partition(|(_, e)| e.kind.marks().contains(&Mark::Sforzando));
    let numbers = |found: Vec<(usize, &Event)>| found.into_iter().map(|(n, _)| n).collect();
    (numbers(with), numbers(without))
}

/// The staves and the sides of the `sfz` printed at `at`, placed as a dynamic is (contract 0.11, Q14):
/// one for both hands between the staves, the right hand's own above its staff, the left hand's below.
fn sfz_places(part: &Part, at: Time) -> Vec<(usize, &'static str)> {
    let voices: Vec<_> = part.staves.iter().map(|s| sfz_voices(s, at)).collect();
    let has: Vec<usize> = (0..voices.len())
        .filter(|&i| !voices[i].0.is_empty())
        .collect();
    // One for both hands is for every note there.
    if has.len() > 1 && voices.iter().all(|(_, without)| without.is_empty()) {
        return vec![(0, "below")];
    }
    let above = |si: usize| si == 0 && part.staves.len() > 1;
    let places = has
        .into_iter()
        .map(|si| (si, if above(si) { "above" } else { "below" }));
    places.collect()
}

/// The `<voice>` of an `sfz` that is for one of the two voices only, while the other has a note too.
fn sfz_voice(part: &Part, staff: usize, at: Time) -> String {
    match sfz_voices(&part.staves[staff], at) {
        (with, without) if !with.is_empty() && !without.is_empty() => {
            format!("<voice>{}</voice>", voice_number(part, staff, with[0]))
        }
        _ => String::new(),
    }
}

/// Places in the voices of one staff.
type VoicePlaces = HashSet<(usize, Time)>;

/// Every dynamic and hairpin of a part, for the staff it is written on, latest first (contract 0.9,
/// D14). One for both hands prints between the staves, once if both hands have the same; one
/// hand's own prints above the right hand's staff or below the left's. A dynamic that stands where
/// an `sfz` goes is written with it, side by side (Q17). Second, for each staff, the voices and places
/// where a note prints no `sfz` of its own: it is with a dynamic, with the other hand's (0.11, Q14), or
/// with the other voice's.
fn printed_directions(part: &Part, divisions: i64) -> (Vec<Vec<Direction>>, Vec<VoicePlaces>) {
    let multi = part.staves.len() > 1;
    let end = part.staves[0].bars.last().map(|b| b.start + b.length);
    let earlier = closing_offset(part);
    let mut out: Vec<Vec<Direction>> = vec![Vec::new(); part.staves.len()];
    let mut joined = vec![HashSet::new(); part.staves.len()];
    for (si, staff) in part.staves.iter().enumerate() {
        for (vi, voice) in staff.voices.iter().enumerate() {
            for e in &voice.events {
                let at = e.at.time;
                let first = || sfz_voices(staff, at).0.first() == Some(&vi);
                if e.kind.marks().contains(&Mark::Sforzando)
                    && !(first() && sfz_places(part, at).iter().any(|p| p.0 == si))
                {
                    joined[si].insert((vi, at));
                }
            }
        }
    }
    for (si, staff) in part.staves.iter().enumerate() {
        // `twin`: the other hand has the very same. `own`: it is for this hand alone.
        let direction = |back: Option<Time>, twin: bool, own: bool, what: &str| {
            let (place, on) = match (twin, own) {
                (true, _) if si > 0 => return None,
                (true, _) | (_, false) => ("below", 1),
                _ if si == 0 => ("above", 1),
                _ => ("below", si + 1),
            };
            let tag = if multi {
                format!("<staff>{on}</staff>")
            } else {
                String::new()
            };
            // It only moves the drawing: the sound changes where the hairpin ends.
            let offset = match back {
                Some(by) => format!("<offset>-{}</offset>", ticks(by, divisions)),
                None => String::new(),
            };
            Some(format!(
                "      <direction placement=\"{place}\"><direction-type>{what}</direction-type>{offset}{tag}</direction>\n"
            ))
        };
        let closing = |at: Time| earlier.filter(|_| Some(at) == end);
        let others = || part.staves.iter().enumerate().filter(|(i, _)| *i != si);
        let mut printed: Vec<Direction> = Vec::new();
        // `cresc { … } ff :|`: the dynamic stands before the sign, and holds behind it too.
        // Not at the start of `ending 2`: it does not follow the end of `ending 1`.
        let endings = later_endings(&staff.bars);
        let is_said = |d: &Dynamic| {
            if endings.iter().any(|e| e.0 == d.at) {
                return false;
            }
            let mut ends = staff.hairpins.iter().filter(|h| h.to == d.at);
            ends.any(|h| h.arrives == Some(d.level)) && is_a_join(&staff.bars, d.at)
        };
        for d in staff.dynamics.iter().filter(|d| !is_said(d)) {
            let other = others().find_map(|(_, s)| s.dynamics.iter().find(|o| o.at == d.at));
            let twin = other.is_some_and(|o| o.level == d.level);
            let own = other.is_some() || part.is_one_hand(si, d);
            let alone = own && !twin;
            let on = if alone { si } else { 0 };
            let place = if alone && si == 0 && multi {
                "above"
            } else {
                "below"
            };
            let with_sfz = sfz_places(part, d.at).contains(&(on, place));
            let word = if with_sfz {
                let level = d.level.as_str();
                format!("<dynamics><{level}/><sfz/></dynamics>")
            } else {
                format!("<dynamics><{}/></dynamics>", d.level.as_str())
            };
            let Some(xml) = direction(closing(d.at), twin, own, &word) else {
                continue;
            };
            if with_sfz {
                let voice = sfz_voice(part, on, d.at);
                let xml = xml.replace("</direction-type>", &format!("</direction-type>{voice}"));
                joined[on].extend((0..part.staves[on].voices.len()).map(|vi| (vi, d.at)));
                out[on].push((d.at, Order::WithSfz, xml));
            } else {
                printed.push((d.at, Order::Dynamic, xml));
            }
        }
        // Between the staves of a piano, by the hand they are for (contract 0.13, D7).
        for w in &staff.words {
            let same = |o: &Words| (o.at, &o.text) == (w.at, &w.text);
            if part.staves[..si].iter().any(|s| s.words.iter().any(same)) {
                continue;
            }
            let (place, tag) = match (si, multi) {
                (_, false) => ("below", String::new()),
                (0, true) => ("below", "<staff>1</staff>".into()),
                (si, true) => ("above", format!("<staff>{}</staff>", si + 1)),
            };
            let what = format!(
                "<direction-type><words font-style=\"italic\" font-weight=\"normal\">{}</words></direction-type>",
                escape(&w.text)
            );
            // Side by side with a dynamic on the same side of the staff, as editions print them, in the order
            // they are written in: *p dolce*, *sempre pp*.
            let head = format!("      <direction placement=\"{place}\">");
            let beside = |d: &Direction| {
                let shares = matches!(d.1, Order::Dynamic | Order::WithSfz);
                shares && d.0 == w.at && d.2.starts_with(&head) && d.2.contains(&tag)
            };
            let mut dynamics = out.iter_mut().flatten().chain(&mut printed);
            if let Some((_, _, xml)) = dynamics.find(|d| beside(d)).filter(|_| has_room(part, w)) {
                let (next, both) = match w.before_dynamic {
                    // Without the space a reader draws them touching.
                    true => {
                        let what = what.replace("</words>", " </words>");
                        ("<direction-type>", format!("{what}<direction-type>"))
                    }
                    false => ("</direction-type>", format!("</direction-type>{what}")),
                };
                *xml = xml.replacen(next, &both, 1);
            } else {
                let xml = format!("{head}{what}{tag}</direction>\n");
                printed.push((w.at, Order::Words, xml));
            }
        }
        for h in &staff.hairpins {
            let same = |o: &Hairpin| {
                (o.from, o.to, o.kind, o.arrives) == (h.from, h.to, h.kind, h.arrives)
            };
            let twin = others().any(|(_, s)| s.hairpins.iter().any(same));
            let own = part.is_one_hand_hairpin(si, h);
            let kind = match h.kind {
                HairpinKind::Cresc => "crescendo",
                HairpinKind::Dim => "diminuendo",
            };
            // The two hands may have one each at the same time, told apart by their number.
            let ends = [
                (h.from, Order::HairpinStart, kind),
                (h.to, Order::HairpinEnd, "stop"),
            ];
            let back = arrival_offset(staff, h);
            for (at, order, kind) in ends {
                let back = back.filter(|_| at == h.to).or(closing(at));
                let wedge = format!("<wedge type=\"{kind}\" number=\"{}\"/>", si + 1);
                printed.extend(direction(back, twin, own, &wedge).map(|xml| (at, order, xml)));
            }
            if let Some(level) = h.arrives {
                let word = format!("<dynamics><{}/></dynamics>", level.as_str());
                let xml = direction(back, twin, own, &word);
                printed.extend(xml.map(|xml| (h.to, Order::Arrival, xml)));
            }
        }
        out[si].extend(printed);
    }
    for printed in &mut out {
        printed.sort_by_key(|(at, order, _)| std::cmp::Reverse((*at, *order)));
    }
    (out, joined)
}

/// Takes out the dynamics that share their sign with an `sfz` of a lower voice alone, by staff, voice and place:
/// each is written right before the note it is for. A reader that meets the lower voice's number before the
/// upper voice's first note takes the lower voice for the first one.
fn for_lower_voices(
    part: &Part,
    directions: &mut [Vec<Direction>],
) -> HashMap<(usize, usize, Time), String> {
    let mut out = HashMap::new();
    for (si, here) in directions.iter_mut().enumerate() {
        here.retain(|(at, order, xml)| {
            let (with, without) = sfz_voices(&part.staves[si], *at);
            let voice = with.first().filter(|vi| **vi > 0 && !without.is_empty());
            let voice = voice.filter(|_| *order == Order::WithSfz);
            out.extend(voice.map(|vi| ((si, *vi, *at), xml.clone())));
            voice.is_none()
        });
    }
    out
}

/// Whether words have room next to the dynamic at their place before the next dynamic or hairpin, which would
/// be drawn over them: a reader makes no room for words. Three letters to a note is the least a score gives.
fn has_room(part: &Part, words: &Words) -> bool {
    let staves = || part.staves.iter();
    let dynamics = staves().flat_map(|s| s.dynamics.iter().map(|d| d.at));
    let hairpins = staves().flat_map(|s| s.hairpins.iter().map(|h| h.from));
    let next = dynamics.chain(hairpins).filter(|at| *at > words.at).min();
    let Some(next) = next else { return true };
    let events = (staves().flat_map(|s| &s.voices)).flat_map(|v| &v.events);
    let between = events
        .map(|e| e.at.time)
        .filter(|at| (words.at..next).contains(at));
    let notes = between.collect::<HashSet<Time>>().len();
    words.text.chars().count() + 2 <= 3 * notes
}

/// One of the two signs of the pedal (contract 0.12, D5).
struct PedalSign {
    at: Time,
    down: bool,
    /// How much earlier a star is drawn where the pedal goes down again, so that the two signs do not
    /// cover each other: an eighth, or less where the pedal was down for less than a half.
    earlier: Time,
}

impl PedalSign {
    /// True for a star at the barline that ends a bar at `end`.
    fn closes(&self, end: Time) -> bool {
        !self.down && self.at == end
    }

    /// The `<direction>`, written where the note or rest at `here` starts, for the last staff.
    fn direction(&self, here: Time, divisions: i64, staff: usize) -> String {
        let kind = if self.down { "start" } else { "stop" };
        let offset = match ticks(self.at - here, divisions) {
            0 if self.earlier > Time::from_integer(0) => {
                format!("<offset>-{}</offset>", ticks(self.earlier, divisions))
            }
            0 => String::new(),
            by => format!("<offset sound=\"yes\">{by}</offset>"),
        };
        format!(
            "      <direction placement=\"below\"><direction-type><pedal type=\"{kind}\" line=\"no\" sign=\"yes\"/></direction-type>{offset}<staff>{staff}</staff></direction>\n"
        )
    }
}

/// Every sign of the pedal, in order.
fn printed_pedals(part: &Part) -> VecDeque<PedalSign> {
    let again = |up: Time| part.pedals.iter().any(|p| p.down == up);
    let signs = part.pedals.iter().flat_map(|p| {
        let down = PedalSign {
            at: p.down,
            down: true,
            earlier: Time::from_integer(0),
        };
        let up = p.up.map(|at| PedalSign {
            at,
            down: false,
            earlier: match again(at) {
                true => Time::new(1, 8).min((at - p.down) / 4),
                false => Time::from_integer(0),
            },
        });
        [Some(down), up]
    });
    signs.flatten().collect()
}

/// What a written note is to the wavy line of a trill.
#[derive(Clone, Copy, PartialEq)]
enum Wavy {
    Start,
    Stop,
}

/// The marks printed at one written note (contract 0.9, D14).
#[derive(Clone, Copy, Default)]
struct Printed {
    staccato: bool,
    tenuto: bool,
    accent: bool,
    marcato: bool,
    staccatissimo: bool,
    sfz: bool,
    fermata: bool,
    /// The wavy line before a rolled chord (contract 0.14, D1), which every note of it has.
    arpeggio: bool,
    /// The wavy line of a trill (contract 0.13, D9).
    wavy: Option<Wavy>,
    slur_start: bool,
    slur_end: bool,
    /// The hands of a piano may have a slur, a wavy line or a rolled chord, each at the same time, told apart
    /// by this number.
    voice_no: usize,
    tuplet: TupletSign,
}

impl Printed {
    /// The marks that print on a written piece: those of the start of a sound on its first piece,
    /// those of its end on its last (D3).
    fn on(marks: &[Mark], first: bool, last: bool) -> Printed {
        let mut printed = Printed::default();
        for mark in marks {
            if !(if mark.at_end() { last } else { first }) {
                continue;
            }
            match mark {
                Mark::Staccato => printed.staccato = true,
                Mark::Tenuto => printed.tenuto = true,
                Mark::Portato => {
                    printed.staccato = true;
                    printed.tenuto = true;
                }
                Mark::Accent => printed.accent = true,
                Mark::Marcato => printed.marcato = true,
                Mark::Staccatissimo => printed.staccatissimo = true,
                Mark::Sforzando => printed.sfz = true,
                Mark::Fermata => printed.fermata = true,
                _ => {}
            }
        }
        printed
    }

    /// `<articulations>`, with no side: the engraver puts them at the note head.
    fn articulations(self) -> String {
        let signs: String = [
            (self.accent, "<accent/>"),
            (self.marcato, "<strong-accent type=\"up\"/>"),
            (self.staccatissimo, "<staccatissimo/>"),
            (self.staccato, "<staccato/>"),
            (self.tenuto, "<tenuto/>"),
        ]
        .into_iter()
        .filter_map(|(on, sign)| on.then_some(sign))
        .collect();
        if signs.is_empty() {
            signs
        } else {
            format!("<articulations>{signs}</articulations>")
        }
    }
}

/// A trill on a tied note has a wavy line, from its sign to the last note of the tie (contract 0.13, D9).
fn wavy_lines(placed: &mut [Placed]) {
    let mut trilled: Option<Pitch> = None;
    for p in placed {
        let Slot::Note {
            pitch,
            tie_start,
            tie_stop,
            ornament,
            marks,
            ..
        } = &mut p.what
        else {
            continue;
        };
        let starts = ornament.is_some_and(|o| o.sign == Sign::Trill) && *tie_start;
        let goes_on = *tie_stop && trilled == Some(*pitch);
        if starts {
            marks.wavy = Some(Wavy::Start);
            trilled = Some(*pitch);
        } else if goes_on && !*tie_start {
            marks.wavy = Some(Wavy::Stop);
            trilled = None;
        }
    }
}

fn slots(voice: &Voice, bars: &[Bar], slurs: &[Slur], voice_no: usize) -> Vec<Placed> {
    // A later ending goes on from the bar before the first one, with its ties.
    let mut later = later_endings(bars).into_iter().peekable();
    let events = &voice.events;
    let mut out: Vec<Placed> = Vec::new();
    // The marks of one written piece of an event, with the ends of its slur (0.9, D7, D14).
    let marks_on = |event: &Event, first: bool, last: bool| Printed {
        slur_start: first && slurs.iter().any(|s| s.first == event.id),
        slur_end: last && slurs.iter().any(|s| s.last == event.id),
        voice_no,
        ..Printed::on(event.kind.marks(), first, last)
    };
    // The pitches the event before ties on into this one.
    let mut tied_in: Vec<Pitch> = Vec::new();
    for event in events {
        if let Some((_, body)) = later.next_if(|(start, _)| event.at.time == *start) {
            tied_in = voice.tied_over(body);
        }
        let mut tied_out: Vec<Pitch> = Vec::new();
        let ornament = event.kind.as_ornament().map(|(o, _)| o);
        let finger = event.kind.as_finger();
        if let Some((pitch, pieces)) = event.kind.as_note_pieces() {
            let tie_next = matches!(event.kind, EventKind::Note { tie_next: true, .. });
            let mut at = event.at.time;
            let last = pieces.len() - 1;
            for (i, written) in pieces.into_iter().enumerate() {
                out.push(Placed::new(
                    at,
                    Slot::Note {
                        pitch,
                        written,
                        tie_start: i < last || tie_next,
                        tie_stop: i > 0 || tied_in.contains(&pitch),
                        chord: false,
                        // The sign is on the first written piece (contract 0.8, D10).
                        ornament: ornament.filter(|_| i == 0),
                        finger: finger.filter(|_| i == 0),
                        marks: marks_on(event, i == 0, i == last),
                    },
                ));
                at += written.value();
            }
            if tie_next {
                tied_out.push(pitch);
            }
        } else if let Some((notes, written)) = event.kind.as_chord() {
            let harmony = match &event.kind {
                EventKind::Chord {
                    name: Some(name), ..
                } if name.print => Some(harmony_xml(name)),
                _ => None,
            };
            for (i, n) in notes.iter().enumerate() {
                let harmony = harmony.clone().filter(|_| i == 0);
                let note = Slot::Note {
                    pitch: n.pitch,
                    written,
                    tie_start: n.tie_next,
                    tie_stop: tied_in.contains(&n.pitch),
                    chord: i > 0,
                    ornament: ornament.filter(|_| i + 1 == notes.len()),
                    finger: n.finger,
                    // Once for the chord, at its first note.
                    marks: Printed {
                        arpeggio: event.kind.marks().contains(&Mark::Arpeggio),
                        ..marks_on(event, i == 0, i == 0)
                    },
                };
                out.push(Placed {
                    harmony,
                    ..Placed::new(event.at.time, note)
                });
                if n.tie_next {
                    tied_out.push(n.pitch);
                }
            }
        } else if let Some((pitch, written, _)) = event.kind.as_grace() {
            // Slash and beams are decided per group, in `group_graces`.
            let slash = false;
            out.push(Placed::new(
                event.at.time,
                Slot::Grace {
                    pitch,
                    written,
                    slash,
                    finger,
                    ends_trill: false,
                },
            ));
        } else if let Some((length, style, written)) = event.kind.as_rest() {
            let fermata = event.kind.marks().contains(&Mark::Fermata);
            out.push(Placed::new(
                event.at.time,
                Slot::Rest {
                    length,
                    style,
                    written,
                    fermata,
                },
            ));
        }
        // At the last written piece of their note.
        let at = out.last().map_or(event.at.time, |p| p.at);
        for n in voice.trill_end(event.id) {
            out.push(Placed::new(
                at,
                Slot::Grace {
                    pitch: n.pitch,
                    written: Duration::new(16, 0),
                    slash: false,
                    finger: n.finger,
                    ends_trill: true,
                },
            ));
        }
        tied_in = tied_out;
    }
    group_graces(events, &mut out);
    wavy_lines(&mut out);
    out
}

/// D8: a lone acciaccatura is slashed; a group is beamed and has no slash, nor has an
/// appoggiatura. A chord name printed on a note with grace notes goes before the first of them.
fn group_graces(events: &[Event], out: &mut [Placed]) {
    let long_at: Vec<Time> = events
        .iter()
        .filter(|e| matches!(e.kind.as_grace(), Some((_, _, true))))
        .map(|e| e.at.time)
        .collect();
    let mut i = 0;
    while i < out.len() {
        if !matches!(out[i].what, Slot::Grace { .. }) {
            i += 1;
            continue;
        }
        let first = i;
        while i < out.len()
            && matches!(out[i].what, Slot::Grace { .. })
            && out[i].at == out[first].at
        {
            i += 1;
        }
        let count = i - first;
        // The end of a trill is at the time of the note before it.
        let ends_trill = first > 0 && out[first - 1].at == out[first].at;
        let long = ends_trill || long_at.contains(&out[first].at);
        for placed in &mut out[first..i] {
            if let Slot::Grace { slash, .. } = &mut placed.what {
                *slash = count == 1 && !long;
            }
        }
        beam_group(out, &(first..i).collect::<Vec<_>>());
        if i < out.len() && out[i].at == out[first].at && out[i].harmony.is_some() {
            out[first].harmony = out[i].harmony.take();
        }
    }
}

/// The `<beam>` elements of a note, the eighths' line first.
fn write_beams(out: &mut String, beams: &Beams) {
    for (level, state) in (1..).zip(beams.iter().flatten()) {
        let _ = writeln!(out, "        <beam number=\"{level}\">{state}</beam>");
    }
}

/// The `<stem>` of a note where two voices share the staff; a whole note has none.
fn write_stem(out: &mut String, stem: Option<Stem>, written: Duration) {
    if let Some(stem) = stem.filter(|_| written.base > 1) {
        let _ = writeln!(out, "        <stem>{}</stem>", stem.as_str());
    }
}

/// A fermata; the lower of two voices has it upside down, below.
fn fermata(stem: Option<Stem>) -> &'static str {
    match stem {
        Some(Stem::Down) => "<fermata type=\"inverted\"/>",
        _ => "<fermata/>",
    }
}

/// The `<notations>` of a note that starts or ends a tie or has an ornament or a finger number,
/// which prints on `side` unless it says otherwise. MusicXML's `<mordent>` is the sign with the
/// vertical line, which goes to the note below.
fn write_notations(
    out: &mut String,
    (tie_start, tie_stop): (bool, bool),
    ornament: Option<(Ornament, SmallSigns)>,
    finger: Option<Finger>,
    side: Place,
    stem: Option<Stem>,
    marks: Printed,
) {
    let lower = stem == Some(Stem::Down);
    let articulations = marks.articulations();
    let slurred = marks.slur_start || marks.slur_end;
    let decorated = ornament.is_some()
        || finger.is_some()
        || !articulations.is_empty()
        || marks.fermata
        || marks.arpeggio
        || marks.wavy.is_some();
    let tuplet = marks.tuplet.xml();
    if tie_start || tie_stop || slurred || decorated || !tuplet.is_empty() {
        out.push_str("        <notations>");
        if tie_stop {
            out.push_str("<tied type=\"stop\"/>");
        }
        if tie_start {
            out.push_str("<tied type=\"start\"/>");
        }
        if marks.slur_end {
            let _ = write!(out, "<slur type=\"stop\" number=\"{}\"/>", marks.voice_no);
        }
        if marks.slur_start {
            let _ = write!(out, "<slur type=\"start\" number=\"{}\"/>", marks.voice_no);
        }
        out.push_str(&tuplet);
        if let Some((ornament, small)) = ornament {
            let element = match ornament.sign {
                Sign::Trill => "trill-mark",
                Sign::Mordent => "mordent",
                Sign::Prall => "inverted-mordent",
                Sign::Turn => "turn",
            };
            // The lower of two voices has its signs below it, out of the way of the upper one.
            let place = if lower { "below" } else { "above" };
            let _ = write!(out, "<ornaments><{element} placement=\"{place}\"/>");
            for (alter, side) in small.iter().zip(["above", "below"]) {
                if let Some(sign) = alter.map(accidental_name) {
                    let _ = write!(
                        out,
                        "<accidental-mark placement=\"{side}\">{sign}</accidental-mark>"
                    );
                }
            }
            if marks.wavy == Some(Wavy::Start) {
                let no = marks.voice_no;
                let _ = write!(
                    out,
                    "<wavy-line type=\"start\" number=\"{no}\" placement=\"{place}\"/>"
                );
            }
            out.push_str("</ornaments>");
        }
        if marks.wavy == Some(Wavy::Stop) {
            let no = marks.voice_no;
            let _ = write!(
                out,
                "<ornaments><wavy-line type=\"stop\" number=\"{no}\"/></ornaments>"
            );
        }
        if let Some(f) = finger {
            let place = match f.place.unwrap_or(side) {
                Place::Above => "above",
                Place::Below => "below",
            };
            // Two fingers are one text: as two elements they would be drawn as a chord's (D10).
            let change = f.change.map_or(String::new(), |c| format!("-{c}"));
            let _ = write!(
                out,
                "<technical><fingering placement=\"{place}\">{}{change}</fingering></technical>",
                f.first
            );
        }
        out.push_str(&articulations);
        if marks.fermata {
            out.push_str(fermata(stem));
        }
        if marks.arpeggio {
            let _ = write!(out, "<arpeggiate number=\"{}\"/>", marks.voice_no);
        }
        out.push_str("</notations>\n");
    }
}

/// The most divisions of a quarter note a score is given. No real music comes near it.
const MOST_DIVISIONS: i64 = 1 << 24;

/// Divisions per quarter note: the smallest number that makes every length a whole number. Only when
/// a piece mixes so many different tuplets that it would be above `MOST_DIVISIONS` are those that do
/// not fit left out: their notes are then rounded, without a gap (`ticks_from`).
fn divisions(piece: &Piece) -> i64 {
    let mut lengths: Vec<Time> = Vec::new();
    for part in &piece.parts {
        lengths.extend(closing_offset(part));
        lengths.extend(printed_pedals(part).iter().map(|p| p.earlier));
        for staff in &part.staves {
            lengths.extend(
                staff
                    .hairpins
                    .iter()
                    .filter_map(|h| arrival_offset(staff, h)),
            );
            for event in staff.voices.iter().flat_map(|v| &v.events) {
                // Each written piece must be a whole number of divisions, not only the sum.
                match event.kind.as_rest() {
                    Some((length, _, _)) => lengths.push(length),
                    None => lengths.extend(event.kind.pieces().iter().map(|p| p.value())),
                }
            }
        }
    }
    let quarters: BTreeSet<i64> = lengths.iter().map(|l| *(l * 4).denom()).collect();
    // What is not in a tuplet first: it always fits.
    let (plain, tuplets): (Vec<i64>, Vec<i64>) =
        quarters.into_iter().partition(|d| d.count_ones() == 1);
    plain.into_iter().chain(tuplets).fold(1, |all, d| {
        let more = all.lcm(&d);
        if more <= MOST_DIVISIONS { more } else { all }
    })
}

/// A length, or a place, in whole divisions.
fn ticks(length: Time, divisions: i64) -> i64 {
    (length * 4 * divisions).floor().to_integer()
}

/// The length of what starts at `at`: up to where the next one starts, so that there is no gap.
fn ticks_from(at: Time, length: Time, divisions: i64) -> i64 {
    ticks(at + length, divisions) - ticks(at, divisions)
}

/// The `<type>` of a note or rest, with the size of a small one: a reader of the file still plays it.
fn type_xml(written: Duration, is_small: bool) -> String {
    let size = if is_small { " size=\"cue\"" } else { "" };
    format!("        <type{size}>{}</type>\n", type_name(written.base))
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
