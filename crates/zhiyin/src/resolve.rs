//! Resolver: the syntax tree to Core IR.
//!
//! Parts come from the `part` lines (R1), or the default part `melody`. The
//! music is a list of blocks; top-level staff lines form one implicit block
//! (decision D1). Blocks number their bars in order, and a written range is
//! checked (R4); every staff appears once in every block (R5). Within each
//! staff line, carrying (R7) is desugared first, so nothing after it knows
//! carrying exists. Pitches follow A1-A4: a plain letter takes its alteration from
//! the key in force (the block's `key` scope, else the header's `key`, else C major),
//! and every bar must fill its time signature (R6). Header defaults are 4/4 and 120 (R3).

use crate::syntax::NewTempoSyntax;
use crate::syntax::{
    BarItem, BarRange, Bend, Block, ChordSyntax, DynamicSyntax, File, GraceSyntax, Hand, JumpWord,
    MarkSyntax, NamedOrnament, NeighbourSyntax, NoteSyntax, OrnamentSyntax, RepeatSyntax,
    RestSyntax, ScopeInfo, Sharing, StaffLine, TempoSpeed, TempoSyntax, TrillEndSyntax,
    TupletSyntax,
};
use crate::{Diagnostic, Severity, diagnostic, error, repeats};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::ops::Range;
use zy_ir::{
    Amount, Bar, BendWords, ChordNote, Clef, ClefChange, Duration, Dynamic, EndNote, Event,
    EventKind, FASTEST, Hairpin, HairpinKind, Instrument, Jump, Key, KeySpan, Letter, Level, Mark,
    Metronome, OctaveLine, Ornament, Part, Passage, Pedal, Piece, Pitch, Position, RestStyle,
    SLOWEST, Sign, Slur, Span, Staff, TempoChange, TempoKind, TempoMark, Time, TimeSig, TrillEnd,
    Tuplet, TupletRatio, Voice, Words, fmt_time, is_a_join, is_struck, is_struck_after,
    later_endings,
};

const DEFAULT_TIME: TimeSig = TimeSig { beats: 4, unit: 4 };
const DEFAULT_TEMPO: i64 = 120;

/// Builds the piece with its hints, or returns no piece and the errors that prevent it.
/// A file with no music (empty, or header lines only) compiles to nothing, with no
/// diagnostics at all (Q5), unless its header lines have errors.
pub fn resolve(source: &str, file: &File) -> (Option<Piece>, Vec<Diagnostic>) {
    let (order, repeated, never) = match crate::form::in_order(source, file) {
        Ok(found) => found,
        Err(diags) => return (None, diags),
    };
    if file.lines.is_empty() && file.blocks.is_empty() {
        return (None, declare_parts(source, file).2);
    }
    let (piece, mut diags) = match build(source, file, &order, &repeated) {
        Ok((piece, hints)) => (Some(piece), hints),
        Err(diags) => (None, diags),
    };
    if piece.is_some() {
        diags.extend(never);
    }
    if file.form.is_some() {
        // A mistake in a block that is played more than once is said once.
        let mut seen = HashSet::new();
        diags.retain(|d| seen.insert((d.code.clone(), d.line, d.column)));
    }
    (piece, diags)
}

/// A staff that can receive music: its id (`vn`, or `pno.rh` for a piano's hand), the part it
/// belongs to, the instrument as written, its sound and clef. A piano is two of these.
struct PartInfo {
    id: String,
    part: String,
    /// True for the staves of an instrument with two (the piano).
    two_staff: bool,
    written: String,
    instrument: Instrument,
    clef: Clef,
}

/// One block's view, explicit or the implicit top-level one.
struct BlockView<'a> {
    /// Where block-level errors point: the `block` keyword, or the first staff line.
    anchor: Span,
    range: Option<BarRange>,
    explicit: bool,
    /// `block verse {`.
    name: Option<&'a str>,
    print: Option<&'a str>,
    /// `block 32 free {`.
    free: bool,
    /// `block upbeat {`.
    upbeat: bool,
    lines: &'a [StaffLine],
    /// The key in force for the block: its scope's, else the header's, else none.
    key: Option<Key>,
    /// The key scope it is in (an index into `File::scopes`), for `let` names.
    scope: Option<usize>,
}

