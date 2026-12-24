//! Is there a newer Gilded Roots? Asked of the program's own page on GitHub: when the patron
//! chooses Help > Check for a new version, or about once a week if they have turned that on.
//!
//! Nothing about the patron or their tree is sent. It is the same visit a browser makes to the
//! download page, and nothing is downloaded or installed: that is left to the patron. The
//! computer's own `curl` makes the visit (Windows 10 and later, macOS and nearly every Linux have
//! it); without it the window offers the download page instead.

use super::*;
use std::sync::mpsc::Receiver;

const LATEST: &str = "https://github.com/dgmcint/Gilded-Roots/releases/latest";
const WEEK: i64 = 7;

#[derive(Default)]
pub(crate) struct NewVer {
    open: bool,
    asking: Option<Receiver<Option<String>>>,
    /// The window was asked for, so it says what was found even when there is nothing new.
    by_hand: bool,
    /// What was found: the newest version, or None when it could not be learned.
    found: Option<Option<String>>,
    looked_once: bool,
}

/// "v1.12.0" as numbers that can be compared. A trial version ("1.4.0-beta") is not one.
fn numbers(v: &str) -> Option<[u32; 3]> {
    let mut n = v.trim().trim_start_matches(['v', 'V']).split('.').map(|p| p.parse::<u32>().ok());
    let out = [n.next()??, n.next()??, n.next().unwrap_or(Some(0))?];
    n.next().is_none().then_some(out)
}

pub(crate) fn newer(found: &str, than: &str) -> bool {
    matches!((numbers(found), numbers(than)), (Some(a), Some(b)) if a > b)
}

/// The version in the address the download page leads to.
fn version_in(address: &str) -> Option<String> {
    let rest = address.trim().strip_prefix("https://github.com/")?;
    let tag = rest.split_once("/releases/tag/")?.1.split(['?', '#', '/']).next()?;
    numbers(tag)?;
    Some(tag.trim_start_matches(['v', 'V']).to_string())
}

/// Ask where the download page leads. None when there is no internet, or no curl.
fn ask() -> Option<String> {
    let mut c = std::process::Command::new(if cfg!(windows) { "curl.exe" } else { "curl" });
    c.args(["--silent", "--head", "--proto", "=https", "--max-time", "15", "-AGildedRoots", "--output", if cfg!(windows) { "NUL" } else { "/dev/null" }, "--write-out", "%{redirect_url}", LATEST]);
    c.stdin(std::process::Stdio::null()).stderr(std::process::Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000); // no black window
    }
    version_in(&String::from_utf8_lossy(&c.output().ok()?.stdout))
}

/// Days since 1970.
fn day() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| (d.as_secs() / 86_400) as i64)
}

impl App {
    pub(crate) fn check_for_new_version(&mut self) {
        let n = &mut self.x.newver;
        (n.open, n.by_hand, n.found) = (true, true, None);
        self.start_asking();
    }

