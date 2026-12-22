//! What to look for next about a person: the facts still missing, the censuses they should be in,
//! and the other records that people of their time and place left. Worked out from what the tree
//! already says, on this computer; nothing is sent anywhere until a search is opened.

use super::*;

/// One thing worth looking for.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Clue {
    /// Names it for good, so one set aside stays so: "death", "census US 1900".
    pub(crate) key: String,
    pub(crate) kind: Kind,
    pub(crate) text: String,
    /// What helps to find it: their age then, where they lived, who is on the same page.
    pub(crate) why: String,
    /// The search for it on a website.
    pub(crate) link: Option<(&'static str, String)>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Kind {
    Missing,
    Census,
    Record,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Land {
    Us,
    Uk,
    Canada,
    Ireland,
    Norway,
    /// A country whose censuses are not known here.
    Other,
}

/// The censuses that name people and can be looked up now. (Nearly all of the US census of 1890 was
/// lost, as were the Irish ones before 1901.)
pub(crate) const CENSUSES: [(Land, &[i32]); 5] = [
    (Land::Us, &[1850, 1860, 1870, 1880, 1900, 1910, 1920, 1930, 1940, 1950]),
    (Land::Uk, &[1841, 1851, 1861, 1871, 1881, 1891, 1901, 1911, 1921]),
    (Land::Canada, &[1851, 1861, 1871, 1881, 1891, 1901, 1906, 1911, 1916, 1921, 1931]),
    (Land::Ireland, &[1901, 1911, 1926]),
    (Land::Norway, &[1801, 1865, 1875, 1891, 1900, 1910, 1920]),
];

/// FamilySearch's number for each US census.
const US_SETS: [(i32, u32); 9] = [(1850, 1401638), (1860, 1473181), (1870, 1438024), (1880, 1417683), (1900, 1325221), (1910, 1727033), (1920, 1488411), (1930, 1810731), (1940, 2000219)];

const PROVINCES: [&str; 14] = ["ontario", "quebec", "nova scotia", "new brunswick", "manitoba", "saskatchewan", "alberta", "british columbia", "prince edward island", "newfoundland", "yukon", "northwest territories", "upper canada", "lower canada"];
const ABROAD: [&str; 48] = [
    "germany", "prussia", "bavaria", "france", "italy", "spain", "portugal", "sweden", "denmark", "finland", "iceland", "netherlands", "holland", "belgium", "switzerland", "austria", "hungary", "bohemia", "poland",
    "russia", "ukraine", "greece", "turkey", "japan", "china", "korea", "india", "mexico", "brazil", "argentina", "chile", "cuba", "australia", "new zealand", "south africa", "philippines", "romania", "croatia",
    "serbia", "slovakia", "slovenia", "czech republic", "czechoslovakia", "lithuania", "latvia", "estonia", "luxembourg", "at sea",
];

/// The country a place is in, when its name says so.
fn land(place: &str) -> Option<Land> {
    let last = place.rsplit(',').map(str::trim).find(|s| !s.is_empty())?;
    let l = last.trim_end_matches('.').to_lowercase();
    if crate::placedata::US_NAMES.iter().any(|n| n.eq_ignore_ascii_case(last)) || crate::placedata::US_STATES.iter().any(|(c, n)| n.to_lowercase() == l || (*c == last && place.contains(','))) {
        return Some(Land::Us);
    }
    // (Utah Territory, Dakota Territory)
    if l.ends_with(" territory") {
        return Some(Land::Us);
    }
    Some(match l.as_str() {
        "england" | "scotland" | "wales" | "united kingdom" | "uk" | "u.k" | "great britain" | "isle of man" => Land::Uk,
        "ireland" | "northern ireland" | "republic of ireland" | "eire" | "irish free state" => Land::Ireland,
        "canada" => Land::Canada,
        "norway" | "norge" | "noreg" => Land::Norway,
        x if PROVINCES.contains(&x) => Land::Canada,
        x if ABROAD.contains(&x) => Land::Other,
        _ => return None,
    })
}

fn prairie(place: &str) -> bool {
    let p = place.to_lowercase();
    ["manitoba", "saskatchewan", "alberta"].iter().any(|x| p.contains(x))
}

/// In the six counties of Northern Ireland, whose census of 1926 did not survive.
fn northern(place: &str) -> bool {
    const SIX: [&str; 7] = ["antrim", "armagh", "down", "fermanagh", "londonderry", "derry", "tyrone"];
    let p = place.to_lowercase();
    p.split(',').map(|x| x.trim().trim_start_matches("county ").trim_start_matches("co. ").trim_start_matches("co ")).any(|x| x == "northern ireland" || x == "belfast" || SIX.contains(&x))
}

/// "About 34 years old then", or for the very young "Under a year old then".
fn age_then(n: i32) -> String {
    match n {
        ..=0 => crate::i18n::tr("Under a year old then").to_string(),
        1 => crate::i18n::tr("About 1 year old then").to_string(),
        n => crate::i18n::trf("About {} years old then", &["About ", " years old then"], &[n.to_string()]),
    }
}

/// Whether some words speak of the census of a year: the two close together.
pub(crate) fn tells_census(text: &str, y: &str) -> bool {
    const WORDS: [&str; 9] = ["census", "censo", "censimento", "recensement", "volksz", "volkstelling", "folketelling", "folket\u{00E6}lling", "folkr\u{00E4}kning"];
    text.match_indices(y).any(|(i, _)| {
        let alone = !text[..i].ends_with(|c: char| c.is_ascii_digit()) && !text[i + y.len()..].starts_with(|c: char| c.is_ascii_digit());
        let mut a = i.saturating_sub(60);
        while !text.is_char_boundary(a) {
            a -= 1;
        }
        let mut b = (i + 64).min(text.len());
        while !text.is_char_boundary(b) {
            b += 1;
        }
        alone && WORDS.iter().any(|w| text[a..b].contains(w))
    })
}

fn yr(date: &str) -> Option<i32> {
    crate::reports::parse_date(date).0
}

/// What the tree says about one person, gathered once.
struct Known {
    /// Every text that could name a record: sources, pictures, research files, tasks and notes.
    texts: Vec<String>,
    /// Events by kind, with their year.
    events: Vec<(String, Option<i32>)>,
}

impl Known {
    fn census(&self, y: i32) -> bool {
        self.events.iter().any(|(k, e)| *e == Some(y) && (k == "Census" || k == "Residence")) || self.texts.iter().any(|t| tells_census(t, &y.to_string()))
    }
    fn says(&self, words: &[&str]) -> bool {
        self.texts.iter().any(|t| words.iter().any(|w| t.contains(w)))
    }
    fn has(&self, kinds: &[&str]) -> bool {
        self.events.iter().any(|(k, _)| kinds.contains(&k.as_str()))
    }
}

impl Db {
    fn known(&self, ix: &Idx, id: u32) -> Known {
        let mut k = Known { texts: Vec::new(), events: Vec::new() };
        let Some(p) = self.people.get(&id) else { return k };
        let pic = |m: &Media| format!("{} {}", m.caption, m.name).to_lowercase();
        let cite = |c: &Source| {
            let title = c.sid.and_then(|s| self.sources.get(&s)).map(|s| format!("{} {}", s.title, s.abbr)).unwrap_or_default();
            let mut t = format!("{title} {} {}", c.text, c.page).to_lowercase();
            c.media.iter().for_each(|m| {
                t.push(' ');
                t.push_str(&pic(m));
            });
            t
        };
        let fams: Vec<&Family> = ix.partner_in.get(&id).into_iter().flatten().filter_map(|f| self.fams.get(f)).collect();
        k.texts.extend(p.sources.iter().chain(p.fx.values().flat_map(|e| &e.cites)).chain(p.events.iter().flat_map(|e| &e.cites)).chain(p.alt_names.iter().flat_map(|a| &a.cites)).map(cite));
        k.texts.extend(fams.iter().flat_map(|f| f.cites.iter().chain(&f.mx.cites).chain(f.events.iter().flat_map(|e| &e.cites))).map(cite));
        k.texts.extend(p.media.iter().map(pic));
        k.texts.extend(p.todos.iter().map(|t| t.text.to_lowercase()));
        k.texts.extend(p.events.iter().map(|e| format!("{} {} {}", e.kind, e.val, e.note).to_lowercase()));
        k.texts.push(p.notes.to_lowercase());
        k.texts.extend(self.research.iter().filter(|r| r.people.contains(&id) || r.facts.iter().any(|f| f.0 == id)).map(|r| format!("{} {} {}", r.title, r.name, r.tags.join(" ")).to_lowercase()));
        k.events.extend(p.events.iter().chain(fams.iter().flat_map(|f| &f.events)).map(|e| (e.kind.clone(), yr(&e.date))));
        k
    }

    /// Where they were, and when, in order of time.
    fn whereabouts(&self, ix: &Idx, id: u32) -> Vec<(i32, String)> {
        let Some(p) = self.people.get(&id) else { return Vec::new() };
        let mut v: Vec<(i32, String)> = Vec::new();
        let mut add = |date: &str, place: &str| {
            if let Some(y) = yr(date).filter(|_| !place.trim().is_empty()) {
                v.push((y, place.trim().to_string()));
            }
        };
        add(&p.bd, &p.bp);
        add(&p.chd, &p.chp);
        p.events.iter().for_each(|e| add(&e.date, &e.place));
        for f in ix.partner_in.get(&id).into_iter().flatten().filter_map(|f| self.fams.get(f)) {
            add(&f.md, &f.mp);
            f.events.iter().for_each(|e| add(&e.date, &e.place));
            f.kids.iter().filter_map(|k| self.people.get(k)).for_each(|k| add(&k.bd, &k.bp));
        }
        // (a child lived where the brothers and sisters were born)
        if let Some(b) = yr(&p.bd).or(yr(&p.chd)) {
            for f in ix.child_of.get(&id).into_iter().flatten().filter_map(|f| self.fams.get(f)) {
                f.kids.iter().filter(|k| **k != id).filter_map(|k| self.people.get(k)).filter(|k| yr(&k.bd).is_some_and(|y| (b..b + 16).contains(&y))).for_each(|k| add(&k.bd, &k.bp));
            }
        }
        add(&p.dd, &p.dp);
        v.sort_by_key(|x| x.0);
        v
    }

    /// What to look for next about someone. `all` brings back what was set aside too.
    pub(crate) fn clues(&self, id: u32, all: bool) -> Vec<Clue> {
        use crate::i18n::{tr, trf};
        let Some(p) = self.people.get(&id) else { return Vec::new() };
        let ix = self.index();
        let known = self.known(&ix, id);
        let mut out: Vec<Clue> = Vec::new();
        let empty = |s: &str| s.trim().is_empty();
        let born = yr(&p.bd).or(yr(&p.chd));
        let died = yr(&p.dd).or(yr(&p.bud));
        let now = crate::reports::current_year();
        let fams: Vec<&Family> = self.fams_of_ix(&ix, id).iter().filter_map(|f| self.fams.get(f)).collect();
        // Many trees never say who is living, so without a word of a death only age tells: nobody who
        // may be alive is asked for a death date. With no birth year, it is guessed from the family.
        let age = {
            let kid = fams.iter().flat_map(|f| &f.kids).filter_map(|k| self.people.get(k)).filter_map(|k| yr(&k.bd)).min().map(|y| y - 25);
            let wed = fams.iter().filter_map(|f| yr(&f.md)).min().map(|y| y - 23);
            born.or(kid).or(wed).map(|b| now - b)
        };
        let told = [&p.dd, &p.bud, &p.dp, &p.bup].iter().any(|s| !empty(s)) || p.fx.contains_key("DEAT") || p.fvals.contains_key("DEAT") || p.fx.contains_key("BURI");
        let dead = told || age.is_some_and(|a| a > 110) || (!p.living && age.is_none_or(|a| a > 95));
        let (father, mother) = self.parents_ix(&ix, id);
        let label = |i: u32| self.people.get(&i).map(display_name).unwrap_or_default();
        let sites = tools::search_links(p);
        let site = |name: &str| sites.iter().find(|s| s.0.starts_with(name)).cloned();
        let named = !empty(&p.surname);
        let fs = || site("FamilySearch").filter(|_| named);
        let grave = || site("Find a Grave").filter(|_| named);
        let mut miss = |key: &str, text: &str, why: String, link: Option<(&'static str, String)>| out.push(Clue { key: key.into(), kind: Kind::Missing, text: text.into(), why, link });

        // the facts themselves
        if empty(&p.bd) {
            let why = if empty(&p.chd) { String::new() } else { trf("Christened {}", &["Christened ", ""], std::slice::from_ref(&p.chd)) };
            miss("birth date", tr("No birth date"), why, fs());
        } else if crate::reports::parse_date(&p.bd).1.is_none() {
            miss("birth day", tr("Only the year of birth is known"), p.bd.clone(), fs());
        }
        if empty(&p.bp) && empty(&p.chp) {
            miss("birth place", tr("No birth place"), String::new(), fs());
        }
        if dead {
            if empty(&p.dd) {
                let last = self.whereabouts(&ix, id).last().map(|(y, at)| trf("Last known in {}, {}", &["Last known in ", ", ", ""], &[y.to_string(), at.clone()]));
                let why = if empty(&p.bud) { last.unwrap_or_default() } else { trf("Buried {}", &["Buried ", ""], std::slice::from_ref(&p.bud)) };
                miss("death date", tr("No death date"), why, grave().or_else(fs));
            } else if crate::reports::parse_date(&p.dd).1.is_none() && yr(&p.dd).is_some() {
                miss("death day", tr("Only the year of death is known"), p.dd.clone(), grave().or_else(fs));
            }
            if empty(&p.dp) && !empty(&p.dd) {
                miss("death place", tr("No death place"), String::new(), grave().or_else(fs));
            }
            if empty(&p.bup) && !empty(&p.dd) && !known.says(&["cremat"]) {
                miss("burial", tr("No burial place"), String::new(), grave());
            }
        }
        match (father, mother) {
            (None, None) => miss("parents", tr("No parents"), if dead { tr("A death record, marriage record or obituary often names them").into() } else { String::new() }, fs()),
            (None, Some(m)) => miss("father", tr("No father"), trf("Mother: {}", &["Mother: ", ""], &[label(m)]), fs()),
            (Some(f), None) => miss("mother", tr("No mother"), trf("Father: {}", &["Father: ", ""], &[label(f)]), fs()),
            _ => {}
        }
        for f in fams.iter().filter(|_| dead) {
            let other = if f.h == Some(id) { f.w } else { f.h };
            match other {
                Some(o) if empty(&f.md) && !matches!(f.kind.as_str(), "Not married" | "Partners" | "Unmarried" | "Friends") => {
                    let first = f.kids.iter().filter_map(|k| self.people.get(k)).filter_map(|k| yr(&k.bd)).min();
                    let why = first.map(|y| trf("Their first known child was born in {}", &["Their first known child was born in ", ""], &[y.to_string()])).unwrap_or_default();
                    miss(&format!("marriage {o}"), &trf("No marriage date with {}", &["No marriage date with ", ""], &[label(o)]), why, fs());
                }
                None if !f.kids.is_empty() => {
                    let kid = f.kids.first().map(|k| label(*k)).unwrap_or_default();
                    miss(&format!("partner {}", f.kids[0]), &trf("The other parent of {}", &["The other parent of ", ""], &[kid]), String::new(), fs());
                }
                _ => {}
            }
        }
        // the main facts that nothing backs up
        if dead {
            let about = |tag: &str, word: &str| {
                let by_fact = p.fx.get(tag).is_some_and(|e| !e.cites.is_empty());
                by_fact || p.sources.iter().any(|s| s.about.eq_ignore_ascii_case(word) || s.about.is_empty())
            };
            let mut bare: Vec<&str> = Vec::new();
            if !empty(&p.bd) && !about("BIRT", "Birth") {
                bare.push(tr("Birth"));
            }
            if !empty(&p.dd) && !about("DEAT", "Death") {
                bare.push(tr("Death"));
            }
            if fams.iter().any(|f| !empty(&f.md) && f.cites.is_empty() && f.mx.cites.is_empty()) && !p.sources.iter().any(|s| s.about.is_empty() || s.about.eq_ignore_ascii_case("Marriage")) {
                bare.push(tr("Marriage"));
            }
            if !bare.is_empty() {
                miss("sources", tr("A source to prove it"), bare.join(", "), fs());
            }
        }

        // the censuses
        let at = self.whereabouts(&ix, id);
        let lands: Vec<(i32, Land)> = at.iter().filter_map(|(y, s)| Some((*y, land(s)?))).collect();
        if let Some(b) = born.filter(|_| dead) {
            // with no death date, as far as is likely
            let last = died.unwrap_or_else(|| at.last().map_or(0, |x| x.0).max(b + 70));
            for (l, years) in CENSUSES {
                for y in years.iter().copied().filter(|y| *y > b && *y < last) {
                    let before = lands.iter().rev().find(|x| x.0 <= y).map(|x| x.1);
                    let after = lands.iter().find(|x| x.0 >= y).map(|x| x.1);
                    let there = matches!((before, after), (Some(a), Some(c)) if a == l && c == l) || matches!((before, after), (Some(a), None) | (None, Some(a)) if a == l);
                    if !there || known.census(y) {
                        continue;
                    }
                    // the place they were in nearest to then
                    let near = at.iter().filter(|x| land(&x.1) == Some(l)).min_by_key(|x| (x.0 - y).abs());
                    if l == Land::Canada && (y == 1906 || y == 1916) && !near.is_some_and(|x| prairie(&x.1)) {
                        continue;
                    }
                    if l == Land::Ireland && y == 1926 && near.is_some_and(|x| northern(&x.1)) {
                        continue;
                    }
                    let n = y.to_string();
                    let text = match l {
                        Land::Us => trf("{} US census", &["", " US census"], std::slice::from_ref(&n)),
                        Land::Uk => trf("{} UK census", &["", " UK census"], std::slice::from_ref(&n)),
                        Land::Canada => trf("{} Canadian census", &["", " Canadian census"], std::slice::from_ref(&n)),
                        Land::Ireland => trf("{} Irish census", &["", " Irish census"], std::slice::from_ref(&n)),
                        _ => trf("{} Norwegian census", &["", " Norwegian census"], std::slice::from_ref(&n)),
                    };
                    let mut why = vec![age_then(y - b)];
                    if died.is_none() && y > at.last().map_or(0, |x| x.0) {
                        why.push(tr("if still living").into());
                    }
                    // someone of the household whose page is found already
                    let home = if y - b < 18 { [father, mother].into_iter().flatten().collect::<Vec<_>>() } else { fams.iter().filter(|f| yr(&f.md).is_none_or(|m| m <= y)).flat_map(|f| [f.h, f.w]).flatten().filter(|x| *x != id).collect() };
                    if let Some(h) = home.into_iter().find(|h| self.people.get(h).is_some_and(|x| yr(&x.dd).is_none_or(|d| d >= y)) && self.known(&ix, *h).census(y)) {
                        why.push(trf("already found for {}, so try the same page", &["already found for ", ", so try the same page"], &[label(h)]));
                    } else if let Some((wy, w)) = near {
                        why.push(trf("in {} in {}", &["in ", " in ", ""], &[w.clone(), wy.to_string()]));
                    }
                    let link = (named && l != Land::Ireland).then(|| census_link(p, y, b, l)).or_else(|| (l == Land::Ireland).then(|| ("National Archives of Ireland", "https://nationalarchives.ie/collections/search-the-census/".to_string())));
                    let code = match l { Land::Us => "US", Land::Uk => "UK", Land::Canada => "CA", Land::Ireland => "IE", _ => "NO" };
                    out.push(Clue { key: format!("census {code} {y}"), kind: Kind::Census, text, why: why.join(", "), link });
                }
            }
            out.sort_by_key(|c| (c.kind as u8, if c.kind == Kind::Census { c.key[10..].parse().unwrap_or(0) } else { 0 }));
        }

        // other records people of their time and place left
        if let (Some(b), true) = (born, dead) {
            let mut rec = |key: &str, text: &str, why: String| out.push(Clue { key: key.into(), kind: Kind::Record, text: text.into(), why, link: fs() });
            let in_us = |from: i32, to: i32| {
                let before = lands.iter().rev().find(|x| x.0 <= to).map(|x| x.1);
                let after = lands.iter().find(|x| x.0 >= from).map(|x| x.1);
                before == Some(Land::Us) && after.is_none_or(|a| a == Land::Us)
            };
            let alive = |y: i32| b < y && died.map_or(y - b < 80, |d| d > y);
            let age = |y: i32| age_then(y - b);
            let military = known.has(&["Military", "Military Service", "Military service", "Military Discharge"]);
            if p.sex == "M" {
                if (1820..=1847).contains(&b) && alive(1861) && in_us(1861, 1865) && !military && !known.says(&["civil war", "union army", "confederate", "infantry", "cavalry", "pension"]) {
                    rec("civil war", tr("Civil War service or pension records (1861-1865)"), age(1861));
                }
                if (1873..=1900).contains(&b) && alive(1918) && in_us(1917, 1918) && !known.says(&["wwi", "world war i ", "world war i,", "first world war", "world war 1", "draft registration", "draft card"]) {
                    rec("draft 1918", tr("World War I draft card (1917-1918)"), age(1917));
                }
                if (1878..=1922).contains(&b) && alive(1942) && in_us(1940, 1942) && !known.says(&["wwii", "world war ii", "second world war", "world war 2", "ww2"]) {
                    rec("draft 1942", tr("World War II draft card (1940-1942)"), age(1942));
                }
            }
            // born in one country, later in another
            let first = lands.first().map(|x| x.1);
            let new = lands.iter().find(|x| matches!(x.1, Land::Us | Land::Canada) && Some(x.1) != first);
            if let (Some(_), Some((y, to))) = (first.filter(|f| !(matches!(f, Land::Us | Land::Canada) && new.is_some_and(|n| n.1 == *f))), new) {
                if !known.has(&["Immigration", "Emigration", "Naturalization"]) && !known.says(&["passenger", "immigration", "emigration", "naturalization", "naturalisation", "ship"]) {
                    let home = at.iter().find(|x| land(&x.1) == first).map(|x| x.1.clone()).unwrap_or_default();
                    let there = if *to == Land::Us { tr("the United States") } else { tr("Canada") };
                    rec("immigration", tr("Passenger list or citizenship papers"), trf("From {}, in {} by {}", &["From ", ", in ", " by ", ""], &[home, there.to_string(), y.to_string()]));
                }
            }
            if let Some(d) = died.filter(|d| (1870..=now).contains(d) && d - b > 15) {
                if lands.last().is_some_and(|x| matches!(x.1, Land::Us | Land::Canada)) && !known.says(&["obituar", "funeral notice", "death notice"]) && !known.has(&["Obituary"]) {
                    rec("obituary", tr("Obituary in a newspaper"), trf("Died in {}", &["Died in ", ""], &[d.to_string()]));
                }
            }
        }
        // on the to-do list already, or set aside
        let todo: HashSet<String> = p.todos.iter().map(|t| t.text.trim().to_lowercase()).collect();
        out.retain(|c| !todo.contains(&c.text.to_lowercase()) && (all || !p.clue_off.contains(&c.key)));
        out
    }

    /// The home person's ancestors with censuses still to find, the most first: (person, years).
    pub(crate) fn census_gaps(&self, home: Option<u32>) -> Vec<(u32, Vec<String>)> {
        let Some(h) = home.filter(|h| self.people.contains_key(h)) else { return Vec::new() };
        let mut v: Vec<(u32, u32, Vec<String>)> = self.ancestors(h).into_iter().map(|(id, gen)| (gen, id, self.clues(id, false).into_iter().filter(|c| c.kind == Kind::Census).map(|c| c.key[10..].to_string()).collect::<Vec<_>>())).filter(|x| !x.2.is_empty()).collect();
        v.sort_by_key(|x| (x.0, x.1));
        v.into_iter().map(|(_, id, y)| (id, y)).collect()
    }
}

/// A search of one census year for someone on FamilySearch.
fn census_link(p: &Person, y: i32, born: i32, l: Land) -> (&'static str, String) {
    use crate::tools::enc;
    let given = p.given.split_whitespace().next().unwrap_or("");
    // (a wife is found under her married name as often as not, so the place is left to the person)
    let mut u = format!("https://www.familysearch.org/search/record/results?q.givenName={}&q.surname={}&q.birthLikeDate.from={}&q.birthLikeDate.to={}", enc(given), enc(&p.surname), born - 3, born + 3);
    match US_SETS.iter().find(|s| l == Land::Us && s.0 == y) {
        Some((_, set)) => u.push_str(&format!("&f.collectionId={set}")),
        None => u.push_str(&format!("&q.residenceDate.from={y}&q.residenceDate.to={y}")),
    }
    ("FamilySearch (free)", u)
}

impl App {
    /// "What to look for next" on a person's Research tab.
    pub(crate) fn clue_panel(&mut self, ui: &mut egui::Ui, id: u32) {
        let tr = crate::i18n::tr;
        if self.x.clues.as_ref().map(|c| (c.0, c.1)) != Some((self.x.data_ver, id)) {
            self.x.clues = Some((self.x.data_ver, id, std::sync::Arc::new(self.db.clues(id, true))));
        }
        let all = self.x.clues.as_ref().map(|c| c.2.clone()).unwrap_or_default();
        let off = self.db.people.get(&id).map(|p| p.clue_off.clone()).unwrap_or_default();
        let shown: Vec<&Clue> = all.iter().filter(|c| !off.contains(&c.key)).collect();
        let aside = all.len() - shown.len();
        let mut task: Option<Clue> = None;
        let mut hide: Option<String> = None;
        let mut back = false;
        let head = crate::i18n::trf("What to look for next ({})", &["What to look for next (", ")"], &[shown.len().to_string()]);
        egui::CollapsingHeader::new(RichText::new(head).size(17.0).strong()).id_salt("clue_panel").default_open(true).show_unindented(ui, |ui| {
            ui.separator();
            if shown.is_empty() {
                ui.label(RichText::new(tr("Nothing stands out: the main facts are here, with the censuses and records to look for.")).weak());
            }
            for (kind, title) in [(Kind::Missing, tr("Missing facts")), (Kind::Census, tr("Censuses they should be in")), (Kind::Record, tr("Other records to try"))] {
                let mut first = true;
                for c in shown.iter().filter(|c| c.kind == kind) {
                    if std::mem::take(&mut first) {
                        ui.add_space(4.0);
                        ui.label(RichText::new(title).strong().color(ui.visuals().hyperlink_color));
                    }
                    ui.push_id(&c.key, |ui| {
                        ui.horizontal(|ui| {
                            // the buttons keep their place on the right, the words take the rest
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button("x").on_hover_text(tr("Not needed: do not suggest this again")).clicked() {
                                    hide = Some(c.key.clone());
                                }
                                if ui.small_button(tr("+ To-do")).on_hover_text(tr("Put this on their to-do list")).clicked() {
                                    task = Some((*c).clone());
                                }
                                if let Some((site, url)) = &c.link {
                                    if ui.small_button(tr("Search")).on_hover_text(crate::i18n::trf("Look for it on {}, in your web browser", &["Look for it on ", ", in your web browser"], &[crate::i18n::trv(site).to_string()])).clicked() {
                                        ui.ctx().open_url(egui::OpenUrl::new_tab(url));
                                        self.auto_log(&format!("Searched for {}: {}", self.db.label(id), c.text), site, Some(id), "");
                                        self.dirty = true;
                                    }
                                }
                                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                    ui.label(RichText::new(c.text.as_str()).size(15.0));
                                    ui.add(egui::Label::new(RichText::new(c.why.as_str()).weak()).truncate()).on_hover_text(c.why.as_str());
                                });
                            });
                        });
                    });
                }
            }
            if aside > 0 {
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(crate::i18n::trf("{} set aside.", &["", " set aside."], &[aside.to_string()])).small().weak());
                    back = ui.link(RichText::new(tr("Bring them back")).small()).clicked();
                });
            }
            ui.add_space(2.0);
            ui.label(RichText::new(tr("Worked out from your tree, on this computer. A census counts as found when a source, picture, research file or note of theirs names it.")).small().weak());
        });
        let Some(p) = self.db.people.get_mut(&id).filter(|_| task.is_some() || hide.is_some() || back) else { return };
        if let Some(c) = task {
            p.todos.push(Todo { text: c.text, note: c.why, added: today(), ..Default::default() });
        }
        p.clue_off.extend(hide);
        if back {
            p.clue_off.clear();
        }
        self.dirty = true;
        self.x.clues = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree() -> Db {
        let mut db = Db::default();
        db.people.insert(1, Person { name: "Tom Harwood".into(), given: "Tom".into(), surname: "Harwood".into(), sex: "M".into(), bd: "3 May 1876".into(), bp: "Buhl, Idaho, USA".into(), dd: "1932".into(), dp: "Buhl, Idaho".into(), ..Default::default() });
        db.people.insert(2, Person { name: "Ida Ellis".into(), given: "Ida".into(), surname: "Ellis".into(), sex: "F".into(), bd: "1880".into(), bp: "Bergen, Norway".into(), ..Default::default() });
        db.people.insert(3, Person { name: "May Harwood".into(), given: "May".into(), surname: "Harwood".into(), bd: "1 Jan 1950".into(), living: true, ..Default::default() });
        db.fams.insert(1, Family { h: Some(1), w: Some(2), md: "1902".into(), mp: "Boise, Idaho".into(), kids: vec![3], ..Default::default() });
        db
    }

    fn keys(db: &Db, id: u32, kind: Kind) -> Vec<String> {
        db.clues(id, false).into_iter().filter(|c| c.kind == kind).map(|c| c.key).collect()
    }

    #[test]
    fn censuses_fit_their_life_and_country() {
        let mut db = tree();
        assert_eq!(keys(&db, 1, Kind::Census), ["census US 1880", "census US 1900", "census US 1910", "census US 1920", "census US 1930"]);
        // born in Norway, in Idaho by 1902: neither country for 1900; no death date, so to about 70
        // (and to 1950, when their child was born)
        assert_eq!(keys(&db, 2, Kind::Census), ["census US 1910", "census US 1920", "census US 1930", "census US 1940"]);
        // a living person is not looked for in one
        assert!(keys(&db, 3, Kind::Census).is_empty());
        // found: by a source, an event, a task
        let t = |s: &str| Source { text: s.into(), ..Default::default() };
        let p = db.people.get_mut(&1).unwrap();
        p.sources.push(t("United States Federal Census, Year: 1910; Census Place: Buhl"));
        p.events.push(Event { kind: "Residence".into(), date: "1 Jun 1900".into(), ..Default::default() });
        p.todos.push(Todo { text: "Find 1880 census".into(), ..Default::default() });
        p.notes = "Born long before the 1920s. He moved in 1930.".into();
        assert_eq!(keys(&db, 1, Kind::Census), ["census US 1920", "census US 1930"]);
        // and the wife is told where to look
        let c = db.clues(2, false).into_iter().find(|c| c.key == "census US 1910").unwrap();
        assert!(c.why.contains("already found for Tom Harwood"), "{}", c.why);
        assert!(c.link.unwrap().1.contains("f.collectionId=1727033"));
    }

    #[test]
    fn missing_facts_and_other_records() {
        let mut db = tree();
        assert_eq!(keys(&db, 1, Kind::Missing), ["death day", "burial", "parents", "sources"]);
        assert_eq!(keys(&db, 1, Kind::Record), ["draft 1918", "obituary"]);
        assert_eq!(keys(&db, 2, Kind::Missing), ["birth day", "death date", "parents", "sources"]);
        assert_eq!(keys(&db, 2, Kind::Record), ["immigration"]);
        assert_eq!(keys(&db, 3, Kind::Missing), ["birth place"]);
        // not marked as living, but may well be: not asked for a death
        let p = db.people.get_mut(&3).unwrap();
        p.living = false;
        assert_eq!(keys(&db, 3, Kind::Missing), ["birth place"]);
        assert!(keys(&db, 3, Kind::Census).is_empty());
        db.people.get_mut(&3).unwrap().fvals.insert("DEAT".into(), "Y".into());
        assert!(keys(&db, 3, Kind::Missing).contains(&"death date".to_string()));
        // set aside, it stays so, and can come back
        db.people.get_mut(&1).unwrap().clue_off.push("burial".into());
        assert!(!keys(&db, 1, Kind::Missing).contains(&"burial".to_string()));
        assert!(db.clues(1, true).iter().any(|c| c.key == "burial"));
        let back: Db = serde_json::from_str(&serde_json::to_string(&db).unwrap()).unwrap();
        assert_eq!(back.people[&1].clue_off, ["burial"]);
        // put on the to-do list, it is not suggested twice
        db.people.get_mut(&1).unwrap().todos.push(Todo { text: "No parents".into(), ..Default::default() });
        assert!(!keys(&db, 1, Kind::Missing).contains(&"parents".to_string()));
        assert!(db.clues(99, true).is_empty());
    }

    #[test]
    fn research_follows_people_who_are_merged_or_renumbered() {
        let mut db = tree();
        db.people.insert(7, Person { name: "Thomas Harwood".into(), given: "Thomas".into(), surname: "Harwood".into(), todos: vec![Todo { text: "Find the will".into(), ..Default::default() }], ..Default::default() });
        db.next = 7;
        db.research.push(crate::research::ResearchItem { id: 1, people: vec![7, 1], fams: vec![1], facts: vec![(7, "Birth".into())], ..Default::default() });
        db.research.push(crate::research::ResearchItem { id: 2, people: vec![2, 55], ..Default::default() });
        db.theories.push(crate::theories::Theory { people: vec![7], ..Default::default() });
        db.letters.push(crate::theories::Letter { people: vec![7], ..Default::default() });
        db.journal.push(Journal { people: vec![7, 1], ..Default::default() });
        db.people.get_mut(&1).unwrap().clue_off = vec!["marriage 2".into(), "burial".into()];
        db.merge_people(1, 7);
        assert_eq!((db.research[0].people.clone(), db.research[0].facts.clone()), (vec![1], vec![(1, "Birth".to_string())]));
        assert_eq!((db.theories[0].people.clone(), db.letters[0].people.clone(), db.journal[0].people.clone()), (vec![1], vec![1], vec![1]));
        assert_eq!(db.people[&1].todos[0].text, "Find the will");
        // now Tom is 3, Ida 1 and May 2; nobody was ever 55
        let m = crate::gedcom::renumber(&mut db, &[2, 3, 1]);
        assert_eq!((m[&1], m[&2]), (3, 1));
        assert_eq!((db.research[0].people.clone(), db.research[0].facts[0].0, db.research[1].people.clone()), (vec![3], 3, vec![1]));
        assert!(db.fams.contains_key(&db.research[0].fams[0]));
        assert_eq!((db.theories[0].people.clone(), db.letters[0].people.clone()), (vec![3], vec![3]));
        assert_eq!(db.people[&3].clue_off, ["marriage 1", "burial"]);
    }

    #[test]
    fn countries_and_census_words() {
        for (s, l) in [("Moy, Inverness-shire, Scotland", Some(Land::Uk)), ("Portland, OR", Some(Land::Us)), ("Salt Lake City, Utah Territory", Some(Land::Us)), ("Toronto, Ontario", Some(Land::Canada)), ("Hamburg, Germany", Some(Land::Other)), ("Buhl", None), ("", None), ("Oslo, Norway.", Some(Land::Norway))] {
            assert_eq!(land(s), l, "{s}");
        }
        assert!(northern("Newry, County Down, Ireland") && northern("Omagh, Northern Ireland") && !northern("Cork, Ireland") && !northern("Downpatrick Head, Mayo, Ireland"));
        assert!(tells_census("1900 united states federal census", "1900"));
        assert!(!tells_census("he moved in 1900. the family bible says so, and much later on, in the spring, came the census", "1900"));
        assert!(!tells_census("census roll 19001", "1900"));
        // letters of more than one byte at the edges of what is looked at
        assert!(!tells_census(&format!("{}1900{}", "\u{00E9}".repeat(45), "\u{00E9}".repeat(45)), "1900"));
    }
}
