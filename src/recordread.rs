//! Rebuilding a tree from a family record: the plain-text copy written with every backup
//! (familyrecord.rs). It is the last resort, for when the tree, its backups and the GEDCOM copy
//! beside them are all lost or damaged. People come back with their ID numbers, names, sex,
//! events, parents, partners, children, notes, sources, file names and contact details. What the
//! text does not hold (the pictures themselves; and in records before 1.6 which fact a source backs
//! up, a family's own events, and all that `recordrest.rs` now adds) cannot come back.
//!
//! A record is read in the language it was written in, whatever the program is set to.
//!
//! Records written since 1.6 set the lines a long entry runs on to two spaces further in and list
//! each source on a line of its own, so each entry is plain to see. Older records used the same
//! indent for everything; there an entry is told from a run-on line by its label ("Born:",
//! "Married ...", a fact's name), by the order a person's entries come in, and by whether the
//! run-on word would have fitted on the line before.

use super::*;
use crate::i18n::{tr, trf};

const WIDTH: usize = 92;

/// What could not be read, for the import report.
#[derive(Default, Debug)]
pub(crate) struct Notes {
    pub(crate) people: usize,
    pub(crate) skipped_lines: usize,
    /// Written by 1.6 or later: it holds everything.
    pub(crate) whole: bool,
}

/// The language a family record is written in, or None if the text is not a family record.
pub(crate) fn language_of(text: &str) -> Option<&'static str> {
    let first = text.trim_start_matches('\u{feff}').lines().next().unwrap_or("").trim();
    if !first.contains(':') || !text.contains(&"=".repeat(40)) {
        return None;
    }
    crate::i18n::LANGUAGES.iter().map(|l| l.0).find(|code| {
        crate::i18n::with_language(code, || {
            let head = lab("FAMILY RECORD: {}");
            // (a language with no translation of it falls back to English, which comes first)
            !head.trim().is_empty() && first.starts_with(head.trim())
        })
    })
}

/// Is this text a family record written by Gilded Roots, in any language it offers?
pub(crate) fn is_record(text: &str) -> bool {
    language_of(text).is_some()
}

/// The text of a label before its `{}` part, in the program's language ("Parents: ").
fn lab(key: &'static str) -> String {
    let segs: Vec<&'static str> = key.split("{}").collect();
    let parts: Vec<String> = (1..segs.len()).map(|_| "\u{1}".to_string()).collect();
    let t = trf(key, &segs, &parts);
    t.split('\u{1}').next().unwrap_or("").to_string()
}

/// The text after a label, in English or the program's language.
fn after<'a>(s: &'a str, key: &'static str) -> Option<&'a str> {
    let en = key.split("{}").next().unwrap_or("");
    if let Some(r) = s.strip_prefix(en) {
        return Some(r);
    }
    let t = lab(key);
    if !t.is_empty() && t != en {
        return s.strip_prefix(t.as_str());
    }
    None
}

/// Every "[123]" in a piece of text, in order.
fn ids_in(s: &str) -> Vec<u32> {
    let mut v = Vec::new();
    let mut rest = s;
    while let Some(i) = rest.find('[') {
        let r = &rest[i + 1..];
        if let Some(j) = r.find(']') {
            if let Ok(n) = r[..j].parse::<u32>() {
                v.push(n);
            }
            rest = &r[j + 1..];
        } else {
            break;
        }
    }
    v
}

/// Month names in the languages family trees turn up in. The first three and four letters of
/// each count too ("Okt", "Sept"), except the few listed after them, which are not cut that way.
const MONTHS: &str = "january february march april may june july august september october november december \
    januar jänner februar feber märz maerz mai juni juli oktober dezember \
    janvier février fevrier mars avril juin juillet août aout septembre octobre novembre décembre decembre \
    enero febrero marzo abril mayo junio julio agosto septiembre setiembre octubre noviembre diciembre \
    gennaio febbraio aprile maggio giugno luglio settembre ottobre dicembre \
    janeiro fevereiro março marco maio junho julho setembro outubro novembro dezembro \
    januari februari maart mei augustus marts maj augusti desember \
    stycznia lutego marca kwietnia maja czerwca lipca sierpnia września października listopada grudnia \
    styczeń luty marzec kwiecień czerwiec lipiec sierpień wrzesień październik listopad grudzień \
    ledna února března dubna května června července srpna září října listopadu prosince \
    leden únor březen duben květen červen červenec srpen říjen prosinec \
    tammikuuta helmikuuta maaliskuuta huhtikuuta toukokuuta kesäkuuta heinäkuuta elokuuta syyskuuta lokakuuta marraskuuta joulukuuta \
    tammikuu helmikuu maaliskuu huhtikuu toukokuu kesäkuu heinäkuu elokuu syyskuu lokakuu marraskuu joulukuu \
    január február március április május június július augusztus szeptember október december \
    января февраля марта апреля мая июня июля августа сентября октября ноября декабря \
    январь февраль март апрель май июнь июль август сентябрь октябрь ноябрь декабрь \
    січня лютого березня квітня травня червня липня серпня вересня жовтня листопада грудня \
    січень лютий березень квітень травень червень липень серпень вересень жовтень листопад грудень";
/// Other words found in dates: "about", "between", days of the week, "BC".
const DATE_WORDS: &str = "abt about bef before aft after bet between btw and from to est estimated cal calculated circa c ca int or unknown say \
    early mid late ant ante post aboutt chr bur ae aet aged age sealing spring summer autumn fall winter bc ad bce ce os ns of the in on by until since \
    um vor nach zwischen und von bis etwa ungefähr geschätzt vers avant après apres entre et de à environ hacia antes después despues y del desde hasta \
    circa prima dopo tra fra e dal al omkring før efter etter mellem mellom og fra til cirka före efter mellan och från till noin ennen jälkeen \
    rond voor na tussen en van tot około przed po między a i kolem před mezi asi körül előtt után között około около до после между и від після між \
    mon tue tues wed thu thur thurs fri sat sun monday tuesday wednesday thursday friday saturday sunday";

fn date_words() -> &'static HashSet<String> {
    static W: std::sync::OnceLock<HashSet<String>> = std::sync::OnceLock::new();
    W.get_or_init(|| {
        let mut h: HashSet<String> = DATE_WORDS.split_whitespace().map(str::to_string).collect();
        for m in MONTHS.split_whitespace() {
            h.insert(m.to_string());
            for n in [3, 4] {
                h.insert(m.chars().take(n).collect());
            }
        }
        h
    })
}

fn date_tokens(s: &str) -> impl Iterator<Item = &str> {
    s.split(|c: char| c.is_whitespace() || "-–—/,.;()?~<>\"'".contains(c)).flat_map(|t| {
        // "01Feb1723" is three words written as one
        let mut v = Vec::new();
        let mut from = 0;
        let digit_at = |i: usize| t.as_bytes()[i].is_ascii_digit();
        for (i, _) in t.char_indices().skip(1) {
            if digit_at(i) != digit_at(from) && !(digit_at(from) && ["st", "nd", "rd", "th", "s"].contains(&t[i..].to_lowercase().as_str())) {
                v.push(&t[from..i]);
                from = i;
            }
        }
        v.push(&t[from..]);
        v
    }).filter(|t| !t.is_empty())
}

fn has_year(s: &str) -> bool {
    date_tokens(s).any(|t| (3..=4).contains(&t.len()) && t.chars().all(|c| c.is_ascii_digit()))
}

/// Whether a piece of text reads as a date ("6 Nov 1976", "about 1870", "1861-1871", "7 März 1805").
fn dateish(s: &str) -> bool {
    let mut digits = false;
    for t in date_tokens(s) {
        let n = t.chars().take_while(|c| c.is_ascii_digit()).count();
        if n > 0 {
            // a day, a year, or one with a letter or two after it ("21st", "1860s"); not a postcode
            if n > 4 && !(n == 8 && n == t.len()) || t.chars().count() > n + 2 || !t.chars().skip(n).all(char::is_alphabetic) {
                return false;
            }
            digits = true;
        } else if !date_words().contains(&t.to_lowercase()) {
            return false;
        }
    }
    digits
}

/// "6 Nov 1976, North Platte, Nebraska" as a date and a place.
fn when_where(s: &str) -> (String, String) {
    let parts: Vec<&str> = s.split(", ").collect();
    let mut k = 0;
    for n in 1..=parts.len() {
        // the date is over once it has its year, unless another year follows ("1891, 1892, Fremont")
        if parts[n - 1].trim().is_empty() || (k > 0 && has_year(&parts[..k].join(", ")) && !has_year(parts[n - 1])) {
            break;
        }
        if dateish(&parts[..n].join(", ")) {
            k = n;
        }
    }
    (parts[..k].join(", ").trim().to_string(), parts[k..].join(", ").trim().to_string())
}

/// A logical entry: its indent and its text with run-on lines joined.
struct Entry {
    indent: usize,
    text: String,
}

fn indent_of(l: &str) -> usize {
    l.len() - l.trim_start_matches(' ').len()
}

/// Where in a person's part of the record an entry belongs; they always come in this order.
#[derive(Clone, Copy, PartialEq, PartialOrd)]
enum Rank {
    Also,
    Vital,
    Fact,
    Parents,
    OtherParents,
    Married,
    Notes,
    Sources,
    Files,
    Contact,
}

/// The names of facts found in a record: as written there, and in English.
struct Kinds(BTreeMap<String, String>);

