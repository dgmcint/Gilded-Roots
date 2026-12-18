//! An mtDNA sequence (the FASTA file a full-sequence test gives, e.g. FamilyTreeDNA's mtFull
//! download) turned into the list of differences from the reference sequence, the way results
//! pages list them: "73G 263G 315.1C 16519C". The reference is the revised Cambridge Reference
//! Sequence (rCRS, NC_012920.1), 16,569 bases, kept in the program so this works offline.

const RCRS: &str = include_str!("../assets/rcrs.txt");

/// The bases of a FASTA file (or bare sequence text): header lines dropped, upper case.
pub fn fasta_bases(text: &str) -> String {
    text.lines()
        .filter(|l| !l.trim_start().starts_with('>') && !l.trim_start().starts_with(';'))
        .flat_map(|l| l.chars())
        .filter(|c| c.is_ascii_alphabetic())
        .map(|c| c.to_ascii_uppercase())
        .collect()
}

/// Whether text looks like a DNA sequence file rather than a list of mutations.
pub fn looks_like_sequence(text: &str) -> bool {
    let b = fasta_bases(text);
    b.len() > 1000 && b.chars().filter(|c| "ACGT".contains(*c)).count() * 10 > b.len() * 9
}

/// The differences between a whole mitochondrial sequence and the reference, in the usual
/// notation, lowest position first. Insertions are "315.1C" (after base 315), deletions "523d",
/// mixed reads keep their letter ("16093Y"). Unread bases (N) are left out. `None` when the
/// sequence is not a whole one (a partial test, or something else).
pub fn differences(sample: &str) -> Option<Vec<String>> {
    let r = RCRS.as_bytes();
    let s = sample.as_bytes();
    if s.len() + 300 < r.len() || s.len() > r.len() + 300 {
        return None;
    }
    let (n, m) = (r.len(), s.len());
    // edit distance in a band round the diagonal: the two hardly ever differ by more than a few
    // bases in length, so this is quick and exact enough
    let band = 40 + n.abs_diff(m);
    let w = 2 * band + 1;
    let big = u32::MAX / 2;
    let mut cost = vec![big; (n + 1) * w];
    let mut from = vec![0u8; (n + 1) * w]; // 1 diagonal, 2 deleted from sample, 3 inserted
    let at = |i: usize, j: usize| -> Option<usize> {
        let k = j as isize - i as isize + band as isize;
        (k >= 0 && (k as usize) < w).then(|| i * w + k as usize)
    };
    let same = |a: u8, b: u8| a == b || a == b'N' || b == b'N';
    for i in 0..=n {
        let lo = i.saturating_sub(band);
        let hi = (i + band).min(m);
        for j in lo..=hi {
            let Some(here) = at(i, j) else { continue };
            if i == 0 && j == 0 {
                cost[here] = 0;
                continue;
            }
            let mut best = (big, 0u8);
            if i > 0 && j > 0 {
                if let Some(p) = at(i - 1, j - 1) {
                    let c = cost[p] + if same(r[i - 1], s[j - 1]) { 0 } else { 2 };
                    if c < best.0 {
                        best = (c, 1);
                    }
                }
            }
            if i > 0 {
                if let Some(p) = at(i - 1, j) {
                    let c = cost[p] + 3;
                    if c < best.0 {
                        best = (c, 2);
                    }
                }
            }
            if j > 0 {
                if let Some(p) = at(i, j - 1) {
                    let c = cost[p] + 3;
                    if c < best.0 {
                        best = (c, 3);
                    }
                }
            }
            cost[here] = best.0;
            from[here] = best.1;
        }
    }
    let end = at(n, m)?;
    // far too many differences: not a human mitochondrial sequence lined up with the reference
    if cost[end] > 600 {
        return None;
    }
    // walk back
    let (mut i, mut j) = (n, m);
    let mut subs: Vec<(usize, u8)> = Vec::new();
    let mut ins: Vec<(usize, u8)> = Vec::new(); // inserted after reference base usize
    let mut dels: Vec<usize> = Vec::new();
    while i > 0 || j > 0 {
        let here = at(i, j)?;
        match from[here] {
            1 => {
                let (a, b) = (r[i - 1], s[j - 1]);
                if a != b && b != b'N' && a != b'N' {
                    subs.push((i, b));
                } else if a == b'N' && b != b'N' && b != b'-' {
                    // (3107 is N in the reference; nothing to report)
                }
                i -= 1;
                j -= 1;
            }
            2 => {
                dels.push(i);
                i -= 1;
            }
            3 => {
                ins.push((i, s[j - 1]));
                j -= 1;
            }
            _ => return None,
        }
    }
    // the convention puts a gap in a run of the same base at the run's far end
    for (p, b) in ins.iter_mut() {
        while *p < n && r[*p] == *b {
            *p += 1;
        }
    }
    for p in dels.iter_mut() {
        while *p < n && r[*p] == r[*p - 1] {
            *p += 1;
        }
    }
    ins.sort();
    dels.sort();
    dels.dedup();
    let mut out: Vec<(usize, usize, String)> = Vec::new();
    for (p, b) in subs {
        out.push((p, 0, format!("{}{}", p, b as char)));
    }
    let mut k = 0;
    while k < ins.len() {
        let p = ins[k].0;
        let mut q = 0;
        while k < ins.len() && ins[k].0 == p {
            q += 1;
            out.push((p, q, format!("{}.{}{}", p, q, ins[k].1 as char)));
            k += 1;
        }
    }
    for p in dels {
        out.push((p, 0, format!("{}d", p)));
    }
    out.sort();
    out.dedup_by(|a, b| a.2 == b.2);
    Some(out.into_iter().map(|x| x.2).collect())
}