/// `order`: the blocks of the file as they are played.
fn build(
    source: &str,
    file: &File,
    order: &[&Block],
    repeated: &[crate::form::Repeated],
) -> Result<(Piece, Vec<Diagnostic>), Vec<Diagnostic>> {
    let time = file.time.unwrap_or(DEFAULT_TIME);
    let (parts, declared, mut diags) = declare_parts(source, file);

    let blocks: Vec<BlockView> = if file.blocks.is_empty() {
        // `resolve` has already returned for a file with no music.
        vec![BlockView {
            anchor: file.lines[0].staff_span,
            range: None,
            explicit: false,
            name: None,
            print: None,
            free: false,
            upbeat: false,
            lines: &file.lines,
            key: file.key,
            scope: None,
        }]
    } else {
        order
            .iter()
            .map(|b| BlockView {
                anchor: b.keyword_span,
                range: b.range,
                explicit: true,
                name: b.name.as_ref().map(|(name, _)| name.as_str()),
                print: b.print.as_deref(),
                free: b.free,
                upbeat: b.upbeat,
                lines: &b.lines,
                key: b.key.or(file.key),
                scope: b.scope,
            })
            .collect()
    };

    let names = define_lets(source, file, &mut diags);
    let mut hints = Vec::new();
    // What a voice has is kept at its staff's index `k`, or for a second voice at `k` after the last
    // staff (contract 0.12, D3); what belongs to the staff, at `k`.
    let second = parts.len();
    let two = two_voices(&blocks, &parts);
    let mut events: Vec<Vec<Event>> = vec![Vec::new(); 2 * second];
    let mut dynamics: Vec<Vec<Dynamic>> = vec![Vec::new(); parts.len()];
    let mut words: Vec<Vec<Words>> = vec![Vec::new(); parts.len()];
    let mut slurs: Vec<Vec<Slur>> = vec![Vec::new(); 2 * second];
    let mut tuplets: Vec<Vec<Tuplet>> = vec![Vec::new(); 2 * second];
    let mut small: Vec<Vec<Passage>> = vec![Vec::new(); 2 * second];
    let mut trill_ends: Vec<Vec<TrillEnd>> = vec![Vec::new(); 2 * second];
    let mut clefs: Vec<Vec<(ClefChange, Span)>> = vec![Vec::new(); parts.len()];
    // With the word each was written with.
    let mut octaves: Vec<Vec<(OctaveLine, Span)>> = vec![Vec::new(); parts.len()];
    // Every new tempo, with the staff it is written on: it is for all of them (0.9, D10).
    let mut tempos: Vec<Pace> = Vec::new();
    // Every `ped` and `*`, on whichever line of its part it is written (0.12, D5).
    let mut presses: Vec<Press> = Vec::new();
    // The slur still open in each voice: it may close on a later line (0.9, D7).
    let mut open_slurs: Vec<Option<OpenSlur>> = vec![None; 2 * second];
    // True after a line that was not read, whose `(` or `)` another line may need.
    let mut slurs_unread = false;
    let mut hairpins: Vec<Vec<Hairpin>> = vec![Vec::new(); parts.len()];
    // The dynamic after the last `}` of each staff's line before, and those that turned out to be
    // where a hairpin arrives: the staff, which of its hairpins, and the place (0.10, D3).
    let mut line_ends: Vec<Option<DynamicSyntax>> = vec![None; parts.len()];
    let mut arrivals: Vec<(usize, usize, Span)> = Vec::new();
    // The same for a dynamic before a `:|`, when the hairpin goes that way (0.13, D1).
    let mut before_repeats: Vec<(usize, usize, Level)> = Vec::new();
    // The repeat signs of the piece, what may not go over them, and what is tied over a barline.
    let mut signs: Vec<repeats::Sign> = Vec::new();
    let mut endings: Vec<repeats::Ending> = Vec::new();
    let mut jumps: Vec<repeats::Mark> = Vec::new();
    // Behind a jump that goes back, a coda is not what comes next in the music.
    let written = blocks.iter().flat_map(|b| b.lines);
    let has_coda = (written.flat_map(|l| &l.jumps)).any(|j| j.word == JumpWord::Coda);
    // What is tied, and which trill still sounds, at the *To Coda* of each voice: the coda goes on from there.
    let mut into_coda: Vec<(Vec<Tied>, Option<TiedTrill>)> = vec![(Vec::new(), None); 2 * second];
    // The same at the end of each block: the next one goes on from there (0.14, D5).
    let mut into_next = into_coda.clone();
    // And before the first ending, which a later one goes on from.
    let mut into_endings = into_coda.clone();
    // A slur that ends on a note tied into the next block, by its voice, its index there, and the index of
    // its passage: it is drawn to where the tie ends.
    let mut tied_slurs: Vec<(usize, usize, usize)> = Vec::new();
    let mut passages: Vec<repeats::Passage> = Vec::new();
    let mut tied_out: Vec<repeats::TiedOut> = Vec::new();
    let mut next_id = 1;
    // u64: a written range can end at u32::MAX, and one past it must not overflow (E01).
    let mut next_bar: u64 = 1;
    // The key timeline: a span wherever the key in force changes (K4). A piece that
    // never has a key keeps it empty, as in 0.1.
    let mut keys: Vec<KeySpan> = Vec::new();
    let mut key_now: Option<Key> = None;
    let mut layout = Layout {
        time,
        odd: BTreeMap::new(),
        less: Vec::new(),
        blocks: Vec::new(),
    };
    // The lines with a bar that is short beside a sign, and where: its joins are checked at the end (0.13, D3).
    let mut short_lines: Vec<repeats::Short> = Vec::new();
    // The ones that are just too short.
    let mut too_short: Vec<repeats::Short> = Vec::new();
    for (nth, block) in blocks.iter().enumerate() {
        let start = next_bar;
        let silent = vec![(Vec::new(), None); 2 * second];
        let mut arriving = std::mem::replace(&mut into_next, silent);
        let next_block = blocks.get(nth + 1);
        // True where that block has a line for this voice, or one that could not be read.
        let goes_on_in = |v: usize, next: &BlockView| {
            next.lines.iter().any(|line| {
                let (_, voice) = voice_of(&line.staff);
                match line_part(source, line, &parts, &declared, file.parts.is_empty()) {
                    Ok(part) => {
                        part.is_some_and(|k| v == k + second * usize::from(voice == Some(1)))
                    }
                    Err(_) => true,
                }
            })
        };
        layout.blocks.push((start, block.name.map(String::from)));
        if block.upbeat && nth > 0 {
            diags.push(upbeat_error(
                source,
                block.anchor,
                "an upbeat can only open the piece",
                "for a section that begins with one, write the sign inside the bar, such as `C5/2. :|: G4/4`",
            ));
            continue;
        }
        if block.key != key_now {
            key_now = block.key;
            if let Ok(from_bar) = u32::try_from(start) {
                keys.push(KeySpan {
                    from_bar,
                    key: key_now,
                });
            }
        }
        let short = match block.free {
            true => Vec::new(),
            false => {
                let ended = signs.iter().any(|s| !s.starts && s.after + 1 == start);
                let next = blocks.get(nth + 1).map_or(&[][..], |b| b.lines);
                let goes_on = next.iter().flat_map(|l| &l.repeats).any(|s| s.after == 0);
                let is_last = nth + 1 == blocks.len();
                short_bars(
                    source,
                    block,
                    &names,
                    time,
                    (ended, goes_on, is_last, start),
                    &layout,
                )
            }
        };
        if block.upbeat {
            layout.uncounted(start);
        }
        for bar in &short {
            let place = start + bar.nth as u64;
            layout.add(place, bar.length, false, bar.offset);
            if bar.offset > Time::from_integer(0) && !block.upbeat {
                layout.uncounted(place);
            }
        }
        if block.upbeat
            && let Some(d) = wrong_upbeat(source, block, &short)
        {
            diags.push(d);
            next_bar = start + 1;
            continue;
        }
        // How many bars of the lines have no number of their own.
        let zero = Time::from_integer(0);
        let cuts = short.iter().filter(|b| b.offset > zero && !block.upbeat);
        let cuts = cuts.count() as u64;
        let first_number = layout.number(start)
            + u64::from(
                short
                    .first()
                    .is_some_and(|b| b.nth == 0 && b.offset > zero && !block.upbeat),
            );
        // R4: a written range starts where the previous block ended, and fits its lines.
        if let Some(r) = block.range {
            if u64::from(r.first) != first_number {
                let message = if first_number == 1 {
                    format!(
                        "this block starts at bar {}; the piece starts at bar 1",
                        r.first
                    )
                } else {
                    format!(
                        "this block starts at bar {}; the previous block ended at bar {}",
                        r.first,
                        first_number - 1
                    )
                };
                diags.push(error(
                    source,
                    "E0304",
                    r.span,
                    message,
                    Some(format!("start this block at bar {first_number}")),
                ));
            }
            if r.last < r.first {
                diags.push(error(
                    source,
                    "E0303",
                    r.span,
                    format!("block {} ends before it starts", r.label()),
                    Some("write the smaller bar number first, such as `block 1..2`".into()),
                ));
                continue;
            }
        }
        let count = match block.range {
            Some(r) => u64::from(r.last - r.first) + 1 + cuts,
            None if block.upbeat => 1,
            None => block.lines.first().map_or(0, |l| l.bars.len() as u64),
        };
        let label = match block.range {
            Some(r) => format!("block {}", r.label()),
            None if block.upbeat => "the upbeat".to_string(),
            None if block.name.is_some() => format!("`{}`", block.name.unwrap_or_default()),
            None if block.explicit => {
                format!("block {}", bar_label(first_number, count - cuts.min(count)))
            }
            None => "the music".to_string(),
        };

        let (block_signs, block_endings, block_jumps, wrong) =
            repeats::of_block(source, block.lines, start, &|bar| layout.named(bar));
        diags.extend(wrong);
        if block_endings.iter().any(|e| e.number == 1) {
            into_endings = vec![(Vec::new(), None); 2 * second];
        }
        // No note is split over a repeat sign or an end of an ending for the writer: they say where a
        // tie goes.
        let is_sign = |bar: u64| {
            block_signs.iter().any(|s| s.after == bar)
                || block_endings
                    .iter()
                    .any(|e| [e.first - 1, e.last].contains(&bar))
                || block_jumps.iter().any(|j| j.after() == bar)
        };
        // An ending that goes back, or a jump before the coda: what comes next in the text is not what comes
        // next in the music.
        let goes_back = |bar: u64| {
            let closed = block_signs.iter().any(|s| !s.starts && s.after == bar);
            let jump = block_jumps.iter().any(|j| j.bar == bar && j.goes_back());
            closed && block_endings.iter().any(|e| e.last == bar) || jump && has_coda
        };
        if block.free {
            let mut longest: Vec<Time> = Vec::new();
            for line in block.lines {
                let items = lengths(source, line, &names, block, true).items;
                for (n, bar) in items.iter().take(count as usize).enumerate() {
                    let lasts: Time = bar
                        .iter()
                        .filter_map(Item::length)
                        .map(Duration::value)
                        .sum();
                    match longest.get_mut(n) {
                        Some(so_far) => *so_far = lasts.max(*so_far),
                        None => longest.push(lasts),
                    }
                }
            }
            layout.add_free(start, longest);
        }

        // A slur stays in a block that has a name, which may be followed by another one each time.
        let closes_slurs = block.name.is_some() || next_block.is_some_and(|b| b.name.is_some());
        // The staves with a line, and which of their voices it is for, if it says so.
        let mut seen: Vec<(usize, Option<usize>, &StaffLine)> = Vec::new();
        let mut mixed: Vec<Option<usize>> = Vec::new();
        // A line whose staff name is wrong may be the "missing" staff: no E0309 then.
        let mut unknown_line = false;
        for line in block.lines {
            let (_, voice) = voice_of(&line.staff);
            let target = match line_part(source, line, &parts, &declared, file.parts.is_empty()) {
                Ok(t) => t,
                Err(d) => {
                    diags.push(d);
                    unknown_line = true;
                    None
                }
            };
            let unread = !line.slurs.is_empty();
            let of_staff = seen.iter().filter(|(k, ..)| Some(*k) == target);
            let voices: Vec<Option<usize>> = of_staff.map(|(_, voice, _)| *voice).collect();
            if voices.iter().any(|v| v.is_none() != voice.is_none()) {
                // `melody:` with `melody.1:` and `melody.2:` is one mistake.
                if !mixed.contains(&target) {
                    diags.push(both_ways(source, line));
                }
                mixed.push(target);
                unknown_line = true;
                slurs_unread |= unread;
                continue;
            }
            if voices.contains(&voice) {
                slurs_unread |= unread;
                unknown_line |= voice.is_some();
                diags.push(error(
                    source,
                    "E0310",
                    line.staff_span,
                    format!("{} already has a line in this block", line.staff),
                    Some(match voice_of(&line.staff) {
                        (staff, Some(_)) => {
                            format!("the upper voice is `{staff}.1:` and the lower one `{staff}.2:`")
                        }
                        _ => {
                            "write the staff once and put all its bars on one line, separated by `|`"
                                .into()
                        }
                    }),
                ));
                continue;
            }
            seen.extend(target.map(|k| (k, voice, line)));
            let bars = line.bars.len() as u64;
            // One hand has the sign inside a bar, and this one does not cut it.
            let whole = |b: &&ShortBar| {
                let earlier = short.iter().filter(|c| c.offset > zero && c.nth < b.nth);
                b.offset > zero && b.nth > 0 && earlier.count() == 0
            };
            if let Some(cut) = short.iter().find(whole)
                && bars + cuts == count
                && !block.upbeat
                && line.repeats.is_empty()
            {
                let bar = layout.named(start + cut.nth as u64);
                let other = &block.lines[cut.line].staff;
                diags.push(error(
                    source,
                    "E0303",
                    line.staff_span,
                    format!(
                        "{other} repeats in the middle of {bar}, but {} has no barline there",
                        line.staff
                    ),
                    Some(format!(
                        "split {bar} of {} with `|` at the same beat",
                        line.staff
                    )),
                ));
                slurs_unread |= unread;
                continue;
            }
            if bars != count {
                // By their numbers: both parts of a bar that a sign cuts are one.
                let (bars, count) = (bars - cuts.min(bars), count - cuts);
                let message = match block.range {
                    Some(r) => format!(
                        "block {} has {count} {}; {} has {bars}",
                        r.label(),
                        if count == 1 { "bar" } else { "bars" },
                        line.staff
                    ),
                    None => format!(
                        "the lines of this block differ: {} has {count} {}, {} has {bars}",
                        block.lines[0].staff,
                        if count == 1 { "bar" } else { "bars" },
                        line.staff
                    ),
                };
                let at = block.range.map_or(line.staff_span, |r| r.span);
                let lone_bar_rest = matches!(line.bars.as_slice(), [bar] if matches!(bar.as_slice(), [BarItem::BarRest(..)]));
                let help = match block.range {
                    // `R` rests one bar: the writer may have meant it to fill the block.
                    Some(_) if lone_bar_rest => format!(
                        "write one `R` for each bar of {}, separated by `|`",
                        line.staff
                    ),
                    Some(r) if bars > 0 => {
                        let last = u64::from(r.first) + bars - 1;
                        let range = if bars == 1 {
                            format!("{}", r.first)
                        } else {
                            format!("{}..{last}", r.first)
                        };
                        format!(
                            "write `block {range}` to match {}, or give {} {count} {}",
                            line.staff,
                            line.staff,
                            if count == 1 { "bar" } else { "bars" }
                        )
                    }
                    Some(_) => "give the line some bars, or remove it".to_string(),
                    None => "give every line of the block the same number of bars".to_string(),
                };
                diags.push(error(source, "E0303", at, message, Some(help)));
                slurs_unread |= unread;
                continue;
            }
            let Some(k) = target else {
                slurs_unread |= unread;
                continue;
            };
            let v = if voice == Some(1) { k + second } else { k };
            let staff_name = line.staff.as_str();
            let turned = turned_back(source, line, |bar| goes_back(start + bar as u64));
            let line = match &turned {
                Some((line, wrong)) => {
                    diags.extend(wrong.iter().cloned());
                    line
                }
                None => line,
            };
            diags.extend(wrong_in_voice(source, line, voice, block.free));

            if let Some(c) =
                (line.clefs.first()).filter(|_| parts[k].clef == Clef::TrebleOctaveDown)
            {
                diags.push(error(
                    source,
                    "E0333",
                    c.span,
                    "a guitar has one clef, so it cannot change".into(),
                    Some("leave it out".into()),
                ));
            }
            diags.extend(no_fingering(source, line, &parts[k]));
            let Lengths {
                items: full,
                ends,
                groups,
                unfilled,
                first_note_error,
                hints: more_hints,
                diags: mut found,
            } = lengths(source, line, &names, block, voice.is_none());
            hints.extend(more_hints);
            diags.append(&mut found);
            // The note a `~` has just tied: its index in `events[v]` and its pitch.
            // And the trill still sounding on it. Both may come from the block before.
            let (mut pending, mut trill) = std::mem::take(&mut arriving[v]);
            let named_before = nth.checked_sub(1).and_then(|n| blocks[n].name);
            // The last chord of this line, for `q`: what it sounds, not how it was written.
            let mut last_chord: Option<Vec<ChordNote>> = None;
            // T12: how much of a note split at the last barline runs on into this bar.
            let mut held = Time::from_integer(0);
            // Where each item of the line starts and ends, for its hairpins, and how many events the
            // staff had before it, for its slurs.
            let mut spans: Vec<((usize, usize), Time, Time, usize)> = Vec::new();
            let errors_before = diags.len();
            for (j, written) in full.iter().enumerate() {
                // Fits u32: a block's bar count matches its lines, or it was reported above.
                let number = start + j as u64;
                let ending = block_endings.iter().find(|e| e.first == number);
                let word = |word: JumpWord| {
                    let mut here = block_jumps.iter().filter(|j| j.bar == number);
                    here.any(|j| j.word == word)
                };
                match ending.map(|e| e.number) {
                    Some(1) => into_endings[v] = (pending.clone(), trill),
                    Some(_) => (pending, trill) = into_endings[v].clone(),
                    None if word(JumpWord::Coda) => {
                        (pending, trill) = std::mem::take(&mut into_coda[v]);
                    }
                    None => {}
                }
                // The first note of a later ending or of the coda goes on with a tie, but as a note of its own.
                let into = match ending.map(|e| e.number) {
                    Some(number) if number > 1 => Some(format!("`ending {number}`")),
                    None if word(JumpWord::Coda) => Some("the coda".into()),
                    _ => None,
                };
                let enters = |now: Time| into.is_some() && now == layout.start(number);
                // For the messages about a tie out of the block before, or into this one.
                let first = |now: Time| j == 0 && now == layout.start(number);
                let tied_from = |now: Time| named_before.filter(|_| first(now) && into.is_none());
                let tied_into = |now: Time| match &into {
                    Some(into) => enters(now).then(|| format!(" in {into}")),
                    None => block
                        .name
                        .filter(|_| first(now))
                        .map(|b| format!(" in `{b}`")),
                };
                if written.is_empty() {
                    // At the `|` that closes the bar, or the staff name if there is none.
                    let at = line.pipes.get(j).copied().unwrap_or(line.staff_span);
                    let sign = |at: Span| &source[at.start as usize..at.end as usize] == ":|";
                    let before = j.checked_sub(1).and_then(|j| line.pipes.get(j));
                    if sign(at) && before.is_some_and(|b| sign(*b)) {
                        let message = "this `:|` is written twice".into();
                        diags.push(error(
                            source,
                            "E0403",
                            at,
                            message,
                            Some("take one out".into()),
                        ));
                        continue;
                    }
                    // An upbeat has no length of its own to be silent for.
                    let help = match block.upbeat && block.lines.len() == 1 {
                        true => "write its notes, or remove the block",
                        false => "write `R` for a bar of silence",
                    };
                    diags.push(error(
                        source,
                        "E0403",
                        at,
                        format!("{} is empty", bar_of(&layout.named(number), &line.staff)),
                        Some(help.into()),
                    ));
                    continue;
                }
                // L3: `R` stands alone in its bar. The bar is then not length-checked, so
                // there is exactly one diagnostic.
                if written.len() > 1
                    && let Some(at) = written.iter().find_map(|i| match i {
                        Item::BarRest(span, _) => Some(*span),
                        _ => None,
                    })
                {
                    diags.push(error(
                        source,
                        "E0404",
                        at,
                        "`R` must be alone in its bar".into(),
                        Some(
                            "give it a bar of its own with `|`, or write a rest of one length, such as `r/4`"
                                .into(),
                        ),
                    ));
                    continue;
                }
                let whole_bar = matches!(written.as_slice(), [Item::BarRest(..)]);
                let next = full.get(j + 1);
                let unchecked =
                    first_note_error || whole_bar || block.free || unfilled.contains(&j);
                let split = if unchecked || is_sign(number) {
                    None
                } else {
                    split_last_note(time, held, written, next.map(Vec::as_slice))
                };
                if !unchecked && split.is_none() {
                    let staff = &line.staff;
                    match short.iter().find(|b| b.nth == j) {
                        Some(short) => {
                            let of = (layout.named(number), &block.lines[short.line].staff[..]);
                            diags.extend(shorter(source, staff, of, short.length, written));
                            short_lines.push(repeats::Short {
                                bar: number,
                                staff: staff.clone(),
                                lasts: short.length,
                                at: written[0].span(),
                            });
                        }
                        None => {
                            let named = layout.named(number);
                            let wrong = bar_check(source, staff, &named, time, held, written);
                            if wrong.as_ref().is_some_and(|d| d.code == "E0401") {
                                let lengths = written.iter().filter_map(Item::length);
                                too_short.push(repeats::Short {
                                    bar: number,
                                    staff: staff.clone(),
                                    lasts: held + lengths.map(Duration::value).sum::<Time>(),
                                    at: written[0].span(),
                                });
                            }
                            diags.extend(wrong);
                        }
                    }
                }
                let incoming = std::mem::replace(&mut held, Time::from_integer(0));
                let bar_length = layout.length(number);
                let mut now = layout.start(number) + incoming;
                if let Some(s) = &split {
                    held = s.over;
                }
                // A2-A4: a written accidental lasts to the barline, for the same letter and octave.
                let mut in_bar: HashMap<(Letter, i8), i8> = HashMap::new();
                // The same as a player reads it off the page, for ornaments (0.8, Q9): every
                // struck note's alteration, a named chord's too.
                let mut on_page: HashMap<(Letter, i8), i8> = HashMap::new();
                for at in 0..=written.len() {
                    // The end of the trill on the item before, whose signs come after that and before this.
                    let mut ends = line.trill_ends.iter().zip(&ends);
                    if let Some((end, octaves)) = at
                        .checked_sub(1)
                        .and_then(|before| ends.find(|(t, _)| (t.bar, t.item) == (j, before)))
                    {
                        let cut = split.is_some() && at == written.len();
                        let read = trill_end(source, end, cut, trill, &pending, events[v].last());
                        diags.extend(read.err().flatten());
                        let mut notes = Vec::new();
                        for (n, octave) in end.notes.iter().zip(octaves) {
                            let place = (n.letter, *octave);
                            let plain = block.key.map_or(0, |k| k.alter_for(n.letter));
                            let alter = n.accidental.or(in_bar.get(&place).copied());
                            let pitch = Pitch {
                                letter: n.letter,
                                alter: alter.unwrap_or(plain),
                                octave: *octave,
                            };
                            in_bar.extend(n.accidental.map(|a| (place, a)));
                            on_page.insert(place, pitch.alter);
                            diags.extend(midi_range(source, n.span, pitch));
                            diags.extend(held_in_trill(
                                source,
                                n.span,
                                pitch,
                                trill,
                                events[v].last(),
                            ));
                            notes.push(EndNote {
                                id: next_id,
                                pitch,
                                finger: n.finger.map(|(finger, _)| finger),
                                src: Some(n.span),
                            });
                            next_id += 1;
                        }
                        let after = events[v].last().map_or(0, |e| e.id);
                        trill_ends[v].push(TrillEnd { after, notes });
                    }
                    let Some(item) = written.get(at) else { break };
                    let dynamic = line.dynamics.iter().find(|d| (d.bar, d.item) == (j, at));
                    let lasts = match item {
                        Item::BarRest(..) => bar_length,
                        _ => item.length().map_or(Time::from_integer(0), Duration::value),
                    };
                    spans.push(((j, at), now, now + lasts, events[v].len()));
                    if let Some(d) = dynamic {
                        diags.extend(wrong_hand(
                            source,
                            d.level.as_str(),
                            d.hand,
                            d.span,
                            &parts[k],
                        ));
                        // `cresc { … } ff` at the end of the block before: with this one after it,
                        // that is where the hairpin arrives (0.10, D3).
                        if let Some(end) = line_ends[k]
                            .clone()
                            .filter(|_| dynamics[k].last().is_some_and(|before| before.at == now))
                        {
                            let hairpin = hairpins[k].iter().rposition(|h| h.to == now);
                            if let Some(n) = hairpin {
                                dynamics[k].pop();
                                let h = &mut hairpins[k][n];
                                h.arrives = Some(end.level);
                                arrivals.push((k, n, end.span));
                            }
                        }
                        dynamics[k].push(Dynamic {
                            at: now,
                            level: d.level,
                            one_hand: parts[k].two_staff,
                        });
                    }
                    let (n, octave, length) = match item {
                        Item::Grace(g, notes) => {
                            // E0321 out of the block before; in one line it is found as that is read.
                            if let Some(tie) = pending.first().map(|t| t.tie) {
                                pending.clear();
                                let notes = match block.name {
                                    Some(name) => {
                                        format!("the grace notes at the start of `{name}`")
                                    }
                                    None => "grace notes".into(),
                                };
                                let message = format!("a tie cannot pass over {notes}");
                                let help = "put the grace notes before the first note of the tie, or remove the `~`";
                                diags.push(error(source, "E0321", tie, message, Some(help.into())));
                            }
                            // One event per grace note at the main note's time, orders -k..-1 (D7).
                            // Signs follow the usual rules (D4): a written sign lasts to the barline.
                            let count = g.notes.len() as i16;
                            let main = written.get(at + 1).and_then(Item::length);
                            let in_tuplet = main.and_then(|main| main.tuplet);
                            let long = if g.long {
                                // The main note, and its first piece when the barline cuts it.
                                let first = match &split {
                                    Some(s) if at + 2 == written.len() => Some(s.inside[0]),
                                    _ => main,
                                };
                                let (Some(main), Some(first)) = (main, first) else {
                                    continue;
                                };
                                match long_grace(source, g, main, first) {
                                    Ok(length) => Some(length),
                                    Err(d) => {
                                        diags.push(d);
                                        continue;
                                    }
                                }
                            } else {
                                None
                            };
                            for (j, (n, (octave, (base, dots)))) in
                                g.notes.iter().zip(notes).enumerate()
                            {
                                let alter = match n.accidental {
                                    Some(a) => {
                                        in_bar.insert((n.letter, *octave), a);
                                        a
                                    }
                                    None => {
                                        in_bar.get(&(n.letter, *octave)).copied().unwrap_or_else(
                                            || block.key.map_or(0, |k| k.alter_for(n.letter)),
                                        )
                                    }
                                };
                                let pitch = Pitch {
                                    letter: n.letter,
                                    alter,
                                    octave: *octave,
                                };
                                diags.extend(midi_range(source, n.span, pitch));
                                on_page.insert((n.letter, *octave), alter);
                                events[v].push(Event {
                                    id: next_id,
                                    at: Position {
                                        time: now,
                                        order: j as i16 - count,
                                    },
                                    kind: EventKind::Grace {
                                        pitch,
                                        written: long.unwrap_or(Duration {
                                            tuplet: in_tuplet,
                                            ..Duration::new(*base, *dots)
                                        }),
                                        long: g.long,
                                        finger: n.finger.map(|(finger, _)| finger),
                                    },
                                    src: Some(n.span),
                                });
                                next_id += 1;
                            }
                            continue;
                        }
                        Item::BarRest(span, marks) => {
                            let into = tied_into(now);
                            diags.extend(no_note_to_join(
                                source,
                                std::mem::take(&mut pending),
                                into.as_deref(),
                            ));
                            events[v].push(Event {
                                id: next_id,
                                at: Position {
                                    time: now,
                                    order: 0,
                                },
                                kind: EventKind::Rest {
                                    length: bar_length,
                                    written: None,
                                    style: RestStyle::FullBar,
                                    marks: marks.iter().map(|(m, _)| *m).collect(),
                                },
                                src: Some(*span),
                            });
                            next_id += 1;
                            now += bar_length;
                            continue;
                        }
                        Item::Rest(r, dur) => {
                            let dur = *dur;
                            let into = tied_into(now);
                            diags.extend(no_note_to_join(
                                source,
                                std::mem::take(&mut pending),
                                into.as_deref(),
                            ));
                            events[v].push(Event {
                                id: next_id,
                                at: Position {
                                    time: now,
                                    order: 0,
                                },
                                kind: EventKind::Rest {
                                    length: dur.value(),
                                    written: Some(dur),
                                    style: if r.hidden {
                                        RestStyle::Hidden
                                    } else {
                                        RestStyle::Normal
                                    },
                                    marks: r.marks.iter().map(|(m, _)| *m).collect(),
                                },
                                src: Some(r.span),
                            });
                            next_id += 1;
                            now += dur.value();
                            continue;
                        }
                        Item::Chord(c, octaves, dur) => {
                            let dur = *dur;
                            if c.notes.is_empty() {
                                diags.push(error(
                                    source,
                                    "E0104",
                                    c.span,
                                    "an empty chord is not built yet".into(),
                                    None,
                                ));
                                continue;
                            }
                            let mut notes = Vec::new();
                            let mut seen: Vec<(Pitch, String)> = Vec::new();
                            for (n, octave) in c.notes.iter().zip(octaves) {
                                // A pitch of the same letter and octave as a tied one is that tie
                                // going on: it keeps the tied pitch's alteration (A4).
                                let tie_carry = pending
                                    .iter()
                                    .map(|t| t.pitch)
                                    .find(|p| p.letter == n.letter && p.octave == *octave);
                                let alter = match n.accidental {
                                    Some(a) if tie_carry.is_some() => a,
                                    // A chord name is absolute: its signs do not last to the
                                    // barline, so a plain note after it is not altered by it.
                                    Some(a) if c.label.is_some() => a,
                                    Some(a) => {
                                        in_bar.insert((n.letter, *octave), a);
                                        a
                                    }
                                    None if tie_carry.is_some() => tie_carry.map_or(0, |p| p.alter),
                                    None => {
                                        in_bar.get(&(n.letter, *octave)).copied().unwrap_or_else(
                                            || block.key.map_or(0, |k| k.alter_for(n.letter)),
                                        )
                                    }
                                };
                                let pitch = Pitch {
                                    letter: n.letter,
                                    alter,
                                    octave: *octave,
                                };
                                diags.extend(midi_range(source, n.span, pitch));
                                if tie_carry.is_none() {
                                    on_page.insert((n.letter, *octave), alter);
                                }
                                let key_alter = block.key.map_or(0, |k| k.alter_for(n.letter));
                                let name = spell(pitch, n.accidental == Some(0), key_alter);
                                // E0504: a chord holds each sound, and each line or space, once.
                                if let Some((message, help)) =
                                    seen.iter().find_map(|(other, other_name)| {
                                        chord_clash(pitch, &name, *other, other_name)
                                    })
                                {
                                    // The writer of a name never wrote the two notes, so say
                                    // which words of the name give them (0.7, D11).
                                    let (message, help) = match &c.label {
                                        Some(label) => (name_clash(label, pitch, &seen), None),
                                        None => (message, Some(help)),
                                    };
                                    diags.push(error(source, "E0504", n.span, message, help));
                                }
                                seen.push((pitch, name));
                                let held = pending.iter().any(|t| t.pitch == pitch);
                                diags.extend(held_finger(source, n, held));
                                notes.push(ChordNote {
                                    pitch,
                                    finger: n.finger.map(|(finger, _)| finger),
                                    tie_next: n.tie.is_some() || c.tie.is_some(),
                                });
                            }
                            // Stored low to high (D5).
                            notes.sort_by_key(|n| n.pitch.midi());
                            let chord: Vec<Pitch> = notes.iter().map(|n| n.pitch).collect();
                            let ornament = c.ornament.and_then(|written| {
                                let here = Ornamented {
                                    pitches: &chord,
                                    pending: &pending,
                                    on_page: &on_page,
                                    key: block.key,
                                };
                                here.ornament(source, written, &mut diags)
                            });
                            let held_over =
                                chord.iter().all(|p| pending.iter().any(|t| t.pitch == *p));
                            diags.extend(held_dynamic(source, dynamic, held_over));
                            let others = chord.len() > 1;
                            let marks =
                                rolled(source, &c.marks, others, c.ornament.is_some(), &mut diags);
                            let marks = played(
                                source,
                                &marks,
                                held_over,
                                notes.iter().any(|n| n.tie_next),
                                &mut diags,
                            );
                            trill = TiedTrill::next(
                                source, trill, ornament, c.ornament, &chord, &pending, &mut diags,
                            );
                            // The ties waiting for this chord must find their pitch in it (D8).
                            diags.extend(match_ties(
                                source,
                                &pending,
                                &seen,
                                true,
                                (c.span, tied_from(now)),
                            ));
                            if !enters(now) {
                                set_note_ties(&pending, &seen, &mut events[v]);
                            }
                            pending.clear();
                            // The ties this chord starts, one per tied pitch.
                            let chord_text = source[c.span.start as usize..c.span.end as usize]
                                .trim_end_matches('~')
                                .to_string();
                            for (n, octave) in c.notes.iter().zip(octaves) {
                                let Some(tie) = n.tie.or(c.tie) else { continue };
                                if let Some((pitch, name)) = seen
                                    .iter()
                                    .find(|(p, _)| p.letter == n.letter && p.octave == *octave)
                                {
                                    pending.push(Tied {
                                        event: events[v].len(),
                                        pitch: *pitch,
                                        name: name.clone(),
                                        tie,
                                        text: if n.tie.is_some() {
                                            crate::syntax::pitch_text(source, n).to_string()
                                        } else {
                                            chord_text.clone()
                                        },
                                        from_note: false,
                                    });
                                }
                            }
                            last_chord = Some(
                                notes
                                    .iter()
                                    .map(|n| ChordNote {
                                        pitch: n.pitch,
                                        tie_next: false,
                                        // `q` repeats a chord without its fingers (0.8, D8).
                                        finger: None,
                                    })
                                    .collect(),
                            );
                            events[v].push(Event {
                                id: next_id,
                                at: Position {
                                    time: now,
                                    order: 0,
                                },
                                kind: EventKind::Chord {
                                    notes,
                                    written: dur,
                                    name: chord_name(c, file.chord_symbols),
                                    ornament,
                                    marks,
                                },
                                src: Some(c.span),
                            });
                            next_id += 1;
                            now += dur.value();
                            continue;
                        }
                        Item::Repeat(r, dur) => {
                            let dur = *dur;
                            // E0317 was reported by `carry`, so there is no chord to build.
                            let Some(mut notes) = last_chord.clone() else {
                                continue;
                            };
                            for n in &mut notes {
                                n.tie_next = r.tie.is_some();
                            }
                            let names: Vec<(Pitch, String)> = notes
                                .iter()
                                .map(|n| {
                                    let key_alter =
                                        block.key.map_or(0, |k| k.alter_for(n.pitch.letter));
                                    (n.pitch, spell(n.pitch, false, key_alter))
                                })
                                .collect();
                            diags.extend(match_ties(
                                source,
                                &pending,
                                &names,
                                true,
                                (r.span, tied_from(now)),
                            ));
                            // The signs follow the usual rules for the new position (D7).
                            for n in &notes {
                                let place = (n.pitch.letter, n.pitch.octave);
                                // A sign that a tie carries here does not last (A4).
                                if !pending.iter().any(|t| t.pitch == n.pitch) {
                                    in_bar.insert(place, n.pitch.alter);
                                    on_page.insert(place, n.pitch.alter);
                                }
                            }
                            let chord: Vec<Pitch> = notes.iter().map(|n| n.pitch).collect();
                            let ornament = r.ornament.and_then(|written| {
                                let here = Ornamented {
                                    pitches: &chord,
                                    pending: &pending,
                                    on_page: &on_page,
                                    key: block.key,
                                };
                                here.ornament(source, written, &mut diags)
                            });
                            trill = TiedTrill::next(
                                source, trill, ornament, r.ornament, &chord, &pending, &mut diags,
                            );
                            let held_over =
                                chord.iter().all(|p| pending.iter().any(|t| t.pitch == *p));
                            diags.extend(held_dynamic(source, dynamic, held_over));
                            let others = chord.len() > 1;
                            let marks =
                                rolled(source, &r.marks, others, r.ornament.is_some(), &mut diags);
                            let marks =
                                played(source, &marks, held_over, r.tie.is_some(), &mut diags);
                            if !enters(now) {
                                set_note_ties(&pending, &names, &mut events[v]);
                            }
                            pending.clear();
                            if let Some(tie) = r.tie {
                                let text = source[r.span.start as usize..r.span.end as usize]
                                    .trim_end_matches('~')
                                    .to_string();
                                for (pitch, name) in &names {
                                    pending.push(Tied {
                                        event: events[v].len(),
                                        pitch: *pitch,
                                        name: name.clone(),
                                        tie,
                                        text: text.clone(),
                                        from_note: false,
                                    });
                                }
                            }
                            events[v].push(Event {
                                id: next_id,
                                at: Position {
                                    time: now,
                                    order: 0,
                                },
                                kind: EventKind::Chord {
                                    notes: notes.clone(),
                                    written: dur,
                                    name: None,
                                    ornament,
                                    marks,
                                },
                                src: Some(r.span),
                            });
                            next_id += 1;
                            now += dur.value();
                            continue;
                        }
                        Item::Note(n, octave, length) => (n, octave, length),
                    };
                    // A note right after a `~`, on the same letter and octave, is the tied note
                    // going on: it keeps that note's alteration (A4) and starts no new one.
                    let tie_carry = pending
                        .iter()
                        .map(|t| t.pitch)
                        .find(|p| p.letter == n.letter && p.octave == *octave);
                    let alter = match n.accidental {
                        Some(a) if tie_carry.is_some() => a,
                        Some(a) => {
                            in_bar.insert((n.letter, *octave), a);
                            a
                        }
                        None if tie_carry.is_some() => tie_carry.map_or(0, |p| p.alter),
                        // Else the key signature (A1): natural when there is no key.
                        None => in_bar
                            .get(&(n.letter, *octave))
                            .copied()
                            .unwrap_or_else(|| block.key.map_or(0, |k| k.alter_for(n.letter))),
                    };
                    let pitch = Pitch {
                        letter: n.letter,
                        alter,
                        octave: *octave,
                    };
                    diags.extend(midi_range(source, n.span, pitch));
                    if tie_carry.is_none() {
                        on_page.insert((n.letter, *octave), alter);
                    }
                    let ornament = n.ornament.and_then(|written| {
                        let here = Ornamented {
                            pitches: &[pitch],
                            pending: &pending,
                            on_page: &on_page,
                            key: block.key,
                        };
                        here.ornament(source, written, &mut diags)
                    });
                    trill = TiedTrill::next(
                        source,
                        trill,
                        ornament,
                        n.ornament,
                        &[pitch],
                        &pending,
                        &mut diags,
                    );
                    let mut dur = *length;
                    // T12: the bar's last note runs past the barline: it is cut there and the
                    // pieces are tied, the first on this side, the rest on both sides.
                    let mut more: Vec<Duration> = Vec::new();
                    if let Some(s) = split.as_ref().filter(|_| at + 1 == written.len()) {
                        let text = source[n.span.start as usize..n.span.end as usize]
                            .trim_end_matches('~');
                        hints.push(split_hint(
                            source,
                            n,
                            text,
                            [number, number + 1].map(|n| layout.named(n)),
                            s,
                        ));
                        dur = s.inside[0];
                        more = s.inside[1..].iter().chain(&s.outside).copied().collect();
                    }
                    // A note after a `~` of the same pitch is another piece of the tied note.
                    let key_alter = block.key.map_or(0, |k| k.alter_for(n.letter));
                    let name = spell(pitch, n.accidental == Some(0), key_alter);
                    let goes_on =
                        matches!(pending.as_slice(), [t] if t.from_note && t.pitch == pitch);
                    let joined = match pending.as_slice() {
                        _ if goes_on && enters(now) => false,
                        [t] if goes_on => {
                            if let EventKind::Note { tied, .. } = &mut events[v][t.event].kind {
                                tied.push(dur);
                                tied.extend(&more);
                            }
                            true
                        }
                        [] => false,
                        // E0503: a tie joins notes of one pitch. The note is read as a new one,
                        // so no second error follows.
                        _ => {
                            diags.extend(match_ties(
                                source,
                                &pending,
                                &[(pitch, name.clone())],
                                false,
                                (n.span, tied_from(now)),
                            ));
                            false
                        }
                    };
                    let held = joined || pending.iter().any(|t| t.pitch == pitch);
                    diags.extend(held_finger(source, n, held));
                    diags.extend(held_dynamic(source, dynamic, held));
                    let marks = rolled(source, &n.marks, false, false, &mut diags);
                    let marks = played(source, &marks, held, n.tie.is_some(), &mut diags);
                    if let Some(t) = pending.first().filter(|_| goes_on)
                        && let EventKind::Note { marks: before, .. } = &mut events[v][t.event].kind
                    {
                        // The tied note is one event with one touch: `C4/2-~ C4/2'` is Q11 of 0.9.
                        let touch = |m: &Mark| m.is_touch() && marks.contains(m);
                        match n.marks.iter().find(|(m, _)| touch(m)) {
                            Some((_, at)) if before.contains(&Mark::Tenuto) => {
                                diags.push(error(
                                    source,
                                    "E0216",
                                    *at,
                                    "this tied note already has `-` on its first note".into(),
                                    Some("keep one of the two".into()),
                                ));
                            }
                            _ if joined => before.extend(&marks),
                            _ => {}
                        }
                    }
                    if !joined {
                        events[v].push(Event {
                            id: next_id,
                            at: Position {
                                time: now,
                                order: 0,
                            },
                            kind: EventKind::Note {
                                pitch,
                                written: dur,
                                tied: more,
                                tie_next: false,
                                ornament,
                                finger: n.finger.map(|(finger, _)| finger),
                                marks,
                            },
                            src: Some(n.span),
                        });
                        next_id += 1;
                    }
                    let before = std::mem::take(&mut pending);
                    let chain_name = match before.first() {
                        Some(t) if goes_on => t.name.clone(),
                        _ => name,
                    };
                    pending = n
                        .tie
                        .map(|tie| Tied {
                            event: events[v].len() - 1,
                            pitch,
                            name: chain_name,
                            tie,
                            text: source[n.span.start as usize..n.span.end as usize]
                                .trim_end_matches('~')
                                .to_string(),
                            from_note: true,
                        })
                        .into_iter()
                        .collect();
                    now += dur.value();
                }
                // What is tied over the barline of a free bar must reach it.
                let ends = layout.start(number) + bar_length;
                if !pending.is_empty() {
                    let pitches = pending.iter().map(|t| (t.pitch, t.name.clone(), t.tie));
                    tied_out.push(repeats::TiedOut {
                        voice: v,
                        bar: number,
                        pitches: pitches.collect(),
                    });
                    if word(JumpWord::End(Jump::ToCoda)) {
                        into_coda[v] = (pending.clone(), trill);
                    }
                    if goes_back(number) {
                        let same: Vec<_> =
                            pending.iter().map(|t| (t.pitch, t.name.clone())).collect();
                        set_note_ties(&pending, &same, &mut events[v]);
                        pending.clear();
                    }
                }
                let goes_on = j + 1 < full.len() || next_block.is_some_and(|b| goes_on_in(v, b));
                if block.free && now < ends && goes_on && !pending.is_empty() {
                    let tie = pending[0].tie;
                    pending.clear();
                    diags.push(tied_too_early(
                        source,
                        &layout.named(number),
                        &line.staff,
                        tie,
                    ));
                }
            }
            for h in &line.hairpins {
                let word = match h.kind {
                    HairpinKind::Cresc => "cresc",
                    HairpinKind::Dim => "dim",
                };
                diags.extend(wrong_hand(source, word, h.hand, h.span, &parts[k]));
                let inside = || spans.iter().filter(|s| h.from <= s.0 && s.0 < h.to);
                // None after an error in the line's bars, which are then not all timed.
                if let (Some(first), Some(last)) = (inside().next(), inside().next_back()) {
                    let hairpin = Hairpin {
                        from: first.1,
                        to: last.2,
                        kind: h.kind,
                        one_hand: parts[k].two_staff,
                        arrives: h.arrives.as_ref().map(|d| d.level),
                    };
                    if let Some(d) = &h.arrives {
                        let word = d.level.as_str();
                        diags.extend(wrong_hand(source, word, d.hand, d.span, &parts[k]));
                        arrivals.push((k, hairpins[k].len(), d.span));
                    }
                    if let Some(d) = &h.before_barline {
                        before_repeats.push((k, hairpins[k].len(), d.level));
                    }
                    passages.push(repeats::Passage {
                        from: hairpin.from,
                        to: hairpin.to,
                        what: format!("this `{word}`"),
                        span: h.span,
                    });
                    hairpins[k].push(hairpin);
                }
            }
            // A dynamic after the last `}` of the line stands where that hairpin ends (Q14).
            if voice != Some(1) {
                line_ends[k] = None;
            }
            for d in &line.dynamics {
                let at_end = full.get(d.bar).is_some_and(|bar| bar.len() == d.item);
                if let Some(last) = spans.iter().rfind(|s| s.0.0 == d.bar).filter(|_| at_end) {
                    let word = d.level.as_str();
                    diags.extend(wrong_hand(source, word, d.hand, d.span, &parts[k]));
                    dynamics[k].push(Dynamic {
                        at: last.2,
                        level: d.level,
                        one_hand: parts[k].two_staff,
                    });
                    line_ends[k] = Some(d.clone());
                }
            }
            tuplets[v].extend(groups.iter().filter_map(|(bar, items, ratio, number)| {
                let place = |item| spans.iter().find(|s| s.0 == (*bar, item));
                Some(Tuplet {
                    from: place(items.start)?.1,
                    to: place(items.end - 1)?.2,
                    ratio: *ratio,
                    number: *number,
                })
            }));
            // None after an error in the line's bars, which are then not all timed.
            let timed = |&[from, to]: &[(usize, usize); 2]| {
                let mut inside = spans.iter().filter(|s| from <= s.0 && s.0 < to);
                let first = inside.next()?;
                Some((first.1, inside.next_back().unwrap_or(first).2))
            };
            let mut keep = |(from, to), what: &str, span| {
                let what = format!("this `{what}`");
                passages.push(repeats::Passage {
                    from,
                    to,
                    what,
                    span,
                });
            };
            for s in &line.small {
                if let Some((from, to)) = timed(&s.place) {
                    keep((from, to), "small", s.span);
                    small[v].push(Passage { from, to });
                }
            }
            octaves[k].extend(line.octaves.iter().filter_map(|o| {
                let (from, to) = timed(&o.place)?;
                keep((from, to), o.sounds.word(), o.span);
                let sounds = o.sounds;
                Some((OctaveLine { from, to, sounds }, o.span))
            }));
            clefs[k].extend(line.clefs.iter().filter_map(|c| {
                let place = spans.iter().find(|s| s.0 == (c.bar, c.item))?;
                let clef = c.clef;
                Some((ClefChange { at: place.1, clef }, c.span))
            }));
            words[k].extend(line.words.iter().filter_map(|w| {
                let place = spans.iter().find(|s| s.0 == (w.bar, w.item))?;
                let mut here =
                    (line.dynamics.iter()).filter(|d| (d.bar, d.item) == (w.bar, w.item));
                Some(Words {
                    at: place.1,
                    text: w.text.clone(),
                    before_dynamic: here.any(|d| w.span.start < d.span.start),
                })
            }));
            // A `~` on the line's last note or chord goes to the first one of the next block.
            let tied_over = match next_block {
                Some(next) if goes_on_in(v, next) => {
                    let tied_over = !pending.is_empty();
                    into_next[v] = (std::mem::take(&mut pending), trill);
                    tied_over
                }
                next => {
                    let into = match next {
                        Some(next) => next.name.map(|name| format!(" in `{name}`")),
                        None => block
                            .name
                            .map(|name| format!(", because `{name}` ends the piece")),
                    };
                    let ties = std::mem::take(&mut pending);
                    diags.extend(no_note_to_join(source, ties, into.as_deref()));
                    false
                }
            };
            for t in &line.tempos {
                // None after an error in the line's bars, which are then not all timed.
                let Some(place) = spans.iter().find(|s| s.0 == (t.bar, t.item)) else {
                    continue;
                };
                let start = place.1 == Time::from_integer(0);
                // Only the word is wrong, not the number after it.
                let word = match t.tempo {
                    Some(_) => "tempo",
                    None => "a-tempo",
                };
                let word = Span {
                    start: t.span.start,
                    end: t.span.start + word.len() as u32,
                };
                let pace = Pace {
                    at: place.1,
                    to: place.1,
                    staff: line.staff.clone(),
                    what: t.tempo.clone().map_or(PaceKind::Back, PaceKind::New),
                };
                if let Some(d) = tempo_twice(source, &tempos, &pace, word) {
                    diags.push(d);
                } else if start && t.tempo.is_none() {
                    diags.push(error(
                        source,
                        "E0219",
                        word,
                        "the piece starts here, so there is no earlier tempo to go back to".into(),
                        Some("`a-tempo` goes after a `rit` or `accel`".into()),
                    ));
                } else if start && file.tempo.is_some() {
                    diags.push(error(
                        source,
                        "E0221",
                        word,
                        "the piece starts here, and its `tempo` line sets the tempo already".into(),
                        Some("keep one of the two".into()),
                    ));
                } else {
                    tempos.push(pace);
                }
            }
            if let Some(p) = line.pedals.first().filter(|_| !parts[k].two_staff) {
                diags.push(error(
                    source,
                    "E0330",
                    p.span,
                    format!("`{}` is for a piano", p.word()),
                    Some("declare one, `part pno piano`, and write its lines `pno.rh:` and `pno.lh:`".into()),
                ));
            } else {
                presses.extend(line.pedals.iter().filter_map(|p| {
                    // After the last note of its bar, a `*` is where that note ends. None after an
                    // error in the line's bars.
                    let on = spans.iter().find(|s| s.0 == (p.bar, p.item)).map(|s| s.1);
                    let ends = || spans.iter().rfind(|s| s.0.0 == p.bar).map(|s| s.2);
                    Some(Press {
                        part: &parts[k].part,
                        at: on.or_else(ends)?,
                        down: p.down,
                        staff: staff_name,
                        span: p.span,
                    })
                }));
            }
            for b in &line.bends {
                let inside = || spans.iter().filter(|s| b.from <= s.0 && s.0 < b.to);
                let (Some(first), Some(last)) = (inside().next(), inside().next_back()) else {
                    continue;
                };
                let pace = Pace {
                    at: first.1,
                    to: last.2,
                    staff: line.staff.clone(),
                    what: PaceKind::Bends(b.kind, b.words.clone()),
                };
                passages.push(repeats::Passage {
                    from: pace.at,
                    to: pace.to,
                    what: format!("this `{}`", b.kind.word()),
                    span: b.span,
                });
                match tempo_twice(source, &tempos, &pace, b.span) {
                    Some(d) => diags.push(d),
                    None => tempos.push(pace),
                }
            }
            // A wrong tie is one mistake: a slur that ends on it is not another.
            let wrong_tie = diags[errors_before..]
                .iter()
                .any(|d| matches!(d.code.as_str(), "E0313" | "E0503"));
            // A later ending goes on from the bar before the first one, not from the ending before it.
            // And the coda from the *To Coda*, not from the jump before it.
            let of = |word| (jumps.iter().chain(&block_jumps)).find(|j| j.word == word);
            let coda = of(JumpWord::Coda).map(|j| layout.start(j.bar));
            let leaves = of(JumpWord::End(Jump::ToCoda)).map(|j| layout.start(j.bar + 1));
            let struck = |events: &[Event], i: usize| {
                let now = events[i].at.time;
                let after = |over: Time| {
                    let before = events.iter().rposition(|e| e.at.time < over);
                    is_struck_after(events, i, before, over)
                };
                if let Some(over) = leaves.filter(|_| coda == Some(now)) {
                    return after(over);
                }
                let mut body = None;
                for e in &block_endings {
                    match layout.start(e.first) {
                        at if e.number == 1 => body = Some(at),
                        at if at == now => return after(body.unwrap_or(at)),
                        _ => {}
                    }
                }
                is_struck(events, i)
            };
            for paren in &line.slurs {
                let place = |item| {
                    let at = spans.iter().position(|s| s.0 == (paren.bar, item))?;
                    let to = spans.get(at + 1).map_or(events[v].len(), |s| s.3);
                    Some((full[paren.bar].get(item)?, spans[at].3, to))
                };
                let open = &mut open_slurs[v];
                if paren.open && slurs_unread {
                    *open = None;
                }
                if paren.open {
                    if let Some(open) = open {
                        open.inside += 1;
                        let help = "close it first with `)`";
                        diags.push(slur_error(
                            source,
                            paren.span,
                            "a slur is already open",
                            Some(help),
                        ));
                        continue;
                    }
                    let first = place(paren.item).and_then(|(item, from, to)| {
                        let wrong = match item {
                            Item::Rest(..) | Item::BarRest(..) => {
                                "a slur starts on a note, not on a rest"
                            }
                            Item::Grace(..) => {
                                "a slur starts on a note of the bar, not on its grace notes"
                            }
                            // It could not be read, and that is reported already.
                            Item::Chord(..) | Item::Repeat(..) if from == to => return None,
                            _ if from == to || !struck(&events[v], from) => {
                                "a slur starts on the first note of a tie"
                            }
                            _ => return Some(from),
                        };
                        diags.push(slur_error(source, paren.span, wrong, None));
                        None
                    });
                    *open = Some(OpenSlur {
                        at: paren.span,
                        first,
                        inside: 0,
                    });
                    continue;
                }
                match open {
                    None if slurs_unread => {}
                    None => {
                        let message = "there is no slur to close here";
                        diags.push(slur_error(source, paren.span, message, None));
                    }
                    Some(open) if open.inside > 0 => open.inside -= 1,
                    Some(OpenSlur { at, first, .. }) => {
                        let (at, first) = (*at, *first);
                        *open = None;
                        // None after an error of the slur's start, or of the line's bars.
                        let (Some(first), Some((item, from, to))) =
                            (first, paren.item.checked_sub(1).and_then(place))
                        else {
                            continue;
                        };
                        let tied_on = match item {
                            Item::Note(n, ..) => n.tie.is_some(),
                            Item::Chord(c, ..) => {
                                c.tie.is_some() || c.notes.iter().all(|n| n.tie.is_some())
                            }
                            Item::Repeat(r, _) => r.tie.is_some(),
                            _ => false,
                        };
                        // The last note of the block, tied into the next one (0.14, Q10).
                        let bar = full[paren.bar].len();
                        let at_end = (paren.bar + 1, paren.item) == (full.len(), bar);
                        let goes_on = tied_on && at_end && tied_over && closes_slurs;
                        let wrong = match item {
                            Item::Rest(..) | Item::BarRest(..) => {
                                "a slur ends on a note, not on a rest"
                            }
                            Item::Grace(..) => {
                                "a slur ends on a note of the bar, not on its grace notes"
                            }
                            Item::Chord(..) | Item::Repeat(..) if from == to => continue,
                            _ if tied_on && wrong_tie => continue,
                            _ if tied_on && !goes_on => "a slur ends on the last note of a tie",
                            _ => {
                                // A tied note that goes on added no event of its own.
                                let last = if from == to { from - 1 } else { from };
                                if (first + 1..=last).all(|e| !is_struck(&events[v], e)) {
                                    let message = "a slur needs two notes or more";
                                    diags.push(slur_error(source, at, message, None));
                                } else {
                                    if goes_on {
                                        tied_slurs.push((v, slurs[v].len(), passages.len()));
                                    }
                                    let end = &events[v][last];
                                    passages.push(repeats::Passage {
                                        from: events[v][first].at.time,
                                        to: end.at.time + end.kind.length(),
                                        what: "this slur".into(),
                                        span: at,
                                    });
                                    slurs[v].push(Slur {
                                        first: events[v][first].id,
                                        last: events[v][last].id,
                                    });
                                }
                                continue;
                            }
                        };
                        diags.push(slur_error(source, paren.span, wrong, None));
                    }
                }
            }
        }
        // A block has one line for a staff, or both of its voices.
        for &(k, voice, line) in seen.iter().filter(|_| !unknown_line) {
            let lines = seen.iter().filter(|s| s.0 == k).count();
            if voice.is_some() && lines == 1 {
                diags.push(one_voice_only(source, line));
            }
        }
        // Where only one line is written, the staff's second voice is hidden.
        for k in (0..parts.len()).filter(|&k| two[k] && diags.is_empty()) {
            if !seen.iter().any(|s| s.0 == k && s.1.is_some()) {
                let bars = (start..start + count).map(|n| (n, RestStyle::Hidden, block.anchor));
                let silent = bars.map(|bar| whole_bar(bar, &layout, &mut next_id));
                events[k + second].extend(silent);
            }
        }
        // R5: a staff left out of a block rests (L6): one whole-bar rest per bar, and a hint.
        for (k, part) in parts.iter().enumerate() {
            if seen.iter().any(|s| s.0 == k) || unknown_line {
                continue;
            }
            if block.lines.is_empty() {
                // A block with no line at all is more likely a mistake than a block of silence;
                // it also has no line to size it, so a written range could ask for billions of bars.
                // One mistake, one message (L10(3)): say it once, for the first staff.
                if k == 0 {
                    diags.push(error(
                        source,
                        "E0309",
                        block.anchor,
                        format!("{label} has no lines"),
                        Some(match block.upbeat {
                            true => "write its notes, or remove the block".into(),
                            false => format!("give the block a line, such as `{}: R`", part.id),
                        }),
                    ));
                }
                continue;
            }
            hints.push(diagnostic(
                source,
                Severity::Hint,
                "H0302",
                block.anchor,
                format!("{label} has no line for {}, so {} rests", part.id, part.id),
                Some(format!("write `{}: R` to rest on purpose", part.id)),
            ));
            // After an error the piece is not built, so the rests are not needed (and a bad
            // range could make `count` huge).
            if diags.is_empty() {
                let bars = (start..start + count).map(|n| (n, RestStyle::FullBar, block.anchor));
                events[k].extend(bars.map(|bar| whole_bar(bar, &layout, &mut next_id)));
            }
        }
        if diags.is_empty() && closes_slurs {
            for open in open_slurs.iter_mut().filter_map(Option::take) {
                let message = format!("this slur is still open at the end of {label}");
                let help = "write `)` after its last note in this block";
                diags.push(slur_error(source, open.at, &message, Some(help)));
                // Its `)` in a later block is no other mistake.
                slurs_unread = true;
            }
        }
        signs.extend(block_signs);
        jumps.extend(block_jumps);
        endings.extend(block_endings);
        next_bar = start + count;
    }
    for (v, slur, passage) in tied_slurs {
        let end = end_of_tie(&events[v], slurs[v][slur].last);
        slurs[v][slur].last = end.id;
        passages[passage].to = end.at.time + end.kind.length();
    }
    if !too_short.is_empty() {
        too_short.extend(short_lines.iter().cloned());
        let (full, is_last) = (time.bar_length(), |bar: u64| bar + 1 == next_bar);
        diags = repeats::perhaps_an_upbeat(source, full, &too_short, is_last, diags);
    }
    // After another error the `)` may be on a line that was not read.
    if diags.is_empty() {
        for open in open_slurs.iter().flatten() {
            let help = "write `)` after its last note";
            let message = "this slur is never closed";
            diags.push(slur_error(source, open.at, message, Some(help)));
        }
    }
    if diags.is_empty() {
        for (k, part) in parts.iter().enumerate().filter(|(k, _)| two[*k]) {
            let voices = [&events[k][..], &events[k + second]];
            diags.extend(holes(source, &part.id, voices, &layout));
        }
    }
    if diags.is_empty() {
        for (k, part) in parts.iter().enumerate() {
            let ends = |v: usize| (&events[v][..], &trill_ends[v][..]);
            let voices = [ends(k), ends(k + second)];
            let starts = layout.bars((next_bar - 1) as u32);
            let starts: Vec<Time> = starts.iter().map(|b| b.start).collect();
            diags.extend(clef_after_trill(
                source, part.clef, &clefs[k], voices, &starts,
            ));
        }
    }
    if !diags.is_empty() {
        return Err(diags);
    }
    signs.sort_by_key(|s| (s.after, s.starts));
    let over = signs_over_blocks(source, &signs, &layout);
    if !over.is_empty() {
        return Err(over);
    }
    // The ones that `times` puts around blocks.
    for r in repeated {
        let (first, _) = layout.blocks[r.first];
        let behind = layout.blocks.get(r.last + 1).map_or(next_bar, |b| b.0);
        signs.extend(
            [(first - 1, true), (behind - 1, false)].map(|(after, starts)| {
                let (times, span) = (r.times, r.span);
                repeats::Sign {
                    after,
                    starts,
                    times,
                    span,
                }
            }),
        );
    }
    let sections = repeats::sections(source, &mut signs, &endings)?;
    let count = next_bar - 1;
    repeats::jumps(source, &jumps, &sections, count, &|bar| layout.named(bar))?;
    diags = repeats::crossed(source, &passages, (&sections, &jumps), |bar| {
        (layout.start(bar), layout.named(bar - 1))
    });
    if !diags.is_empty() {
        return Err(diags);
    }

    // A tempo in the first bar, before its first note, is the tempo the piece starts at.
    // Where a `rit` starts on a new tempo, the tempo comes first.
    tempos.sort_by_key(|t| (t.at, t.to));
    let first = match tempos.first() {
        Some(Pace {
            at,
            what: PaceKind::New(tempo),
            ..
        }) if *at == Time::from_integer(0) => Some(tempo.clone()),
        _ => None,
    };
    if first.is_some() {
        tempos.remove(0);
    }
    let (tempo, tempo_mark) = match (&file.tempo, &first) {
        (_, Some(tempo)) => (speed(tempo), Some(printed_tempo(tempo))),
        // On its header line, a number alone prints nothing (D9).
        (Some(tempo), None) => {
            let prints = !matches!(tempo.speed, TempoSpeed::Quarters(_));
            (speed(tempo), prints.then(|| printed_tempo(tempo)))
        }
        (None, None) => (Time::from_integer(DEFAULT_TEMPO), None),
    };
    let later = tempos.iter().filter_map(|t| match &t.what {
        PaceKind::New(tempo) if mosso(tempo).is_none() => Some(tempo),
        _ => None,
    });
    let written = file.tempo.iter().chain(&first).chain(later);
    hints.extend(written.filter_map(|t| tempo_word_hint(source, t, speed(t), "")));
    // *Più mosso* and *Tempo I*, whose number is known when the order played is.
    let mut from_before: Vec<(usize, Mosso, TempoSyntax)> = Vec::new();
    for (n, t) in tempos.iter().enumerate() {
        if let PaceKind::New(tempo) = &t.what
            && let Some(kind) = mosso(tempo)
        {
            from_before.push((n, kind, tempo.clone()));
        }
    }
    let tempo_changes = tempos
        .iter()
        .map(|t| TempoChange {
            at: t.at,
            kind: match &t.what {
                PaceKind::New(tempo) => TempoKind::Tempo {
                    tempo: speed(tempo),
                    mark: printed_tempo(tempo),
                },
                PaceKind::Back => TempoKind::ATempo,
                PaceKind::Bends(kind, words) => {
                    let (to, words) = (t.to, words.as_deref().map(bend_words));
                    match kind {
                        Bend::Rit => TempoKind::Rit { to, words },
                        Bend::Accel => TempoKind::Accel { to, words },
                    }
                }
            },
        })
        .collect();

    // With no errors, every bar was written out, so the numbers fit u32.
    let staves: Vec<String> = parts.iter().map(|p| p.id.clone()).collect();
    let places: Vec<(String, usize, Span)> = arrivals
        .into_iter()
        .map(|(k, n, at)| (parts[k].id.clone(), n, at))
        .collect();
    let cut: Vec<Diagnostic> = (octaves.iter().zip(&events))
        .filter_map(|(lines, events)| cut_tie(source, lines, events))
        .collect();
    if !cut.is_empty() {
        return Err(cut);
    }
    let mut bars = layout.bars((next_bar - 1) as u32);
    for section in &sections {
        // A `:|` that goes back to the beginning has no `|:` to print.
        let first = section.first;
        let written = signs.iter().any(|s| s.starts && s.after + 1 == first);
        bars[first as usize - 1].repeat_start = written;
        for last in section.goes_back() {
            bars[last as usize - 1].repeat_end = true;
            bars[last as usize - 1].times = Some(section.times).filter(|n| *n > 2);
        }
        for (number, (first, last)) in (1..).zip(&section.endings) {
            for bar in &mut bars[*first as usize - 1..*last as usize] {
                bar.ending = Some(number);
            }
        }
    }
    for (block, (first, _)) in blocks.iter().zip(&layout.blocks) {
        bars[*first as usize - 1].section = block.print.map(String::from);
    }
    for jump in &jumps {
        let bar = &mut bars[jump.bar as usize - 1];
        match jump.word {
            JumpWord::Segno => bar.segno = true,
            JumpWord::Coda => bar.coda = true,
            JumpWord::End(word) => bar.jump = Some(word),
        }
    }
    let named = |bar: u64| layout.named(bar);
    diags = repeats::fits(source, &bars, (&signs, &jumps), &short_lines, &named);
    if !diags.is_empty() {
        return Err(diags);
    }
    let back = |b: &Bar| {
        let jump = b.jump.filter(|j| j.goes_back()).map(Jump::as_str);
        let word = jump.or(b.repeat_end.then_some(":|"))?;
        Some((b.end(), format!("at the `{word}`")))
    };
    let mut goes_back: Vec<(Time, String)> = bars.iter().filter_map(back).collect();
    // A pedal that is down at the end of a block with a name comes up there.
    for pair in layout.blocks.windows(2) {
        if let (_, Some(name)) = &pair[0] {
            goes_back.push((layout.start(pair[1].0), format!("at the end of `{name}`")));
        }
    }
    goes_back.sort_by_key(|(at, _)| *at);
    let leaves = bars.iter().find(|b| b.jump == Some(Jump::ToCoda));
    let leaves = leaves.map(Bar::end);
    let into: Vec<Time> = later_endings(&bars).iter().map(|(_, body)| *body).collect();
    let pedals = pedals(source, presses, (&goes_back, &into, leaves))?;
    let mut piece = Piece {
        title: file.title.clone(),
        tempo,
        tempo_mark,
        tempo_changes,
        ornaments: file.ornaments.unwrap_or_default(),
        final_rit: file.final_rit.unwrap_or(false),
        style: file.style,
        parts: {
            // A piano's two staves are one part (R12).
            let mut out: Vec<Part> = Vec::new();
            let voices = events.into_iter().zip(tuplets).zip(small).zip(trill_ends);
            let mut voices: Vec<Voice> = voices
                .map(|(((events, tuplets), small), trill_ends)| Voice {
                    events,
                    tuplets,
                    small,
                    trill_ends,
                })
                .collect();
            let wrong = repeats::ties(
                source,
                &tied_out,
                (&sections, &jumps),
                &voices,
                &bars,
                &named,
            );
            if !wrong.is_empty() {
                return Err(wrong);
            }
            let lower = voices.split_off(second);
            let lower_slurs = slurs.split_off(second);
            let voices = voices.into_iter().zip(lower).zip(two);
            let slurs = slurs.into_iter().zip(lower_slurs);
            let marks = dynamics.into_iter().zip(hairpins).zip(slurs);
            let signs = clefs.into_iter().zip(octaves);
            for (
                ((p, ((upper, lower), two)), ((dynamics, hairpins), (mut slurs, lower_slurs))),
                ((clefs, octaves), words),
            ) in (parts.into_iter().zip(voices).zip(marks)).zip(signs.zip(words))
            {
                slurs.extend(lower_slurs);
                let staff = Staff {
                    id: p.id,
                    clef: p.clef,
                    bars: bars.clone(),
                    keys: keys.clone(),
                    dynamics,
                    hairpins,
                    words,
                    slurs,
                    clefs: clefs.into_iter().map(|(c, _)| c).collect(),
                    octaves: octaves.into_iter().map(|(line, _)| line).collect(),
                    voices: if two { vec![upper, lower] } else { vec![upper] },
                };
                match out.last_mut() {
                    Some(last) if p.two_staff && last.id == p.part => last.staves.push(staff),
                    _ => out.push(Part {
                        pedals: pedals.get(&p.part).cloned().unwrap_or_default(),
                        id: p.part,
                        instrument: p.instrument,
                        staves: vec![staff],
                    }),
                }
            }
            out
        },
    };
    for (n, kind, written) in from_before {
        let before = piece.tempo_before_change(n);
        let (now, how) = match kind {
            Mosso::First => (piece.tempo, None),
            Mosso::Faster => (before * Time::new(6, 5), Some(", a fifth faster")),
            Mosso::Slower => (before * Time::new(4, 5), Some(", a fifth slower")),
        };
        // A whole number, which the hint says and a person can write.
        let (slowest, fastest) = (Time::from(SLOWEST), Time::from(FASTEST));
        let how = how.map(|how| match now.round() {
            now if now > fastest => ", the fastest there is",
            now if now < slowest => ", the slowest there is",
            _ => how,
        });
        let now = how.map_or(now, |_| now.round().clamp(slowest, fastest));
        hints.extend(how.and_then(|how| tempo_word_hint(source, &written, now, how)));
        if let TempoKind::Tempo { tempo, .. } = &mut piece.tempo_changes[n].kind {
            *tempo = now;
        }
    }
    // Only now is it known how loud each hairpin starts, which the other hand may have said.
    for (k, n, level) in before_repeats {
        let id = &staves[k];
        let place = piece.parts.iter().enumerate().find_map(|(p, part)| {
            let i = part.staves.iter().position(|s| s.id == *id)?;
            Some((p, i))
        });
        let Some((p, i)) = place else { continue };
        let h = piece.parts[p].staves[i].hairpins[n];
        let joins = is_a_join(&piece.parts[p].staves[i].bars, h.to);
        if joins && h.arrives.is_none() && h.goes(piece.heard_from(p, i, &h), level) {
            piece.parts[p].staves[i].hairpins[n].arrives = Some(level);
        }
    }
    let wrong_ways: Vec<Diagnostic> = places
        .into_iter()
        .filter_map(|(staff, n, at)| arrives_wrong_way(source, &piece, &staff, n, at))
        .collect();
    if !wrong_ways.is_empty() {
        return Err(wrong_ways);
    }
    match piece.validate() {
        Ok(()) => Ok((piece, hints)),
        // The checks above should make this unreachable; if not, it is a compiler bug.
        Err(e) => Err(vec![error(
            source,
            "E0000",
            blocks[0].anchor,
            format!("internal error: {e}"),
            Some("this is a bug in zhiyin; please report it with the source that caused it".into()),
        )]),
    }
}