impl Kinds {
    fn new(body: &[&str]) -> Kinds {
        let mut m = BTreeMap::new();
        let known = crate::model::EVENT_TAGS.iter().map(|x| x.1).chain(crate::model::FAM_TAGS.iter().map(|x| x.1)).chain(crate::model::EVENT_KINDS.iter().copied());
        for n in known {
            m.insert(n.to_string(), n.to_string());
            m.entry(tr_any(n)).or_insert_with(|| n.to_string());
        }
        // the user's own kinds of facts, from the entries that give a date
        for l in body.iter().filter(|l| indent_of(l) == 2) {
            if let Some(k) = dated_fact(l.trim()) {
                m.entry(k.to_string()).or_insert_with(|| k.to_string());
            }
        }
        Kinds(m)
    }

    /// Whether a line starts with a kind of fact every tree has, not one of the user's own.
    fn built_in(t: &str) -> bool {
        crate::model::EVENT_TAGS.iter().any(|(_, n)| t.starts_with(n) || t.starts_with(&tr_any(n)))
    }

    /// The fact's name a line starts with (the longest that fits), as written.
    fn at<'a>(&self, t: &'a str) -> Option<&'a str> {
        let ends = |r: &str| r.is_empty() || r.starts_with(": ") || r.starts_with(" (") || r.starts_with(". ");
        // names sharing a beginning are few, so look back from where the line would sort
        let first: String = t.chars().take(1).collect();
        self.0.range(first.clone()..).take_while(|(k, _)| k.starts_with(&first)).filter(|(k, _)| t.starts_with(k.as_str()) && ends(&t[k.len()..])).map(|(k, _)| k.len()).max().map(|n| &t[..n])
    }
}

/// "Star Scout (12 May 1990, ...": the name of a fact, when a date follows it in brackets.
fn dated_fact(t: &str) -> Option<&str> {
    let i = t.find(" (")?;
    let (k, inside) = (&t[..i], &t[i + 2..]);
    let inside = inside.split(')').next().unwrap_or("");
    let ok = k.chars().next().is_some_and(|c| c.is_uppercase() || c == '_' || c.is_ascii_digit()) && !k.contains(": ") && !k.contains(". ") && k.chars().count() <= 70 && !k.contains('[');
    (ok && !when_where(inside).0.is_empty()).then_some(k)
}

/// The kind of entry a line under a person starts, if it reads as the start of one.
fn rank_of(t: &str, kinds: &Kinds) -> Option<Rank> {
    const LABELS: [(&str, Rank); 8] = [
        ("Also: {}", Rank::Also),
        ("Parents: {}", Rank::Parents),
        ("Other parents: {}", Rank::OtherParents),
        ("Other parents ({}): {}", Rank::OtherParents),
        ("Married {}", Rank::Married),
        ("Sources: {}", Rank::Sources),
        ("Files: {}", Rank::Files),
        ("Contact: {}", Rank::Contact),
    ];
    for (k, r) in LABELS {
        if after(t, k).is_some() {
            // these always lead to someone's ID
            if matches!(r, Rank::Parents | Rank::OtherParents | Rank::Married) && ids_in(t).is_empty() && !t.contains('[') {
                continue;
            }
            return Some(r);
        }
    }
    if t == sources_label() {
        return Some(Rank::Sources);
    }
    if ["Born", "Christened", "Died", "Buried"].iter().any(|en| t.starts_with(&format!("{}: ", tr_any(en)))) {
        return Some(Rank::Vital);
    }
    if t == tr("Notes:") {
        return Some(Rank::Notes);
    }
    if t.starts_with(tr("Family with an unknown partner")) {
        return Some(Rank::Married);
    }
    (kinds.at(t).is_some() || dated_fact(t).is_some()).then_some(Rank::Fact)
}

fn sources_label() -> String {
    lab("Sources: {}").trim_end().to_string()
}

fn tr_any(en: &str) -> String {
    crate::i18n::tr_dyn(en)
}

fn open_bracket(s: &str) -> bool {
    s.matches('(').count() > s.matches(')').count()
}

/// Joins the indented lines under a person into entries. `hang` says run-on lines are set two
/// spaces further in and paragraphs four (records from 1.6 on).
fn entries(lines: &[&str], hang: bool, kinds: &Kinds) -> Vec<Entry> {
    let mut out: Vec<Entry> = Vec::new();
    let mut prev_len = 0usize;
    let mut rank: Option<Rank> = None;
    for l in lines {
        let ind = indent_of(l);
        let t = l.trim();
        if t.is_empty() && ind == 0 {
            continue;
        }
        // how this line joins the entry before it, if it does
        let mut join: Option<char> = None;
        let mut starts: Option<Rank> = None;
        if hang {
            if let Some(last) = out.last() {
                let under = matches!(rank, Some(Rank::Notes | Rank::Sources | Rank::Married)) && last.indent == 2;
                if ind == last.indent + 2 && !(under && rank == Some(Rank::Notes)) {
                    join = Some(' ');
                } else if ind == last.indent + 4 && !under {
                    join = Some('\n');
                }
            }
            if join.is_none() && ind == 2 {
                starts = rank_of(t, kinds).or(Some(Rank::Fact));
            }
        } else {
            let w = t.split_whitespace().next().unwrap_or("").chars().count();
            let full = prev_len + 1 + w > WIDTH;
            if ind == 2 {
                // entries come in order: after "Sources:" nothing can be a fact any more
                starts = rank_of(t, kinds).filter(|r| rank.is_none_or(|was| *r >= was));
                if let Some(last) = out.last().filter(|e| e.indent == 2 && rank != Some(Rank::Notes)) {
                    let fact = rank == Some(Rank::Fact) && starts == Some(Rank::Fact);
                    // the line before was full and what it says is not finished yet
                    let unfinished = open_bracket(&last.text) || last.text.ends_with([',', ';']) || last.text.ends_with(").");
                    let bare = kinds.at(t).is_none_or(|k| k.len() == t.len());
                    // "Residence Religion: Presbyterian": a note's words can be the name of a fact
                    let in_note = last.text.contains("). ") && !last.text.ends_with(['.', ')']) && kinds.at(t).is_some_and(|k| t[k.len()..].starts_with(": ")) && dated_fact(t).is_none();
                    // or it is one of several lines of a value, with the date after the last of them
                    let lines_of_value = fact && last.text.contains('\n') && !last.text.contains(" (") && !Kinds::built_in(t);
                    let mid = full && (unfinished || (fact && (bare || in_note))) || lines_of_value;
                    if starts.is_none() || mid {
                        starts = None;
                        join = Some(if full { ' ' } else { '\n' });
                    }
                }
            } else if let Some(last) = out.last() {
                if ind == last.indent && full && !t.is_empty() {
                    join = Some(' ');
                }
            }
        }
        match join.zip(out.last_mut()) {
            Some((c, last)) => {
                last.text.push(c);
                last.text.push_str(t);
            }
            None => {
                if ind == 2 {
                    rank = starts.or(rank);
                }
                out.push(Entry { indent: ind, text: t.to_string() });
            }
        }
        prev_len = l.trim_end().chars().count();
    }
    out
}

/// The name before "[id]" as given name, surname and suffix, knowing the surname heading.
fn split_person_name(name: &str, heading: &str) -> (String, String, String, String) {
    let mut name = name.trim().to_string();
    let mut maiden = String::new();
    // "Mary Smith (née Jones)"
    if let Some(i) = name.rfind(" (née ") {
        if name.ends_with(')') {
            maiden = name[i + 7..name.len() - 1].trim().to_string();
            name.truncate(i);
        }
    }
    if name == "Unnamed" || name == "(no name)" {
        return (String::new(), String::new(), String::new(), maiden);
    }
    let h = heading.trim();
    if h.is_empty() {
        return (name, String::new(), String::new(), maiden);
    }
    // "SMITH, John, Jr" (surname first)
    let up = name.to_uppercase();
    if up.starts_with(&format!("{h}, ")) {
        let rest = &name[h.len() + 2..];
        let (g, sfx) = match rest.rsplit_once(", ") {
            Some((g, s)) => (g.to_string(), s.to_string()),
            None => (rest.to_string(), String::new()),
        };
        return (g, name[..h.len()].to_string(), sfx, maiden);
    }
    if up == h {
        return (String::new(), name, String::new(), maiden);
    }
    // the surname as a word, the last time it comes
    let words: Vec<&str> = name.split(' ').collect();
    let hw: Vec<&str> = h.split(' ').collect();
    for i in (0..words.len().saturating_sub(hw.len() - 1)).rev() {
        let w = words[i..i + hw.len()].join(" ");
        if w.to_uppercase() == h {
            return (words[..i].join(" "), w, words[i + hw.len()..].join(" "), maiden);
        }
    }
    let (g, s) = split_name(&name);
    (g, s, String::new(), maiden)
}

/// A family as one partner's record tells it.
#[derive(Clone, Default)]
struct Told {
    fid: Option<u32>,
    spouse: Option<u32>,
    when: String,
    kids: Vec<u32>,
    events: Vec<Event>,
    note: String,
}

/// Reads a family record back into a tree.
pub(crate) fn to_db(text: &str) -> Result<(Db, Notes), String> {
    let Some(code) = language_of(text) else {
        return Err(tr("This is not a family record written by Gilded Roots.").to_string());
    };
    crate::i18n::with_language(code, || read(text)).ok_or_else(|| tr("No people could be read from this family record.").to_string())
}

