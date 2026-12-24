//! Help > Send feedback: a form for a bug report, a comment or idea, or a question, with pictures.
//!
//! Like Help > Check for a new version, it is only ever opened by the person: nothing asks for
//! feedback, and the program itself sends nothing. When they press the button, the pictures (and
//! the report as text) are saved in a folder that opens on their computer, and a new issue on the
//! project's GitHub page opens in their web browser with the words filled in; they drag the
//! pictures in and post it themselves.

use super::*;

const ISSUES: &str = "https://github.com/dgmcint/Gilded-Roots/issues/new";
/// Web addresses longer than this are cut by some browsers and by GitHub.
const MOST_URL: usize = 7000;

pub(crate) const KINDS: [&str; 3] = ["Something is wrong (a bug)", "A comment or an idea", "A question"];

/// What is being written.
#[derive(Default)]
pub(crate) struct Feedback {
    pub(crate) kind: usize,
    pub(crate) title: String,
    pub(crate) text: String,
    /// For a bug: what was done, step by step, and what happened.
    pub(crate) steps: String,
    /// Pictures added: their files on this computer.
    pub(crate) pictures: Vec<PathBuf>,
    pub(crate) with_system: bool,
    pub(crate) with_log: bool,
    /// Frames to wait with the window hidden before taking the screenshot.
    pub(crate) shot: u8,
    /// Where the last report was saved.
    pub(crate) saved: Option<PathBuf>,
}

impl Feedback {
    pub(crate) fn new() -> Feedback {
        Feedback { with_system: true, with_log: true, ..Default::default() }
    }
}

/// The version of the program and the computer it runs on: nothing about the tree.
pub(crate) fn system_lines(ctx: &egui::Context, s: &Settings) -> String {
    let r = ctx.screen_rect();
    let ppp = ctx.pixels_per_point();
    format!(
        "Gilded Roots {}\nSystem: {} ({})\nWindow: {:.0} x {:.0} points, scale {:.2}\nLanguage: {}\nDrawing: {}",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        std::env::consts::ARCH,
        r.width(),
        r.height(),
        ppp,
        if s.language.is_empty() { "English" } else { s.language.as_str() },
        if s.gfx_wgpu { "wgpu" } else { "OpenGL" }
    )
}

/// The last lines of the startup problem log, and a save problem showing now, if any.
pub(crate) fn problem_lines(save_error: Option<&str>) -> String {
    let mut out = String::new();
    if let Ok(t) = std::fs::read_to_string(base_dir().join("Startup problems.txt")) {
        let lines: Vec<&str> = t.lines().filter(|l| !l.trim().is_empty()).collect();
        for l in &lines[lines.len().saturating_sub(10)..] {
            out.push_str(l);
            out.push('\n');
        }
    }
    if let Some(e) = save_error {
        out.push_str(&format!("Save problem: {e}\n"));
    }
    out.trim_end().to_string()
}

/// The report as text, in Markdown for GitHub.
pub(crate) fn report_text(f: &Feedback, system: &str, log: &str, pictures_note: bool) -> String {
    let mut b = String::new();
    b.push_str(&format!("**{}**\n\n", KINDS[f.kind.min(2)]));
    b.push_str(f.text.trim());
    b.push_str("\n\n");
    if f.kind == 0 && !f.steps.trim().is_empty() {
        b.push_str(&format!("### Steps\n\n{}\n\n", f.steps.trim()));
    }
    if pictures_note && !f.pictures.is_empty() {
        b.push_str(&format!("### Pictures\n\n{} picture(s): drag them here from the folder Gilded Roots opened.\n\n", f.pictures.len()));
    }
    if f.with_system && !system.is_empty() {
        b.push_str(&format!("### Version and system\n\n```\n{system}\n```\n\n"));
    }
    if f.with_log && !log.is_empty() {
        b.push_str(&format!("### Recent problems\n\n```\n{log}\n```\n\n"));
    }
    b.push_str("_Sent from Help > Send feedback in Gilded Roots._\n");
    b
}

/// The address of a new GitHub issue with the title and words filled in. When the report is too
/// long for a web address, the body says the full report is in report.txt instead.
pub(crate) fn issue_url(f: &Feedback, body: &str) -> String {
    let prefix = ["[Bug] ", "[Idea] ", "[Question] "][f.kind.min(2)];
    let title = format!("{prefix}{}", f.title.trim());
    let label = ["bug", "enhancement", "question"][f.kind.min(2)];
    let mut url = format!("{ISSUES}?labels={label}&title={}&body={}", crate::tools::enc(&title), crate::tools::enc(body));
    if url.len() > MOST_URL {
        let short = format!("{}\n\n_The full report is too long for a web address: it is in report.txt in the folder Gilded Roots opened. Please drag that file here too._\n", f.text.trim().chars().take(1500).collect::<String>());
        url = format!("{ISSUES}?labels={label}&title={}&body={}", crate::tools::enc(&title), crate::tools::enc(&short));
    }
    url
}