/// E0408: a repeated section begins and ends in the same block, where one of the two has a name (contract 0.14,
/// D3). In the first block it may go back to the beginning, and so to an upbeat.
fn signs_over_blocks(source: &str, signs: &[repeats::Sign], layout: &Layout) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    // The sign before, by the block it is in.
    let mut before: Option<(usize, bool)> = None;
    for sign in signs {
        // A `:|` belongs to the bar before it, a `|:` to the one behind it.
        let bar = sign.after + u64::from(sign.starts);
        let n = layout
            .blocks
            .iter()
            .rposition(|(first, _)| *first <= bar)
            .unwrap_or(0);
        let (first, name) = &layout.blocks[n];
        let opens_piece = layout.number(*first) <= 1 && before.is_none();
        let open = before.filter(|(_, starts)| *starts).map(|(n, _)| n);
        let is_known = before.is_some_and(|(m, _)| m == n);
        before = Some((n, sign.starts));
        if sign.starts || is_known {
            continue;
        }
        let call = |name: &Option<String>| match name {
            Some(name) => format!("`{name}`"),
            None => "a block without a name".into(),
        };
        let here = call(name);
        let from = open.map(|m| &layout.blocks[m].1);
        let (message, help) = match from {
            Some(from) if from.is_some() || name.is_some() => (
                format!(
                    "this repeated section starts in {} and ends in {here}",
                    call(from)
                ),
                "write `|:` and `:|` in one block".into(),
            ),
            None if name.is_some() && !opens_piece => (
                format!("there is no `|:` in {here} for this `:|`"),
                "write it where the repeated section starts".into(),
            ),
            _ => continue,
        };
        out.push(error(source, "E0408", sign.span, message, Some(help)));
    }
    out
}

