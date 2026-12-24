//! The research notepad (F10): a floating window of dated pages for jotting things down while
//! researching. It is kept with the tree and saved as you type. A line (or the text selected)
//! can be sent to the selected person's notes or to-do list, to a new source or to the research
//! journal. Typing @ and a name links a person ("@Ann Lee #4").

use super::*;

/// One page of the notepad.
#[derive(Serialize, Deserialize, Clone, Default, Debug, PartialEq)]
#[serde(default)]
pub(crate) struct NotePage {
    pub(crate) id: u32,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub(crate) title: String,
    /// The day the page was started, as "2026-11-24".
    #[serde(skip_serializing_if = "String::is_empty")]
    pub(crate) day: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub(crate) text: String,
}

impl Db {
    /// Adds a new page, named after today, and gives its id.
    pub(crate) fn notepad_new_page(&mut self) -> u32 {
        let id = self.notepad.iter().map(|p| p.id).max().unwrap_or(0) + 1;
        let day = today();
        self.notepad.push(NotePage { id, title: nice_day(&day), day, text: String::new() });
        id
    }
}

/// "2026-11-24" as "24 Nov 2026".
pub(crate) fn nice_day(d: &str) -> String {
    let months = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    let p: Vec<&str> = d.split('-').collect();
    match (p.first().and_then(|y| y.parse::<u32>().ok()), p.get(1).and_then(|m| m.parse::<usize>().ok()), p.get(2).and_then(|d| d.parse::<u32>().ok())) {
        (Some(y), Some(m), Some(dd)) if (1..=12).contains(&m) => format!("{dd} {} {y}", months[m - 1]),
        _ => d.to_string(),
    }
}

/// People linked on a page with "@Name #12": their ids, once each, in order.
pub(crate) fn person_links(text: &str) -> Vec<u32> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(at) = rest.find('@') {
        rest = &rest[at + 1..];
        let line = rest.split('\n').next().unwrap_or("");
        let end = line.find('@').unwrap_or(line.len());
        if let Some(h) = line[..end].find('#') {
            let digits: String = line[h + 1..].chars().take_while(|c| c.is_ascii_digit()).collect();
            if let Ok(id) = digits.parse::<u32>() {
                if !out.contains(&id) {
                    out.push(id);
                }
            }
        }
    }
    out
}

/// The name being typed after an @ just before the cursor (char position): where the @ is
/// (char position) and the letters so far. None when the cursor is not in such a word.
pub(crate) fn typing_mention(text: &str, cursor: usize) -> Option<(usize, String)> {
    let chars: Vec<char> = text.chars().collect();
    let cursor = cursor.min(chars.len());
    let mut i = cursor;
    while i > 0 {
        let c = chars[i - 1];
        if c == '@' {
            let typed: String = chars[i..cursor].iter().collect();
            // a finished link ("@Ann Lee #4") or a whole line typed is not a name being typed
            if typed.contains('#') || typed.chars().count() > 30 || typed.trim().is_empty() {
                return None;
            }
            // an e-mail address is not a link
            if i >= 2 && chars[i - 2].is_alphanumeric() {
                return None;
            }
            return Some((i - 1, typed));
        }
        if c == '\n' {
            return None;
        }
        i -= 1;
    }
    None
}

/// `text` with the @word from `at` to `cursor` (char positions) replaced by a link to a person.
pub(crate) fn put_mention(text: &str, at: usize, cursor: usize, label: &str, id: u32) -> (String, usize) {
    let a: String = text.chars().take(at).collect();
    let b: String = text.chars().skip(cursor).collect();
    let link = format!("@{label} #{id} ");
    let n = a.chars().count() + link.chars().count();
    (format!("{a}{link}{b}"), n)
}

/// The web addresses written on a page (http://, https:// or www.), each once, in order.
pub(crate) fn web_links(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for w in text.split(|c: char| c.is_whitespace() || "<>\"'()[]{}".contains(c)) {
        let w = w.trim_end_matches(|c: char| ".,;:!?".contains(c));
        let low = w.to_ascii_lowercase();
        let ok = ((low.starts_with("http://") || low.starts_with("https://")) && w.len() > 10) || (low.starts_with("www.") && w[4..].contains('.'));
        if ok && !out.iter().any(|x| x == w) {
            out.push(w.to_string());
        }
    }
    out
}

