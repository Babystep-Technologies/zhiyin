//! A `form` means exactly its blocks typed out in that order (contract 0.14, D3): the same score, the same sound
//! and the same performance.

use std::path::Path;

/// The fixtures whose twin has the same bars: where a section is repeated, the score has signs and the twin has not.
#[test]
fn a_form_prints_as_its_twin() {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures");
    for id in [
        "096a-a-form",
        "096b-no-form",
        "096c-two-keys",
        "096d-dynamics-go-on",
        "096f-a-tie-between-blocks",
        "096h-a-slur-to-the-tied-note",
        "096i-after-an-upbeat",
        "096j-the-pedal-comes-up",
        "096l-a-free-block",
        "096n-tied-chords",
    ] {
        let read = |name: &str| std::fs::read_to_string(fixtures.join(id).join(name)).expect(id);
        same(&read("input.zy"), &read("written-out.zy"));
    }
}

fn same(form: &str, typed: &str) {
    let [a, b] = [form, typed].map(zhiyin::compile);
    let both = || format!("{form}\n--- typed out ---\n{typed}");
    assert!(a.musicxml.is_some(), "{}\n{:?}", both(), a.diagnostics);
    assert!(b.musicxml.is_some(), "{}\n{:?}", both(), b.diagnostics);
    assert!(a.musicxml == b.musicxml, "another score:\n{}", both());
    assert!(a.midi == b.midi, "another sound:\n{}", both());
    assert!(
        a.performance == b.performance,
        "another performance:\n{}",
        both()
    );
}

/// The same numbers each time.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) as usize % sides
    }

    fn pick<'a>(&mut self, of: &[&'a str]) -> &'a str {
        of[self.roll(of.len())]
    }

    fn bar(&mut self, octave: usize) -> String {
        let n = |d: &mut Dice| format!("{}{octave}", d.pick(&["C", "D", "E", "F", "G", "A", "B"]));
        let (a, b, c, d) = (n(self), n(self), n(self), n(self));
        match self.roll(12) {
            0 => "R".into(),
            1 => format!("({a}/4 {b} {c} {d})"),
            2 => format!("{a}/4' {b}- {c}#{octave}/2").replace(&format!("{octave}#"), "#"),
            3 => format!("triplet {{ {a}/8 {b} {c} }} {d}/4 {a}/2"),
            4 => {
                let chord = self.pick(&["C E G", "D F# A", "E G B", "F Ab C"]);
                format!("[{}]/1", chord.replacen(' ', &format!("{octave} "), 1))
            }
            5 => format!("cresc {{ {a}/4 {b} {c} {d} }}"),
            6 => format!("f {a}/2 pp {b}"),
            7 => format!("tempo 90 {a}/2 rit {{ {b} }}"),
            8 => format!("{a}/2!tr \"dolce\" {b}/2"),
            9 => format!("clef bass {a}/2 clef treble {b}"),
            10 => format!("{a}/2. r/4"),
            _ => format!("mf {a}/8 {b} {c} {d} {a}/2!accent"),
        }
    }

    fn line(&mut self, octave: usize, bars: usize) -> String {
        let mut out: Vec<String> = Vec::new();
        while out.len() < bars {
            if out.len() + 1 < bars && self.roll(5) == 0 {
                let note = self.pick(&["C", "E", "G"]);
                out.push(format!("{note}{octave}/1~"));
                out.push(format!("{note}{octave}/2 r"));
            } else {
                out.push(self.bar(octave));
            }
        }
        out.join(" | ")
    }

    /// One to four blocks for a piano, each with its key and its text as it is in a form, and behind `@` typed out.
    fn blocks(&mut self) -> Vec<(&'static str, String)> {
        let keys = ["C major", "G major", "Eb major", "A minor"];
        (0..1 + self.roll(4))
            .map(|_| {
                let bars = 1 + self.roll(3);
                let (rh, lh) = (self.line(5, bars), self.line(3, bars));
                // One hand writes the tempo, and what the left hand has of it is left out.
                let lh = lh
                    .replace("tempo 90 ", "")
                    .replace("rit { ", "")
                    .replace(" }", "");
                let lh = match lh.contains('{') {
                    true => vec!["R"; bars].join(" | "),
                    false => lh,
                };
                let lh = lh.replace("clef bass ", "").replace("clef treble ", "");
                let down = if self.roll(3) == 0 { "ped " } else { "" };
                let text = |up: &str| format!("    pno.rh: {rh}\n    pno.lh: {down}{lh}{up}\n");
                let typed = text(if down.is_empty() { "" } else { " *" });
                // Half of the time the pedal comes up by itself.
                let text = if self.roll(2) == 0 {
                    text("")
                } else {
                    typed.clone()
                };
                (self.pick(&keys), format!("{text}@{typed}"))
            })
            .collect()
    }
}