/// Reads the record; `tr` gives the words of the language it is written in.
pub(crate) fn read(text: &str) -> Option<(Db, Notes)> {
    let text = text.trim_start_matches('\u{feff}').replace("\r\n", "\n");
    let lines: Vec<&str> = text.lines().collect();
    let mut notes = Notes::default();
    let mut db = Db::default();
    let first = lines.first().copied().unwrap_or("");
    let title = first.split_once(": ").map(|x| x.1).unwrap_or("").trim();
    db.title = crate::notes::mixed_case(title);

    // the blocks between "====" rules: their headings and where their lines start
    let rule = |l: &str| l.len() >= 20 && l.chars().all(|c| c == '=');
    let mut blocks: Vec<(usize, usize)> = Vec::new(); // (start of content, end)
    let mut i = 0;
    while i + 2 < lines.len() {
        if rule(lines[i]) && rule(lines[i + 2]) {
            blocks.push((i + 3, lines.len()));
            if blocks.len() > 1 {
                let n = blocks.len();
                blocks[n - 2].1 = i;
            }
            i += 3;
        } else {
            i += 1;
        }
    }
    let everyone = blocks.iter().copied().find(|(s, e)| lines[*s..*e].iter().any(|l| l.starts_with("---- ") && l.ends_with(" ----")))?;
    // the home person: no. 1 of the ancestors
    for (s, e) in &blocks {
        if let Some(l) = lines[*s..*e].iter().find(|l| l.trim_start().starts_with("1. ")) {
            if let Some(id) = ids_in(l).first() {
                db.home = Some(*id);
            }
            break;
        }
    }
    let body = &lines[everyone.0..everyone.1];
    // (records since 1.6 tell of the curly brackets near the top)
    notes.whole = lines.iter().take(20).any(|l| l.contains("{ }"));
    let hang = notes.whole || is_hanging(body);
    let kinds = Kinds::new(body);
    // the sources at the end
    let mut titles: HashMap<String, u32> = HashMap::new();
    if let Some((s, e)) = blocks.iter().copied().rfind(|(s, _)| *s > everyone.0 && lines[*s - 2].trim() == tr("SOURCES")) {
        let end = tr("(end of the family record)");
        let src_lines: Vec<&str> = lines[s..e].iter().copied().filter(|l| indent_of(l) > 0 && l.trim() != end).collect();
        for mut r in source_list(&src_lines, hang, body) {
            // "S12. 1880 census": its own number
            let own = r.title.strip_prefix('S').and_then(|t| t.split_once(". ")).and_then(|(n, t)| Some((n.parse::<u32>().ok()?, t.to_string()))).filter(|_| hang);
            let id = own.as_ref().map(|x| x.0).unwrap_or(db.sources.len() as u32 + 1);
            if let Some((_, t)) = own {
                r.title = if t == "-" { String::new() } else { t };
            }
            titles.entry(r.title.clone()).or_insert(id);
            db.sources.insert(id, r);
        }
    }

    // each person: a line at the left edge with [id], then indented lines
    let mut heading = String::new();
    let mut told: BTreeMap<u32, Vec<Told>> = BTreeMap::new();
    let mut parents_of: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
    let mut other_parents: Vec<(u32, Vec<u32>, String)> = Vec::new();
    // sources said to be about certain facts: (person, fact, source)
    let mut tagged: Vec<(u32, String, Source)> = Vec::new();
    let mut k = 0;
    while k < body.len() {
        let l = body[k];
        if l.starts_with("---- ") && l.ends_with(" ----") {
            let h = l[5..l.len() - 5].trim();
            heading = if h.starts_with('(') && h.ends_with(')') { String::new() } else { h.to_string() };
            k += 1;
            continue;
        }
        if l.trim().is_empty() || indent_of(l) > 0 {
            if !l.trim().is_empty() {
                notes.skipped_lines += 1;
            }
            k += 1;
            continue;
        }
        // "Name [12] (male), living"
        let Some(open) = l.rfind(" [") else {
            notes.skipped_lines += 1;
            k += 1;
            continue;
        };
        let Some(close) = l[open..].find(']').map(|c| open + c) else {
            k += 1;
            continue;
        };
        let Ok(id) = l[open + 2..close].parse::<u32>() else {
            k += 1;
            continue;
        };
        let tail = &l[close + 1..];
        let mut p = Person::default();
        let (given, surname, suffix, maiden) = split_person_name(&l[..open], &heading);
        p.given = given;
        p.surname = surname;
        p.suffix = suffix;
        p.maiden = maiden;
        p.name = compose_name(&p.given, &p.surname);
        let male = format!("({})", tr("male"));
        let female = format!("({})", tr("female"));
        if tail.contains("(male)") || tail.contains(&male) {
            p.sex = "M".into();
        } else if tail.contains("(female)") || tail.contains(&female) {
            p.sex = "F".into();
        }
        p.living = tail.contains(", living") || tail.contains(&format!(", {}", tr("living")));
        // the lines under them
        let mut j = k + 1;
        while j < body.len() && (indent_of(body[j]) > 0 || (body[j].trim().is_empty() && body.get(j + 1).is_some_and(|n| indent_of(n) >= 4))) {
            j += 1;
        }
        let ents = entries(&body[k + 1..j], hang, &kinds);
        let mut fams: Vec<Told> = Vec::new();
        let mut in_notes = false;
        let mut in_sources = false;
        let mut note_lines: Vec<String> = Vec::new();
        for en in &ents {
            let t = en.text.as_str();
            if en.indent >= 4 && in_notes {
                note_lines.push(t.to_string());
                continue;
            }
            if en.indent >= 6 && in_sources {
                let (t, about) = facts_of(t);
                let c = citation(t, &titles, &db);
                if about.is_empty() {
                    p.sources.push(c);
                } else {
                    tagged.extend(about.into_iter().map(|a| (id, a, c.clone())));
                }
                continue;
            }
            if en.indent >= 6 {
                if let Some(r) = after(t, "Children: {}") {
                    if let Some(f) = fams.last_mut() {
                        f.kids = ids_in(r);
                    }
                } else if let Some(r) = after(t, "Family note: {}") {
                    if let Some(f) = fams.last_mut() {
                        f.note = r.to_string();
                    }
                } else if let Some(f) = fams.last_mut() {
                    f.events.push(event(t, &kinds));
                }
                continue;
            }
            in_notes = t == tr("Notes:");
            in_sources = t == sources_label();
            if in_notes || in_sources {
                continue;
            }
            if let Some(r) = after(t, "Also: {}") {
                for a in r.split("; ") {
                    if let Some(m) = after(a, "maiden name {}") {
                        p.maiden = m.trim().to_string();
                    } else if let Some(n) = after(a, "known as \"{}\"") {
                        p.nick = n.trim_end_matches(['"', '“', '”', '»', '«', '’']).trim().to_string();
                    } else if !a.trim().is_empty() {
                        let (g, s) = split_name(a.trim());
                        p.alt_names.push(AltName { given: g, surname: s, ..Default::default() });
                    }
                }
                continue;
            }
            let mut fixed = false;
            for (en_label, which) in [("Born", 0), ("Christened", 1), ("Died", 2), ("Buried", 3)] {
                let r = t.strip_prefix(&format!("{en_label}: ")).or_else(|| t.strip_prefix(&format!("{}: ", tr_any(en_label))));
                if let Some(r) = r {
                    let (mut d, mut pl) = when_where(r.lines().next().unwrap_or(""));
                    if let Some((r, note)) = r.split_once('\n') {
                        // the note under it
                        (d, pl) = when_where(r.trim());
                        p.fx.entry(["BIRT", "CHR", "DEAT", "BURI"][which].to_string()).or_default().note = note.trim().to_string();
                    }
                    match which {
                        0 => (p.bd, p.bp) = (d, pl),
                        1 => (p.chd, p.chp) = (d, pl),
                        2 => (p.dd, p.dp) = (d, pl),
                        _ => (p.bud, p.bup) = (d, pl),
                    }
                    fixed = true;
                    break;
                }
            }
            if fixed {
                continue;
            }
            if let Some(r) = after(t, "Parents: {}") {
                parents_of.insert(id, ids_in(r));
                continue;
            }
            if let Some(r) = after(t, "Other parents ({}): {}") {
                let (how, who) = r.split_once("): ").unwrap_or(("", r));
                let how = ["adopted", "foster", "sealing", "birth"].into_iter().find(|h| tr_any(h).to_lowercase() == how).unwrap_or(how);
                other_parents.push((id, ids_in(who), how.to_string()));
                continue;
            }
            if let Some(r) = after(t, "Other parents: {}") {
                other_parents.push((id, ids_in(r), String::new()));
                continue;
            }
            if let Some(r) = after(t, "Married {}") {
                let sp = ids_in(r).first().copied();
                // what follows the name and years: ", date, place"
                let mut rest = r.find(']').map(|i| &r[i + 1..]).unwrap_or("");
                if rest.starts_with(" (") {
                    rest = rest.find(')').map(|i| &rest[i + 1..]).unwrap_or("");
                }
                let (fid, rest) = family_number(rest);
                fams.push(Told { fid, spouse: sp, when: rest.strip_prefix(", ").unwrap_or(rest).trim().to_string(), ..Default::default() });
                continue;
            }
            for un in ["Family with an unknown partner", tr("Family with an unknown partner")] {
                if let Some(r) = t.strip_prefix(un) {
                    let (fid, r) = family_number(r);
                    fams.push(Told { fid, spouse: None, when: r.strip_prefix(", ").unwrap_or(r).trim().to_string(), ..Default::default() });
                    fixed = true;
                    break;
                }
            }
            if fixed {
                continue;
            }
            if let Some(r) = after(t, "Sources: {}") {
                p.sources = citations(r, &titles, &db);
                continue;
            }
            if let Some(r) = after(t, "Files: {}") {
                let chosen = format!(" ({})", tr("profile photo"));
                if let Some(f) = r.split(", ").find_map(|f| f.trim().strip_suffix(chosen.as_str())) {
                    p.portrait = f.to_string();
                }
                p.media = r.split(", ").map(|f| f.trim().strip_suffix(chosen.as_str()).unwrap_or(f)).filter(|f| !f.trim().is_empty()).map(|f| Media { file: f.trim().to_string(), name: plain_file_name(f.trim()), ..Default::default() }).collect();
                continue;
            }
            if let Some(r) = after(t, "Contact: {}") {
                for c in r.split("; ") {
                    let c = c.trim();
                    if c.contains('@') && !c.contains(' ') {
                        p.contact.email = c.to_string();
                    } else if c.chars().filter(|x| x.is_ascii_digit()).count() >= 6 && c.chars().all(|x| x.is_ascii_digit() || " ()+-.x".contains(x)) {
                        p.contact.phone = c.to_string();
                    } else {
                        p.contact.addr = c.to_string();
                    }
                }
                continue;
            }
            // anything else is a fact: "Residence: value (date, place). note"
            p.events.push(event(t, &kinds));
        }
        if !note_lines.is_empty() {
            p.notes = note_lines.join("\n");
        }
        if !fams.is_empty() {
            told.insert(id, fams);
        }
        db.people.insert(id, p);
        notes.people += 1;
        k = j;
    }
    if db.people.is_empty() {
        return None;
    }

    // families: each couple told by both partners becomes one family
    let sex = |db: &Db, id: u32| db.people.get(&id).map(|p| p.sex.clone()).unwrap_or_default();
    let mut by_pair: BTreeMap<(u32, u32, usize), u32> = BTreeMap::new();
    let mut next_fam = told.values().flatten().filter_map(|t| t.fid).max().unwrap_or(0) + 1;
    let ids: Vec<u32> = told.keys().copied().collect();
    for pid in ids {
        let list = told[&pid].clone();
        let mut seen: HashMap<u32, usize> = HashMap::new();
        for t in list {
            let fid = match t.spouse {
                _ if t.fid.is_some() => t.fid.unwrap_or(0),
                Some(sp) => {
                    let n = seen.entry(sp).or_insert(0);
                    let key = (pid.min(sp), pid.max(sp), *n);
                    *n += 1;
                    *by_pair.entry(key).or_insert_with(|| {
                        let f = next_fam;
                        next_fam += 1;
                        f
                    })
                }
                None => {
                    let f = next_fam;
                    next_fam += 1;
                    f
                }
            };
            let fam = db.fams.entry(fid).or_default();
            let (d, pl) = when_where(&t.when);
            if fam.md.is_empty() && fam.mp.is_empty() {
                fam.md = d;
                fam.mp = pl;
            }
            if fam.kids.len() < t.kids.len() {
                fam.kids = t.kids.clone();
            }
            if fam.notes.is_empty() {
                fam.notes = t.note.clone();
            }
            if fam.events.is_empty() {
                fam.events = t.events.clone();
            }
            // who is husband and who wife: as a child's "Parents:" line has them, else by sex
            let pair: Vec<u32> = [Some(pid), t.spouse].into_iter().flatten().collect();
            let from_kid = t.kids.iter().filter_map(|k| parents_of.get(k)).find(|v| v.iter().all(|x| pair.contains(x)) && v.len() == pair.len()).cloned();
            let (h, w) = match (from_kid, t.spouse) {
                (Some(v), Some(_)) if v.len() == 2 => (Some(v[0]), Some(v[1])),
                (_, Some(sp)) => {
                    if sex(&db, pid) == "F" || sex(&db, sp) == "M" {
                        (Some(sp), Some(pid))
                    } else {
                        (Some(pid), Some(sp))
                    }
                }
                (_, None) => {
                    if sex(&db, pid) == "F" {
                        (None, Some(pid))
                    } else {
                        (Some(pid), None)
                    }
                }
            };
            let fam = db.fams.get_mut(&fid).unwrap();
            fam.h = h;
            fam.w = w;
        }
    }
    // other sets of parents, and which family the charts show
    for (child, who, how) in &other_parents {
        if let Some((fid, _)) = db.fams.iter().find(|(_, f)| f.kids.contains(child) && [f.h, f.w].iter().flatten().count() == who.len() && who.iter().all(|x| f.h == Some(*x) || f.w == Some(*x))) {
            let fid = *fid;
            if !how.is_empty() {
                db.fams.get_mut(&fid).unwrap().pedi.insert(*child, how.clone());
            }
        }
    }
    for (child, who) in &parents_of {
        let mine: Vec<u32> = db.fams.iter().filter(|(_, f)| f.kids.contains(child)).map(|(k, _)| *k).collect();
        if mine.len() > 1 {
            if let Some(fid) = mine.iter().find(|fid| {
                let f = &db.fams[*fid];
                who.iter().all(|x| f.h == Some(*x) || f.w == Some(*x))
            }) {
                let fid = *fid;
                if let Some(p) = db.people.get_mut(child) {
                    p.pref_parents = Some(fid);
                }
            }
        }
    }
    tag_sources(&mut db, tagged);
    for (s, e) in blocks.iter().copied().filter(|(s, _)| *s > everyone.0) {
        let head = lines[s - 2].trim();
        let part: Vec<&str> = lines[s..e].iter().copied().filter(|l| indent_of(l) > 0).collect();
        if head == tr("BOOKMARKS AND GROUPS") {
            read_groups(&mut db, entries(&part, true, &Kinds(BTreeMap::new())));
        } else if head == tr("RESEARCH FILES") {
            read_research(&mut db, entries(&part, true, &Kinds(BTreeMap::new())));
        }
    }
    if let Some((s, e)) = blocks.iter().copied().find(|(s, _)| *s > everyone.0 && lines[*s - 2].trim() == tr("OTHER DETAILS")) {
        let part: Vec<&str> = lines[s..e].iter().copied().filter(|l| indent_of(l) > 0).collect();
        notes.skipped_lines += crate::recordrest::put_back(&mut db, entries(&part, true, &Kinds(BTreeMap::new())).into_iter().map(|e| e.text));
    }
    // each citation shows its source's title
    let titles: HashMap<u32, String> = db.sources.iter().map(|(k, s)| (*k, if s.title.is_empty() { "(untitled source)".to_string() } else { s.title.clone() })).collect();
    db.each_cite_mut(&mut |c| {
        if let Some(t) = c.sid.and_then(|s| titles.get(&s)) {
            c.text = t.clone();
        }
    });
    let top = [db.people.keys().max(), db.fams.keys().max(), db.sources.keys().max(), db.repos.keys().max()].into_iter().flatten().max().copied();
    db.next = top.unwrap_or(0) + 1;
    Some((db, notes))
}

