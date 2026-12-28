//! The small signs at mordents and pralls (contract 0.12, D11). They are in the MusicXML, and Verovio can
//! draw them, but its MusicXML reader (6.4.1) keeps them only for trills and turns. So where a score has
//! one, `zy render` lets Verovio turn the score into MEI, its own format, and adds the sign there.

/// The sign at one mordent as MEI writes it, `accidlower="s"`, or None without one.
type Small = Option<String>;

/// The sign at each mordent and prall of the score, in the order in which the MEI has them: bar by bar, and
/// in a bar part by part. None when no sign is missing.
pub fn missing_signs(musicxml: &str) -> Option<Vec<Small>> {
    let mut bars: Vec<Vec<Small>> = Vec::new();
    let mut bar = 0;
    for line in musicxml.lines().map(str::trim_start) {
        if line.starts_with("<part ") {
            bar = 0;
        } else if line.starts_with("<measure ") {
            bar += 1;
            if bars.len() < bar {
                bars.push(Vec::new());
            }
        } else if line.contains("mordent placement=") && bar > 0 {
            bars[bar - 1].push(small(line));
        }
    }
    let signs = bars.concat();
    signs.iter().any(Option::is_some).then_some(signs)
}

fn small(line: &str) -> Small {
    let mark = line.split("<accidental-mark placement=\"").nth(1)?;
    let (side, rest) = mark.split_once("\">")?;
    let sign = match rest.split('<').next()? {
        "sharp" => "s",
        "flat" => "f",
        "natural" => "n",
        "double-sharp" => "x",
        "flat-flat" => "ff",
        _ => return None,
    };
    let side = if side == "above" { "upper" } else { "lower" };
    Some(format!("accid{side}=\"{sign}\""))
}

/// The MEI with these signs at its mordents; as it was when it has another number of them.
pub fn with_signs(mei: &str, signs: &[Small]) -> String {
    let pieces: Vec<&str> = mei.split("<mordent ").collect();
    if pieces.len() != signs.len() + 1 {
        return mei.to_string();
    }
    let mut out = pieces[0].to_string();
    for (piece, sign) in pieces[1..].iter().zip(signs) {
        out.push_str("<mordent ");
        if let Some(sign) = sign {
            out.push_str(sign);
            out.push(' ');
        }
        out.push_str(piece);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signs_go_bar_by_bar_then_part_by_part() {
        let mordent =
            |mark: &str| format!("<ornaments><mordent placement=\"above\"/>{mark}</ornaments>");
        let sharp = mordent("<accidental-mark placement=\"below\">sharp</accidental-mark>");
        let flat = "<inverted-mordent placement=\"above\"/><accidental-mark placement=\"above\">flat</accidental-mark>";
        let xml = format!(
            "<part id=\"P1\">\n<measure number=\"1\">\n{sharp}\n<measure number=\"2\">\n{}\n<part id=\"P2\">\n<measure number=\"1\">\n{flat}\n",
            mordent("")
        );
        let signs = missing_signs(&xml).unwrap();
        let sharp = Some("accidlower=\"s\"".to_string());
        assert_eq!(signs, [sharp, Some("accidupper=\"f\"".to_string()), None]);
        let mei = "<mordent a/><mordent b/><mordent c/>";
        let with = "<mordent accidlower=\"s\" a/><mordent accidupper=\"f\" b/><mordent c/>";
        assert_eq!(with_signs(mei, &signs), with);
        assert_eq!(with_signs("<mordent a/>", &signs), "<mordent a/>");
        assert_eq!(missing_signs(&mordent("")), None);
    }
}