#[test]
fn random_pieces_sound_as_typed_out() {
    let mut dice = Dice(14);
    for _ in 0..400 {
        let blocks = dice.blocks();
        let names = ["verse", "chorus", "b", "last-time"];
        let header = "part pno piano\n";
        let scope = |key: &str, name: &str, lines: &str| {
            format!("key {key} {{\n  block {name}{{\n{lines}  }}\n}}\n")
        };
        let order: Vec<usize> = (0..1 + dice.roll(6))
            .map(|_| dice.roll(blocks.len()))
            .collect();
        let mut form = header.to_string();
        for ((key, lines), name) in blocks.iter().zip(names) {
            let text = lines.split('@').next().unwrap();
            form += &scope(key, &format!("{name} "), text);
        }
        let called: Vec<&str> = order.iter().map(|&n| names[n]).collect();
        form += &format!("form {}\n", called.join(" "));
        let mut typed = header.to_string();
        for (nth, (key, lines)) in order.iter().map(|&n| &blocks[n]).enumerate() {
            // At the end of the piece nothing comes behind it, so a pedal there needs no `*`.
            let is_last = nth + 1 == order.len();
            let mut texts = lines.split('@');
            let text = if is_last { texts.next() } else { texts.nth(1) };
            typed += &scope(key, "", text.unwrap());
        }
        same(&form, &typed);
    }
}

/// Ties between the blocks, also through a whole one, and slurs to where they end: typed out, the `)` stands
/// there.
#[test]
fn random_ties_between_blocks() {
    let mut dice = Dice(125);
    for _ in 0..400 {
        let tied = dice.pick(&["C5", "F#5", "[C5 E5]", "[D5 Bb5]"]);
        let low = dice.pick(&["R", "C3/1", "ped C3/2 * G3"]);
        // Each block begins with the tied note; all but the last one end with it.
        let whole = |d: &mut Dice| d.roll(3) == 0;
        let blocks: Vec<Option<(String, bool)>> = (0..1 + dice.roll(3))
            .map(|_| {
                let middle = format!("{} G4/4", dice.pick(&["r/4", "A4/4", "mf A4/4"]));
                (!whole(&mut dice)).then(|| (middle, dice.roll(2) == 0))
            })
            .collect();
        let order: Vec<usize> = (0..1 + dice.roll(5))
            .map(|_| dice.roll(blocks.len()))
            .collect();
        let hands = |rh: &str| format!("  pno.rh: {rh}\n  pno.lh: {low}\n");
        let two = |rh: &str| format!("  pno.rh: {rh}\n  pno.lh: {low} | {low}\n");
        let names = ["a", "b", "c"];
        let mut form = "part pno piano\n".to_string();
        for (block, name) in blocks.iter().zip(names) {
            let lines = match block {
                None => hands(&format!("{tied}/1~")),
                Some((middle, slur)) => {
                    let (open, close) = if *slur { ("(", ")") } else { ("", "") };
                    two(&format!("{tied}/2 {middle} | {open}G4/2 {tied}~{close}"))
                }
            };
            form += &format!("block {name} {{\n{lines}}}\n");
        }
        form += &format!("block last {{\n{}}}\n", hands(&format!("{tied}/2 D5")));
        let called: Vec<&str> = order.iter().map(|&n| names[n]).collect();
        form += &format!("form {} last\n", called.join(" "));

        let mut typed = "part pno piano\n".to_string();
        let mut open = false;
        for block in order.iter().map(|&n| &blocks[n]) {
            let close = if open && block.is_some() { ")" } else { "" };
            let lines = match block {
                None => hands(&format!("{tied}/1~")),
                Some((middle, slur)) => {
                    open = *slur;
                    let slur = if *slur { "(" } else { "" };
                    two(&format!("{tied}/2{close} {middle} | {slur}G4/2 {tied}~"))
                }
            };
            typed += &format!("block {{\n{lines}}}\n");
        }
        let close = if open { ")" } else { "" };
        typed += &format!("block {{\n{}}}\n", hands(&format!("{tied}/2{close} D5")));
        same(&form, &typed);
    }
}