/// A `ped` or a `*`, where it happens (contract 0.12, D5).
struct Press<'a> {
    part: &'a str,
    at: Time,
    down: bool,
    /// The line it is written on.
    staff: &'a str,
    span: Span,
}

/// Each time a pedal is down, by part. At one moment it comes up before it goes down, so a `ped` while
/// it is down is a change, and it comes up where the music `goes_back` (contract 0.13, D1, D4), and at the end of a
/// block with a name (contract 0.14, D3): at the place given with it. `into` has where the music goes into an ending or, where it `leaves`, the coda. E0331: a `*` with
/// no pedal to lift, and one the other line has already.
fn pedals(
    source: &str,
    mut presses: Vec<Press>,
    (goes_back, into, leaves): (&[(Time, String)], &[Time], Option<Time>),
) -> Result<HashMap<String, Vec<Pedal>>, Vec<Diagnostic>> {
    let mut out: HashMap<String, Vec<Pedal>> = HashMap::new();
    let mut diags = Vec::new();
    presses.sort_by_key(|p| (p.at, p.down));
    for (i, p) in presses.iter().enumerate() {
        let earlier = presses[..i].iter().rfind(|e| e.part == p.part);
        let twin = earlier.filter(|e| (e.at, e.down) == (p.at, p.down));
        let pedals = out.entry(p.part.to_string()).or_default();
        let sign = lift_at_repeats(pedals, goes_back, p.at);
        let is_down = pedals.last_mut().filter(|pedal| pedal.up.is_none());
        let word = if p.down { "presses" } else { "lifts" };
        let wrong =
            |message, help: &str| error(source, "E0331", p.span, message, Some(help.into()));
        if let Some(twin) = twin {
            diags.push(wrong(
                format!("`{}` already {word} the pedal here", twin.staff),
                "the pedal is for both hands, so write it once",
            ));
            continue;
        }
        match is_down {
            Some(pedal) => pedal.up = Some(p.at),
            None if !p.down && sign.is_some() => {
                let sign = sign.expect("just looked");
                let help =
                    format!("it comes up {sign} by itself; `ped` behind that presses it again");
                diags.push(wrong(
                    "the pedal is up here, so `*` has nothing to lift".into(),
                    &help,
                ));
            }
            None if !p.down => {
                diags.push(wrong(
                    "the pedal is up here, so `*` has nothing to lift".into(),
                    "`ped` before an earlier note presses it",
                ));
            }
            None => {}
        }
        if p.down {
            pedals.push(Pedal {
                down: p.at,
                up: None,
            });
        }
    }
    for pedals in out.values_mut() {
        if let Some(end) = goes_back.last() {
            lift_at_repeats(pedals, goes_back, end.0 + 1);
        }
    }
    // Each ending would need its own `*`, and only the first could have one.
    for p in presses.iter().filter(|p| p.down) {
        let mut pedals = out.get(p.part).into_iter().flatten();
        let Some(pedal) = pedals.find(|pedal| pedal.down == p.at) else {
            continue;
        };
        let over = |at: &Time| pedal.down < *at && pedal.up.is_none_or(|up| *at < up);
        let Some(place) = into.iter().find(|at| over(at)).filter(|_| diags.is_empty()) else {
            continue;
        };
        let (message, help) = match leaves == Some(*place) {
            true => (
                "the pedal is still down at the `to-coda`",
                "write `*` before it, and `ped` again in the next bar and in the coda",
            ),
            false => (
                "the pedal is still down where the endings start",
                "write `*` before `ending 1`, and `ped` again in each ending",
            ),
        };
        diags.push(error(
            source,
            "E0410",
            p.span,
            message.into(),
            Some(help.into()),
        ));
    }
    if diags.is_empty() {
        Ok(out)
    } else {
        Err(diags)
    }
}

/// Lifts a pedal that is still down where the music goes back before `now`, and gives the sign or word there if
/// that was the last thing to happen to it.
fn lift_at_repeats<'a>(
    pedals: &mut [Pedal],
    goes_back: &'a [(Time, String)],
    now: Time,
) -> Option<&'a str> {
    let pedal = pedals.last_mut()?;
    if pedal.up.is_none() {
        let mut signs = goes_back.iter().map(|(at, _)| *at);
        pedal.up = signs.find(|at| pedal.down < *at && *at < now);
    }
    let sign = goes_back.iter().find(|(at, _)| pedal.up == Some(*at));
    sign.map(|(_, sign)| sign.as_str())
}

/// The staff a line is for, and which of its voices: 0 for `pno.lh.1`, 1 for `pno.lh.2`, a number past
/// that for another one, and none for `pno.lh`.
fn voice_of(staff: &str) -> (&str, Option<usize>) {
    match staff.rsplit_once('.') {
        Some((base, n)) if n.bytes().all(|b| b.is_ascii_digit()) => {
            let which = ["1", "2"].iter().position(|v| *v == n);
            (base, Some(which.unwrap_or(2)))
        }
        _ => (staff, None),
    }
}

/// Which staves have two voices somewhere in the piece.
fn two_voices(blocks: &[BlockView], parts: &[PartInfo]) -> Vec<bool> {
    let lines = blocks.iter().flat_map(|b| b.lines);
    let numbered: HashSet<&str> = lines
        .map(|line| voice_of(&line.staff))
        .filter_map(|(staff, voice)| voice.map(|_| staff))
        .collect();
    let has = |p: &PartInfo| numbered.contains(p.id.as_str());
    parts.iter().map(has).collect()
}

/// One printed group of a tuplet: the bar and the items of it, the ratio, and the number if it is another.
type Group = (usize, Range<usize>, TupletRatio, Option<u8>);

/// A staff line with the length of everything in it.
struct Lengths<'a> {
    /// By bar.
    items: Vec<Vec<Item<'a>>>,
    /// The octaves of the notes of each `trill-end` of the line.
    ends: Vec<Vec<i8>>,
    groups: Vec<Group>,
    /// The bars whose length is not checked, because of an error that is reported already.
    unfilled: HashSet<usize>,
    /// After E0301 the lengths are stand-ins, so no bar is checked.
    first_note_error: bool,
    hints: Vec<Diagnostic>,
    diags: Vec<Diagnostic>,
}

/// Reads the lengths of a line: carried from note to note, and in tuplets and runs.
fn lengths<'a>(
    source: &str,
    line: &'a StaffLine,
    names: &'a Names<'a>,
    block: &BlockView,
    one_voice: bool,
) -> Lengths<'a> {
    let (mut full, ends, mut found) = carry(source, line, names, block.scope);
    // After E0301 the line's lengths are stand-ins, so its bars are not checked.
    let first_note_error = found.iter().any(|d| d.code == "E0301" || d.code == "E0317");
    let hints = found
        .extract_if(.., |d| d.severity != Severity::Error)
        .collect();
    let mut diags = found;
    // Each tuplet's groups, as the bar and the items of it they hold.
    let mut groups: Vec<Group> = Vec::new();
    // The bars with a tuplet that does not add up, which are not checked again.
    let mut unfilled: HashSet<usize> = HashSet::new();
    if one_voice && !block.free {
        // Nor are those with a `_` that cannot be there.
        let has_hidden = |bar: &[BarItem]| {
            let mut items = bar.iter();
            items.any(|i| matches!(i, BarItem::Rest(r) if r.hidden))
        };
        let bars = line.bars.iter().enumerate();
        unfilled.extend(bars.filter(|(_, bar)| has_hidden(bar)).map(|(n, _)| n));
    }
    for t in line.tuplets.iter().filter(|_| !first_note_error) {
        let ratio = match t.sharing {
            Sharing::Ratio(ratio) => ratio,
            Sharing::Run(length, number) => {
                // `carry` has given its notes their length. Without a ratio they print none.
                let notes = t.from.1..t.to.1;
                let first = notes
                    .clone()
                    .find(|&j| full[t.from.0][j].length().is_some());
                if let (Some(ratio), Some(first)) = (length.tuplet, first) {
                    groups.push((t.from.0, first..notes.end, ratio, number));
                }
                continue;
            }
        };
        match tuplet_groups(source, line, t, ratio, &full) {
            Ok(found) => {
                for (bar, items) in found {
                    for item in &mut full[bar][items.clone()] {
                        item.set_length(|l| l.tuplet = Some(ratio));
                    }
                    groups.push((bar, items, ratio, None));
                }
            }
            Err(d) => {
                diags.push(d);
                unfilled.extend(t.from.0..=t.to.0);
            }
        }
    }
    Lengths {
        items: full,
        ends,
        groups,
        unfilled,
        first_note_error,
        hints,
        diags,
    }
}

/// E0412.
fn upbeat_error(source: &str, at: Span, message: &str, help: &str) -> Diagnostic {
    error(source, "E0412", at, message.into(), Some(help.into()))
}

/// E0412: an upbeat that is not one short bar.
fn wrong_upbeat(source: &str, block: &BlockView, short: &[ShortBar]) -> Option<Diagnostic> {
    let line = block.lines.iter().find(|l| !l.bars.is_empty())?;
    if line.bars.len() > 1 {
        let message = "an upbeat ends at the first barline";
        let help = "write the bars behind it in `block 1`";
        let at = line.pipes.first().copied().unwrap_or(line.staff_span);
        return Some(upbeat_error(source, at, message, help));
    }
    // An empty one, or one that could not be read, has its own message.
    if !short.is_empty() || line.bars[0].is_empty() {
        return None;
    }
    let message = "this upbeat fills a whole bar, so it is bar 1";
    let help = "write it as the first bar of `block 1`";
    Some(upbeat_error(source, block.anchor, message, help))
}

/// A bar of a block that is shorter than its time signature, and may be (contract 0.13, D3).
struct ShortBar {
    /// Which of the block's bars, and which of its lines says how long it is: one that has the most.
    nth: usize,
    line: usize,
    length: Time,
    /// How far into its bar it starts: the upbeat, and the second part of a bar that a sign cuts.
    offset: Time,
}

/// The bars of a block that are short: an upbeat, those beside a repeat sign, and the last of a piece whose
/// upbeat it leaves room for. Two of them with a sign between are one bar, if they are no more than that.
/// `(ended, goes_on, start)`: whether a `:|` stands right before the block, whether a `|:` stands right behind it,
/// and the place of its first bar.
fn short_bars(
    source: &str,
    block: &BlockView,
    names: &Names,
    time: TimeSig,
    (ended, goes_on, is_last, start): (bool, bool, bool, u64),
    layout: &Layout,
) -> Vec<ShortBar> {
    let (full, zero) = (time.bar_length(), Time::from_integer(0));
    let count = block.lines.iter().map(|l| l.bars.len()).max().unwrap_or(0);
    let mut signs: Vec<usize> = (block.lines.iter().flat_map(|l| &l.repeats))
        .map(|s| s.after)
        .collect();
    signs.extend(ended.then_some(0));
    signs.extend(goes_on.then_some(count));
    let upbeat = layout.odd.get(&1).map_or(zero, |odd| odd.offset);
    let jumps = || block.lines.iter().flat_map(|l| &l.jumps);
    // Where the music goes back is like a repeat sign, but no bar is cut there.
    let jumps_back = |n: usize| jumps().any(|j| j.bar == n && j.word.goes_back());
    let beside =
        |n: usize| block.upbeat || signs.contains(&n) || signs.contains(&(n + 1)) || jumps_back(n);
    let ends = |n: usize| is_last && n + 1 == count && upbeat > zero;
    if !(0..count).any(|n| beside(n) || ends(n)) {
        return Vec::new();
    }
    // Where no note is split over the barline for the writer.
    let mut whole = signs.clone();
    whole.extend(jumps().map(|j| match j.word {
        JumpWord::Segno | JumpWord::Coda => j.bar,
        JumpWord::End(_) => j.bar + 1,
    }));
    // A line with fewer bars than the others has not cut one that they have cut.
    let read = |line: &StaffLine| match line.bars.len() == count {
        true => written_lengths(source, line, names, block, time, &whole),
        false => Vec::new(),
    };
    let lines: Vec<Vec<Option<Time>>> = block.lines.iter().map(read).collect();
    let mut out: Vec<ShortBar> = Vec::new();
    for nth in 0..count {
        let known = lines.iter().enumerate();
        let known = known.filter_map(|(i, bars)| Some((bars.get(nth).copied()??, i)));
        // Where two lines are as long, the first.
        let longest = known.max_by_key(|(length, i)| (*length, std::cmp::Reverse(*i)));
        let Some((length, line)) = longest.filter(|(length, _)| zero < *length && *length < full)
        else {
            continue;
        };
        if !beside(nth) && !(ends(nth) && length == upbeat) {
            continue;
        }
        let is_ending = |l: &StaffLine| l.endings.iter().any(|e| e.bars.0 == nth);
        // Two short bars with a sign between them are the parts of one, even where they are too long for it.
        let cut = match nth {
            0 => (ended || signs.contains(&0) && start > 1)
                .then(|| layout.odd.get(&(start - 1)))
                .flatten()
                .is_some_and(|odd| !odd.free && odd.offset == zero),
            _ => (out.last())
                .is_some_and(|b| b.nth + 1 == nth && b.offset == zero && signs.contains(&nth)),
        };
        let offset = match block.upbeat || cut && !block.lines.iter().any(is_ending) {
            true => full - length,
            false => zero,
        };
        out.push(ShortBar {
            nth,
            line,
            length,
            offset,
        });
    }
    out
}

