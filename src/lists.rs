//! Ready-made lists to print, the ones PAF users reach for: everyone in alphabetical order,
//! marriages, end-of-line ancestors, people linked to nobody, missing LDS ordinances, contact
//! details and possible duplicates.

use super::*;

pub(crate) const LISTS: &[(&str, &str)] = &[
    ("Everyone, in alphabetical order", "Each person's ID, name, birth and death"),
    ("Marriages", "Every couple, with when and where they married"),
    ("End-of-line ancestors", "The selected person's ancestors with no parents recorded: where each line stops"),
    ("People linked to nobody", "People with no parents, partners or children in the tree"),
    ("Missing LDS ordinances", "People who have died, with the ordinances not yet recorded"),
    ("Contact details", "Addresses, phones and emails of living relatives"),
    ("Possible duplicates", "Pairs of people who may be the same person"),
    ("Kinship list", "Everyone related to the home person, and exactly how: grandparents, cousins, in-laws and so on"),
    ("Missing information", "For each person, what is not recorded yet: birth date or place, death, parents, sources"),
    ("Censuses to look for", "The home person's ancestors, with the censuses they should be in that are not found yet"),
];

fn sort_key(p: &Person) -> (String, String, u32) {
    (p.surname.to_lowercase(), p.given.to_lowercase(), 0)
}

fn table(head: &[&str], rows: &[Vec<String>]) -> String {
    let mut b = String::from("<table><tr>");
    for h in head {
        b.push_str(&format!("<th>{}</th>", esc(h)));
    }
    b.push_str("</tr>");
    for r in rows {
        b.push_str("<tr>");
        for c in r {
            b.push_str(&format!("<td>{}</td>", c));
        }
        b.push_str("</tr>");
    }
    b.push_str("</table>");
    b
}

/// An ordinance counts as recorded when it has a date, a temple or a status (such as
/// "Child" or "Completed").
pub(crate) fn ordinance_done(e: &Event) -> bool {
    [&e.date, &e.place, &e.temp, &e.stat].iter().any(|s| !s.trim().is_empty())
}

fn recorded(e: &Option<Event>) -> bool {
    e.as_ref().is_some_and(ordinance_done)
}

impl App {
    /// The list `kind` (an index into LISTS) as a page to print.
    /// The kinship list's table: blood relatives nearest first (by generations apart, then
    /// older generations first), then the partners of root and of those relatives.
    fn kinship_table(&self, db: &Db, root: u32) -> String {
        let mut kin = db.blood_kin(root);
        kin.sort_by_key(|(id, da, dbb, _)| (da + dbb, -(da - dbb), db.people.get(id).map(sort_key)));
        let related: HashSet<u32> = kin.iter().map(|k| k.0).collect();
        let mut rows: Vec<Vec<String>> = Vec::new();
        let row = |id: u32, rel: String| {
            let p = &db.people[&id];
            vec![esc(&rel), esc(&display_name(p)), dp(&p.bd, &p.bp), dp(&p.dd, &p.dp), id.to_string()]
        };
        let cap = |s: String| {
            let mut c = s.chars();
            c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
        };
        // root's own partners first
        let mut partners: Vec<(u32, String)> = Vec::new();
        let mut done: HashSet<u32> = HashSet::from([root]);
        for fid in db.fams_of(root) {
            let f = &db.fams[&fid];
            if let Some(s) = (if f.h == Some(root) { f.w } else { f.h }).filter(|s| db.people.contains_key(s)) {
                if done.insert(s) {
                    rows.push(row(s, cap(pick_sex(&db.people[&s].sex, "spouse", "husband", "wife").to_string())));
                }
            }
        }
        for (id, da, dbb, half) in &kin {
            let p = &db.people[id];
            let term = kin_term(*da, *dbb, &p.sex, *half);
            rows.push(row(*id, cap(term.clone())));
            done.insert(*id);
            // their partners who are not blood relatives themselves: in-laws
            for fid in db.fams_of(*id) {
                let f = &db.fams[&fid];
                if let Some(s) = (if f.h == Some(*id) { f.w } else { f.h }).filter(|s| db.people.contains_key(s) && !related.contains(s)) {
                    let word = pick_sex(&db.people[&s].sex, "spouse", "husband", "wife");
                    partners.push((s, format!("{} of {} ({})", cap(word.to_string()), display_name(p), term)));
                }
            }
        }
        for (s, rel) in partners {
            if done.insert(s) {
                rows.push(row(s, rel));
            }
        }
        format!("<p>{} relatives.</p>{}", rows.len(), table(&["Relationship", "Name", "Born", "Died", "ID"], &rows))
    }