/// Saves the pictures and the report in a new folder under feedback/ in the data folder.
fn save_report(f: &Feedback, body: &str) -> Result<PathBuf, String> {
    let stamp = format!("{}-{}", today(), unix_secs() % 100000);
    let dir = base_dir().join("feedback").join(format!("Feedback {stamp}"));
    std::fs::create_dir_all(&dir).map_err(|e| io_msg(&e))?;
    for (i, p) in f.pictures.iter().enumerate() {
        let name = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| format!("picture-{}.png", i + 1));
        let to = dir.join(format!("{}-{}", i + 1, name));
        std::fs::copy(p, &to).map_err(|e| io_msg(&e))?;
    }
    std::fs::write(dir.join("report.txt"), body).map_err(|e| io_msg(&e))?;
    Ok(dir)
}

/// Keeps a screenshot of the window as a PNG file, for the report.
fn save_screenshot(img: &egui::ColorImage, ppp: f32) -> Option<PathBuf> {
    let dir = base_dir().join("feedback");
    std::fs::create_dir_all(&dir).ok()?;
    let path = dir.join(format!("Screenshot {}-{}.png", today(), unix_secs() % 100000));
    let [w, h] = img.size;
    let bytes: Vec<u8> = img.pixels.iter().flat_map(|c| c.to_array()).collect();
    let mut buf = image::RgbaImage::from_raw(w as u32, h as u32, bytes)?;
    // a Retina screen gives twice the pixels: kept at the window's own size, which is plenty to read
    if ppp > 1.2 {
        let (nw, nh) = ((w as f32 / ppp).round() as u32, (h as f32 / ppp).round() as u32);
        buf = image::imageops::resize(&buf, nw.max(1), nh.max(1), image::imageops::FilterType::Triangle);
    }
    buf.save(&path).ok()?;
    Some(path)
}