/// How long each bar of a line is as it is written; none where a mistake or an `R` says nothing.
fn written_lengths(
    source: &str,
    line: &StaffLine,
    names: &Names,
    block: &BlockView,
    time: TimeSig,
    signs: &[usize],
) -> Vec<Option<Time>> {
    let read = lengths(
        source,
        line,
        names,
        block,
        voice_of(&line.staff).1.is_none(),
    );
    let mut held = Time::from_integer(0);
    let mut out = Vec::new();
    for (n, bar) in read.items.iter().enumerate() {
        let next = read.items.get(n + 1).map(Vec::as_slice);
        let split = split_last_note(time, held, bar, next).filter(|_| !signs.contains(&(n + 1)));
        let total: Time = bar
            .iter()
            .filter_map(Item::length)
            .map(Duration::value)
            .sum();
        let unknown =
            read.unfilled.contains(&n) || bar.iter().any(|i| matches!(i, Item::BarRest(..)));
        out.push((!unknown).then_some(held + total));
        held = split.map_or(Time::from_integer(0), |s| s.over);
    }
    out
}

/// Where each bar of the piece starts and how long it is: as the time signature says, in a free block as long as
/// the longest voice in it (contract 0.12, D6), or short beside a repeat sign (contract 0.13, D3). A bar that a
/// sign cuts is two here. They go by their place, from 1; `named` has their numbers.
struct Layout {
    time: TimeSig,
    /// For each bar that is not as the time signature says its length, and how much later everything after it
    /// starts than if it were.
    odd: BTreeMap<u64, Odd>,
    /// From which bar on the numbers are how much less than the places: the upbeat is 0, and both parts of a bar
    /// that is cut have one number.
    less: Vec<(u64, u64)>,
    /// The first bar of each block, and its name if it has one.
    blocks: Vec<(u64, Option<String>)>,
}

#[derive(Clone, Copy)]
struct Odd {
    length: Time,
    later: Time,
    free: bool,
    /// How far into its bar it starts.
    offset: Time,
}

impl Layout {
    fn length(&self, bar: u64) -> Time {
        let odd = self.odd.get(&bar);
        odd.map_or(self.time.bar_length(), |odd| odd.length)
    }

    fn start(&self, bar: u64) -> Time {
        let before = self.odd.range(..bar).next_back();
        let later = before.map_or(Time::from_integer(0), |(_, odd)| odd.later);
        self.time.bar_length() * (bar as i64 - 1) + later
    }

    fn add(&mut self, bar: u64, length: Time, free: bool, offset: Time) {
        let usual = self.time.bar_length();
        let later = self.start(bar) - usual * (bar as i64 - 1) + length - usual;
        let odd = Odd {
            length,
            later,
            free,
            offset,
        };
        self.odd.insert(bar, odd);
    }

    /// Adds free bars, which come after all that are here. One in which every line rests is as long as
    /// the time signature says.
    fn add_free(&mut self, first: u64, longest: Vec<Time>) {
        for (bar, length) in (first..).zip(longest) {
            let is_empty = length <= Time::from_integer(0);
            let length = if is_empty {
                self.time.bar_length()
            } else {
                length
            };
            self.add(bar, length, true, Time::from_integer(0));
        }
    }

    /// The bar in which `at` lies, where that is not a free one.
    fn place_at(&self, at: Time) -> u64 {
        let mut odd = self.odd.iter().rev();
        let last = odd.find(|(b, _)| self.start(**b) <= at);
        let Some((bar, odd)) = last else {
            return 1 + (at / self.time.bar_length()).to_integer() as u64;
        };
        let behind = at - self.start(*bar) - odd.length;
        if behind < Time::from_integer(0) {
            return *bar;
        }
        bar + 1 + (behind / self.time.bar_length()).to_integer() as u64
    }

    /// Whether what starts at `at` is in a free bar.
    fn is_free(&self, at: Time) -> bool {
        let mut bars = self.odd.iter().filter(|(_, odd)| odd.free);
        bars.any(|(&b, odd)| self.start(b) <= at && at < self.start(b) + odd.length)
    }

    fn number(&self, bar: u64) -> u64 {
        let less = self.less.iter().rfind(|(from, _)| *from <= bar);
        bar - less.map_or(0, |(_, less)| *less)
    }

    /// The bar has no number of its own.
    fn uncounted(&mut self, bar: u64) {
        let less = self.less.last().map_or(0, |(_, less)| *less);
        self.less.push((bar, less + 1));
    }

    /// A bar as a message calls it.
    fn named(&self, bar: u64) -> String {
        match (self.number(bar), self.block_at(bar)) {
            (0, _) => "the upbeat".into(),
            // In a block with a name, which may be played in several places, the bars are counted from its
            // first one.
            (number, Some((first, Some(name)))) => {
                format!("bar {} of `{name}`", number + 1 - self.number(*first))
            }
            (number, _) => format!("bar {number}"),
        }
    }

    /// The block a bar is in.
    fn block_at(&self, bar: u64) -> Option<&(u64, Option<String>)> {
        self.blocks.iter().rfind(|(first, _)| *first <= bar)
    }

    fn bars(&self, count: u32) -> Vec<Bar> {
        let bar = |n: u32| {
            let odd = self.odd.get(&n.into());
            Bar {
                number: self.number(n.into()) as u32,
                start: self.start(n.into()),
                length: self.length(n.into()),
                time: self.time,
                offset: odd.map_or(Time::from_integer(0), |odd| odd.offset),
                free: odd.is_some_and(|odd| odd.free),
                repeat_start: false,
                ending: None,
                repeat_end: false,
                times: None,
                section: None,
                segno: false,
                coda: false,
                jump: None,
            }
        };
        (1..=count).map(bar).collect()
    }
}

/// E0407: a tie out of a bar in free time that goes on when the note ends (contract 0.12, D6).
fn tied_too_early(source: &str, bar: &str, staff: &str, tie: Span) -> Diagnostic {
    error(
        source,
        "E0407",
        tie,
        format!("`{staff}` ends before free {bar} does, so this tie does not reach the barline"),
        Some(
            "leave the `~` out: the note sounds until the barline anyway; or write it longer"
                .into(),
        ),
    )
}

/// A rest that lasts the whole of bar `n`.
fn whole_bar((n, style, src): (u64, RestStyle, Span), layout: &Layout, next_id: &mut u32) -> Event {
    let id = *next_id;
    *next_id += 1;
    Event {
        id,
        at: Position {
            time: layout.start(n),
            order: 0,
        },
        kind: EventKind::Rest {
            length: layout.length(n),
            written: None,
            style,
            marks: Vec::new(),
        },
        src: Some(src),
    }
}

/// E0328: `pno.lh:` and `pno.lh.1:` in one block (contract 0.12, D3).
fn both_ways(source: &str, line: &StaffLine) -> Diagnostic {
    let (staff, _) = voice_of(&line.staff);
    error(
        source,
        "E0328",
        line.staff_span,
        format!("this block has a line for all of `{staff}` and one for a voice of it"),
        Some(format!(
            "write `{staff}:`, or `{staff}.1:` and `{staff}.2:` for two voices"
        )),
    )
}

/// E0328: `pno.lh.1:` in a block without `pno.lh.2:`.
fn one_voice_only(source: &str, line: &StaffLine) -> Diagnostic {
    let (staff, voice) = voice_of(&line.staff);
    let other = if voice == Some(0) { 2 } else { 1 };
    error(
        source,
        "E0328",
        line.staff_span,
        format!(
            "`{}` needs a line for the other voice, `{staff}.{other}`",
            line.staff
        ),
        Some(format!(
            "write both, or `{staff}:` where there is one voice"
        )),
    )
}

/// What a line cannot have: `_` where the staff has one voice and the bar is not free (E0329), and on the second line what is
/// for the whole staff (E0219, contract 0.12, D3). Each is said once for a line.
fn wrong_in_voice(
    source: &str,
    line: &StaffLine,
    voice: Option<usize>,
    free: bool,
) -> Vec<Diagnostic> {
    let mut found = Vec::new();
    let (staff, _) = voice_of(&line.staff);
    if voice.is_none() && !free {
        let hidden = line.bars.iter().flatten().find_map(|item| match item {
            BarItem::Rest(r) if r.hidden => Some(r.span),
            _ => None,
        });
        found.extend(hidden.map(|at| {
            let rest = source[at.start as usize..at.end as usize].replace(['_', '~'], "");
            error(
                source,
                "E0329",
                at,
                "`_` is for a staff with two voices".into(),
                Some(format!("write `r{rest}` for a rest the score draws")),
            )
        }));
    }
    if let (Some(_), Some(o)) = (voice, line.octaves.first()) {
        found.push(error(
            source,
            "E0332",
            o.span,
            format!("`{}` is for a staff with one voice", o.sounds.word()),
            Some(format!(
                "write this block with one line, `{staff}:`, or leave it out"
            )),
        ));
    }
    if voice == Some(1) {
        found.extend(line.clefs.first().map(|c| {
            error(
                source,
                "E0227",
                c.span,
                format!("a clef is for both voices, so it goes on `{staff}.1`"),
                Some("a hidden rest can carry it there, such as `clef treble _/4`".into()),
            )
        }));
        found.extend(line.words.first().map(|w| {
            error(
                source,
                "E0230",
                w.span,
                format!("words for the player go on `{staff}.1`, for both voices"),
                Some("a hidden rest can carry them there, such as `\"dolce\" _/4`".into()),
            )
        }));
        let dynamics = line.dynamics.iter().map(|d| d.span);
        let hairpins = line.hairpins.iter().map(|h| h.span);
        let first = dynamics.chain(hairpins).min_by_key(|at| at.start);
        found.extend(first.map(|at| {
            error(
                source,
                "E0219",
                at,
                format!("dynamics are for both voices, so they go on `{staff}.1`"),
                Some("a hidden rest can carry one there, such as `p _/4`".into()),
            )
        }));
    }
    found
}

/// E0226: an `8va` that starts or ends inside a tie, whose notes would stand in two places on the page. One that
/// goes on in the next one's braces does not end there.
fn cut_tie(source: &str, lines: &[(OctaveLine, Span)], events: &[Event]) -> Option<Diagnostic> {
    let voice = Voice {
        events: if lines.is_empty() {
            Vec::new()
        } else {
            events.to_vec()
        },
        tuplets: Vec::new(),
        small: Vec::new(),
        trill_ends: Vec::new(),
    };
    let joins = |a: &OctaveLine, b: &OctaveLine| a.to == b.from && a.sounds == b.sounds;
    let cuts = |(i, (line, _)): &(usize, &(OctaveLine, Span))| {
        let goes_on = lines.get(i + 1).is_some_and(|(next, _)| joins(line, next));
        let came = i.checked_sub(1).is_some_and(|b| joins(&lines[b].0, line));
        !came && voice.is_tied_at(line.from) || !goes_on && voice.is_tied_at(line.to)
    };
    let (_, (line, at)) = lines.iter().enumerate().find(cuts)?;
    Some(error(
        source,
        "E0226",
        *at,
        format!(
            "`{}` cannot start or end between tied notes",
            line.sounds.word()
        ),
        Some("put all of the tied notes in its braces, or none".into()),
    ))
}

/// E0406: a place where both voices of a staff are hidden, so the page has a hole, but in a free bar. The first of each
/// bar, at the lower voice's `_`.
fn holes(source: &str, staff: &str, voices: [&[Event]; 2], layout: &Layout) -> Vec<Diagnostic> {
    let hidden = |events: &[Event]| -> Vec<(Time, Time, Option<Span>)> {
        let rests = events.iter().filter_map(|e| match e.kind.as_rest() {
            Some((length, RestStyle::Hidden, _)) => Some((e.at.time, e.at.time + length, e.src)),
            _ => None,
        });
        rests.collect()
    };
    let [upper, lower] = voices.map(hidden);
    let mut found = Vec::new();
    let mut last_bar = 0;
    for (from, to, src) in lower.into_iter().filter(|l| !layout.is_free(l.0)) {
        let next = upper.partition_point(|(_, end, _)| *end <= from);
        let bar = layout.place_at(from);
        if let (true, Some(at)) = (upper.get(next).is_some_and(|u| u.0 < to), src)
            && bar != last_bar
        {
            last_bar = bar;
            found.push(error(
                source,
                "E0406",
                at,
                format!(
                    "both voices of `{staff}` have `_` here, so {} has a hole in it",
                    layout.named(bar)
                ),
                Some("write a rest the score draws, such as `r/4`, in one of them".into()),
            ));
        }
    }
    found
}

/// A change of the tempo, and the staff it is written on.
struct Pace {
    at: Time,
    /// Where it ends: `at`, or later for a `rit` or `accel`.
    to: Time,
    staff: String,
    what: PaceKind,
}

enum PaceKind {
    New(TempoSyntax),
    /// `a-tempo`.
    Back,
    /// With the words it prints, when they are written.
    Bends(Bend, Option<String>),
}

/// E0327: another staff already changes the tempo where `new` does (contract 0.9, D10). What the
/// staff itself writes there, the parser has checked.
fn tempo_twice(source: &str, tempos: &[Pace], new: &Pace, word: Span) -> Option<Diagnostic> {
    let clash =
        |t: &&Pace| t.staff != new.staff && (t.at == new.at || (t.at < new.to && new.at < t.to));
    let other = tempos.iter().find(clash)?;
    Some(error(
        source,
        "E0327",
        word,
        format!("`{}` already changes the tempo here", other.staff),
        Some("the tempo is for everyone, so write it once".into()),
    ))
}

/// The tempo words zhiyin knows, with the usual number of quarter notes a minute (0.9, D9).
pub(crate) const TEMPO_WORDS: [(&str, u32); 9] = [
    ("largo", 50),
    ("larghetto", 63),
    ("adagio", 70),
    ("andante", 92),
    ("moderato", 108),
    ("allegretto", 116),
    ("allegro", 138),
    ("vivace", 160),
    ("presto", 184),
];

/// Quarter notes a minute for a tempo that is only a word: its first word decides, and one that is
/// not known plays at the default.
fn usual_tempo(words: &str) -> u32 {
    let first: String = words.chars().take_while(|c| c.is_alphabetic()).collect();
    let first = first.to_lowercase();
    let known = TEMPO_WORDS.iter().find(|(word, _)| *word == first);
    known.map_or(DEFAULT_TEMPO as u32, |(_, number)| *number)
}

/// What *Più mosso*, *Meno mosso* and *Tempo I* say about the tempos before them (contract 0.13, D8).
#[derive(Clone, Copy)]
enum Mosso {
    Faster,
    Slower,
    First,
}

/// None for a tempo that has a number, or another word.
fn mosso(t: &TempoSyntax) -> Option<Mosso> {
    let (text, _) = t.word.as_ref().filter(|_| t.speed == TempoSpeed::Word)?;
    let words = plain_words(text);
    let is_there = |first| words.windows(2).any(|w| w[0] == first && w[1] == "mosso");
    match (words.first()?.as_str(), words.get(1).map(String::as_str)) {
        ("tempo", Some("i" | "1" | "primo")) => Some(Mosso::First),
        _ if is_there("piu") => Some(Mosso::Faster),
        _ if is_there("meno") => Some(Mosso::Slower),
        _ => None,
    }
}

/// The words of a text in small letters, with no accents, dots or commas.
fn plain_words(text: &str) -> Vec<String> {
    let plain = |c: char| match c {
        'ù' | 'ú' => 'u',
        c => c,
    };
    // An accent may also be a character of its own, after its letter.
    let text = text.to_lowercase().replace(['\u{300}', '\u{301}'], "");
    let words = text.split(|c: char| !c.is_alphanumeric() || c == 'º');
    let words = words.filter(|w| !w.is_empty());
    words.map(|w| w.chars().map(plain).collect()).collect()
}

/// What `rit "poco rit."` prints, and how much slower *poco* or *molto* makes it. *Poco a poco* is little by
/// little, not a little.
fn bend_words(text: &str) -> BendWords {
    let words = plain_words(text).join(" ").replace("poco a poco", "");
    let amount = words.split(' ').find_map(|word| match word {
        "poco" => Some(Amount::Poco),
        "molto" => Some(Amount::Molto),
        _ => None,
    });
    BendWords {
        text: text.into(),
        amount: amount.unwrap_or(Amount::Usual),
    }
}

/// Quarter notes a minute.
fn speed(t: &TempoSyntax) -> Time {
    match t.speed {
        TempoSpeed::Quarters(n) => Time::from_integer(n.into()),
        TempoSpeed::Beat(metronome) => metronome.quarters(),
        TempoSpeed::Word => {
            let word = t.word.as_ref().map_or("", |(word, _)| word);
            Time::from_integer(usual_tempo(word).into())
        }
    }
}

/// What the score prints for it.
fn printed_tempo(t: &TempoSyntax) -> TempoMark {
    let quarter = Duration::new(4, 0);
    TempoMark {
        word: t.word.as_ref().map(|(word, _)| word.clone()),
        metronome: match t.speed {
            TempoSpeed::Quarters(per_minute) => Some(Metronome {
                beat: quarter,
                per_minute,
            }),
            TempoSpeed::Beat(metronome) => Some(metronome),
            TempoSpeed::Word => None,
        },
    }
}

/// H0203: which number a tempo word plays at, and `how` it comes from the tempo before.
fn tempo_word_hint(source: &str, t: &TempoSyntax, number: Time, how: &str) -> Option<Diagnostic> {
    let (word, at) = t.word.as_ref().filter(|_| t.speed == TempoSpeed::Word)?;
    Some(diagnostic(
        source,
        Severity::Hint,
        "H0203",
        *at,
        format!("`{word}` has no number, so it plays at {number} quarter notes a minute{how}"),
        Some(format!("`tempo 4={number} \"{word}\"`")),
    ))
}

/// R9: every pitch is at most G9, MIDI key 127 (E0501). The lowest pitch zhiyin
/// can write, Cbb0, is key 10, so only the top can be exceeded (Q6).
fn midi_range(source: &str, span: Span, pitch: Pitch) -> Option<Diagnostic> {
    let key = pitch.midi();
    let sign = match pitch.alter {
        2 => "##",
        1 => "#",
        -1 => "b",
        -2 => "bb",
        _ => "",
    };
    let name = format!("{}{sign}{}", pitch.letter.as_str(), pitch.octave);
    (key > 127).then(|| {
        error(
            source,
            "E0501",
            span,
            format!("{name} is above the highest MIDI note, G9"),
            Some(format!(
                "write a lower octave, such as `{}8`",
                &name[..name.len() - 1]
            )),
        )
    })
}

/// E0219: `p:rh` or `cresc:rh` on a part with one staff, or on the left hand's line (contract 0.9, D5).
fn wrong_hand(
    source: &str,
    word: &str,
    hand: Option<Hand>,
    at: Span,
    part: &PartInfo,
) -> Option<Diagnostic> {
    let hand = hand?;
    let is_right = part.id.ends_with(".rh");
    let (message, help) = if !part.two_staff {
        (
            format!("`{word}:{hand}` is for one hand of a piano, and this line has no hands"),
            format!("write `{word}`"),
        )
    } else if is_right != (hand == Hand::Right) {
        let (theirs, here) = match hand {
            Hand::Right => ("right", "left"),
            Hand::Left => ("left", "right"),
        };
        let line_hand = if is_right { Hand::Right } else { Hand::Left };
        (
            format!("`{word}:{hand}` is for the {theirs} hand, and this is the {here} hand's line"),
            format!(
                "write `{word}:{line_hand}`, or `{word}:{hand}` on the `{}.{hand}` line",
                part.part
            ),
        )
    } else {
        return None;
    };
    Some(error(source, "E0219", at, message, Some(help)))
}

/// E0219: the first of two dynamics after hairpin `n` of a staff is not the way it goes (0.10, D3).
fn arrives_wrong_way(
    source: &str,
    piece: &Piece,
    staff: &str,
    n: usize,
    at: Span,
) -> Option<Diagnostic> {
    let (p, i) = piece.parts.iter().enumerate().find_map(|(p, part)| {
        let i = part.staves.iter().position(|s| s.id == staff)?;
        Some((p, i))
    })?;
    let h = &piece.parts[p].staves[i].hairpins[n];
    let (start, end) = (piece.heard_from(p, i, h), h.arrives?);
    let word = match h.kind {
        HairpinKind::Cresc => "cresc",
        HairpinKind::Dim => "dim",
    };
    (!h.goes(start, end)).then(|| {
        error(
            source,
            "E0219",
            at,
            format!(
                "a `{word}` that starts at `{}` cannot arrive at `{}`",
                start.as_str(),
                end.as_str()
            ),
            Some("leave out one of the two dynamics".into()),
        )
    })
}

/// The line without what stands at the end of an ending that goes back and would hold from the next bar on, which
/// is not the next one played: a dynamic after a hairpin is only where that arrives, and an `a-tempo` or `tempo`
/// after a *rit.* is a mistake. None for a line that has none of it.
fn turned_back(
    source: &str,
    line: &StaffLine,
    goes_back: impl Fn(usize) -> bool,
) -> Option<(StaffLine, Vec<Diagnostic>)> {
    let mut out = line.clone();
    for h in &mut out.hairpins {
        if let Some(d) = h.before_barline.take_if(|_| goes_back(h.to.0)) {
            out.dynamics.retain(|other| other.span != d.span);
            h.arrives.get_or_insert(d);
        }
    }
    let early = |t: &NewTempoSyntax| {
        let bar = t.bar.checked_sub(1).filter(|bar| goes_back(*bar))?;
        let close = line.pipes.get(bar)?;
        (t.span.start < close.start).then_some(t.span)
    };
    let wrong: Vec<Diagnostic> = (out.tempos.iter())
        .filter_map(|t| Some((t, early(t)?)))
        .map(|(t, span)| {
            let written = &source[span.start as usize..span.end as usize];
            let mut endings = line.endings.iter();
            let place = match endings.any(|e| e.bars.0 < t.bar && t.bar <= e.bars.1) {
                true => "in this ending",
                false => "before the music goes back",
            };
            error(
                source,
                if t.tempo.is_some() { "E0221" } else { "E0219" },
                span,
                format!("`{written}` has no note after it {place}"),
                Some("leave it out: the music goes back here, to the tempo it had there".into()),
            )
        })
        .collect();
    out.tempos.retain(|t| early(t).is_none());
    (out != *line).then_some((out, wrong))
}

/// E0219: a dynamic on a note that a tie leads into. It is sounding already, so nothing starts
/// there to be loud or soft (Q12 of 0.9).
fn held_dynamic(source: &str, d: Option<&DynamicSyntax>, held: bool) -> Option<Diagnostic> {
    let d = d.filter(|_| held)?;
    let text = &source[d.span.start as usize..d.span.end as usize];
    Some(error(
        source,
        "E0219",
        d.span,
        format!("the note after `{text}` is held by a tie, so it does not start there"),
        Some(format!(
            "write `{text}` before the first note of the tie, or before the next note"
        )),
    ))
}