/// The text to send: what is selected, or else the whole line the cursor is on.
pub(crate) fn line_at(text: &str, sel: Option<(usize, usize)>) -> String {
    let Some((a, b)) = sel else { return String::new() };
    let chars: Vec<char> = text.chars().collect();
    let (a, b) = (a.min(b).min(chars.len()), a.max(b).min(chars.len()));
    if a != b {
        return chars[a..b].iter().collect::<String>().trim().to_string();
    }
    let start = chars[..a].iter().rposition(|c| *c == '\n').map_or(0, |i| i + 1);
    let end = chars[a..].iter().position(|c| *c == '\n').map_or(chars.len(), |i| a + i);
    chars[start..end].iter().collect::<String>().trim().to_string()
}

impl App {
    pub(crate) fn notepad_window(&mut self, ctx: &egui::Context) {
        if !self.x.notepad_open {
            return;
        }
        let tr = crate::i18n::tr;
        if self.db.notepad.is_empty() {
            self.x.notepad_page = self.db.notepad_new_page();
            self.dirty = true;
        }
        if !self.db.notepad.iter().any(|p| p.id == self.x.notepad_page) {
            self.x.notepad_page = self.db.notepad.last().map(|p| p.id).unwrap_or(0);
        }
        let mut open = true;
        let mut changed = false;
        let mut print: Option<String> = None;
        let mut open_person: Option<u32> = None;
        let sel = self.sel.filter(|s| self.db.people.contains_key(s));
        crate::look::window_of("notepad_open", crate::look::wtitle(tr("Research notepad"))).id(egui::Id::new("notepad")).open(&mut open).default_size([520.0, 460.0]).min_width(360.0).show(ctx, |ui| {
            // the pages, as tabs
            ui.horizontal_wrapped(|ui| {
                let pages: Vec<(u32, String)> = self.db.notepad.iter().map(|p| (p.id, p.title.clone())).collect();
                for (id, t) in pages {
                    let t = if t.trim().is_empty() { tr("(untitled)").to_string() } else { t };
                    if ui.selectable_label(self.x.notepad_page == id, t).clicked() {
                        self.x.notepad_page = id;
                        self.x.notepad_confirm = false;
                    }
                }
                if ui.button(tr("+ New page")).on_hover_text(tr("Start a page for today")).clicked() {
                    self.x.notepad_page = self.db.notepad_new_page();
                    changed = true;
                }
            });
            ui.separator();
            let Some(ix) = self.db.notepad.iter().position(|p| p.id == self.x.notepad_page) else { return };
            ui.horizontal(|ui| {
                ui.label(tr("Title:"));
                changed |= ui.add(egui::TextEdit::singleline(&mut self.db.notepad[ix].title).desired_width(220.0)).changed();
                ui.label(RichText::new(crate::i18n::trf("Started {}", &["Started ", ""], &[nice_day(&self.db.notepad[ix].day)])).small().weak());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let now = crate::notepaper::PAPERS[(self.settings.note_paper as usize).min(3)];
                    egui::ComboBox::from_id_salt("note_paper").selected_text(crate::i18n::trv(now)).show_ui(ui, |ui| {
                        for (n, l) in crate::notepaper::PAPERS.iter().enumerate() {
                            if ui.selectable_value(&mut self.settings.note_paper, n as u8, crate::i18n::trv(l)).changed() {
                                save_settings(&self.settings);
                            }
                        }
                    });
                });
            });
            // a page long enough to fill the window when it is expanded
            // (the rows are counted in the font's own lines, whatever the room between them)
            let line = ui.text_style_height(&egui::TextStyle::Body);
            let page_rows = (((ui.available_height() - 190.0) / line) as usize).max(14);
            let out = crate::richnote::edit_on(
                ui,
                egui::Id::new(("notepad_text", self.x.notepad_page)),
                &mut self.db.notepad[ix].text,
                page_rows,
                tr("Jot things down as you research: what you looked at, names to follow up, call numbers..."),
                crate::notepaper::paper(self.settings.note_paper),
            );
            changed |= out.response.changed();
            if let Some(r) = out.cursor_range {
                self.x.notepad_cursor = Some((r.primary.ccursor.index, r.secondary.ccursor.index));
            }
            let text = self.db.notepad[ix].text.clone();
            // web addresses on the page, to open with a click
            let links = web_links(&text);
            if !links.is_empty() {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(tr("Links on this page:")).small().weak());
                    for l in &links {
                        let full = if l.to_ascii_lowercase().starts_with("http") { l.clone() } else { format!("https://{l}") };
                        let shown: String = if l.chars().count() > 48 { l.chars().take(46).chain("\u{2026}".chars()).collect() } else { l.clone() };
                        if ui.link(RichText::new(shown).small()).on_hover_text(&full).clicked() {
                            ui.ctx().open_url(egui::OpenUrl::new_tab(full));
                        }
                    }
                });
            }
            // typing @ and a name offers the people it could be
            if let Some((c, _)) = self.x.notepad_cursor.filter(|(a, b)| a == b) {
                if let Some((at, typed)) = typing_mention(&text, c) {
                    let q = typed.to_lowercase();
                    let mut found: Vec<(u32, String)> = self.db.people.iter().filter(|(_, p)| p.name.to_lowercase().contains(&q)).map(|(i, p)| (*i, p.name.clone())).take(8).collect();
                    found.sort_by(|a, b| a.1.cmp(&b.1));
                    if !found.is_empty() {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new(tr("Link to:")).small().weak());
                            for (id, name) in found {
                                if ui.small_button(format!("{} #{}", name, id)).on_hover_text(self.db.label(id)).clicked() {
                                    let (t, n) = put_mention(&text, at, c, &name, id);
                                    self.db.notepad[ix].text = t;
                                    let mut st = egui::text_edit::TextEditState::load(ui.ctx(), egui::Id::new(("notepad_text", self.x.notepad_page))).unwrap_or_default();
                                    st.cursor.set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(n))));
                                    st.store(ui.ctx(), egui::Id::new(("notepad_text", self.x.notepad_page)));
                                    self.x.notepad_cursor = Some((n, n));
                                    changed = true;
                                }
                            }
                        });
                    }
                }
            }
            let people: Vec<u32> = person_links(&text).into_iter().filter(|i| self.db.people.contains_key(i)).collect();
            if !people.is_empty() {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(tr("People on this page:")).small().weak());
                    for id in people {
                        if ui.link(RichText::new(self.db.label(id)).small()).on_hover_text(tr("Open this person")).clicked() {
                            open_person = Some(id);
                        }
                    }
                });
            } else if links.is_empty() {
                ui.label(RichText::new(tr("Type @ and a name to link a person.")).small().weak());
            }
            let text = self.db.notepad[ix].text.clone();
            let line = line_at(&text, self.x.notepad_cursor);
            ui.horizontal_wrapped(|ui| {
                let who = sel.map(|s| self.db.label(s));
                let can = sel.is_some() && !line.is_empty();
                let hint = if sel.is_none() { tr("Select a person first") } else if line.is_empty() { tr("Put the cursor on a line, or select some text") } else { tr("Sends the line the cursor is on, or the text selected") };
                if ui.add_enabled(can, egui::Button::new(tr("Line to their notes")).small()).on_hover_text(hint).on_disabled_hover_text(hint).clicked() {
                    if let Some(p) = sel.and_then(|s| self.db.people.get_mut(&s)) {
                        if !p.notes.is_empty() && !p.notes.ends_with('\n') {
                            p.notes.push('\n');
                        }
                        p.notes.push_str(&line);
                        self.status = crate::i18n::trf("Added to {}'s notes.", &["Added to ", "'s notes."], &[who.clone().unwrap_or_default()]);
                        changed = true;
                    }
                }
                if ui.add_enabled(can, egui::Button::new(tr("Line to their to-do list")).small()).on_hover_text(hint).on_disabled_hover_text(hint).clicked() {
                    if let Some(p) = sel.and_then(|s| self.db.people.get_mut(&s)) {
                        p.todos.push(Todo { text: line.clone(), added: today(), ..Default::default() });
                        self.status = crate::i18n::trf("Added to {}'s to-do list.", &["Added to ", "'s to-do list."], &[who.clone().unwrap_or_default()]);
                        changed = true;
                    }
                }
                if let Some(w) = who {
                    ui.label(RichText::new(w).small().weak());
                }
            });
            ui.horizontal_wrapped(|ui| {
                let hint = if line.is_empty() { tr("Put the cursor on a line, or select some text") } else { tr("Sends the line the cursor is on, or the text selected") };
                let line_people: Vec<u32> = person_links(&line).into_iter().filter(|i| self.db.people.contains_key(i)).collect();
                if ui.add_enabled(!line.is_empty(), egui::Button::new(tr("Line to a new source")).small()).on_hover_text(hint).on_disabled_hover_text(hint).clicked() {
                    let id = self.db.alloc();
                    self.db.sources.insert(id, SourceRec { title: line.trim().to_string(), ..Default::default() });
                    self.status = crate::i18n::trf("New source \"{}\" made. Fill in its details on the Sources tab.", &["New source \"", "\" made. Fill in its details on the Sources tab."], &[line.trim().to_string()]);
                    changed = true;
                }
                if ui.add_enabled(!line.is_empty(), egui::Button::new(tr("Line to the research journal")).small()).on_hover_text(hint).on_disabled_hover_text(hint).clicked() {
                    let mut who = line_people.clone();
                    if who.is_empty() {
                        who.extend(sel);
                    }
                    self.db.journal.push(Journal { date: today(), goal: line.trim().to_string(), people: who, ..Default::default() });
                    self.status = tr("Added to the research journal.").to_string();
                    changed = true;
                }
            });
            ui.horizontal(|ui| {
                ui.label(RichText::new(tr("Saved as you type, with your tree.")).small().weak());
                if ui.small_button(tr("Print page...")).on_hover_text(tr("Opens the page ready to print or save as a PDF")).clicked() {
                    let pg = &self.db.notepad[ix];
                    let title = if pg.title.trim().is_empty() { nice_day(&pg.day) } else { pg.title.trim().to_string() };
                    let started = crate::i18n::trf("Started {}", &["Started ", ""], &[nice_day(&pg.day)]);
                    let body = format!("<h1>{}</h1><p><small>{}</small></p>{}", crate::reports::esc(&title), crate::reports::esc(&started), crate::richnote::to_html(&pg.text));
                    print = Some(crate::reports::page(&title, &body, false));
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if self.x.notepad_confirm {
                        if ui.small_button(tr("Cancel")).clicked() {
                            self.x.notepad_confirm = false;
                        }
                        if ui.small_button(tr("Delete")).clicked() {
                            let id = self.x.notepad_page;
                            self.db.notepad.retain(|p| p.id != id);
                            self.x.notepad_confirm = false;
                            changed = true;
                        }
                        ui.label(RichText::new(tr("Delete this page? Undo brings it back.")).small());
                    } else if ui.small_button(tr("Delete page...")).clicked() {
                        self.x.notepad_confirm = true;
                    }
                });
            });
        });
        if changed {
            self.dirty = true;
        }
        if let Some(h) = print {
            self.open_print(h);
        }
        if let Some(id) = open_person {
            self.goto(id);
            self.view = View::Person;
        }
        if !open {
            self.x.notepad_open = false;
            // a page left empty is not kept
            let before = self.db.notepad.len();
            self.db.notepad.retain(|p| !(p.text.trim().is_empty() && p.title == nice_day(&p.day)));
            if self.db.notepad.len() != before {
                self.dirty = true;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn people_are_linked_with_an_at_sign() {
        let t = "Asked @Ann Lee #4 about @Tom #12 and @Ann Lee #4 again. Mail me@home.org";
        assert_eq!(person_links(t), vec![4, 12]);
        assert_eq!(typing_mention("Saw @an", 7), Some((4, "an".into())));
        assert_eq!(typing_mention("me@home", 7), None);
        assert_eq!(typing_mention("@Ann Lee #4 ok", 14), None);
        let (t, n) = put_mention("Saw @an today", 4, 7, "Ann Lee", 4);
        assert_eq!(t, "Saw @Ann Lee #4  today");
        assert_eq!(n, 16);
    }

    #[test]
    fn web_addresses_are_found_once_without_their_punctuation() {
        let t = "See https://www.familysearch.org/search, and www.findagrave.com.\nAgain (https://www.familysearch.org/search). Not a link: www. or http:";
        assert_eq!(web_links(t), vec!["https://www.familysearch.org/search".to_string(), "www.findagrave.com".to_string()]);
    }

    #[test]
    fn lines_and_days() {
        let t = "first line\nsecond line here\nthird";
        assert_eq!(line_at(t, Some((14, 14))), "second line here");
        assert_eq!(line_at(t, Some((0, 5))), "first");
        assert_eq!(line_at(t, Some((t.chars().count(), t.chars().count()))), "third");
        assert_eq!(line_at(t, None), "");
        assert_eq!(nice_day("2026-11-24"), "24 Nov 2026");
        assert_eq!(nice_day("someday"), "someday");
    }

    #[test]
    fn the_notepad_keeps_pages_with_the_tree_and_sends_lines() {
        let mut db = crate::sample::sample_family();
        let id = db.notepad_new_page();
        db.notepad[0].text = "Check the 1910 census for Buhl".into();
        let back: Db = serde_json::from_str(&serde_json::to_string(&db).unwrap()).unwrap();
        assert_eq!(back.notepad, db.notepad);
        let p = *db.people.keys().next().unwrap();
        let mut app = App::for_test(db);
        app.sel = Some(p);
        app.x.notepad_open = true;
        app.x.notepad_page = id;
        let ctx = egui::Context::default();
        let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(1400.0, 900.0))), ..Default::default() };
        let _ = ctx.run(input, |ctx| app.notepad_window(ctx));
        assert_eq!(app.db.notepad.len(), 1);
    }
}