/// One difference as a results table shows it.
#[derive(Debug, PartialEq)]
pub struct Row {
    /// "16298", "309.1"
    pub position: String,
    /// the reference base there; empty for an insertion
    pub reference: String,
    /// the base in this sequence; "-" where it is missing
    pub result: String,
}

/// The parts of the sequence results pages show apart.
pub const REGIONS: [&str; 3] = ["HVR1", "HVR2", "Coding region"];

/// A list of mutations ("A73G 309.1C 16298C 523d"...) as rows in three tables, HVR1 (16024 to
/// 16569), HVR2 (1 to 576) and the coding region (the rest), each lowest position first.
pub fn rows(mutations: &str) -> [Vec<Row>; 3] {
    let r = RCRS.as_bytes();
    let mut out: [Vec<(usize, usize, Row)>; 3] = [Vec::new(), Vec::new(), Vec::new()];
    for w in mutations.split(|c: char| c.is_whitespace() || c == ',' || c == ';') {
        let w = w.trim();
        if !is_mutation(w) {
            continue;
        }
        let t = w.trim_start_matches(|c: char| "ACGTacgt".contains(c));
        let digits = t.chars().take_while(|c| c.is_ascii_digit()).count();
        let pos: usize = t[..digits].parse().unwrap_or(0);
        let mut rest = &t[digits..];
        let mut sub = 0usize;
        if let Some(x) = rest.strip_prefix('.') {
            let d = x.chars().take_while(|c| c.is_ascii_digit()).count();
            sub = x[..d].parse().unwrap_or(1);
            rest = &x[d..];
        }
        let result = match rest {
            "d" | "D" | "-" => "-".to_string(),
            x => x.trim_end_matches('!').to_uppercase(),
        };
        let reference = if sub > 0 { String::new() } else { (r[pos - 1] as char).to_string() };
        let region = if pos >= 16024 { 0 } else if pos <= 576 { 1 } else { 2 };
        let position = if sub > 0 { format!("{pos}.{sub}") } else { pos.to_string() };
        out[region].push((pos, sub, Row { position, reference, result }));
    }
    out.map(|mut v| {
        v.sort_by_key(|x| (x.0, x.1));
        v.dedup_by(|a, b| a.2 == b.2);
        v.into_iter().map(|x| x.2).collect()
    })
}

/// Mutations from a file: a sequence (FASTA) is compared with the reference; anything else is
/// read as a list such as a results page gives ("A73G, 263G, 315.1C...").
pub fn from_file_text(text: &str) -> Result<String, String> {
    if looks_like_sequence(text) {
        return differences(&fasta_bases(text)).map(|v| v.join(" ")).ok_or_else(|| crate::i18n::tr("This sequence is not a whole mitochondrial sequence, so it can't be compared with the reference. Paste the mutations from the results page instead.").to_string());
    }
    let words: Vec<String> = text
        .split(|c: char| c.is_whitespace() || c == ',' || c == ';' || c == '"')
        .map(|w| w.trim())
        .filter(|w| is_mutation(w))
        .map(|w| w.to_string())
        .collect();
    if words.is_empty() {
        Err(crate::i18n::tr("No mutations were found in this file.").to_string())
    } else {
        Ok(words.join(" "))
    }
}