    pub(crate) fn list_html(&self, kind: usize) -> String {
        let title = LISTS.get(kind).map(|l| l.0).unwrap_or("List");
        let db = self.print_db();
        let name = |id: u32| db.people.get(&id).map(|p| esc(&display_name(p))).unwrap_or_default();
        let mut people: Vec<&u32> = db.people.keys().collect();
        people.sort_by_key(|id| sort_key(&db.people[id]));
        let (intro, body) = match kind {
            0 => {
                let rows: Vec<Vec<String>> = people.iter().map(|id| {
                    let p = &db.people[id];
                    vec![id.to_string(), esc(&display_name(p)), dp(&p.bd, &p.bp), dp(&p.dd, &p.dp)]
                }).collect();
                (format!("{} people.", rows.len()), table(&["ID", "Name", "Born", "Died"], &rows))
            }
            1 => {
                let mut fams: Vec<(&u32, &Family)> = db.fams.iter().filter(|(_, f)| f.h.is_some() && f.w.is_some()).collect();
                fams.sort_by_key(|(_, f)| (f.h.and_then(|h| db.people.get(&h)).map(sort_key), parse_date(&f.md).0));
                let rows: Vec<Vec<String>> = fams.iter().map(|(fid, f)| {
                    vec![fid.to_string(), name(f.h.unwrap()), name(f.w.unwrap()), dp(&f.md, &f.mp)]
                }).collect();
                (format!("{} couples.", rows.len()), table(&["Family", "Husband", "Wife", "Married"], &rows))
            }
            2 => {
                let Some(root) = self.sel.or(self.db.home) else { return page(title, "<p>Choose a person first.</p>", false) };
                // Walk the ancestors that exist, numbering father 2n and mother 2n+1; someone who
                // appears on more than one line is listed once, with their lowest number.
                let mut seen: HashMap<u32, u128> = HashMap::new();
                let mut q = std::collections::VecDeque::from([(root, 1u128, 0usize)]);
                let mut rows = vec![];
                while let Some((id, n, g)) = q.pop_front() {
                    if seen.contains_key(&id) || g > 120 {
                        continue;
                    }
                    seen.insert(id, n);
                    let (f, m) = db.parents(id);
                    if f.is_none() && m.is_none() {
                        if let Some(p) = db.people.get(&id) {
                            rows.push((n, vec![n.to_string(), (g + 1).to_string(), esc(&display_name(p)), dp(&p.bd, &p.bp), dp(&p.dd, &p.dp)]));
                        }
                    }
                    if let Some(f) = f {
                        q.push_back((f, n.saturating_mul(2), g + 1));
                    }
                    if let Some(m) = m {
                        q.push_back((m, n.saturating_mul(2).saturating_add(1), g + 1));
                    }
                }
                rows.sort_by_key(|r| r.0);
                let rows: Vec<Vec<String>> = rows.into_iter().map(|r| r.1).collect();
                (
                    format!("For {}. {} lines stop here; the number is each person's place in the ancestor numbering (father = 2 &times; child, mother = 2 &times; child + 1).", name(root), rows.len()),
                    table(&["No.", "Generation", "Name", "Born", "Died"], &rows),
                )
            }
            3 => {
                let ix = db.index();
                let rows: Vec<Vec<String>> = people.iter().filter(|id| ix.child_of.get(id).is_none_or(|v| v.is_empty()) && ix.partner_in.get(id).is_none_or(|v| v.is_empty())).map(|id| {
                    let p = &db.people[id];
                    vec![id.to_string(), esc(&display_name(p)), dp(&p.bd, &p.bp), dp(&p.dd, &p.dp)]
                }).collect();
                (format!("{} people with no family links.", rows.len()), table(&["ID", "Name", "Born", "Died"], &rows))
            }
            4 => {
                let mut rows = vec![];
                for id in &people {
                    let Some(p) = self.db.people.get(id) else { continue };
                    if p.living {
                        continue;
                    }
                    let missing: Vec<String> = self
                        .lds_rows(**id)
                        .into_iter()
                        .filter(|r| r.kind != "LDS initiatory" && !recorded(&r.event))
                        .map(|r| esc(&r.label))
                        .collect();
                    if !missing.is_empty() {
                        rows.push(vec![id.to_string(), esc(&display_name(p)), dp(&p.bd, &p.bp), dp(&p.dd, &p.dp), missing.join("<br>")]);
                    }
                }
                (
                    format!("{} people who have died with ordinances not recorded. Living people are left out. An ordinance with a date, temple or status counts as recorded.", rows.len()),
                    table(&["ID", "Name", "Born", "Died", "Not recorded"], &rows),
                )
            }
            5 => {
                let rows: Vec<Vec<String>> = people.iter().filter_map(|id| {
                    let p = self.db.people.get(id)?;
                    if p.contact.is_empty() {
                        return None;
                    }
                    let c = &p.contact;
                    Some(vec![esc(&display_name(p)), esc(c.addr.trim()).replace('\n', "<br>"), esc(c.phone.trim()), esc(c.email.trim())])
                }).collect();
                (format!("{} people. Keep this list private: it holds living people's details.", rows.len()), table(&["Name", "Address", "Phone", "Email"], &rows))
            }
            7 => {
                let Some(root) = self.db.home.or(self.sel).filter(|r| db.people.contains_key(r)) else { return page(title, "<p>Choose a home person first (Search > Home person...).</p>", false) };
                // a home person kept private shows as "Living": say "the home person" instead
                let who = if db.people.get(&root).is_some_and(|p| p.living && display_name(p).starts_with("Living")) { "the home person".to_string() } else { name(root) };
                (format!("Everyone related to {}, nearest first. Husbands and wives of relatives come last.", who), self.kinship_table(&db, root))
            }
            9 => {
                let gaps = self.db.census_gaps(self.db.home.or(self.sel));
                let rows: Vec<Vec<String>> = gaps.iter().filter_map(|(id, years)| {
                    let p = self.db.people.get(id)?;
                    Some(vec![id.to_string(), name(*id), dp(&p.bd, &p.bp), dp(&p.dd, &p.dp), esc(&years.join(", "))])
                }).collect();
                (format!("{} ancestors of the home person, nearest first. Cross off each one as you find it.", rows.len()), table(&["ID", "Name", "Born", "Died", "Censuses to look for"], &rows))
            }
            8 => {
                // what is missing for each person; living people are only asked for a birth date
                // and place, parents and sources
                let ix = self.db.index();
                let year_now = crate::reports::current_year();
                let mut counts = [0usize; 6];
                let labels = ["birth date", "birth place", "death date", "parents", "sources", "anything at all"];
                let mut rows = vec![];
                for id in &people {
                    let Some(p) = self.db.people.get(id) else { continue };
                    let mut miss: Vec<usize> = Vec::new();
                    if p.bd.trim().is_empty() && p.chd.trim().is_empty() {
                        miss.push(0);
                    }
                    if p.bp.trim().is_empty() && p.chp.trim().is_empty() {
                        miss.push(1);
                    }
                    let born = crate::reports::parse_date(if p.bd.trim().is_empty() { &p.chd } else { &p.bd }).0;
                    let surely_dead = !p.living || born.is_some_and(|y| year_now - y > 110);
                    if surely_dead && p.dd.trim().is_empty() && p.bud.trim().is_empty() {
                        miss.push(2);
                    }
                    if ix.child_of.get(id).is_none_or(|v| v.is_empty()) {
                        miss.push(3);
                    }
                    if p.sources.is_empty() {
                        miss.push(4);
                    }
                    if miss.is_empty() {
                        continue;
                    }
                    for m in &miss {
                        counts[*m] += 1;
                    }
                    if miss.len() >= 5 {
                        counts[5] += 1;
                    }
                    let what: Vec<&str> = miss.iter().map(|m| labels[*m]).collect();
                    rows.push(vec![id.to_string(), name(**id), dp(&db.people[id].bd, &db.people[id].bp), esc(&what.join(", "))]);
                }
                let summary = (0..5).filter(|i| counts[*i] > 0).map(|i| format!("{} without {}", counts[i], labels[i])).collect::<Vec<_>>().join(" \u{00B7} ");
                (
                    format!("{} of {} people have something still to find. {}", rows.len(), self.db.people.len(), summary),
                    table(&["ID", "Name", "Born", "Not recorded yet"], &rows),
                )
            }
            _ => {
                let pairs = self.db.duplicate_pairs();
                let rows: Vec<Vec<String>> = pairs.iter().filter(|(a, b, _)| db.people.contains_key(a) && db.people.contains_key(b)).map(|(a, b, why)| {
                    let (pa, pb) = (&db.people[a], &db.people[b]);
                    vec![
                        format!("#{} {}<br><small>{}</small>", a, esc(&display_name(pa)), dp(&pa.bd, &pa.bp)),
                        format!("#{} {}<br><small>{}</small>", b, esc(&display_name(pb)), dp(&pb.bd, &pb.bp)),
                        esc(why),
                    ]
                }).collect();
                (format!("{} pairs to check. Merge them with Edit > Find duplicates and merge.", rows.len()), table(&["Person", "Maybe the same as", "Why"], &rows))
            }
        };
        page(title, &format!("<p>{}</p>{}", intro, body), false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinship_names_everyone_from_one_pass() {
        let mut db = Db::default();
        let mk = |g: &str, sex: &str| Person { given: g.into(), surname: "Lee".into(), sex: sex.into(), ..Default::default() };
        for (id, g, sx) in [(1, "Gramps", "M"), (2, "Gran", "F"), (3, "Dad", "M"), (4, "Aunt", "F"), (5, "Mum", "F"), (6, "Me", "M"), (7, "Sis", "F"), (8, "Uncle", "M"), (9, "Cuz", "M"), (10, "Other", "F"), (11, "Halfbro", "M"), (12, "Son", "M")] {
            db.people.insert(id, mk(g, sx));
        }
        db.fams.insert(100, Family { h: Some(1), w: Some(2), kids: vec![3, 4], ..Default::default() });
        db.fams.insert(101, Family { h: Some(3), w: Some(5), kids: vec![6, 7], ..Default::default() });
        db.fams.insert(102, Family { h: Some(8), w: Some(4), kids: vec![9], ..Default::default() });
        db.fams.insert(103, Family { h: Some(3), w: Some(10), kids: vec![11], ..Default::default() });
        db.fams.insert(104, Family { h: Some(6), kids: vec![12], ..Default::default() });
        let kin: HashMap<u32, String> = db.blood_kin(6).into_iter().map(|(id, a, b, half)| (id, kin_term(a, b, &db.people[&id].sex, half))).collect();
        assert_eq!(kin[&3], "father");
        assert_eq!(kin[&5], "mother");
        assert_eq!(kin[&1], "grandfather");
        assert_eq!(kin[&7], "sister");
        assert_eq!(kin[&11], "half-brother");
        assert_eq!(kin[&4], "aunt");
        assert_eq!(kin[&9], "1st cousin");
        assert_eq!(kin[&12], "son");
        // the aunt's husband and the father's other partner are not blood relatives
        assert!(!kin.contains_key(&8) && !kin.contains_key(&10));
    }

    #[test]
    fn every_list_prints() {
        let mut db = crate::sample::sample_family();
        let some = *db.people.keys().next().unwrap();
        db.people.get_mut(&some).unwrap().contact.phone = "555-0100".into();
        let app = App::for_test(db);
        for k in 0..LISTS.len() {
            let h = app.list_html(k);
            assert!(h.contains("<table>"), "list {k}");
            assert!(h.contains(&esc(LISTS[k].0)), "list {k} has its title");
        }
        assert!(app.list_html(5).contains("555-0100"));
        // the missing-information list names what is missing
        let m = app.list_html(8);
        let _ = std::fs::write(std::env::temp_dir().join("gr_missing.html"), &m);
        assert!(m.contains("Not recorded yet") && m.contains("sources"));
    }

    #[test]
    fn missing_ordinances_and_end_of_line() {
        let t = "0 HEAD\n0 @I1@ INDI\n1 NAME Ann /Lee/\n1 DEAT Y\n1 BAPL\n2 DATE 1 JAN 1900\n2 TEMP SLAKE\n1 FAMS @F1@\n0 @I2@ INDI\n1 NAME Bob /Lee/\n1 DEAT Y\n1 FAMS @F1@\n0 @I3@ INDI\n1 NAME Cal /Lee/\n1 FAMC @F1@\n1 BIRT\n2 DATE 1990\n0 @F1@ FAM\n1 HUSB @I2@\n1 WIFE @I1@\n1 CHIL @I3@\n0 TRLR\n";
        let db = gedcom::parse_ged(t);
        let mut app = App::for_test(db);
        let ann = *app.db.people.iter().find(|(_, p)| p.given == "Ann").unwrap().0;
        let cal = *app.db.people.iter().find(|(_, p)| p.given == "Cal").unwrap().0;
        app.db.people.get_mut(&cal).unwrap().living = true;
        app.settings.hide_living = false;
        let h = app.list_html(4);
        // Ann's baptism is recorded; her endowment is not. Cal is living, so left out.
        let ann_row = h.split("<tr>").find(|r| r.contains("Ann Lee")).unwrap();
        assert!(!ann_row.contains("Baptism") && ann_row.contains("Endowment"), "{ann_row}");
        assert!(!h.contains("Cal Lee"));
        app.sel = Some(cal);
        let e = app.list_html(2);
        assert!(e.contains("Ann Lee") && e.contains("Bob Lee") && !e.contains("Cal Lee</td>"), "{e}");
        let _ = ann;
    }
}