/// Whether run-on lines are set further in than the entry they belong to (records from 1.6 on).
fn is_hanging(body: &[&str]) -> bool {
    let bare = sources_label();
    let mut last = "";
    for l in body {
        match indent_of(l) {
            0 => {}
            2 => {
                last = l.trim();
                if last == bare {
                    return true;
                }
            }
            // under a marriage: children and family notes, six in; under "Notes:", four in
            4 if last != tr("Notes:") => return true,
            _ => {}
        }
    }
    false
}

/// The list of sources at the end of the record.
fn source_list(lines: &[&str], hang: bool, body: &[&str]) -> Vec<SourceRec> {
    let none = Kinds(BTreeMap::new());
    if hang {
        // the title, then the author and the publication facts as paragraphs under it
        return entries(lines, true, &none)
            .into_iter()
            .map(|e| {
                // the last paragraph is whom it is used for
                let text = match e.text.rsplit_once('\n') {
                    Some((t, who)) if only_ids(who) => t,
                    _ => e.text.as_str(),
                };
                let mut p = text.splitn(3, '\n').map(str::to_string);
                let title = p.next().unwrap_or_default();
                match (p.next(), p.next()) {
                    (Some(author), Some(publ)) => SourceRec { title, author, publ, ..Default::default() },
                    (publ, _) => SourceRec { title, publ: publ.unwrap_or_default(), ..Default::default() },
                }
            })
            .collect();
    }
    // Older records run them together: "U.S. City Directories, 1821-1989. Ancestry.com". The title
    // is the part that people's own source lists use.
    let mut used: HashSet<String> = HashSet::new();
    let label = lab("Sources: {}");
    let mut k = 0;
    while k < body.len() {
        let Some(first) = body[k].strip_prefix("  ").and_then(|l| l.strip_prefix(label.as_str())) else {
            k += 1;
            continue;
        };
        let mut t = first.to_string();
        k += 1;
        while k < body.len() && indent_of(body[k]) == 2 && !starts_files(body[k].trim()) {
            t.push(' ');
            t.push_str(body[k].trim());
            k += 1;
        }
        for piece in t.split("; ") {
            for (i, _) in piece.match_indices(", ") {
                used.insert(piece[..i].to_string());
            }
            used.insert(piece.to_string());
        }
    }
    let mut out: Vec<SourceRec> = Vec::new();
    let mut joined: Vec<String> = Vec::new();
    let mut prev = 0;
    for l in lines {
        let t = l.trim();
        let w = t.split_whitespace().next().unwrap_or("").chars().count();
        let cited = t.match_indices(". ").map(|(i, _)| i).chain([t.len()]).any(|i| used.contains(&t[..i]));
        match joined.last_mut().filter(|_| prev + 1 + w > WIDTH && !cited) {
            Some(j) => {
                j.push(' ');
                j.push_str(t);
            }
            None => joined.push(t.to_string()),
        }
        prev = l.trim_end().chars().count();
    }
    for t in joined {
        let cuts: Vec<usize> = t.match_indices(". ").map(|(i, _)| i).chain([t.len()]).collect();
        let hit = cuts.iter().rev().copied().find(|i| used.contains(&t[..*i]));
        // a line that no one cites and that doesn't start like a title is more of the one before
        if hit.is_none() && t.chars().next().is_some_and(char::is_lowercase) {
            if let Some(last) = out.last_mut() {
                last.publ.push('\n');
                last.publ.push_str(&t);
                continue;
            }
        }
        // else the first full stop that isn't an abbreviation's ("U.S. ", "St. ")
        let cut = hit.unwrap_or_else(|| cuts.iter().copied().find(|i| t[..*i].rsplit(' ').next().is_some_and(|w| w.chars().count() > 3 && !w.contains('.'))).unwrap_or(t.len()));
        out.push(SourceRec { title: t[..cut].to_string(), publ: t[cut..].trim_start_matches(". ").to_string(), ..Default::default() });
    }
    out
}