/// A slur whose `)` is still to come.
#[derive(Clone, Copy)]
struct OpenSlur {
    /// Its `(`.
    at: Span,
    /// The event it starts on, by index; none when that was an error.
    first: Option<usize>,
    /// How many wrong ones were opened inside it, whose `)` are not its own.
    inside: usize,
}

fn slur_error(source: &str, at: Span, message: &str, help: Option<&str>) -> Diagnostic {
    error(source, "E0218", at, message.into(), help.map(String::from))
}

/// The marks of a note or chord, without those a tie leaves no place for (contract 0.9, D3): one
/// that belongs to the start of a sound on a note that is `held` (E0324), and one that belongs to
/// its end on a note that is `tied_on` (E0326).
fn played(
    source: &str,
    marks: &[MarkSyntax],
    held: bool,
    tied_on: bool,
    diags: &mut Vec<Diagnostic>,
) -> Vec<Mark> {
    let mut kept = Vec::new();
    for &(mark, at) in marks {
        let cannot = crate::syntax::to_be(mark);
        // Only a chord is rolled (contract 0.14, D1).
        if held && mark == Mark::Arpeggio {
            diags.push(error(
                source,
                "E0324",
                at,
                "this chord is held by a tie, so it cannot be rolled".into(),
                Some("write it on the first chord of the tie".into()),
            ));
        } else if held && !mark.at_end() {
            diags.push(error(
                source,
                "E0324",
                at,
                format!("this note is held by a tie, so it cannot {cannot}"),
                Some("write it on the first note of the tie".into()),
            ));
        } else if tied_on && mark.at_end() {
            let sign = match mark {
                Mark::Portato => "-'",
                Mark::Fermata => "!fermata",
                Mark::Staccatissimo => "!staccatissimo",
                _ => "'",
            };
            diags.push(error(
                source,
                "E0326",
                at,
                format!("this note is tied on, so it cannot {cannot}"),
                Some(format!("write `{sign}` on the last note of the tie")),
            ));
        } else {
            kept.push(mark);
        }
    }
    kept
}

/// The marks of a note, or of a chord with `others` in it, without an `!arpeggio` that cannot be there
/// (E0216): on a single note, or beside an ornament (contract 0.14, D1).
fn rolled(
    source: &str,
    marks: &[MarkSyntax],
    others: bool,
    ornament: bool,
    diags: &mut Vec<Diagnostic>,
) -> Vec<MarkSyntax> {
    let mut kept = marks.to_vec();
    kept.retain(|&(mark, at)| {
        let wrong = match mark {
            Mark::Arpeggio if !others => (
                "only a chord can be rolled",
                "write its notes in brackets, such as `[C4 E G]/1!arpeggio`",
            ),
            Mark::Arpeggio if ornament => (
                "a rolled chord cannot have an ornament as well",
                "keep one of the two",
            ),
            _ => return true,
        };
        let (message, help) = (wrong.0.into(), Some(wrong.1.into()));
        diags.push(error(source, "E0216", at, message, help));
        false
    });
    kept
}

/// Whether a trill sounds on the last event, `main`, and ends there, for its `trill-end` (E0228). `cut` says
/// that a barline cuts that note. Err(None) when the trill has an error of its own.
fn trill_end(
    source: &str,
    end: &TrillEndSyntax,
    cut: bool,
    trill: Option<TiedTrill>,
    pending: &[Tied],
    main: Option<&Event>,
) -> Result<(), Option<Diagnostic>> {
    let refuse = |message: &str, help: &str| {
        let (message, help) = (message.to_string(), Some(help.to_string()));
        Err(Some(error(source, "E0228", end.span, message, help)))
    };
    let Some(trill) = trill else {
        // `!tr` is there, but could not be read.
        if main.is_some_and(|e| {
            let at = e.src.map_or(0, |s| s.start as usize);
            source[at..end.span.start as usize].contains("!tr")
        }) {
            return Err(None);
        }
        return refuse(
            "there is no trill before this `trill-end`",
            "such as `F5/2!tr trill-end { E5 F }`",
        );
    };
    if pending.iter().any(|t| t.pitch == trill.main) {
        return refuse(
            "the trill goes on through this tie",
            "write `trill-end` after the last note of the tie, such as `F5/2!tr~ F5/4 trill-end { E5 F }`",
        );
    }
    if cut {
        return refuse(
            "a barline cuts this note, so its trill ends in the next bar",
            "write the tie yourself, with `trill-end` after the second note: `F5/2!tr~ | F5/4 trill-end { E5 F }`",
        );
    }
    Ok(())
}

/// E0506: a note of a trill's end that the chord goes on holding, so it cannot be struck.
fn held_in_trill(
    source: &str,
    at: Span,
    pitch: Pitch,
    trill: Option<TiedTrill>,
    main: Option<&Event>,
) -> Option<Diagnostic> {
    let main_key = trill?.main.midi();
    let (notes, _) = main?.kind.as_chord()?;
    let is_held = |p: Pitch| p.midi() == pitch.midi() && p.midi() != main_key;
    notes.iter().find(|n| is_held(n.pitch))?;
    let name = format!("{}{}", crate::chordname::pitch_class(pitch), pitch.octave);
    Some(error(
        source,
        "E0506",
        at,
        format!("the trill cannot end with {name}, which the chord holds"),
        None,
    ))
}

/// E0227: a new clef in the middle of a bar, right after the small notes that end a trill in either of the
/// staff's `voices`. Verovio draws those after the clef, so they would be read in it. `starts` has the bars:
/// at a barline the clef is drawn behind it instead.
fn clef_after_trill(
    source: &str,
    mut now: Clef,
    clefs: &[(ClefChange, Span)],
    voices: [(&[Event], &[TrillEnd]); 2],
    starts: &[Time],
) -> Option<Diagnostic> {
    let mut changes = clefs.iter().filter(|(c, _)| {
        let is_new = c.clef != now;
        now = c.clef;
        is_new && !starts.contains(&c.at)
    });
    let follows = |at: Time| {
        voices.iter().any(|(events, ends)| {
            let mut mains = ends
                .iter()
                .filter_map(|t| events.iter().find(|e| e.id == t.after));
            mains.any(|e| e.at.time + e.kind.length() == at)
        })
    };
    let (_, at) = changes.find(|(c, _)| follows(c.at))?;
    Some(error(
        source,
        "E0227",
        *at,
        "a clef cannot come right after the small notes that end a trill, but at a barline".into(),
        Some("write it before the trill, or a note later".into()),
    ))
}

/// E0217: a finger on a note that a tie leads into: it is not struck, so no finger plays it.
fn held_finger(source: &str, n: &NoteSyntax, held: bool) -> Option<Diagnostic> {
    let (_, at) = n.finger.filter(|_| held)?;
    Some(error(
        source,
        "E0217",
        at,
        "this note is held by a tie, so its finger is on the first note".into(),
        Some("to change finger while holding, write `^1-2` there".into()),
    ))
}

/// E0325: fingering is for the piano, and for the default part, which plays as one
/// (contract 0.8, D8). Said once for a staff line, at its first finger.
fn no_fingering(source: &str, line: &StaffLine, part: &PartInfo) -> Option<Diagnostic> {
    if part.instrument.midi_program == 1 {
        return None;
    }
    let first = line.bars.iter().flatten().find_map(|item| match item {
        BarItem::Note(n) => n.finger,
        BarItem::Grace(g) => g.notes.iter().find_map(|n| n.finger),
        BarItem::Chord(c) => c.notes.iter().find_map(|n| n.finger),
        _ => None,
    });
    let mut ends = line.trill_ends.iter().flat_map(|t| &t.notes);
    let in_end = ends.find_map(|n| n.finger);
    let (_, at) = [first, in_end]
        .into_iter()
        .flatten()
        .min_by_key(|(_, at)| at.start)?;
    Some(error(
        source,
        "E0325",
        at,
        format!(
            "fingering for the {} comes in a later version",
            part.written
        ),
        Some("`^` works for the piano".into()),
    ))
}

/// A trill on a note that may be tied on: it goes on striking its upper note until the tie ends.
#[derive(Clone, Copy)]
struct TiedTrill {
    main: Pitch,
    above: Pitch,
    /// The `!tr`.
    at: Span,
}

impl TiedTrill {
    /// The trill that sounds after the event with these `pitches`: its own, or the one from before
    /// when a tie brings that here. E0506 when the event holds the upper note of the latter (Q13).
    fn next(
        source: &str,
        before: Option<TiedTrill>,
        ornament: Option<Ornament>,
        written: Option<OrnamentSyntax>,
        pitches: &[Pitch],
        pending: &[Tied],
        diags: &mut Vec<Diagnostic>,
    ) -> Option<TiedTrill> {
        if let (
            Some(Ornament {
                sign: Sign::Trill,
                above: Some(above),
                ..
            }),
            Some((_, at)),
        ) = (ornament, written)
        {
            let main = *pitches.last()?;
            return Some(TiedTrill { main, above, at });
        }
        let trill = before.filter(|b| pending.iter().any(|t| t.pitch == b.main))?;
        if !pitches.iter().any(|p| p.midi() == trill.above.midi()) {
            return Some(trill);
        }
        let name = format!(
            "{}{}",
            crate::chordname::pitch_class(trill.above),
            trill.above.octave
        );
        diags.push(error(
            source,
            "E0506",
            trill.at,
            format!("`!tr` needs {name}, which a chord it is tied into holds"),
            Some(format!(
                "leave {name} out of that chord, or end the tie before it"
            )),
        ));
        None
    }
}

/// A note or chord with an ornament, and what decides its neighbour notes: the ties waiting for
/// it, the signs a player sees in its bar, and the key.
struct Ornamented<'a> {
    /// Low to high; the last one is decorated (contract 0.8, D3).
    pitches: &'a [Pitch],
    pending: &'a [Tied],
    on_page: &'a HashMap<(Letter, i8), i8>,
    key: Option<Key>,
}

impl Ornamented<'_> {
    /// The ornament with its neighbour notes, or None with one error.
    fn ornament(
        &self,
        source: &str,
        (named, at): OrnamentSyntax,
        diags: &mut Vec<Diagnostic>,
    ) -> Option<Ornament> {
        // A note above G9 has its own error.
        let main = *self.pitches.last().filter(|p| p.midi() <= 127)?;
        let mark = &source[at.start as usize..at.end as usize];
        let mut refuse = |code: &str, message: String, help: Option<&str>| {
            diags.push(error(source, code, at, message, help.map(str::to_string)));
        };
        if self.pending.iter().any(|t| t.pitch == main) {
            refuse(
                "E0324",
                "this note is held by a tie, so it cannot start an ornament".into(),
                Some("write it on the first note of the tie"),
            );
            return None;
        }
        if let Some((at, message, help)) = wrong_neighbour(source, main, named) {
            diags.push(error(source, "E0229", at, message, Some(help)));
            return None;
        }
        let sign = named.sign;
        let (above, below) = sign.neighbours();
        let above = above.then(|| self.neighbour(main, true, named.above));
        let below = below.then(|| self.neighbour(main, false, named.below));
        for (neighbour, which) in [(above, "upper"), (below, "lower")] {
            let Some(n) = neighbour else { continue };
            let name = format!("{}{}", crate::chordname::pitch_class(n), n.octave);
            if n.midi() > 127 {
                let message = format!(
                    "the {which} note of `{mark}`, {name}, is above the highest MIDI note, G9"
                );
                refuse("E0501", message, None);
                return None;
            }
            if n.octave < 0 {
                let message = format!("the {which} note of `{mark}` is below C0, the lowest pitch");
                refuse("E0505", message, None);
                return None;
            }
            if self.pitches.iter().any(|p| p.midi() == n.midi()) {
                let message = format!("`{mark}` needs {name}, which the chord already holds");
                refuse("E0506", message, None);
                return None;
            }
        }
        let signed = |n: Option<NeighbourSyntax>| n.is_some_and(|n| n.accidental.is_some());
        Some(Ornament {
            sign,
            above,
            below,
            above_signed: signed(named.above),
            below_signed: signed(named.below),
        })
    }

    /// The next letter up or down, at the pitch a plain letter would have if it were written here
    /// (A1 to A4), counting a named chord's signs, which are on the page too (Q9). Where that is not
    /// at least a semitone away (F above E-sharp), it is altered until it is one (contract 0.8, D5).
    /// An accidental in the ornament's brackets says it instead (contract 0.12, D11).
    fn neighbour(&self, main: Pitch, up: bool, named: Option<NeighbourSyntax>) -> Pitch {
        let (letter, wraps) = if up {
            main.letter.up()
        } else {
            main.letter.down()
        };
        let step = if up { 1 } else { -1 };
        let octave = main.octave + if wraps { step } else { 0 };
        let plain = self.key.map_or(0, |k| k.alter_for(letter));
        let mut pitch = Pitch {
            letter,
            alter: self
                .on_page
                .get(&(letter, octave))
                .copied()
                .unwrap_or(plain),
            octave,
        };
        if let Some(alter) = named.and_then(|n| n.accidental) {
            return Pitch { alter, ..pitch };
        }
        while (pitch.midi() - main.midi()) * i32::from(step) < 1 {
            pitch.alter += step;
        }
        pitch
    }
}

/// What is wrong with the notes in an ornament's brackets on the note `main`, if anything: where, why and
/// what to write (contract 0.12, D11).
fn wrong_neighbour(
    source: &str,
    main: Pitch,
    named: NamedOrnament,
) -> Option<(Span, String, String)> {
    let text = |at: Span| &source[at.start as usize..at.end as usize];
    let (up, down) = (main.letter.up().0, main.letter.down().0);
    if let (Some(a), Some(b)) = (named.above, named.below)
        && (a.letter, b.letter) == (down, up)
    {
        let at = Span {
            start: a.span.start,
            end: b.span.end,
        };
        let help = format!("`!turn[{} {}]`", text(b.span), text(a.span));
        return Some((at, "the note above comes first".into(), help));
    }
    let name = format!("{}{}", crate::chordname::pitch_class(main), main.octave);
    for (note, side, letter) in [(named.above, "above", up), (named.below, "below", down)] {
        let Some(n) = note else { continue };
        let written = text(n.span);
        if n.letter != letter {
            let a = match letter {
                Letter::A | Letter::E | Letter::F => "an",
                _ => "a",
            };
            let message = format!("the note {side} {name} is {a} {letter:?}, not `{written}`");
            let example = crate::syntax::ornament_example(named.sign, main.letter);
            return Some((n.span, message, format!("such as `{example}`")));
        }
        let Some(alter) = n.accidental else { continue };
        // Its octave: the letters go from C to B.
        let octave = main.octave + i8::from(side == "above" && letter == Letter::C)
            - i8::from(side == "below" && letter == Letter::B);
        let there = Pitch {
            letter,
            alter,
            octave,
        };
        let far = there.midi() - main.midi();
        if (side == "above" && far < 1) || (side == "below" && far > -1) {
            let than = if side == "above" { "higher" } else { "lower" };
            let message = format!("`{written}` is no {than} than {name}");
            let help = "an ornament goes to another key: at least a semitone away";
            return Some((n.span, message, help.into()));
        }
    }
    None
}

/// Edits (insertions, deletions, substitutions) to turn `a` into `b`.
pub(crate) fn edit_distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut diagonal = row[0];
        row[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let above = row[j + 1];
            row[j + 1] = (above + 1)
                .min(row[j] + 1)
                .min(diagonal + usize::from(ca != *cb));
            diagonal = above;
        }
    }
    row[b.len()]
}

/// `3`, or `3..4`, for the bars a block covers.
fn bar_label(start: u64, count: u64) -> String {
    if count <= 1 {
        start.to_string()
    } else {
        format!("{start}..{}", start + count - 1)
    }
}

/// R1: the one-staff instruments (contracts 0.1 and 0.10), as display name, General MIDI program and clef.
fn instrument(name: &str) -> Option<(&'static str, u8, Clef)> {
    match name {
        "violin" => Some(("Violin", 41, Clef::Treble)),
        "flute" => Some(("Flute", 74, Clef::Treble)),
        "cello" => Some(("Cello", 43, Clef::Bass)),
        "guitar" => Some(("Guitar", 25, Clef::TrebleOctaveDown)),
        _ => None,
    }
}

/// R1: checks the `part` lines once. Returns the parts that can receive music, in
/// declaration order, every declared name (including failed ones, so their staff
/// lines add no second error), and the errors. No `part` line: the default `melody`.
fn declare_parts(source: &str, file: &File) -> (Vec<PartInfo>, HashSet<String>, Vec<Diagnostic>) {
    if file.parts.is_empty() {
        let melody = PartInfo {
            id: "melody".into(),
            part: "melody".into(),
            two_staff: false,
            written: "melody".into(),
            instrument: Instrument {
                name: "Melody".into(),
                midi_program: 1,
            },
            clef: Clef::Treble,
        };
        return (
            vec![melody],
            HashSet::from(["melody".to_string()]),
            Vec::new(),
        );
    }
    let mut parts = Vec::new();
    let mut declared = HashSet::new();
    let mut errors = Vec::new();
    for p in &file.parts {
        if !declared.insert(p.name.clone()) {
            errors.push(error(
                source,
                "E0306",
                p.name_span,
                format!("part `{}` is already declared", p.name),
                Some("give the part another name".into()),
            ));
        } else if p.instrument == "piano" {
            for (staff, clef) in [("rh", Clef::Treble), ("lh", Clef::Bass)] {
                parts.push(PartInfo {
                    id: format!("{}.{staff}", p.name),
                    part: p.name.clone(),
                    two_staff: true,
                    written: p.instrument.clone(),
                    instrument: Instrument {
                        name: "Piano".into(),
                        midi_program: 1,
                    },
                    clef,
                });
            }
        } else if let Some((name, program, clef)) = instrument(&p.instrument) {
            parts.push(PartInfo {
                id: p.name.clone(),
                part: p.name.clone(),
                two_staff: false,
                written: p.instrument.clone(),
                instrument: Instrument {
                    name: name.into(),
                    midi_program: program,
                },
                clef,
            });
        } else {
            errors.push(error(
                source,
                "E0305",
                p.instrument_span,
                format!("`{}` is not an instrument zhiyin knows", p.instrument),
                Some("use violin, flute, cello, guitar or piano".into()),
            ));
        }
    }
    (parts, declared, errors)
}

/// R2: the part a staff line writes to, as an index into `parts`. `Ok(None)`
/// when the part's declaration already failed, so the line adds no error.
/// `default_part` is true when the file has no `part` line.
fn line_part(
    source: &str,
    line: &StaffLine,
    parts: &[PartInfo],
    declared: &HashSet<String>,
    default_part: bool,
) -> Result<Option<usize>, Diagnostic> {
    let fail = |code: &str, message: String, help: String| {
        error(source, code, line.staff_span, message, Some(help))
    };
    let (staff, voice) = voice_of(&line.staff);
    let (part_name, staff_name) = match staff.split_once('.') {
        Some((part, staff)) => (part, Some(staff)),
        None => (staff, None),
    };
    if let Some(k) = parts.iter().position(|p| p.id == staff) {
        if voice.is_some_and(|v| v > 1) {
            return Err(fail(
                "E0328",
                format!(
                    "a staff has two voices at most, so there is no `{}`",
                    line.staff
                ),
                format!("`{staff}.1:` is the upper one and `{staff}.2:` the lower"),
            ));
        }
        return Ok(Some(k));
    }
    if let Some(k) = parts.iter().position(|p| p.part == part_name) {
        let two = parts[k].two_staff;
        return match staff_name {
            Some(staff) if two => Err(fail(
                "E0315",
                format!("`{part_name}.{staff}` is not a staff of the piano"),
                format!("use `{part_name}.rh` or `{part_name}.lh`"),
            )),
            None if two => Err(fail(
                "E0314",
                format!("`{part_name}` is a piano with two staves, so its line names one of them"),
                format!(
                    "write `{part_name}.rh:` for the right hand or `{part_name}.lh:` for the left"
                ),
            )),
            // `melody.1.2`: one number too many.
            Some(more)
                if voice.is_some() && more.bytes().all(|b| b.is_ascii_digit() || b == b'.') =>
            {
                Err(fail(
                    "E0308",
                    format!("`{}` is not a staff or a voice", line.staff),
                    format!("a voice has one number: `{part_name}.1` or `{part_name}.2`"),
                ))
            }
            Some(staff) => Err(fail(
                "E0308",
                format!(
                    "{} has one staff, so there is no `{part_name}.{staff}`",
                    parts[k].written
                ),
                format!("write `{part_name}:`"),
            )),
            None => Ok(Some(k)),
        };
    }
    if declared.contains(part_name) {
        return Ok(None);
    }
    if default_part {
        return Err(fail(
            "E0307",
            format!("there is no staff `{staff}`"),
            "with no `part` line, the piece has one staff, `melody`".into(),
        ));
    }
    // The nearest declared name within two edits; ties go to the earlier name.
    let mut names: Vec<&String> = declared.iter().collect();
    names.sort();
    let nearest = names
        .into_iter()
        .map(|n| (edit_distance(part_name, n), n))
        .filter(|(d, _)| *d <= 2)
        .min();
    let help = match nearest {
        Some((_, n)) => format!("did you mean `{n}`?"),
        None => "declare it with a `part` line".into(),
    };
    Err(fail(
        "E0307",
        format!("there is no part `{part_name}`"),
        help,
    ))
}