    fn start_asking(&mut self) {
        if self.x.newver.asking.is_some() {
            return;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(ask());
        });
        self.x.newver.asking = Some(rx);
        self.settings.update_day = day();
        save_settings(&self.settings);
    }

    pub(crate) fn new_version_window(&mut self, ctx: &egui::Context) {
        let tr = crate::i18n::tr;
        if !self.x.newver.looked_once {
            self.x.newver.looked_once = true;
            // (a clock set back does not stop it for good)
            if self.settings.update_check && (day() - self.settings.update_day).abs() >= WEEK {
                self.start_asking();
            }
        }
        if let Some(rx) = &self.x.newver.asking {
            match rx.try_recv() {
                Ok(v) => {
                    // on its own it speaks up only for something new that has not been passed over
                    let news = v.as_ref().is_some_and(|v| newer(v, env!("CARGO_PKG_VERSION")) && *v != self.settings.update_skip);
                    let n = &mut self.x.newver;
                    n.open |= news;
                    (n.asking, n.found) = (None, Some(v));
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => ctx.request_repaint_after(std::time::Duration::from_millis(300)),
                Err(_) => {
                    self.x.newver.asking = None;
                    self.x.newver.found = Some(None);
                }
            }
        }
        if !self.x.newver.open {
            return;
        }
        let mine = env!("CARGO_PKG_VERSION");
        let found = self.x.newver.found.clone();
        let by_hand = self.x.newver.by_hand;
        let (mut open, mut close, mut changed) = (true, false, false);
        crate::look::window_of("newver.open", crate::look::wtitle(tr("New version"))).id(egui::Id::new("new-version")).open(&mut open).collapsible(false).resizable(false).pivot(Align2::CENTER_CENTER).default_pos(ctx.screen_rect().center()).show(ctx, |ui| {
            ui.set_width(430.0);
            match &found {
                None => {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(tr("Looking for a new version..."));
                    });
                }
                Some(Some(v)) if newer(v, mine) => {
                    ui.heading(crate::i18n::trf("Gilded Roots {} is ready", &["Gilded Roots ", " is ready"], std::slice::from_ref(v)));
                    ui.label(crate::i18n::trf("You have version {}.", &["You have version ", "."], &[mine.to_string()]));
                    ui.add_space(4.0);
                    ui.label(tr("It is free, and it is up to you. Your tree stays where it is: download the new version and install it over this one. Make a backup first."));
                    ui.add_space(8.0);
                    ui.horizontal_wrapped(|ui| {
                        if ui.button(RichText::new(tr("Open the download page")).strong()).clicked() {
                            crate::photobook::open_url(LATEST);
                            close = true;
                        }
                        if ui.button(tr("Later")).clicked() {
                            close = true;
                        }
                        if !by_hand && ui.button(tr("Skip this version")).clicked() {
                            self.settings.update_skip = v.clone();
                            (changed, close) = (true, true);
                        }
                    });
                }
                Some(Some(_)) => {
                    ui.heading(tr("You have the newest version"));
                    ui.label(crate::i18n::trf("You have version {}.", &["You have version ", "."], &[mine.to_string()]));
                }
                Some(None) => {
                    ui.label(tr("Could not find out. This computer may not be connected to the internet. You can also look at the download page yourself."));
                    ui.add_space(6.0);
                    if ui.button(tr("Open the download page")).clicked() {
                        crate::photobook::open_url(LATEST);
                        close = true;
                    }
                }
            }
            ui.add_space(8.0);
            ui.separator();
            changed |= self.new_version_choice(ui);
        });
        if changed {
            save_settings(&self.settings);
        }
        if !open || close {
            let n = &mut self.x.newver;
            (n.open, n.by_hand) = (false, false);
        }
    }

    /// The choice to be told, also in Settings. Off until it is turned on.
    pub(crate) fn new_version_choice(&mut self, ui: &mut egui::Ui) -> bool {
        let tr = crate::i18n::tr;
        let c = ui.checkbox(&mut self.settings.update_check, tr("Tell me when there is a new version")).changed();
        ui.label(RichText::new(tr("Looks at the Gilded Roots page on GitHub about once a week. Nothing about you or your family is sent, and nothing is installed by itself.")).small().color(crate::settings::soft_text(ui)));
        c
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_higher_version_is_news() {
        for (a, b) in [("1.3.1", "1.3.0"), ("v1.10.0", "1.9.9"), ("2.0", "1.99.99")] {
            assert!(newer(a, b) && !newer(b, a), "{a} {b}");
        }
        for (a, b) in [("1.3.0", "1.3.0"), ("", "1.3.0"), ("1.4.0-beta", "1.3.0"), ("latest", "1.3.0"), ("1.2.3.4", "1.0.0")] {
            assert!(!newer(a, b), "{a} {b}");
        }
        assert!(numbers(env!("CARGO_PKG_VERSION")).is_some());
    }

    #[test]
    fn the_version_is_read_from_the_address() {
        assert_eq!(version_in("https://github.com/dgmcint/Gilded-Roots/releases/tag/v1.3.0").as_deref(), Some("1.3.0"));
        for bad in ["", "https://github.com/dgmcint/Gilded-Roots/releases", "https://example.com/releases/tag/v9.0.0", "https://github.com/a/b/releases/tag/nightly"] {
            assert_eq!(version_in(bad), None, "{bad}");
        }
    }

    /// Asks for real: cargo test asks_github -- --ignored --nocapture
    #[test]
    #[ignore]
    fn asks_github() {
        println!("NEWEST {:?}", ask());
    }
}