/// "16129A", "A73G", "315.1C", "523d", "C16519c", "309.2C", "16093Y"...
fn is_mutation(w: &str) -> bool {
    let t = w.trim_start_matches(|c: char| "ACGTacgt".contains(c));
    let digits = t.chars().take_while(|c| c.is_ascii_digit()).count();
    if digits == 0 || digits > 5 {
        return false;
    }
    let pos: usize = t[..digits].parse().unwrap_or(0);
    if pos == 0 || pos > 16569 {
        return false;
    }
    let rest = &t[digits..];
    let rest = rest.strip_prefix('.').map(|r| r.trim_start_matches(|c: char| c.is_ascii_digit())).unwrap_or(rest);
    !rest.is_empty() && rest.len() <= 2 && rest.chars().all(|c| "ACGTRYKMSWNDdacgt-!".contains(c))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(edits: &[(usize, &str)]) -> String {
        // positions are the reference's, 1 = first base; "" deletes, a longer string inserts after
        let mut s: Vec<String> = RCRS.chars().map(|c| c.to_string()).collect();
        for (p, e) in edits {
            s[*p - 1] = e.to_string();
        }
        s.concat()
    }

    #[test]
    fn the_reference_has_no_differences() {
        assert_eq!(RCRS.len(), 16569);
        assert_eq!(differences(RCRS).unwrap(), Vec::<String>::new());
    }

    #[test]
    fn changes_insertions_and_deletions() {
        let r = RCRS.as_bytes();
        // 73 A>G, 263 A>G, an extra C in the run of Cs that ends at 315, base 16519 T>C
        assert_eq!(&RCRS[72..73], "A");
        assert_eq!(&RCRS[310..315], "CCCCC");
        let s = with(&[(73, "G"), (263, "G"), (313, "CC"), (16519, "C")]);
        assert_eq!(differences(&s).unwrap(), vec!["73G", "263G", "315.1C", "16519C"]);
        // two extra Cs, and a base taken out
        let s = with(&[(311, "CCC"), (8281, "")]);
        let d = differences(&s).unwrap();
        assert!(d.contains(&"315.1C".to_string()) && d.contains(&"315.2C".to_string()), "{d:?}");
        assert_eq!(d.iter().filter(|x| x.ends_with('d')).count(), 1);
        let _ = r;
        // a mixed read keeps its letter, an unread base is left out
        assert_eq!(differences(&with(&[(16093, "Y"), (5000, "N")])).unwrap(), vec!["16093Y"]);
    }

    #[test]
    fn three_tables() {
        let [h1, h2, cr] = rows("16298C 72C A93G 309.1C 315.1C 750G 15110A 523d");
        assert_eq!(h1, vec![Row { position: "16298".into(), reference: "T".into(), result: "C".into() }]);
        assert_eq!(h2.iter().map(|r| r.position.as_str()).collect::<Vec<_>>(), vec!["72", "93", "309.1", "315.1", "523"]);
        assert_eq!((h2[1].reference.as_str(), h2[2].reference.as_str(), h2[4].result.as_str()), ("A", "", "-"));
        assert_eq!(cr.iter().map(|r| (r.position.as_str(), r.reference.as_str())).collect::<Vec<_>>(), vec![("750", "A"), ("15110", "G")]);
    }

    #[test]
    fn fasta_files_and_lists() {
        let fa = format!(">test,HVR2,CR,HVR1\r\n{}\r\n", with(&[(73, "G")]).as_bytes().chunks(80).map(|c| std::str::from_utf8(c).unwrap()).collect::<Vec<_>>().join("\r\n"));
        assert!(looks_like_sequence(&fa));
        assert_eq!(from_file_text(&fa).unwrap(), "73G");
        assert!(from_file_text(">part\nGATCACAGGTCTATCACCCTATTAACC").is_err());
        assert_eq!(from_file_text("HVR1: C16519T, 16129A\nHVR2: A73G 315.1C, 523d").unwrap(), "C16519T 16129A A73G 315.1C 523d");
        assert!(differences("ACGT").is_none());
    }
}

#[cfg(test)]
#[test]
#[ignore]
fn a_real_file() {
    // GR_MT_FILE=path cargo test a_real_file -- --ignored --nocapture
    let Ok(p) = std::env::var("GR_MT_FILE") else { return };
    let text = std::fs::read_to_string(p).unwrap();
    let t = std::time::Instant::now();
    let m = from_file_text(&text).expect("read");
    let v: Vec<&str> = m.split(' ').collect();
    eprintln!("REAL {} differences, {} insertions, {} deletions, {} mixed, in {:?}", v.len(), v.iter().filter(|x| x.contains('.')).count(), v.iter().filter(|x| x.ends_with('d')).count(), v.iter().filter(|x| x.ends_with(|c: char| "RYKMSW".contains(c))).count(), t.elapsed());
}