/// A note with its octave and length, or a rest with its length, after carrying.
enum Item<'a> {
    Note(&'a NoteSyntax, i8, Duration),
    /// A chord, the octave of each of its pitches, and its length.
    /// A named chord is already spelled out as pitches here, so it is owned.
    Chord(Box<std::borrow::Cow<'a, ChordSyntax>>, Vec<i8>, Duration),
    /// `q`: the last chord of the line again, and its length.
    Repeat(&'a RepeatSyntax, Duration),
    Rest(&'a RestSyntax, Duration),
    /// A whole-bar rest: as long as its bar, whatever that is.
    BarRest(Span, &'a [MarkSyntax]),
    /// Grace notes: each pitch with its octave and written length. They take no time in the bar.
    /// An appoggiatura's length is settled later, from its main note (`long_grace`).
    Grace(&'a GraceSyntax, Vec<(i8, (u8, u8))>),
}

impl Item<'_> {
    fn span(&self) -> Span {
        match self {
            Item::Note(n, ..) => n.span,
            Item::Chord(c, ..) => c.span,
            Item::Repeat(r, _) => r.span,
            Item::Rest(r, _) => r.span,
            Item::BarRest(span, _) => *span,
            Item::Grace(g, _) => g.span,
        }
    }

    /// The written length; a whole-bar rest has none of its own.
    fn length(&self) -> Option<Duration> {
        match self {
            Item::Note(_, _, l) | Item::Chord(_, _, l) | Item::Repeat(_, l) | Item::Rest(_, l) => {
                Some(*l)
            }
            Item::BarRest(..) | Item::Grace(..) => None,
        }
    }

    fn in_tuplet(&self) -> bool {
        self.length().is_some_and(|l| l.tuplet.is_some())
    }

    /// Changes the length of a note, chord or rest.
    fn set_length(&mut self, change: impl FnOnce(&mut Duration)) {
        match self {
            Item::Note(_, _, l) | Item::Chord(_, _, l) | Item::Repeat(_, l) | Item::Rest(_, l) => {
                change(l);
            }
            Item::BarRest(..) | Item::Grace(..) => {}
        }
    }
}

/// E0301 for a note that has no length to take.
fn no_length_yet(after_run: bool) -> String {
    if after_run {
        "the first note after a run needs a length".into()
    } else {
        "the first note of a staff line needs a length".into()
    }
}

/// Desugars carrying (R7) on one staff line: a note without an octave takes the
/// previous note's octave number, and a note or rest without a length takes the
/// running length, that of the previous note or rest. Both start fresh on every
/// line, and a rest never changes the octave. Returns the items bar by bar, with
/// E0301 when the first note or rest is incomplete and H0301 on leaps the carry causes.
fn carry<'a>(
    source: &str,
    line: &'a StaffLine,
    names: &'a Names<'a>,
    scope: Option<usize>,
) -> (Vec<Vec<Item<'a>>>, Vec<Vec<i8>>, Vec<Diagnostic>) {
    let mut diags = Vec::new();
    // The octaves of the notes of each `trill-end`.
    let mut ends: Vec<Vec<i8>> = Vec::new();
    // The previous note and its octave, and the running length.
    let mut previous: Option<(&NoteSyntax, i8)> = None;
    let mut running: Option<(u8, u8)> = None;
    // True after a run, whose notes have no length to carry.
    let mut after_run = false;
    // True once a chord has been written on this line, for `q`.
    let mut had_chord = false;
    let bars = line
        .bars
        .iter()
        .enumerate()
        .map(|(number, bar)| {
            bar.iter()
                .enumerate()
                .map(|(place, item)| {
                // The notes of a run share its length, and the running length waits outside.
                let run = line.tuplets.iter().find_map(|t| match t.sharing {
                    Sharing::Run(length, _) if t.from <= (number, place) && (number, place) < t.to => {
                        Some(length)
                    }
                    _ => None,
                });
                let outside = running;
                if run.is_some() {
                    running = Some((4, 0));
                }
                let mut item = match item {
                    BarItem::Note(n) => {
                        let octave = match previous {
                            None => {
                                // Say only what is missing: a length may be written, or carried
                                // from a rest before the note.
                                let letter = n.letter.as_str();
                                let no_octave = n.octave.is_none();
                                let no_length = n.length.is_none() && running.is_none();
                                let (what, help) = match (no_octave, no_length) {
                                    (true, true) => (
                                        Some("an octave and a length"),
                                        format!("write both after the letter, such as `{letter}4/4`"),
                                    ),
                                    (true, false) => (
                                        Some("an octave"),
                                        format!(
                                            "write the octave after the letter, such as `{letter}4`"
                                        ),
                                    ),
                                    (false, true) => (
                                        Some("a length"),
                                        format!(
                                            "write the length after the octave, such as `{letter}{}/4`",
                                            n.octave.unwrap_or(4)
                                        ),
                                    ),
                                    (false, false) => (None, String::new()),
                                };
                                if let Some(what) = what {
                                    diags.push(error(
                                        source,
                                        "E0301",
                                        n.span,
                                        format!("the first note of a staff line needs {what}"),
                                        Some(help),
                                    ));
                                }
                                // Stand-ins keep the rest of the line quiet after E0301; no piece is built.
                                n.octave.unwrap_or(4)
                            }
                            Some((before, before_octave)) => {
                                let octave = n.octave.unwrap_or(before_octave);
                                if n.octave.is_none() {
                                    diags.extend(leap_hint(source, before, before_octave, n, octave));
                                }
                                // After grace notes the line's first note may still lack a length.
                                if n.length.is_none() && running.is_none() {
                                    let letter = n.letter.as_str();
                                    diags.push(error(
                                        source,
                                        "E0301",
                                        n.span,
                                        no_length_yet(after_run),
                                        Some(format!(
                                            "write the length after the octave, such as `{letter}{octave}/4`"
                                        )),
                                    ));
                                }
                                octave
                            }
                        };
                        let length = n.length.or(running).unwrap_or((4, 0));
                        previous = Some((n, octave));
                        running = Some(length);
                        Item::Note(n, octave, Duration::new(length.0, length.1))
                    }
                    BarItem::Chord(c) => {
                        // Each pitch takes the octave of the one written before it (R13); the
                        // leap hint looks only from the previous event to the chord's first pitch.
                        let mut octaves = Vec::new();
                        diags.extend(signs_hint(source, c));
                        for (k, n) in c.notes.iter().enumerate() {
                            let octave = match previous {
                                None => {
                                    if n.octave.is_none() {
                                        diags.push(error(
                                            source,
                                            "E0301",
                                            n.span,
                                            "the first note of a staff line needs an octave".into(),
                                            Some(format!(
                                                "write the octave after the letter, such as `{}4`",
                                                n.letter.as_str()
                                            )),
                                        ));
                                    }
                                    n.octave.unwrap_or(4)
                                }
                                Some((before, before_octave)) => {
                                    let octave = n.octave.unwrap_or(before_octave);
                                    // A chord name is not a melodic step: no leap hint (0.6).
                                    if k == 0 && n.octave.is_none() && c.named.is_none() {
                                        diags.extend(leap_hint(
                                            source,
                                            before,
                                            before_octave,
                                            n,
                                            octave,
                                        ));
                                    }
                                    octave
                                }
                            };
                            previous = Some((n, octave));
                            octaves.push(octave);
                        }
                        if c.length.is_none() && running.is_none() {
                            diags.push(error(
                                source,
                                "E0301",
                                c.span,
                                no_length_yet(after_run),
                                Some("write the length after the `]`, such as `[C4 E4]/4`".into()),
                            ));
                        }
                        let length = c.length.or(running).unwrap_or((4, 0));
                        running = Some(length);
                        had_chord = true;
                        let dur = Duration::new(length.0, length.1);
                        match &c.named {
                            Some(named) if c.notes.len() == 1 => {
                                let (expanded, octaves) =
                                    spell_named(source, c, named, octaves[0], &mut diags);
                                Item::Chord(Box::new(expanded), octaves, dur)
                            }
                            _ => Item::Chord(Box::new(std::borrow::Cow::Borrowed(c)), octaves, dur),
                        }
                    }
                    BarItem::Use(u) => {
                        let found = names
                            .defs
                            .iter()
                            .find(|d| d.name == u.name && (d.scope.is_none() || d.scope == scope));
                        let def = match found {
                            Some(def) => def,
                            None => match names.defs.iter().find(|d| d.name == u.name) {
                                // E0319: the name belongs to another key scope.
                                Some(other) => {
                                    let home = other
                                        .scope
                                        .map_or(String::new(), |k| names.scopes[k].text.clone());
                                    let help = match scope {
                                        Some(k) => format!(
                                            "define it inside `{}`, or outside any key with every accidental written",
                                            names.scopes[k].text
                                        ),
                                        None => "define it outside any key, with every accidental written"
                                            .to_string(),
                                    };
                                    diags.push(error(
                                        source,
                                        "E0319",
                                        u.span,
                                        format!("`{}` is defined in `{home}`, not here", u.name),
                                        Some(help),
                                    ));
                                    other
                                }
                                // Defined later, or not at all: the word is not a note.
                                None => {
                                    diags.push(crate::syntax::not_a_note(
                                        source,
                                        &u.name,
                                        u.span,
                                    ));
                                    let length = u.length.or(running).unwrap_or((4, 0));
                                    running = Some(length);
                                    return Item::Rest(&names.stand_in, Duration::new(length.0, length.1));
                                }
                            },
                        };
                        if u.length.is_none() && running.is_none() {
                            diags.push(error(
                                source,
                                "E0301",
                                u.span,
                                no_length_yet(after_run),
                                Some(format!("write the length after the name, such as `{}/4`", u.name)),
                            ));
                        }
                        let length = u.length.or(running).unwrap_or((4, 0));
                        running = Some(length);
                        had_chord = true;
                        previous = Some((&def.last, def.last_octave));
                        if let (Some((show, at)), None) = (u.sym, &def.chord.label) {
                            let word = if show { "!sym" } else { "!nosym" };
                            diags.push(error(
                                source,
                                "E0116",
                                at,
                                format!("`{word}` marks a named chord, and `{}` is not one", u.name),
                                Some(format!(
                                    "write the chord in `let {}` with a name, such as `[C4 maj]`, or remove the mark",
                                    u.name
                                )),
                            ));
                        }
                        let chord = ChordSyntax {
                            notes: def.chord.notes.clone(),
                            named: None,
                            sym: u.sym,
                            label: def.chord.label.clone(),
                            length: u.length,
                            tie: u.tie,
                            ornament: u.ornament,
                            marks: u.marks.clone(),
                            open: u.span,
                            close: u.span,
                            span: u.span,
                        };
                        Item::Chord(
                            Box::new(std::borrow::Cow::Owned(chord)),
                            def.octaves.clone(),
                            Duration::new(length.0, length.1),
                        )
                    }
                    BarItem::Repeat(r) => {
                        if !had_chord {
                            diags.push(error(
                                source,
                                "E0317",
                                r.span,
                                "`q` repeats the chord before it, and there is none".into(),
                                Some("write the chord first, such as `[C4 E4 G4]/1`".into()),
                            ));
                        }
                        if r.length.is_none() && running.is_none() {
                            diags.push(error(
                                source,
                                "E0301",
                                r.span,
                                no_length_yet(after_run),
                                Some("write the length after the `q`, such as `q/4`".into()),
                            ));
                        }
                        let length = r.length.or(running).unwrap_or((4, 0));
                        running = Some(length);
                        Item::Repeat(r, Duration::new(length.0, length.1))
                    }
                    // `R` is one bar of silence: no length to carry, and no octave to change.
                    BarItem::BarRest(span, marks) => Item::BarRest(*span, marks),
                    // Grace notes carry the octave like notes (contract 0.7, D3), but their lengths
                    // never carry in or out: one grace is an eighth and a group sixteenths (D2).
                    BarItem::Grace(g) => {
                        let default = if g.notes.len() == 1 { (8, 0) } else { (16, 0) };
                        let mut notes = Vec::new();
                        for n in &g.notes {
                            let octave = match previous {
                                Some((_, before)) => n.octave.unwrap_or(before),
                                None => {
                                    if n.octave.is_none() {
                                        diags.push(error(
                                            source,
                                            "E0301",
                                            n.span,
                                            "the first note of a staff line needs an octave".into(),
                                            Some(format!(
                                                "write the octave after the letter, such as `{}4`",
                                                n.letter.as_str()
                                            )),
                                        ));
                                    }
                                    n.octave.unwrap_or(4)
                                }
                            };
                            previous = Some((n, octave));
                            notes.push((octave, n.length.unwrap_or(default)));
                        }
                        Item::Grace(g, notes)
                    }
                    BarItem::Rest(r) => {
                        // `_` on a staff with one voice is reported already.
                        let misplaced = r.hidden && voice_of(&line.staff).1.is_none();
                        if r.length.is_none() && running.is_none() && !misplaced {
                            diags.push(error(
                                source,
                                "E0301",
                                r.span,
                                "the first rest of a staff line needs a length".into(),
                                Some(if r.hidden { "write `_/4`" } else { "write `r/4`" }.into()),
                            ));
                        }
                        let length = r.length.or(running).unwrap_or((4, 0));
                        running = Some(length);
                        Item::Rest(r, Duration::new(length.0, length.1))
                    }
                };
                if let Some(run) = run {
                    item.set_length(|l| *l = run);
                    running = outside;
                    after_run = true;
                }
                // The end of its trill carries the octave as grace notes do (contract 0.12, D10).
                let mut here = line.trill_ends.iter();
                if let Some(end) = here.find(|t| (t.bar, t.item) == (number, place)) {
                    let octaves = end.notes.iter().map(|n| {
                        let octave = n.octave.or(previous.map(|p| p.1)).unwrap_or(4);
                        previous = Some((n, octave));
                        octave
                    });
                    ends.push(octaves.collect());
                }
                item
                })
                .collect()
        })
        .collect();
    (bars, ends, diags)
}

/// A chord named by `let`, spelled out where it was written (contract 0.6, D7 to D9).
struct LetDef {
    name: String,
    scope: Option<usize>,
    /// The pitches, each with its alteration and octave written out.
    chord: ChordSyntax,
    octaves: Vec<i8>,
    /// The last pitch written in the definition, and its octave: the running octave after a use.
    last: NoteSyntax,
    last_octave: i8,
}

struct Names<'a> {
    defs: Vec<LetDef>,
    scopes: &'a [ScopeInfo],
    /// A rest to put where a name could not be used, so the bar still adds up.
    stand_in: RestSyntax,
}

/// Spells out every `let` of the file, in order (contract 0.6, D7 to D9). A plain letter takes
/// the signature of the key scope the `let` is in, or none at the top.
fn define_lets<'a>(source: &str, file: &'a File, diags: &mut Vec<Diagnostic>) -> Names<'a> {
    let mut defs: Vec<LetDef> = Vec::new();
    for l in &file.lets {
        // A part may be declared after the `let`, so the parts are checked here (D7).
        let is_part = file.parts.iter().any(|p| p.name == l.name)
            || (file.parts.is_empty() && l.name == "melody");
        if is_part {
            diags.push(error(
                source,
                "E0118",
                l.name_span,
                format!(
                    "`{}` is already the name of a part, so it cannot name a chord",
                    l.name
                ),
                Some("choose another name, such as `tri`".to_string()),
            ));
            continue;
        }
        let key = l.scope.and_then(|k| file.scopes[k].key);
        // E0316: a name is defined once, and a key scope may not reuse a name of the top.
        if let Some(first) = defs.iter().find(|d| {
            d.name == l.name && (d.scope == l.scope || d.scope.is_none() || l.scope.is_none())
        }) {
            let line = file
                .lets
                .iter()
                .find(|o| o.name == first.name && o.scope == first.scope)
                .map_or(1, |o| {
                    source[..o.name_span.start as usize].matches('\n').count() + 1
                });
            diags.push(error(
                source,
                "E0316",
                l.name_span,
                format!("`{}` is already defined", l.name),
                Some(format!(
                    "choose another name; line {line} defines `{}`",
                    l.name
                )),
            ));
            continue;
        }
        let c = &l.chord;
        let first = &c.notes[0];
        let (chord, octaves): (ChordSyntax, Vec<i8>) = match &c.named {
            Some(named) => {
                if first.octave.is_none() {
                    diags.push(error(
                        source,
                        "E0301",
                        first.span,
                        "the first note of a `let` needs an octave".into(),
                        Some(format!(
                            "write the octave after the letter, such as `{}4`",
                            first.letter.as_str()
                        )),
                    ));
                }
                let (spelled, octaves) =
                    spell_named(source, c, named, first.octave.unwrap_or(4), diags);
                (spelled.into_owned(), octaves)
            }
            None => {
                let mut octaves = Vec::new();
                let mut notes = Vec::new();
                let mut before: Option<i8> = None;
                for n in &c.notes {
                    let octave = match (n.octave, before) {
                        (Some(o), _) => o,
                        (None, Some(b)) => b,
                        (None, None) => {
                            diags.push(error(
                                source,
                                "E0301",
                                n.span,
                                "the first note of a `let` needs an octave".into(),
                                Some(format!(
                                    "write the octave after the letter, such as `{}4`",
                                    n.letter.as_str()
                                )),
                            ));
                            4
                        }
                    };
                    before = Some(octave);
                    octaves.push(octave);
                    let alter = n
                        .accidental
                        .unwrap_or_else(|| key.map_or(0, |k| k.alter_for(n.letter)));
                    notes.push(NoteSyntax {
                        letter: n.letter,
                        accidental: Some(alter),
                        octave: Some(octave),
                        length: None,
                        tie: None,
                        ornament: None,
                        marks: Vec::new(),
                        finger: None,
                        span: n.span,
                    });
                }
                let mut spelled = c.clone();
                spelled.notes = notes;
                (spelled, octaves)
            }
        };
        // After a use, the running octave is that of the last pitch written (a named chord: its root).
        let last_at = if c.named.is_some() {
            0
        } else {
            c.notes.len() - 1
        };
        let last_octave = if c.named.is_some() {
            first.octave.unwrap_or(4)
        } else {
            octaves[last_at]
        };
        defs.push(LetDef {
            name: l.name.clone(),
            scope: l.scope,
            last: c.notes[last_at].clone(),
            last_octave,
            chord,
            octaves,
        });
    }
    Names {
        defs,
        scopes: &file.scopes,
        stand_in: RestSyntax {
            hidden: false,
            length: None,
            marks: Vec::new(),
            span: Span { start: 0, end: 0 },
        },
    }
}

/// A named chord written out as pitches (contract 0.6, D1 to D6), each with its octave. The
/// notes carry their accidental always, so neither the key nor an earlier sign in the bar can
/// change them: a chord name is absolute. A bass that is not in the chord is E0115, and the
/// chord then keeps only its root so nothing else is reported.
fn named_root(named: &crate::syntax::NamedSyntax) -> (Letter, i8) {
    named.root
}

fn spell_named<'a>(
    source: &str,
    c: &'a ChordSyntax,
    named: &crate::syntax::NamedSyntax,
    root_octave: i8,
    diags: &mut Vec<Diagnostic>,
) -> (std::borrow::Cow<'a, ChordSyntax>, Vec<i8>) {
    let root = &c.notes[0];
    let pitch = Pitch {
        letter: root.letter,
        alter: root.accidental.unwrap_or(0),
        octave: root_octave,
    };
    let alterations: Vec<String> = named.alterations.iter().map(|w| w.text.clone()).collect();
    let bass = named
        .bass
        .as_ref()
        .map(|b| (b.letter, b.accidental.unwrap_or(0)));
    // An unknown quality was reported by the syntax pass; the chord is then just its root.
    if !crate::chordname::is_quality(&named.quality.text) {
        return (std::borrow::Cow::Borrowed(c), vec![root_octave]);
    }
    match crate::chordname::expand(pitch, &named.quality.text, &alterations, bass) {
        // E0505: only a bass goes below the octave that was written (0.7, D11).
        Ok(pitches) if pitches.iter().any(|p| p.octave < 0) => {
            let name = bass.map_or(String::new(), |(letter, alter)| {
                crate::chordname::pitch_class(Pitch {
                    letter,
                    alter,
                    octave: 0,
                })
            });
            diags.push(error(
                source,
                "E0505",
                c.span,
                format!("`bass {name}` puts {name} below C0, the lowest pitch"),
                None,
            ));
            (std::borrow::Cow::Borrowed(c), vec![root_octave])
        }
        Ok(pitches) => {
            let octaves = pitches.iter().map(|p| p.octave).collect();
            let notes = pitches
                .iter()
                .map(|p| NoteSyntax {
                    letter: p.letter,
                    accidental: Some(p.alter),
                    octave: Some(p.octave),
                    length: None,
                    tie: None,
                    ornament: None,
                    marks: Vec::new(),
                    finger: None,
                    span: root.span,
                })
                .collect();
            let label = crate::syntax::Label {
                root: named_root(named),
                quality: named.quality.text.clone(),
                text: format!("{}{}", named.quality.text, alterations.concat()),
                alterations,
                bass,
            };
            let spelled = ChordSyntax {
                notes,
                named: None,
                sym: c.sym,
                label: Some(label),
                length: c.length,
                tie: c.tie,
                ornament: c.ornament,
                marks: c.marks.clone(),
                open: c.open,
                close: c.close,
                span: c.span,
            };
            (std::borrow::Cow::Owned(spelled), octaves)
        }
        Err(e) => {
            let (at, message, help) = match e {
                crate::chordname::NameError::BassNotInChord(names) => {
                    let (last, first) = names.split_last().expect("a chord has notes");
                    let list = if first.is_empty() {
                        last.clone()
                    } else {
                        format!("{} or {last}", first.join(", "))
                    };
                    let b = named.bass.as_ref().expect("a bass");
                    (
                        b.span,
                        format!(
                            "`{}` is not a note of this chord",
                            crate::syntax::pitch_text(source, b)
                        ),
                        format!("the bass is one of the chord's notes: {list}"),
                    )
                }
                crate::chordname::NameError::TooManyAccidentals(name) => (
                    c.span,
                    format!("this chord needs `{name}`, which has more than two sharps or flats"),
                    "write the notes out, or choose another root".to_string(),
                ),
            };
            diags.push(error(source, "E0115", at, message, Some(help)));
            (std::borrow::Cow::Borrowed(c), vec![root_octave])
        }
    }
}

/// A note or chord pitch that a `~` has just tied, while the next event is awaited.
#[derive(Clone)]
struct Tied {
    /// Its event's index in the staff's events.
    event: usize,
    pitch: Pitch,
    /// How it is spelled in a message: `F#4`, or `F=4` for a natural the key would alter.
    name: String,
    /// The `~`.
    tie: Span,
    /// What the tie follows, as written, without the `~`: a note, a pitch of a chord, or a chord.
    text: String,
    /// True for a single note; false for a pitch of a chord.
    from_note: bool,
}

/// The last note or chord of a tie that the event with this id starts or goes on with. The pieces of a
/// single note are one event already.
fn end_of_tie(events: &[Event], id: u32) -> &Event {
    let mut notes = events.iter().skip_while(|e| e.id != id);
    let mut notes = notes.by_ref().filter(|e| e.kind.as_grace().is_none());
    let mut end = notes
        .next()
        .expect("the slur ends on an event of its voice");
    for next in notes {
        let tied = match &end.kind {
            EventKind::Note { tie_next, .. } => *tie_next,
            EventKind::Chord { notes, .. } => notes.iter().all(|n| n.tie_next),
            _ => false,
        };
        if !tied {
            break;
        }
        end = next;
    }
    end
}

/// E0313: the ties of a note or chord have nothing to join. A tie on a whole chord is one
/// mistake, so it gives one message.
fn no_note_to_join(source: &str, ties: Vec<Tied>, place: Option<&str>) -> Vec<Diagnostic> {
    let place = place.unwrap_or_default();
    let mut seen: Vec<Span> = Vec::new();
    let mut out = Vec::new();
    for t in ties {
        if seen.contains(&t.tie) {
            continue;
        }
        seen.push(t.tie);
        out.push(error(
            source,
            "E0313",
            t.tie,
            format!("the tie after `{}` has no note to join{place}", t.text),
            Some(if t.from_note {
                "remove the `~`, or write the note it joins".into()
            } else {
                "remove the `~`, or write the chord it joins".into()
            }),
        ));
    }
    out
}