/// "[2], [14], [31]" and nothing else.
fn only_ids(t: &str) -> bool {
    !t.trim().is_empty() && t.split(',').all(|x| x.trim().strip_prefix('[').and_then(|x| x.strip_suffix(']')).is_some_and(|x| x.parse::<u32>().is_ok()))
}

/// "1900 census, page 4 {Birth | Residence 1900}" as the source and the facts it is about.
fn facts_of(t: &str) -> (&str, Vec<String>) {
    match t.strip_suffix('}').and_then(|x| x.rsplit_once(" {")) {
        Some((s, about)) => (s, about.split(" | ").map(|a| a.trim().to_string()).filter(|a| !a.is_empty()).collect()),
        None => (t, Vec::new()),
    }
}

/// Puts each source with the fact it is about.
fn tag_sources(db: &mut Db, tagged: Vec<(u32, String, Source)>) {
    use crate::familyrecord::{event_labels, family_tag, VITALS};
    let own: HashMap<u32, Vec<String>> = db.people.iter().map(|(k, p)| (*k, event_labels(&p.events))).collect();
    let fam: HashMap<u32, Vec<String>> = db.fams.iter().map(|(k, f)| (*k, event_labels(&f.events))).collect();
    // each family's sources are listed under both partners: take them from the first
    let mut fams_of: HashMap<u32, Vec<(u32, String, bool)>> = HashMap::new();
    for (fid, f) in db.fams.iter() {
        for (who, first) in [(f.h, true), (f.w, f.h.is_none())] {
            if let Some(who) = who {
                fams_of.entry(who).or_default().push((*fid, family_tag(f, who), first));
            }
        }
    }
    for (id, about, mut c) in tagged {
        if let Some(i) = own.get(&id).and_then(|l| l.iter().position(|x| *x == about)) {
            if let Some(p) = db.people.get_mut(&id) {
                p.events[i].cites.push(c);
            }
            continue;
        }
        let mut done = false;
        for (fid, with, first) in fams_of.get(&id).into_iter().flatten() {
            let Some(what) = about.strip_suffix(with.as_str()) else { continue };
            let Some(at) = fam[fid].iter().position(|x| x == what).map(|i| i as i32).or(if what == tr("Marriage") { Some(-1) } else if what == tr("Family") { Some(-2) } else { None }) else { continue };
            // (two marriages to the same person: the first one takes them)
            if *first {
                if let Some(f) = db.fams.get_mut(fid) {
                    match at {
                        -1 => f.mx.cites.push(c.clone()),
                        -2 => f.cites.push(c.clone()),
                        i => f.events[i as usize].cites.push(c.clone()),
                    }
                }
            }
            done = true;
            break;
        }
        if done {
            continue;
        }
        let Some(p) = db.people.get_mut(&id) else { continue };
        if let Some(a) = p.alt_names.iter_mut().enumerate().find(|(n, _)| crate::familyrecord::other_name_tag(*n) == about).map(|x| x.1) {
            a.cites.push(c);
            continue;
        }
        if about == tr("Name") {
            p.fx.entry("NAME".into()).or_default().cites.push(c);
            continue;
        }
        let known = VITALS.iter().map(|v| v.1).chain(crate::model::FACTS).find(|n| tr_any(n) == about);
        c.about = if about == tr("General") { String::new() } else { known.map(str::to_string).unwrap_or(about) };
        p.sources.push(c);
    }
}

fn read_groups(db: &mut Db, list: Vec<Entry>) {
    for (n, e) in list.into_iter().enumerate() {
        let (name, ids) = e.text.rsplit_once(": ").unwrap_or((e.text.trim_end_matches(':'), ""));
        let ids: Vec<u32> = ids_in(ids).into_iter().filter(|i| db.people.contains_key(i)).collect();
        if n == 0 {
            db.bookmarks = ids;
        } else {
            db.groups.push(Group { name: name.to_string(), ids: ids.into_iter().collect(), ..Default::default() });
        }
    }
}

fn read_research(db: &mut Db, list: Vec<Entry>) {
    for (n, e) in list.into_iter().enumerate() {
        let mut r = crate::research::ResearchItem { id: n as u32 + 1, ..Default::default() };
        let mut lines = e.text.splitn(3, '\n');
        r.title = lines.next().unwrap_or("").to_string();
        for (i, x) in lines.next().unwrap_or("").trim_start_matches('|').split(" | ").map(str::trim).filter(|x| !x.is_empty()).enumerate() {
            if only_ids(x) {
                r.people = ids_in(x).into_iter().filter(|i| db.people.contains_key(i)).collect();
            } else if let Some(t) = x.strip_prefix('#') {
                r.tags.push(t.to_string());
            } else if i == 0 && is_media_name(x) {
                r.file = x.to_string();
                r.name = plain_file_name(x);
                r.kind = crate::research::rkind_of(x);
            } else {
                r.date = x.to_string();
            }
        }
        r.text = lines.next().unwrap_or("").to_string();
        db.research.push(r);
    }
}

fn starts_files(t: &str) -> bool {
    after(t, "Files: {}").is_some() || after(t, "Contact: {}").is_some()
}

/// "1797482695292-27-01_Letter.pdf" as the name the file had: "01_Letter.pdf".
fn plain_file_name(f: &str) -> String {
    let mut r = f;
    if let Some((a, b)) = r.split_once('-') {
        if a.len() >= 10 && a.chars().all(|c| c.is_ascii_digit()) {
            r = b;
            if let Some((c, d)) = r.split_once('-') {
                if !c.is_empty() && c.len() <= 5 && c.chars().all(|x| x.is_ascii_digit()) {
                    r = d;
                }
            }
        }
    }
    if r.is_empty() { f.to_string() } else { r.to_string() }
}

/// "Residence: value (date, place). note" as an event.
fn event(t: &str, kinds: &Kinds) -> Event {
    let name = kinds.at(t).or_else(|| dated_fact(t));
    let (kind, rest) = match name {
        Some(k) => (k, &t[k.len()..]),
        None => {
            let i = [t.find(": "), t.find(" ("), t.find(". ")].into_iter().flatten().min().unwrap_or(t.len());
            t.split_at(i)
        }
    };
    let kind = kinds.0.get(kind).cloned().unwrap_or_else(|| kind.trim_end_matches(':').trim().to_string());
    // the "(date, place)" part: brackets followed by the end, a note or a new line. The first with
    // a date in it, or else the first of them
    let mut found: Option<(usize, usize)> = None;
    let mut i = 0;
    while let Some(o) = rest[i..].find(" (").map(|x| x + i) {
        let mut depth = 0;
        let end = rest[o + 1..].char_indices().find_map(|(j, c)| {
            match c {
                '(' => depth += 1,
                ')' => depth -= 1,
                _ => {}
            }
            (depth == 0).then_some(o + 1 + j)
        });
        if let Some(e) = end {
            let next = &rest[e + 1..];
            if next.is_empty() || next.starts_with(". ") || next.starts_with(".\n") {
                let dated = !when_where(&rest[o + 2..e]).0.is_empty();
                // brackets in the note ("Clerk. Worked nights (see letter)") are not the place
                if dated || (found.is_none() && !rest[..o].contains(". ")) {
                    found = Some((o, e));
                }
                if dated {
                    break;
                }
            }
        }
        i = o + 2;
    }
    let cut = |s: &str| s.strip_prefix('.').unwrap_or(s).trim().to_string();
    let (val, when, note) = match found {
        Some((o, e)) => (&rest[..o], &rest[o + 2..e], cut(&rest[e + 1..])),
        None => match rest.find(". ") {
            Some(i) => (&rest[..i], "", cut(&rest[i..])),
            None => (rest, "", String::new()),
        },
    };
    let (date, place) = when_where(when);
    Event { kind, val: val.trim_start_matches(':').trim().to_string(), date, place, note, ..Default::default() }
}

/// " [F12], 1 May 1901, Leeds": the family's own number, and the rest.
fn family_number(t: &str) -> (Option<u32>, &str) {
    match t.trim_start().strip_prefix("[F").and_then(|x| x.split_once(']')) {
        Some((n, rest)) if n.parse::<u32>().is_ok() => (n.parse().ok(), rest),
        _ => (None, t),
    }
}

/// The source whose title a text starts with (the longest such title), and where the title ends.
fn title_at(s: &str, titles: &HashMap<String, u32>, db: &Db) -> Option<(u32, usize)> {
    // since 1.6 the source's number follows its title: "1880 census [S12], page 4"
    if let Some((i, (n, _))) = s.find("[S").and_then(|i| Some((i, s[i + 2..].split_once(']')?))) {
        if let Some(id) = n.parse::<u32>().ok().filter(|n| db.sources.contains_key(n)) {
            return Some((id, i + n.len() + 3));
        }
    }
    s.char_indices().filter(|(i, c)| matches!(c, ',' | ';') && s[i + 1..].starts_with(' ')).map(|(i, _)| i).take_while(|i| *i < 600).chain([s.len()]).filter_map(|i| titles.get(&s[..i]).map(|id| (*id, i))).last()
}