/// A form with `times` and brackets, and the blocks it plays.
fn random_form(dice: &mut Dice, blocks: usize, depth: usize) -> (String, Vec<usize>) {
    let names = ["verse", "chorus", "b", "last-time"];
    let (mut text, mut order) = (Vec::new(), Vec::new());
    for _ in 0..1 + dice.roll(3) {
        let (what, mut played) = if depth > 0 && dice.roll(3) == 0 {
            let (inside, played) = random_form(dice, blocks, depth - 1);
            (format!("({inside})"), played)
        } else {
            let n = dice.roll(blocks);
            (names[n].to_string(), vec![n])
        };
        let times = [1, 1, 2, 3][dice.roll(4)];
        text.push(match times {
            1 => what,
            n => format!("{what} times {n}"),
        });
        played = played.repeat(times);
        order.extend(played);
    }
    (text.join(" "), order)
}

/// `verse times 2` sounds as `verse verse` (contract 0.14, D6), however deep the brackets are.
#[test]
fn random_times_sound_as_typed_out() {
    let mut dice = Dice(126);
    for _ in 0..200 {
        let blocks = dice.blocks();
        let (with_times, order) = random_form(&mut dice, blocks.len(), 1);
        let names = ["verse", "chorus", "b", "last-time"];
        let mut piece = "part pno piano\n".to_string();
        for ((key, lines), name) in blocks.iter().zip(names) {
            // Going back, a section starts as it did the first time (R46), so each says how.
            let text = lines.split('@').next().unwrap();
            let text = text
                .replace("rh: ", "rh: mf tempo 100 ")
                .replace("lh: ", "lh: mf ");
            let text = text
                .replace("lh: mf ped", "lh: ped mf")
                .replace("tempo 100 tempo 90", "tempo 90");
            let text = text
                .replace("mf mf", "mf")
                .replace("mf f ", "f ")
                .replace("100 mf", "100")
                .replace("mf tempo 100 f ", "tempo 100 f ");
            piece += &format!("key {key} {{\n  block {name} {{\n{text}  }}\n}}\n");
        }
        let played: Vec<&str> = order.iter().map(|&n| names[n]).collect();
        let [a, b] = [with_times, played.join(" ")].map(|form| format!("{piece}form {form}\n"));
        let [x, y] = [&a, &b].map(|text| zhiyin::compile(text));
        assert!(x.midi.is_some(), "{a}\n{:?}", x.diagnostics);
        // A tempo that is said again is the same sound.
        let heard = |out: &zhiyin::Output| {
            let dump = zy_midi::dump(out.ir.as_ref().expect("no errors"));
            let mut tempo = String::new();
            let mut lines: Vec<String> = Vec::new();
            for line in dump.lines() {
                let now = line.split(" from ").next().unwrap_or(line);
                if line.starts_with("tempo") && std::mem::replace(&mut tempo, now.into()) == now {
                    continue;
                }
                lines.push(line.into());
            }
            lines
        };
        assert!(
            heard(&x) == heard(&y),
            "another sound:\n{a}\n--- as ---\n{b}"
        );
    }
}