impl App {
    pub(crate) fn feedback_window(&mut self, ctx: &egui::Context) {
        let Some(mut f) = self.x.feedback.take() else { return };
        let tr = crate::i18n::tr;
        // a screenshot was asked for: the window stays out of the way until it arrives
        if f.shot > 0 {
            let got = ctx.input(|i| i.events.iter().find_map(|e| if let egui::Event::Screenshot { image, .. } = e { Some(image.clone()) } else { None }));
            if let Some(img) = got {
                match save_screenshot(&img, ctx.pixels_per_point()) {
                    Some(p) => f.pictures.push(p),
                    None => self.status = tr("The screenshot could not be kept.").to_string(),
                }
                f.shot = 0;
            } else {
                if f.shot == 2 {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot);
                    f.shot = 1;
                }
                ctx.request_repaint();
                self.x.feedback = Some(f);
                return;
            }
        }
        let mut open = true;
        let mut send = false;
        let mut copy = false;
        let system = system_lines(ctx, &self.settings);
        let log = problem_lines(self.save_error.as_deref());
        crate::look::window_of("feedback", crate::look::wtitle(tr("Send feedback"))).id(egui::Id::new("feedback")).open(&mut open).default_width(560.0).show(ctx, |ui| {
            ui.label(tr("Tell us what went wrong, what you would like, or ask a question. Nothing is sent by Gilded Roots: the button below opens a new report on the project's GitHub page in your web browser, with your words filled in, for you to check and post."));
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                for (i, k) in KINDS.iter().enumerate() {
                    ui.radio_value(&mut f.kind, i, crate::i18n::trv(k));
                }
            });
            egui::Grid::new("fb").num_columns(2).spacing([8.0, 6.0]).show(ui, |ui| {
                ui.label(tr("In a few words"));
                ui.add(egui::TextEdit::singleline(&mut f.title).hint_text(tr("e.g. The map opens too far zoomed in")).desired_width(400.0));
                ui.end_row();
                ui.label(tr("More about it"));
                ui.add(egui::TextEdit::multiline(&mut f.text).desired_rows(5).desired_width(400.0));
                ui.end_row();
                if f.kind == 0 {
                    ui.label(tr("How to make it happen"));
                    ui.add(egui::TextEdit::multiline(&mut f.steps).hint_text(tr("1. Open the Map tab\n2. Choose Everyone\n3. ...")).desired_rows(3).desired_width(400.0));
                    ui.end_row();
                }
            });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(tr("Pictures")).strong());
                if ui.button(tr("Add pictures...")).clicked() {
                    if let Some(files) = rfd::FileDialog::new().add_filter(tr("Pictures"), &["png", "jpg", "jpeg", "gif", "webp", "bmp"]).pick_files() {
                        for p in files {
                            if !f.pictures.contains(&p) {
                                f.pictures.push(p);
                            }
                        }
                    }
                }
                if ui.button(tr("Take a screenshot of Gilded Roots")).on_hover_text(tr("This window steps aside for a moment while the picture is taken")).clicked() {
                    f.shot = 2;
                }
            });
            let mut drop = None;
            ui.horizontal_wrapped(|ui| {
                for (i, p) in f.pictures.iter().enumerate() {
                    ui.vertical(|ui| {
                        ui.add(egui::Image::new(img_uri(p)).fit_to_exact_size(vec2(120.0, 90.0)).maintain_aspect_ratio(true));
                        ui.horizontal(|ui| {
                            let name = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                            ui.label(RichText::new(name.chars().take(18).collect::<String>()).small().weak());
                            if ui.small_button("x").on_hover_text(tr("Remove")).clicked() {
                                drop = Some(i);
                            }
                        });
                    });
                }
            });
            if let Some(i) = drop {
                f.pictures.remove(i);
            }
            ui.separator();
            ui.checkbox(&mut f.with_system, tr("Include the version and system"));
            if f.with_system {
                ui.label(RichText::new(&system).small().monospace().weak());
            }
            ui.add_enabled_ui(!log.is_empty(), |ui| {
                ui.checkbox(&mut f.with_log, tr("Include recent problems")).on_disabled_hover_text(tr("No problems have been noted"));
            });
            if f.with_log && !log.is_empty() {
                egui::ScrollArea::vertical().id_salt("fblog").max_height(80.0).show(ui, |ui| {
                    ui.label(RichText::new(&log).small().monospace().weak());
                });
            }
            ui.add_space(4.0);
            ui.label(RichText::new(tr("Reports on GitHub can be read by anyone, and posting needs a free GitHub account. Please leave out names, dates and places of living people, and check your pictures for anything private.")).small().color(ui.visuals().warn_fg_color));
            ui.horizontal(|ui| {
                let ready = !f.title.trim().is_empty() && !f.text.trim().is_empty();
                if ui.add_enabled(ready, egui::Button::new(RichText::new(tr("Open the report on GitHub")).strong())).on_disabled_hover_text(tr("Write a few words and a little more about it first")).clicked() {
                    send = true;
                }
                if ui.add_enabled(ready, egui::Button::new(tr("Copy the report"))).on_hover_text(tr("To paste into an email or anywhere else")).clicked() {
                    copy = true;
                }
            });
            if let Some(d) = &f.saved {
                ui.label(RichText::new(crate::i18n::trf("Saved in {}", &["Saved in ", ""], &[d.display().to_string()])).small().weak());
            }
        });
        if send {
            let body = report_text(&f, &system, &log, true);
            match save_report(&f, &body) {
                Ok(dir) => {
                    open_folder(&dir.join("report.txt"));
                    ctx.open_url(egui::OpenUrl::new_tab(issue_url(&f, &body)));
                    self.status = tr("Your report opened in the web browser. Drag the pictures in from the folder that opened, then post it there.").to_string();
                    f.saved = Some(dir);
                }
                Err(e) => self.status = crate::i18n::trf("The report could not be saved: {}", &["The report could not be saved: ", ""], &[e]),
            }
        }
        if copy {
            ctx.copy_text(report_text(&f, &system, &log, false));
            self.status = tr("Report copied.").to_string();
        }
        if open {
            self.x.feedback = Some(f);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_report_becomes_a_github_issue_address() {
        let mut f = Feedback::new();
        f.title = "Map too close".into();
        f.text = "It opens on one pin & stays there.".into();
        f.steps = "1. Open Map".into();
        f.pictures.push(PathBuf::from("/tmp/a.png"));
        let body = report_text(&f, "Gilded Roots 1.4.0", "", true);
        assert!(body.contains("### Steps") && body.contains("1 picture(s)") && !body.contains("Recent problems"));
        let url = issue_url(&f, &body);
        assert!(url.starts_with("https://github.com/dgmcint/Gilded-Roots/issues/new?labels=bug&title=%5BBug%5D+Map+too+close&body="));
        assert!(url.contains("%26+stays"));
        // a very long report is cut, and says where the rest is
        f.text = "word ".repeat(3000);
        let long = issue_url(&f, &report_text(&f, "", "", true));
        assert!(long.len() < MOST_URL + 4000 && long.contains("report.txt"));
    }
}