/// "Title, page" as a citation.
fn citation(s: &str, titles: &HashMap<String, u32>, db: &Db) -> Source {
    match title_at(s, titles, db) {
        Some((id, n)) => Source { sid: Some(id), text: db.sources[&id].title.clone(), page: s[n..].trim_start_matches([',', ';', ' ']).to_string(), ..Default::default() },
        None => Source { text: s.to_string(), ..Default::default() },
    }
}

/// "Title, page; Another title" (records before 1.6) as citations. Pages have semicolons of their
/// own, so a new citation starts only where a title does; they are in alphabetical order.
fn citations(s: &str, titles: &HashMap<String, u32>, db: &Db) -> Vec<Source> {
    let mut starts = vec![0usize];
    for (i, _) in s.match_indices("; ") {
        let at = i + 2;
        let from = *starts.last().unwrap();
        if title_at(&s[at..], titles, db).is_some() && s[at..] >= s[from..i] {
            starts.push(at);
        }
    }
    let ends: Vec<usize> = starts.iter().skip(1).map(|x| x - 2).chain([s.len()]).collect();
    starts.into_iter().zip(ends).map(|(a, b)| citation(&s[a..b], titles, db)).collect()
}

/// What the file is, for the import window ("From ...").
pub(crate) fn made_by() -> &'static str {
    tr("a family record in plain text, written by Gilded Roots")
}

/// What a family record cannot give back, for the import report. `whole`: it is from 1.6 or later.
pub(crate) fn left_behind(whole: bool) -> Vec<String> {
    let mut v = vec![tr("This tree was rebuilt from a plain-text family record. The photos, documents and recordings themselves are not in the text; those still in the media folder were joined up again.").to_string()];
    if !whole {
        v.push(tr("This record was written by version 1.5, which left out which fact each source is about, divorces and other family events, DNA results, the notepad, the journal, to-dos and albums. If a backup or the GEDCOM file saved with the record still opens, use that instead.").to_string());
    }
    v
}

/// Where the files a rebuilt tree names can be found, everyone's own and those of families,
/// sources, albums and research: in the open tree's media folder, in the backup copy beside the
/// record, or in the media folder beside the backups folder the record is in.
pub(crate) fn find_files(db: &Db, record: &Path) -> Vec<(String, PathBuf)> {
    let dirs: Vec<PathBuf> = record.ancestors().skip(1).take(2).map(|d| d.join("media")).filter(|d| d.is_dir()).collect();
    let mut names: Vec<String> = crate::media::media_in_use(db).into_iter().filter(|f| is_media_name(f)).collect();
    names.sort();
    names
        .into_iter()
        .filter_map(|f| {
            let here = crate::storage::safe_media_path(&f)?;
            let there = dirs.iter().map(|d| match crate::mediafolders::media_folder_of(d, &f) {
                Some(folder) => crate::mediafolders::sub_dir(d, &folder).join(&f),
                None => d.join(&f),
            });
            let at = [here].into_iter().chain(there).find(|p| p.is_file())?;
            Some((f, at))
        })
        .collect()
}

/// Copies those files into the media folder of the tree now open, where they aren't there already.
/// (The program then puts each in the folder of the person it belongs to.)
pub(crate) fn bring_files(db: &Db, found: &[(String, PathBuf)], rep: &mut ImportReport) {
    rep.media_found = found.iter().filter(|(f, from)| mfile(f).is_file() || std::fs::copy(from, media_dir().join(f)).is_ok()).count();
    rep.media = crate::media::media_in_use(db).len();
    rep.media_missing = rep.media.saturating_sub(rep.media_found);
}

/// Saves the rebuilt tree as "Rebuilt from Family record 2026-12-23.ged" beside the record (never
/// over another file), so that other programs can read it too.
pub(crate) fn save_ged_beside(record: &Path, db: &Db) -> Result<PathBuf, String> {
    let dir = record.parent().unwrap_or(Path::new("."));
    let stem = record.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    let path = (1..).map(|n| dir.join(if n == 1 { format!("Rebuilt from {stem}.ged") } else { format!("Rebuilt from {stem} ({n}).ged") })).find(|p| !p.exists()).unwrap();
    atomic_write(&path, crate::gedcom::to_ged(db).as_bytes()).map_err(|e| io_msg(&e))?;
    Ok(path)
}

impl App {
    /// File > Backups > Rebuild a tree from a family record: choose one, then the import window.
    pub(crate) fn rebuild_pick(&mut self) {
        let Some(path) = rfd::FileDialog::new().set_title(tr("Choose a family record (Family record <date>.txt)")).set_directory(data_dir().join("backups")).add_filter("Text", &["txt"]).pick_file() else { return };
        let ok = std::fs::read(&path).map(|b| is_record(&String::from_utf8_lossy(&b))).unwrap_or(false);
        if !ok {
            self.status = tr("This is not a family record written by Gilded Roots.").to_string();
            self.notice = Some(self.status.clone());
            return;
        }
        self.open_import(&path);
        if self.x.import.is_none() {
            self.notice = Some(self.status.clone());
        }
    }
}