/// A single note tied to a chord that has its pitch: the note's last piece is tied on.
fn set_note_ties(pending: &[Tied], next: &[(Pitch, String)], events: &mut [Event]) {
    for t in pending.iter().filter(|t| t.from_note) {
        if next.iter().any(|(p, _)| *p == t.pitch)
            && let EventKind::Note { tie_next, .. } = &mut events[t.event].kind
        {
            *tie_next = true;
        }
    }
}

/// E0503: every tied pitch must be in the next event. `next` is that event's pitches, as pitch
/// and spelled name; `chord` is true when it is a chord. `from` is the named block before, when the tie
/// comes from there.
fn match_ties(
    source: &str,
    pending: &[Tied],
    next: &[(Pitch, String)],
    chord: bool,
    (at, from): (Span, Option<&str>),
) -> Vec<Diagnostic> {
    let from = from.map_or(String::new(), |name| format!(" at the end of `{name}`"));
    let mut out = Vec::new();
    for t in pending {
        if next.iter().any(|(p, _)| *p == t.pitch) {
            continue;
        }
        let (message, help) = if !chord && pending.len() == 1 {
            // A single tied pitch and a single note: say how the note differs.
            let (pitch, name) = (&next[0].0, &next[0].1);
            if t.pitch.midi() == pitch.midi() {
                // Two spellings of one sound (`C#` and `Db`) are told to spell the second
                // note as the first.
                let spelled = t.name.trim_end_matches(|c: char| c.is_ascii_digit());
                (
                    format!(
                        "`{name}` is spelled differently from the `{}` it is tied to{from}",
                        t.name
                    ),
                    format!("write it as `{spelled}`, the way the tied note is spelled"),
                )
            } else {
                (
                    format!(
                        "`{name}` is not the same pitch as the `{}` it is tied to{from}",
                        t.name
                    ),
                    "tie notes of one pitch, or remove the `~` to play two notes".to_string(),
                )
            }
        } else {
            let what = if chord { "chord" } else { "note" };
            (
                format!(
                    "`{}` is tied{from}, but the next {what} has no `{}`",
                    t.name, t.name
                ),
                format!("tie only notes the next {what} repeats, or remove the `~`"),
            )
        };
        out.push(error(source, "E0503", at, message, Some(help)));
    }
    out
}

/// E0504 inside a chord name: `pitch` clashes with a note in `seen`, and both come from the name.
fn name_clash(label: &crate::syntax::Label, pitch: Pitch, seen: &[(Pitch, String)]) -> String {
    let show = |p: Pitch| {
        let class = crate::chordname::pitch_class(p);
        let word = crate::chordname::giver(label.root, &label.quality, &label.alterations, p);
        format!("{class}{} (`{word}`)", p.octave)
    };
    let same_line = |p: Pitch| p.letter == pitch.letter && p.octave == pitch.octave;
    let other = seen
        .iter()
        .map(|(p, _)| *p)
        .find(|p| same_line(*p) || p.midi() == pitch.midi())
        .unwrap_or(pitch);
    let why = if same_line(other) {
        "are on the same line or space"
    } else {
        "sound the same"
    };
    format!(
        "the name gives both {} and {}, which {why}",
        show(pitch),
        show(other)
    )
}

/// E0504: why `pitch` cannot join a chord that already has `other`, as message and help.
fn chord_clash(
    pitch: Pitch,
    name: &str,
    other: Pitch,
    other_name: &str,
) -> Option<(String, String)> {
    if pitch.letter == other.letter && pitch.octave == other.octave {
        Some(if pitch.alter == other.alter {
            (
                format!("`{name}` is written twice in one chord"),
                "write it once".to_string(),
            )
        } else {
            (
                format!(
                    "`{name}` is on the same line or space as the `{other_name}` in this chord"
                ),
                "a chord holds one note on each line or space; remove one".to_string(),
            )
        })
    } else if pitch.midi() == other.midi() {
        Some((
            format!("`{name}` sounds the same as the `{other_name}` in this chord"),
            "write the note once".to_string(),
        ))
    } else {
        None
    }
}

/// A pitch as a message spells it: `C4`, `F#4`, and `F=4` when the natural needs its sign.
fn spell(pitch: Pitch, written_natural: bool, key_alter: i8) -> String {
    let sign = match pitch.alter {
        2 => "##",
        1 => "#",
        -1 => "b",
        -2 => "bb",
        _ if written_natural || key_alter != 0 => "=",
        _ => "",
    };
    format!("{}{sign}{}", pitch.letter.as_str(), pitch.octave)
}

/// R6: a bar's written lengths add up exactly to its time signature. A short bar
/// is reported at its first note (E0401), a long one at the first note that goes
/// past the barline (E0402).
fn bar_check(
    source: &str,
    staff: &str,
    bar: &str,
    time: TimeSig,
    held: Time,
    items: &[Item<'_>],
) -> Option<Diagnostic> {
    let full = time.bar_length();
    let meter = format!("{}/{}", time.beats, time.unit);
    // The part of a split note held over from the bar before counts first (T12).
    let mut total = held;
    let mut first_over = None;
    for item in items {
        total += item.length().map_or(Time::from_integer(0), Duration::value);
        if total > full && first_over.is_none() {
            first_over = Some(item.span());
        }
    }
    let (lasts, bar) = (bar_time(total), bar_of(bar, staff));
    if total < full {
        Some(error(
            source,
            "E0401",
            items[0].span(),
            format!(
                "{bar} lasts {lasts}; {meter} needs {} more",
                bar_time(full - total)
            ),
            Some(silence(full - total)),
        ))
    } else {
        first_over.map(|span| {
            error(
                source,
                "E0402",
                span,
                format!(
                    "{bar} lasts {lasts}; {meter} is {} shorter",
                    bar_time(total - full)
                ),
                Some(format!(
                    "shorten the bar by {}, or end it earlier with `|`",
                    amount_in_words(total - full)
                )),
            )
        })
    }
}

/// "bar 2 of melody", or for "bar 2 of `chorus`" "bar 2 of melody in `chorus`".
pub(crate) fn bar_of(bar: &str, staff: &str) -> String {
    match bar.split_once(" of ") {
        Some((bar, block)) => format!("{bar} of {staff} in {block}"),
        None => format!("{bar} of {staff}"),
    }
}

/// The help for a bar that is too short.
pub(crate) fn silence(missing: Time) -> String {
    match rests_for(missing) {
        Some(rests) => format!(
            "add {} of silence, such as {rests}",
            amount_in_words(missing)
        ),
        None => format!("add {} of silence", bar_time(missing)),
    }
}

/// E0401 for a line that has less in a short bar than another one: `of` is the bar, and the staff of that line.
fn shorter(
    source: &str,
    staff: &str,
    (bar, other): (String, &str),
    length: Time,
    items: &[Item<'_>],
) -> Option<Diagnostic> {
    let lasts = items.iter().filter_map(Item::length);
    let missing = length - lasts.map(Duration::value).sum::<Time>();
    if missing <= Time::from_integer(0) {
        return None;
    }
    Some(error(
        source,
        "E0401",
        items[0].span(),
        format!(
            "{bar} is {} shorter in {staff} than in {other}",
            amount_in_words(missing)
        ),
        Some(silence(missing)),
    ))
}

/// The groups of one `triplet { }` or `tuplet 5:4 { }` (contract 0.12, D1): the bar and the items of
/// each. Notes of one written length make as many groups as they fill, over barlines too, and with
/// other lengths the braces are one group. Grace notes do not count. An error when a group is not
/// filled at the `}` (E0405) or at a barline (E0222).
fn tuplet_groups(
    source: &str,
    line: &StaffLine,
    t: &TupletSyntax,
    ratio: TupletRatio,
    full: &[Vec<Item<'_>>],
) -> Result<Vec<(usize, Range<usize>)>, Diagnostic> {
    let notes = i64::from(ratio.notes);
    // The items of each bar that is inside, with their lengths.
    let bars: Vec<(usize, Vec<(usize, Duration)>)> = (t.from.0..=t.to.0)
        .map(|b| {
            // Without a bar after it, a `|` before the `}` ends the line's last bar.
            let bar = full.get(b).map_or(&[][..], Vec::as_slice);
            let inside = bar
                .iter()
                .enumerate()
                .filter(|(j, _)| t.from <= (b, *j) && (b, *j) < t.to);
            (
                b,
                inside.filter_map(|(j, i)| Some((j, i.length()?))).collect(),
            )
        })
        .collect();
    let lengths = || bars.iter().flat_map(|(_, items)| items).map(|(_, l)| *l);
    // The length that the group has `notes` of, or a multiple: the shortest one, without its dots.
    let Some(base) = lengths().map(|l| l.base).max() else {
        let message = format!("`{} {{ }}` has no notes in it", t.word);
        return Err(error(source, "E0222", t.close, message, None));
    };
    let whole = Duration::new(base, 0).value() * notes;
    let is_full = |total: Time| (total / whole).is_integer();
    let first = lengths().next();
    let even = lengths().all(|l| Some(l) == first);
    // Three dotted eighths are a triplet, and so are two in the time of a quarter.
    let of_notes = lengths().count() % ratio.notes as usize == 0;
    let mut out = Vec::new();
    for (b, items) in &bars {
        let mut total = Time::from_integer(0);
        let mut start = None;
        for (n, (j, length)) in items.iter().enumerate() {
            let first = *start.get_or_insert(*j);
            total += length.value();
            let done = if even && of_notes {
                total == length.value() * notes
            } else {
                is_full(total) && (even || n + 1 == items.len())
            };
            if done {
                out.push((*b, first..j + 1));
                (total, start) = (Time::from_integer(0), None);
            }
        }
        // More than one bar of notes with different lengths has no one group.
        let crosses = !even && bars.iter().filter(|(_, items)| !items.is_empty()).count() > 1;
        if *b < t.to.0 && (start.is_some() || crosses) {
            let message = format!("a {} stays inside one bar", t.word);
            let help = "close it with `}` before the `|`".to_string();
            return Err(error(source, "E0222", line.pipes[*b], message, Some(help)));
        }
        if start.is_none() {
            continue;
        }
        let total: Time = items.iter().map(|(_, length)| length.value()).sum();
        let groups = (total / whole).floor();
        let over = total - whole * groups;
        let missing = whole - over;
        let should = |groups: Time| {
            let notes = groups * notes;
            format!("it should last as long as {notes} `/{base}` notes")
        };
        let too_long = groups > Time::from_integer(0) && over < missing;
        let (what, help) = if too_long {
            let over = amount_in_words(over);
            (format!("is {over} too long"), should(groups))
        } else {
            let help = match rests_for(missing) {
                Some(rests) => format!("add a note, or a rest such as {rests}"),
                None => should(groups + 1),
            };
            (format!("needs {} more", amount_in_words(missing)), help)
        };
        let message = format!("this {} {what}", t.word);
        return Err(error(source, "E0405", t.close, message, Some(help)));
    }
    Ok(out)
}

/// How a note is cut at the barline (T12).
struct Split {
    /// The pieces that fit in this bar, longest first.
    inside: Vec<Duration>,
    /// The pieces that go into the next bar.
    outside: Vec<Duration>,
    /// The length of the part in the next bar.
    over: Time,
}

/// The length of an appoggiatura (contract 0.7, D2 and D6), which is both printed and played: the
/// one written for it, shorter than its `main` note (E0214); or else half of `first`, the main
/// note's first written piece, or two thirds when that has one dot. E0322 when that is shorter
/// than a 64th, the shortest length there is.
fn long_grace(
    source: &str,
    g: &GraceSyntax,
    main: Duration,
    first: Duration,
) -> Result<Duration, Diagnostic> {
    let note = &g.notes[0];
    if let Some((base, dots)) = note.length {
        let length = Duration {
            tuplet: main.tuplet,
            ..Duration::new(base, dots)
        };
        if length.value() < main.value() {
            return Ok(length);
        }
        let text = &source[note.span.start as usize..note.span.end as usize];
        let slash = text.find('/').unwrap_or(0) as u32;
        return Err(error(
            source,
            "E0214",
            Span {
                start: note.span.start + slash,
                ..note.span
            },
            "a long grace must be shorter than the note it leans on".into(),
            None,
        ));
    }
    match first {
        // Two thirds of a dotted note is the note without its dot.
        Duration { dots: 1, .. } => Ok(Duration { dots: 0, ..first }),
        Duration { base, .. } if base < 64 => Ok(Duration {
            base: base * 2,
            ..first
        }),
        _ => Err(error(
            source,
            "E0322",
            g.span,
            "a 64th note is too short to lean on".into(),
            None,
        )),
    }
}

/// T12: when the bar's last note starts inside the bar and runs past its end, but not past the
/// whole of the next bar, and both parts can be written, how to cut it. `None` for anything else
/// (the bar is then checked as it always was).
fn split_last_note(
    time: TimeSig,
    held: Time,
    items: &[Item<'_>],
    next: Option<&[Item<'_>]>,
) -> Option<Split> {
    let full = time.bar_length();
    let Some(Item::Note(_, _, last)) = items.last().filter(|i| !i.in_tuplet()) else {
        return None;
    };
    // The next bar must exist and be written out in notes and rests, not empty or an `R`.
    let next = next?;
    if next.is_empty() || next.iter().any(|i| matches!(i, Item::BarRest(..))) {
        return None;
    }
    let last = last.value();
    let before = items[..items.len() - 1].iter().fold(held, |t, i| {
        t + i.length().map_or(Time::from_integer(0), Duration::value)
    });
    let total = before + last;
    let over = total - full;
    if before >= full || over <= Time::from_integer(0) || over > full {
        return None;
    }
    Some(Split {
        inside: pieces(full - before)?,
        outside: pieces(over)?,
        over,
    })
}

/// H0401: a note was cut at the barline. Says how to write the tie by hand.
fn split_hint(
    source: &str,
    n: &NoteSyntax,
    text: &str,
    [bar, next]: [String; 2],
    split: &Split,
) -> Diagnostic {
    let (span, tied_on) = (n.span, n.tie.is_some());
    let name = crate::syntax::pitch_text(source, n);
    // Staccato and portato go on the last note of the tie, every other mark on the first (0.9, D3).
    let written = |at: Span| &source[at.start as usize..at.end as usize];
    let (ends, starts): (Vec<&MarkSyntax>, _) = n.marks.iter().partition(|(m, _)| m.at_end());
    let mut first: Vec<Span> = starts.iter().map(|(_, at)| *at).collect();
    first.extend(n.ornament.map(|(_, at)| at));
    first.extend(n.finger.map(|(_, at)| at));
    first.sort_by_key(|at| at.start);
    let first: String = first.into_iter().map(written).collect();
    let end: String = ends.iter().map(|(_, at)| written(*at)).collect();
    let write = |ds: &[Duration], first: &str, end: &str, last_tied: bool| -> String {
        let n = ds.len();
        ds.iter()
            .enumerate()
            .map(|(i, d)| {
                let tie = if i + 1 < n || last_tied { "~" } else { "" };
                let first = if i == 0 { first } else { "" };
                let end = if i + 1 == n { end } else { "" };
                let dots = ".".repeat(usize::from(d.dots));
                format!("{name}/{}{dots}{first}{end}{tie}", d.base)
            })
            .collect::<Vec<_>>()
            .join(" ")
    };
    diagnostic(
        source,
        Severity::Hint,
        "H0401",
        span,
        format!("`{text}` runs past the end of {bar}, so it is split and tied into {next}"),
        Some(format!(
            "write the tie yourself, such as `{} | {}`",
            write(&split.inside, &first, "", true),
            write(&split.outside, "", &end, tied_on)
        )),
    )
}

/// The fewest written lengths that add up to `amount` exactly, longest first: 3/8 is a dotted
/// quarter. `None` when no combination of up to six notes does (a 64th with two dots is the
/// shortest, so some tiny amounts cannot be written).
fn pieces(amount: Time) -> Option<Vec<Duration>> {
    const UNIT: i64 = 256; // 1/256 of a whole note, the shortest written length's step
    let units = (amount * UNIT).to_integer();
    if amount * UNIT != Time::from_integer(units) || !(1..=16 * UNIT).contains(&units) {
        return None;
    }
    let mut all = Vec::new();
    for base in [1u8, 2, 4, 8, 16, 32, 64] {
        for dots in 0u8..=2 {
            let d = Duration::new(base, dots);
            all.push((d, (d.value() * UNIT).to_integer()));
        }
    }
    all.sort_by_key(|&(_, u)| std::cmp::Reverse(u));
    // fewest[u] is the least number of notes that make u units; choice[u] the longest first one.
    let size = units as usize;
    let mut fewest = vec![usize::MAX; size + 1];
    let mut choice = vec![0usize; size + 1];
    fewest[0] = 0;
    for u in 1..=size {
        for (k, &(_, len)) in all.iter().enumerate() {
            let len = len as usize;
            if len <= u && fewest[u - len] != usize::MAX && fewest[u - len] + 1 < fewest[u] {
                fewest[u] = fewest[u - len] + 1;
                choice[u] = k;
            }
        }
    }
    if fewest[size] > 6 {
        return None;
    }
    let mut out = Vec::new();
    let mut u = size;
    while u > 0 {
        let (d, len) = all[choice[u]];
        out.push(d);
        u -= len as usize;
    }
    Some(out)
}

/// "a quarter note", "a dotted eighth note", or the fraction when one note does not fit.
pub(crate) fn amount_in_words(amount: Time) -> String {
    match pieces(amount).as_deref() {
        Some([d]) => {
            let name = match d.base {
                1 => "whole",
                2 => "half",
                4 => "quarter",
                8 => "eighth",
                16 => "16th",
                32 => "32nd",
                _ => "64th",
            };
            let dotted = match d.dots {
                0 => "",
                1 => "dotted ",
                _ => "double-dotted ",
            };
            let article = if dotted.is_empty() && d.base == 8 {
                "an"
            } else {
                "a"
            };
            format!("{article} {dotted}{name} note")
        }
        _ => bar_time(amount),
    }
}

/// Rests that fill `amount` exactly, written the way the person would: `r/4`, or `r/2 r/8`.
fn rests_for(amount: Time) -> Option<String> {
    let list: Vec<String> = pieces(amount)?
        .iter()
        .map(|d| format!("r/{}{}", d.base, ".".repeat(usize::from(d.dots))))
        .collect();
    Some(format!("`{}`", list.join(" ")))
}

/// A length in a bar message: "5/4", or "3 whole notes" when it is a whole number,
/// so it can't be read as beats (Q10).
pub(crate) fn bar_time(t: Time) -> String {
    if *t.denom() == 1 {
        let n = *t.numer();
        format!("{n} whole {}", if n == 1 { "note" } else { "notes" })
    } else {
        fmt_time(t)
    }
}

/// Steps on the staff: C0 is 0, D0 is 1, C1 is 7.
fn staff_step(n: &NoteSyntax, octave: i8) -> i32 {
    octave as i32 * 7
        + match n.letter {
            Letter::C => 0,
            Letter::D => 1,
            Letter::E => 2,
            Letter::F => 3,
            Letter::G => 4,
            Letter::A => 5,
            Letter::B => 6,
        }
}

fn pitch_name(n: &NoteSyntax, octave: i8) -> String {
    let sign = match n.accidental {
        Some(2) => "##",
        Some(1) => "#",
        Some(-1) => "b",
        Some(-2) => "bb",
        _ => "",
    };
    format!("{}{sign}{octave}", n.letter.as_str())
}

/// H0101: `!turn [Db B=]`. With a space the brackets are a chord, and nothing in it says that it is one.
fn signs_hint(source: &str, c: &ChordSyntax) -> Option<Diagnostic> {
    let before = &source[..c.open.start as usize];
    let word = before.trim_end_matches([' ', '\t']);
    let sign = ["!turn", "!tr", "!prall", "!mordent"]
        .into_iter()
        .find(|sign| word.ends_with(sign) && word.len() < before.len())?;
    let bare = |n: &NoteSyntax| {
        n.accidental.is_some() && n.octave.is_none() && n.tie.is_none() && n.finger.is_none()
    };
    let plain = c.named.is_none()
        && c.length.is_none()
        && c.tie.is_none()
        && c.ornament.is_none()
        && c.marks.is_empty()
        && c.sym.is_none();
    let takes = if sign == "!turn" { 2 } else { 1 };
    if !plain || c.notes.len() != takes || !c.notes.iter().all(bare) {
        return None;
    }
    let brackets = &source[c.open.start as usize..c.close.end as usize];
    Some(diagnostic(
        source,
        Severity::Hint,
        "H0101",
        c.open,
        format!("this is a chord, not the signs of the `{sign}`"),
        Some(format!(
            "for the signs, take out the space: `{sign}{brackets}`"
        )),
    ))
}

/// H0301 when a carried octave makes a leap larger than a fifth (open question 3).
fn leap_hint(
    source: &str,
    before: &NoteSyntax,
    before_octave: i8,
    n: &NoteSyntax,
    octave: i8,
) -> Option<Diagnostic> {
    const NAMES: [&str; 8] = [
        "unison", "step", "third", "fourth", "fifth", "sixth", "seventh", "octave",
    ];
    let leap = staff_step(n, octave) - staff_step(before, before_octave);
    if leap.abs() < 5 {
        return None;
    }
    // The other octave gives the smaller interval, the other way.
    let other = octave - leap.signum() as i8;
    let other_leap = staff_step(n, other) - staff_step(before, before_octave);
    let direction = |l: i32| if l < 0 { "below" } else { "above" };
    let way = |l: i32| if l < 0 { "down" } else { "up" };
    Some(diagnostic(
        source,
        Severity::Hint,
        "H0301",
        n.span,
        format!(
            "the carried octave makes {}, a {} {} {}",
            pitch_name(n, octave),
            NAMES[leap.unsigned_abs() as usize],
            direction(leap),
            pitch_name(before, before_octave)
        ),
        // No help when the other octave can't be written (octaves are 0 to 9).
        (0..=9).contains(&other).then(|| {
            format!(
                "write {} for the {} {}",
                pitch_name(n, other),
                NAMES[other_leap.unsigned_abs() as usize],
                way(other_leap)
            )
        }),
    ))
}

/// The name a chord prints, if it was written with one (contract 0.6, D10 and D11): `!sym` and
/// `!nosym` decide for this chord, and `chord-symbols on` for the rest.
fn chord_name(c: &ChordSyntax, default: Option<bool>) -> Option<zy_ir::ChordName> {
    let label = c.label.as_ref()?;
    let pc = |(letter, alter): (Letter, i8)| zy_ir::PitchClass { letter, alter };
    Some(zy_ir::ChordName {
        root: pc(label.root),
        quality: label.quality.clone(),
        text: label.text.clone(),
        bass: label.bass.map(pc),
        print: c.sym.map_or(default.unwrap_or(false), |(show, _)| show),
    })
}