/// What differs between a tree and the one rebuilt from its record (empty when nothing does).
#[cfg(test)]
pub(crate) fn compare(a: &Db, b: &Db, tags: bool) -> String {
    use std::fmt::Write;
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    let mut eg: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    let mut miss = |what: &'static str, s: String| {
        *counts.entry(what).or_default() += 1;
        let v = eg.entry(what).or_default();
        if v.len() < 4 {
            v.push(s);
        }
    };
    let norm = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    for (id, p) in &a.people {
        let Some(q) = b.people.get(id) else {
            miss("person missing", format!("[{id}]"));
            continue;
        };
        if styled_name_as(p, 0) != styled_name_as(q, 0) {
            miss("name", format!("[{id}] {:?} / {:?}", styled_name_as(p, 0), styled_name_as(q, 0)));
        }
        if norm(&p.given) != norm(&q.given) || norm(&p.surname) != norm(&q.surname) {
            miss("given/surname split", format!("[{id}] {:?} {:?} / {:?} {:?}", p.given, p.surname, q.given, q.surname));
        }
        if (p.sex == "M" || p.sex == "F" || q.sex == "M" || q.sex == "F") && p.sex != q.sex {
            miss("sex", format!("[{id}]"));
        }
        if p.living != q.living {
            miss("living", format!("[{id}]"));
        }
        for (what, x, y) in [("birth", (&p.bd, &p.bp), (&q.bd, &q.bp)), ("christening", (&p.chd, &p.chp), (&q.chd, &q.chp)), ("death", (&p.dd, &p.dp), (&q.dd, &q.dp)), ("burial", (&p.bud, &p.bup), (&q.bud, &q.bup))] {
            if (show_date(x.0.trim()), norm(x.1)) != (show_date(y.0.trim()), norm(y.1)) {
                miss(what, format!("[{id}] {:?} {:?} / {:?} {:?}", x.0, x.1, y.0, y.1));
            }
        }
        if p.events.len() != q.events.len() {
            miss("number of events", format!("[{id}] {} / {}", p.events.len(), q.events.len()));
        } else {
            for (e, f) in p.events.iter().zip(&q.events) {
                let k = if e.kind.trim().is_empty() { "Other".to_string() } else { e.kind.trim().to_string() };
                if (k, norm(&e.val), show_date(e.date.trim()), norm(&e.place), norm(&e.note)) != (f.kind.clone(), norm(&f.val), f.date.clone(), norm(&f.place), norm(&f.note)) {
                    miss("event", format!("[{id}] {:?}|{:?}|{:?}|{:?}|{:?} / {:?}|{:?}|{:?}|{:?}|{:?}", e.kind, e.val, e.date, e.place, e.note, f.kind, f.val, f.date, f.place, f.note));
                }
            }
        }
        let pn = |d: &Db, id: u32| {
            let mut v: Vec<String> = Vec::new();
            if !d.people[&id].notes.trim().is_empty() {
                v.push(d.people[&id].notes.trim().to_string());
            }
            v.extend(d.people[&id].note_refs.iter().filter_map(|r| d.notes.get(r)).map(|n| n.text.trim().to_string()).filter(|t| !t.is_empty()));
            norm(&v.join("\n"))
        };
        if pn(a, *id) != pn(b, *id) {
            miss("notes", format!("[{id}]"));
        }
        let par = |d: &Db, id: u32| {
            let mut v: Vec<u32> = d.famc(id).and_then(|f| d.fams.get(&f)).map(|f| [f.h, f.w].into_iter().flatten().collect()).unwrap_or_default();
            v.sort();
            v
        };
        if par(a, *id) != par(b, *id) {
            miss("parents", format!("[{id}] {:?} / {:?}", par(a, *id), par(b, *id)));
        }
        let fams = |d: &Db, id: u32| {
            let mut v: Vec<(Option<u32>, String, String, Vec<u32>)> = d
                .fams_of(id)
                .iter()
                .filter_map(|f| d.fams.get(f))
                .map(|f| (if f.h == Some(id) { f.w } else { f.h }, show_date(f.md.trim()), norm(&f.mp), f.kids.clone()))
                .collect();
            v.sort();
            v
        };
        if fams(a, *id) != fams(b, *id) {
            miss("partners and children", format!("[{id}] {:?} / {:?}", fams(a, *id), fams(b, *id)));
        }
        let files = |p: &Person| p.media.iter().map(|m| m.file.clone()).filter(|f| !f.is_empty()).collect::<Vec<_>>();
        if files(p) != files(q) {
            miss("files", format!("[{id}]"));
        }
        let mut cs: Vec<String> = Vec::new();
        for c in [&p.contact.addr, &p.contact.phone, &p.contact.email] {
            if !c.trim().is_empty() {
                cs.push(norm(c));
            }
        }
        let mut ds: Vec<String> = Vec::new();
        for c in [&q.contact.addr, &q.contact.phone, &q.contact.email] {
            if !c.trim().is_empty() {
                ds.push(norm(c));
            }
        }
        cs.sort();
        ds.sort();
        if cs != ds {
            miss("contact", format!("[{id}] {cs:?} / {ds:?}"));
        }
        // sources with their pages, as the record lists them
        let st = |d: &Db, p: &Person| {
            let mut v: Vec<String> = crate::familyrecord::sources_line(d, &p.sources, false).into_iter().chain(p.events.iter().flat_map(|e| crate::familyrecord::sources_line(d, &e.cites, false))).map(|t| norm(&t)).collect();
            v.sort();
            v.dedup();
            v
        };
        // (the facts in one order)
        let facts = |d: &Db| {
            let mut v: Vec<String> = crate::familyrecord::sources_with_facts(d, *id, false)
                .iter()
                .map(|t| {
                    let (s, mut about) = facts_of(t);
                    about.sort();
                    norm(&format!("{s} {about:?}"))
                })
                .collect();
            v.sort();
            v
        };
        let (x, y) = if tags { (facts(a), facts(b)) } else { (st(a, p), st(b, q)) };
        if tags {
            let fe = |d: &Db| {
                let mut v: Vec<String> = d.fams_of(*id).iter().filter_map(|f| d.fams.get(f)).flat_map(|f| f.events.iter()).map(|e| norm(&format!("{}|{}|{}|{}|{}", e.kind, e.val, show_date(&e.date), e.place, e.note))).collect();
                v.sort();
                v
            };
            if fe(a) != fe(b) {
                miss("family events", format!("[{id}] {:?} / {:?}", fe(a), fe(b)));
            }
            let vn = |p: &Person| crate::familyrecord::VITALS[1..].iter().map(|(t, _)| p.fx.get(*t).map(|e| norm(&e.note)).unwrap_or_default()).collect::<Vec<_>>();
            if vn(p) != vn(q) {
                miss("notes on facts", format!("[{id}] {:?} / {:?}", vn(p), vn(q)));
            }
            if p.portrait != q.portrait {
                miss("profile photo", format!("[{id}] {:?} / {:?}", p.portrait, q.portrait));
            }
        }
        if x != y {
            let only = |x: &[String], y: &[String]| x.iter().filter(|t| !y.contains(t)).cloned().collect::<Vec<_>>();
            miss("sources", format!("[{id}] {:?} / {:?}", only(&x, &y), only(&y, &x)));
        }
    }
    if tags {
        // and nothing at all left over
        for l in crate::recordrest::other_details(a, b) {
            miss("left over", l);
        }
        if a.bookmarks != b.bookmarks {
            miss("bookmarks", format!("{:?} / {:?}", a.bookmarks, b.bookmarks));
        }
        let gr = |d: &Db| d.groups.iter().map(|g| (g.name.clone(), g.ids.clone())).collect::<Vec<_>>();
        if gr(a) != gr(b) {
            miss("groups", format!("{:?} / {:?}", gr(a), gr(b)));
        }
        let rs = |d: &Db| d.research.iter().map(|r| (norm(&r.title), r.file.clone(), r.date.clone(), r.people.clone(), r.tags.clone(), norm(&r.text), r.kind)).collect::<Vec<_>>();
        for (x, y) in rs(a).iter().zip(rs(b).iter()).filter(|(x, y)| x != y) {
            miss("research files", format!("{x:?} / {y:?}"));
        }
        if a.research.len() != b.research.len() {
            miss("research files", format!("{} / {}", a.research.len(), b.research.len()));
        }
    }
    if b.people.len() != a.people.len() {
        miss("people count", format!("{} / {}", a.people.len(), b.people.len()));
    }
    let mut o = String::new();
    for (k, n) in &counts {
        let _ = writeln!(o, "{k}: {n}");
        for e in &eg[k] {
            let _ = writeln!(o, "    {e}");
        }
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_and_places_are_told_apart() {
        assert_eq!(when_where("6 Nov 1976, North Platte, Nebraska, USA"), ("6 Nov 1976".into(), "North Platte, Nebraska, USA".into()));
        assert_eq!(when_where("about 1870, Indiana"), ("about 1870".into(), "Indiana".into()));
        assert_eq!(when_where("1861-1871, Bathurst"), ("1861-1871".into(), "Bathurst".into()));
        assert_eq!(when_where("January 27, 1935, Paxton"), ("January 27, 1935".into(), "Paxton".into()));
        assert_eq!(when_where("Lincoln, Lancaster County"), ("".into(), "Lincoln, Lancaster County".into()));
        assert_eq!(when_where("1565"), ("1565".into(), "".into()));
        for (t, d, p) in [
            ("7 März 1805, Eschelbronn, Baden", "7 März 1805", "Eschelbronn, Baden"),
            ("21 Okt 1854, Germany", "21 Okt 1854", "Germany"),
            ("186?, Vintjärn, Sweden", "186?", "Vintjärn, Sweden"),
            ("Wed, Jun 8, 1932, Lincoln, Nebraska", "Wed, Jun 8, 1932", "Lincoln, Nebraska"),
            ("1834-1857; 1864-1875, Delaware, New York", "1834-1857; 1864-1875", "Delaware, New York"),
            ("1891, 1892, Fremont City, NE", "1891, 1892", "Fremont City, NE"),
            ("1837, , Erie, Pennsylvania", "1837", ", Erie, Pennsylvania"),
            ("3 APR 1791, ,,, Denmark", "3 APR 1791", ",,, Denmark"),
            ("12 mai 1801, Lyon", "12 mai 1801", "Lyon"),
            ("March, Cambridgeshire", "", "March, Cambridgeshire"),
            ("12 Marion Street, Omaha", "", "12 Marion Street, Omaha"),
        ] {
            assert_eq!(when_where(t), (d.to_string(), p.to_string()), "{t}");
        }
    }

    /// The photos named in a record are found in the backup copy or the media folder, in whichever
    /// person's folder they are, for people, families, albums and research alike.
    #[test]
    fn files_are_found_beside_the_record() {
        let dir = std::env::temp_dir().join(format!("gr-find-{}", std::process::id()));
        let own = dir.join("media/Lee, Ann (1)/Photos");
        std::fs::create_dir_all(&own).unwrap();
        std::fs::create_dir_all(dir.join("backups/media")).unwrap();
        std::fs::write(own.join("9797482695292-1-ann.jpg"), "a").unwrap();
        std::fs::write(dir.join("backups/media/9797482695292-2-wedding.jpg"), "b").unwrap();
        std::fs::write(dir.join("media/9797482695292-3-will.pdf"), "c").unwrap();
        let m = |f: &str| Media { file: f.into(), ..Default::default() };
        let mut db = Db::default();
        db.people.insert(1, Person { media: vec![m("9797482695292-1-ann.jpg"), m("9797482695292-9-lost.jpg")], ..Default::default() });
        db.fams.insert(1, Family { h: Some(1), media: vec![m("9797482695292-2-wedding.jpg")], ..Default::default() });
        db.research.push(crate::research::ResearchItem { file: "9797482695292-3-will.pdf".into(), ..Default::default() });
        let found = find_files(&db, &dir.join("backups/Family record 2026-12-22.txt"));
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(found.iter().map(|f| f.0.as_str()).collect::<Vec<_>>(), ["9797482695292-1-ann.jpg", "9797482695292-2-wedding.jpg", "9797482695292-3-will.pdf"]);
        assert!(found[0].1.ends_with("Lee, Ann (1)/Photos/9797482695292-1-ann.jpg"));
    }

    #[test]
    fn names_are_split_by_their_heading() {
        assert_eq!(split_person_name("Doyle Gene McIntosh Jr", "MCINTOSH"), ("Doyle Gene".into(), "McIntosh".into(), "Jr".into(), "".into()));
        assert_eq!(split_person_name("MCINTOSH, Doyle Gene, Jr", "MCINTOSH"), ("Doyle Gene".into(), "MCINTOSH".into(), "Jr".into(), "".into()));
        assert_eq!(split_person_name("Mary Ann van der Berg (née Smith)", "VAN DER BERG"), ("Mary Ann".into(), "van der Berg".into(), "".into(), "Smith".into()));
        assert_eq!(split_person_name("Unnamed", ""), ("".into(), "".into(), "".into(), "".into()));
    }

    /// A record as 1.5 wrote it: run-on lines at the same indent, sources run together.
    const OLD: &str = "FAMILY RECORD: MILLER FAMILY\nWritten by Gilded Roots on 2026-12-22. 3 people, 1 families.\n\n\
============================================================================================\n\
ANCESTORS OF THE HOME PERSON (Ahnentafel: the father of no. n is 2n, the mother 2n+1)\n\
============================================================================================\n\nGeneration 1\n  1. Karl Miller [7]\n\n\
============================================================================================\nEVERYONE, BY SURNAME\n\
============================================================================================\n\n---- MILLER ----\n\n\
Anna Miller [9] (female)\n  Born: 7 März 1805, Eschelbronn, Baden\n  Death (additional)\n  Married Karl Miller [8] (1800-)\n      Children: Karl Miller [7]\n\n\
Karl Miller [8] (male)\n  Born: 1800\n  Married Anna Miller [9] (1805-)\n      Children: Karl Miller [7]\n\n\
Karl Miller [7] (male)\n\
\x20 Residence (1910, San Francisco Assembly District 37, San Francisco, California, USA).\n  Occupation: Grocer; Marital Status: Married\n\
\x20 Occupation: Retired from the railroad\n  Age 60, 30 years of service\n  Watchman (28 March 1951, Hornell, New York)\n\
\x20 Mission (1995-1997, San Fernando). Entered in November.\n  \n  Valencia - 4 mo.\n  Palmdale - 5 mo.\n\
\x20 Parents: Karl Miller [8] (1800-) and Anna Miller [9] (1805-)\n\
\x20 Sources: 1910 United States Federal Census, Year: 1910; Census Place: San Francisco; Roll:\n  T624_98; U.S. City Directories, 1821-1989; U.S., Find A Grave Index, 1600s-Current\n\n\
============================================================================================\nSOURCES\n\
============================================================================================\n\
\x20 U.S. City Directories, 1821-1989. Ancestry.com\n  1910 United States Federal Census. Ancestry.com\n  U.S., Find A Grave Index, 1600s-Current. Ancestry.com\n\n(end of the family record)\n";

    #[test]
    fn a_record_from_before_1_6_is_read() {
        let (db, _) = to_db(OLD).unwrap();
        assert_eq!((db.people.len(), db.fams.len(), db.sources.len(), db.home), (3, 1, 3, Some(7)));
        let k = &db.people[&7];
        let ev: Vec<(&str, &str, &str, &str)> = k.events.iter().map(|e| (e.kind.as_str(), e.val.as_str(), e.date.as_str(), e.note.as_str())).collect();
        assert_eq!(ev, [
            ("Residence", "", "1910", "Occupation: Grocer; Marital Status: Married"),
            ("Occupation", "Retired from the railroad\nAge 60, 30 years of service\nWatchman", "28 March 1951", ""),
            ("Mission", "", "1995-1997", "Entered in November.\n\nValencia - 4 mo.\nPalmdale - 5 mo."),
        ]);
        let c: Vec<(&str, &str)> = k.sources.iter().map(|c| (c.text.as_str(), c.page.as_str())).collect();
        assert_eq!(c, [("1910 United States Federal Census", "Year: 1910; Census Place: San Francisco; Roll: T624_98"), ("U.S. City Directories, 1821-1989", ""), ("U.S., Find A Grave Index, 1600s-Current", "")]);
        assert_eq!((db.people[&9].bd.as_str(), db.people[&9].events[0].kind.as_str()), ("7 März 1805", "Death (additional)"));
        let f = db.fams.values().next().unwrap();
        assert_eq!((f.h, f.w, f.kids.clone()), (Some(8), Some(9), vec![7]));
    }

    /// Whatever language it was written in, it is read, and facts get their English names back.
    #[test]
    fn a_record_in_any_language_comes_back() {
        let mut db = crate::sample::sample_family();
        let id = *db.people.keys().next().unwrap();
        let p = db.people.get_mut(&id).unwrap();
        p.events.push(Event { kind: "Death (additional)".into(), date: "1901".into(), note: "One.\n\nTwo: a long second paragraph that runs on well past the end of the line, so that it has to be wrapped (twice).".into(), ..Default::default() });
        p.contact.addr = "1 Main Street\nOmaha, Nebraska".into();
        p.nick = "Bud".into();
        // a source about several facts, one about the second of two alike, and one about a marriage
        db.sources.insert(900, SourceRec { title: "St. Mary's register, 1880-1901".into(), author: "Parish".into(), publ: "Leeds".into(), ..Default::default() });
        let cite = |page: &str| Source { sid: Some(900), text: "St. Mary's register, 1880-1901".into(), page: page.into(), ..Default::default() };
        let p = db.people.get_mut(&id).unwrap();
        for _ in 0..2 {
            p.events.push(Event { kind: "Residence".into(), date: "1900".into(), place: "Leeds".into(), ..Default::default() });
        }
        p.events.last_mut().unwrap().cites.push(cite("p. 4; line 2"));
        p.fx.entry("NAME".into()).or_default().cites.push(cite("p. 4; line 2"));
        p.fx.entry("BIRT".into()).or_default().note = "Born at home.\n\nThe midwife was Mrs. Lee.".into();
        p.sources.push(Source { about: "Death".into(), ..cite("p. 9") });
        p.sources.push(cite("p. 9"));
        p.media.push(Media { file: "1797482695292-27-Bud.jpg".into(), ..Default::default() });
        p.portrait = "1797482695292-27-Bud.jpg".into();
        let fid = *db.fams.iter().find(|(_, f)| f.h.is_some() && f.w.is_some()).unwrap().0;
        let f = db.fams.get_mut(&fid).unwrap();
        f.mx.cites.push(cite("p. 12"));
        f.events.push(Event { kind: "Divorce".into(), date: "1910".into(), place: "Leeds".into(), cites: vec![cite("p. 30")], ..Default::default() });
        db.bookmarks = vec![id];
        db.groups.push(Group { name: "Leeds: the first families".into(), ids: db.people.keys().copied().take(30).collect(), ..Default::default() });
        db.research.push(crate::research::ResearchItem { id: 1, title: "Letter home".into(), file: "1797482695292-28-letter.pdf".into(), kind: crate::research::rkind_of("letter.pdf"), date: "3 May 1899".into(), people: vec![id], tags: vec!["Leeds".into()], text: "Dear all,\nwe have arrived.".into(), ..Default::default() });
        for l in crate::i18n::offered() {
            let text = crate::i18n::with_language(l.0, || crate::familyrecord::family_record(&db));
            assert_eq!(language_of(&text), Some(l.0));
            let (back, _) = to_db(&text).unwrap();
            let report = compare(&db, &back, true);
            assert!(report.trim().is_empty(), "{}: {report}", l.2);
            let notes = |d: &Db| d.people[&id].events.iter().map(|e| e.note.clone()).collect::<Vec<_>>();
            assert_eq!(notes(&back), notes(&db));
            let r = back.people[&id].events.last().unwrap();
            assert_eq!((r.cites.len(), r.cites[0].page.as_str()), (1, "p. 4; line 2"), "the second of the two");
            let f = back.fams.values().find(|f| !f.mx.cites.is_empty()).unwrap();
            assert_eq!((f.mx.cites.len(), f.events.last().unwrap().cites.len()), (1, 1), "once, though both partners list them");
            assert_eq!((back.people[&id].nick.as_str(), &back.people[&id].contact.addr), ("Bud", &db.people[&id].contact.addr), "{}", l.2);
        }
    }

    /// File > Import takes a record: whole, with what to know about it, and a GEDCOM file beside it.
    #[test]
    fn a_record_can_be_imported() {
        let dir = std::env::temp_dir().join(format!("gr-rebuild-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("Family record 2026-12-22.txt");
        // as Windows writes it
        std::fs::write(&f, OLD.replace('\n', "\r\n")).unwrap();
        let src = load_import(&f).unwrap();
        assert!(src.rebuilt);
        let (db, rep) = parse_import(&src, &ImportChoices::default(), false);
        assert_eq!((rep.people, rep.families, rep.warnings.len()), (3, 1, 2));
        let a = save_ged_beside(&f, &db).unwrap();
        let b = save_ged_beside(&f, &db).unwrap();
        assert!(a != b && a.ends_with("Rebuilt from Family record 2026-12-22.ged"));
        let (again, _) = read_ged_file(&a).unwrap();
        assert_eq!((again.people.len(), again.fams.len(), again.sources.len()), (3, 1, 3));
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(plain_file_name("1797482695292-27-01_Letter.pdf"), "01_Letter.pdf");
        assert_eq!(plain_file_name("letter-1890.jpg"), "letter-1890.jpg");
    }

    #[test]
    fn events_come_apart() {
        let k = Kinds::new(&[]);
        let e = event("Residence (1900, Palmyra, Otoe, Nebraska, USA). Marital Status: Married", &k);
        assert_eq!((e.kind.as_str(), e.date.as_str(), e.place.as_str(), e.note.as_str()), ("Residence", "1900", "Palmyra, Otoe, Nebraska, USA", "Marital Status: Married"));
        let e = event("Occupation: Union Pacific Railroad (UP) (North Platte)", &k);
        assert_eq!((e.val.as_str(), e.place.as_str()), ("Union Pacific Railroad (UP)", "North Platte"));
    }

    /// A tree written as a family record and read back has the same people, facts and families.
    #[test]
    fn a_tree_comes_back_from_its_family_record() {
        let db = crate::sample::sample_family();
        let text = crate::familyrecord::family_record(&db);
        let (back, _) = to_db(&text).unwrap();
        let report = compare(&db, &back, true);
        assert!(report.trim().is_empty(), "{report}");
    }

    /// The same with a real tree: GR_RECORD_JSON=<tree.json>, and optionally GR_RECORD_TXT=<a
    /// family record written from it>.
    #[test]
    #[ignore]
    fn a_real_tree_comes_back() {
        let Some(p) = std::env::var_os("GR_RECORD_JSON") else { return };
        let mut db: Db = serde_json::from_slice(&std::fs::read(p).unwrap()).unwrap();
        crate::gedcom::migrate(&mut db);
        let text = match std::env::var_os("GR_RECORD_TXT") {
            Some(t) => std::fs::read_to_string(t).unwrap(),
            None => crate::familyrecord::family_record(&db),
        };
        let t0 = std::time::Instant::now();
        let (back, n) = to_db(&text).unwrap();
        println!("read {} people in {:?}, {} lines skipped", n.people, t0.elapsed(), n.skipped_lines);
        if let Some(p) = std::env::var_os("GR_BACK") {
            std::fs::write(p, serde_json::to_vec(&back).unwrap()).unwrap();
        }
        println!("{}", compare(&db, &back, std::env::var_os("GR_RECORD_TXT").is_none()));
    }
}
