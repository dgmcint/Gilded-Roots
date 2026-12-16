//! The photo book's own window.
//!
//! The book maker is a web page (see photobook.rs), so its window holds the computer's own web
//! view: WebKit on a Mac, Edge WebView2 on Windows. The window is a second copy of Gilded Roots
//! started with `--photo-book-window`, which keeps it apart from the main window: if the web view
//! has trouble, the tree is not touched. It is told its address on its standard input, so the key
//! in the address never shows in the list of running programs, and it closes when that input does,
//! which is when Gilded Roots closes.
//!
//! Where there is no web view, or it will not start, the book opens in the browser instead.
//! Linux always uses the browser, unless built with the feature `linux-book-window` (for testing).

/// The word on the command line that makes this copy of the program a book window.
const WORD: &str = "--photo-book-window";

/// Open the book at `url` in a window of its own. False when this build has no window for it.
pub(crate) fn open(url: &str) -> bool {
    let back = url.to_string();
    start(WORD, url, move || crate::photobook::open_url(&back))
}

/// Open a report's page in a window of its own (see reportwindow.rs). False when there is none.
pub(crate) fn open_report(page: &std::path::Path) -> bool {
    let what = serde_json::json!({"page": page, "browser": crate::i18n::tr("Open in my web browser")}).to_string();
    let page = page.to_path_buf();
    start(crate::reportwindow::WORD, &what, move || crate::open_path(&page))
}

/// Start another copy of the program as a window, and tell it what to show. If the window fails,
/// `otherwise` is done instead.
fn start(word: &str, what: &str, otherwise: impl FnOnce() + Send + 'static) -> bool {
    use std::io::Write;
    if !have() {
        return false;
    }
    let Ok(me) = std::env::current_exe() else { return false };
    let Ok(mut child) = std::process::Command::new(me).arg(word).stdin(std::process::Stdio::piped()).spawn() else { return false };
    let Some(mut pipe) = child.stdin.take() else { return false };
    if writeln!(pipe, "{}", what).is_err() {
        return false;
    }
    let _ = std::thread::Builder::new().name("second-window".into()).spawn(move || {
        // the pipe is held open for as long as the window is, and closes with Gilded Roots
        let done = child.wait();
        drop(pipe);
        if !done.map_or(false, |s| s.success()) {
            otherwise();
        }
    });
    true
}

/// When this copy of the program was started to be a book window, be one, and never return.
pub(crate) fn run_if_asked() {
    if !std::env::args().skip(1).any(|a| a == WORD) {
        return;
    }
    let mut url = String::new();
    let _ = std::io::stdin().read_line(&mut url);
    let url = url.trim().to_string();
    // only ever a book lent by Gilded Roots on this computer
    if !ours(&url) {
        std::process::exit(2);
    }
    show(url);
    std::process::exit(3);
}

fn ours(url: &str) -> bool {
    url.strip_prefix("http://127.0.0.1:").and_then(|r| r.split_once('/')).map_or(false, |(port, key)| port.parse::<u16>().is_ok() && key.len() > 20)
}

const fn have() -> bool {
    cfg!(any(target_os = "macos", windows, feature = "linux-book-window"))
}

#[cfg(not(any(target_os = "macos", windows, feature = "linux-book-window")))]
fn show(_url: String) {}

#[cfg(any(target_os = "macos", windows, feature = "linux-book-window"))]
fn show(url: String) {
    use tao::event::{Event, WindowEvent};
    use tao::event_loop::{ControlFlow, EventLoopBuilder};
    enum Say {
        /// Gilded Roots has closed, or this window has finished saving.
        Gone,
        /// Print the pages now shown, on paper this many inches wide and high.
        Print(f64, f64),
    }
    let events = EventLoopBuilder::<Say>::with_user_event().build();
    let tell = events.create_proxy();
    let later = events.create_proxy();
    let asked = events.create_proxy();
    std::thread::spawn(move || {
        // nothing more is ever sent: this returns when Gilded Roots closes its end
        let _ = std::io::copy(&mut std::io::stdin(), &mut std::io::sink());
        let _ = tell.send_event(Say::Gone);
    });
    #[cfg(target_os = "macos")]
    let _menu = mac_menu("Gilded Roots photo book");
    let window = match tao::window::WindowBuilder::new()
        .with_title("Gilded Roots photo book")
        .with_inner_size(tao::dpi::LogicalSize::new(1280.0, 860.0))
        .with_min_inner_size(tao::dpi::LogicalSize::new(480.0, 480.0))
        .build(&events)
    {
        Ok(w) => w,
        Err(_) => return,
    };
    let root: String = url.splitn(4, '/').take(3).collect::<Vec<_>>().join("/") + "/";
    // Windows keeps the web view's working files in a folder; beside the program may not be allowed
    let mut place = wry::WebContext::new(Some(std::env::temp_dir().join("gilded-roots-photo-book")));
    let builder = wry::WebViewBuilder::new_with_web_context(&mut place)
        .with_url(format!("{}#window", url))
        // a Mac web view does nothing when a page asks to print, so the page asks this window
        .with_initialization_script(if cfg!(target_os = "macos") { "window.GRprint=1" } else { "" })
        .with_ipc_handler(move |m| {
            if let Some((w, h)) = paper(m.body()) {
                let _ = asked.send_event(Say::Print(w, h));
            }
        })
        // this window only ever shows the book
        .with_navigation_handler(move |to| to.starts_with(&root) || to == "about:blank");
    #[cfg(not(target_os = "linux"))]
    let view = builder.build(&window);
    #[cfg(target_os = "linux")]
    let view = {
        use tao::platform::unix::WindowExtUnix;
        use wry::WebViewBuilderExtUnix;
        match window.default_vbox() {
            Some(b) => builder.build_gtk(b),
            None => return,
        }
    };
    let view = match view {
        Ok(v) => v,
        Err(_) => return,
    };
    let _ = view.focus();
    let mut leaving = false;
    events.run(move |e, _, flow| {
        *flow = ControlFlow::Wait;
        match e {
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } if !leaving => {
                leaving = true;
                // the last change may be less than a second old: save it before going
                let _ = view.evaluate_script("window.__bookSave&&window.__bookSave()");
                window.set_visible(false);
                let later = later.clone();
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_millis(900));
                    let _ = later.send_event(Say::Gone);
                });
            }
            Event::UserEvent(Say::Print(w, h)) => print(&view, w, h),
            Event::UserEvent(Say::Gone) => *flow = ControlFlow::Exit,
            _ => {}
        }
    });
}

/// The paper in a message such as "print 11 8.5", in inches.
#[cfg_attr(not(any(target_os = "macos", windows, feature = "linux-book-window")), allow(dead_code))]
fn paper(said: &str) -> Option<(f64, f64)> {
    let (w, h) = said.strip_prefix("print ")?.split_once(' ')?;
    let ok = |s: &str| s.parse::<f64>().ok().filter(|n| (3.0..60.0).contains(n));
    Some((ok(w)?, ok(h)?))
}

/// The Mac's print window, with the paper already chosen and turned the right way. The pages have
/// their own white edge, so there are no margins.
#[cfg(target_os = "macos")]
fn print(view: &wry::WebView, w: f64, h: f64) {
    use objc2_app_kit::{NSPaperOrientation, NSPrintInfo};
    use wry::WebViewExtMacOS;
    let info = NSPrintInfo::sharedPrintInfo();
    info.setOrientation(NSPaperOrientation::Portrait);
    let mut size = info.paperSize();
    (size.width, size.height) = (w.min(h) * 72.0, w.max(h) * 72.0);
    info.setPaperSize(size);
    info.setOrientation(if w > h { NSPaperOrientation::Landscape } else { NSPaperOrientation::Portrait });
    info.setHorizontallyCentered(false);
    info.setVerticallyCentered(false);
    let _ = view.print_with_options(&wry::PrintOptions { margins: wry::PrintMargin { top: 0.0, right: 0.0, bottom: 0.0, left: 0.0 } });
}

#[cfg(any(windows, all(target_os = "linux", feature = "linux-book-window")))]
fn print(view: &wry::WebView, _w: f64, _h: f64) {
    let _ = view.print();
}

/// Without an Edit menu, Cmd+C, Cmd+V and the rest do nothing in a Mac web view.
#[cfg(target_os = "macos")]
pub(crate) fn mac_menu(name: &str) -> Option<muda::Menu> {
    use muda::{Menu, PredefinedMenuItem as P, Submenu};
    let app = Submenu::with_items(name, true, &[&P::hide(None), &P::hide_others(None), &P::show_all(None), &P::separator(), &P::close_window(None)]).ok()?;
    let edit = Submenu::with_items("Edit", true, &[&P::undo(None), &P::redo(None), &P::separator(), &P::cut(None), &P::copy(None), &P::paste(None), &P::select_all(None)]).ok()?;
    let window = Submenu::with_items("Window", true, &[&P::minimize(None), &P::maximize(None), &P::fullscreen(None)]).ok()?;
    let menu = Menu::with_items(&[&app, &edit, &window]).ok()?;
    menu.init_for_nsapp();
    Some(menu)
}

#[cfg(test)]
mod tests {
    #[test]
    fn only_real_paper_sizes_are_printed_on() {
        assert_eq!(super::paper("print 11 8.5"), Some((11.0, 8.5)));
        for bad in ["", "print", "print 11", "print 0 5", "print NaN 5", "print 1e9 5", "other 11 8.5"] {
            assert_eq!(super::paper(bad), None, "{bad}");
        }
    }

    #[test]
    fn a_book_window_only_opens_our_own_book() {
        assert!(super::ours("http://127.0.0.1:50123/0123456789abcdef0123456789abcdef/"));
        for bad in ["", "http://example.com/0123456789abcdef0123456789abcdef/", "http://127.0.0.1:80@example.com/0123456789abcdef0123456789", "file:///etc/passwd", "http://127.0.0.1:50123/"] {
            assert!(!super::ours(bad), "{}", bad);
        }
    }
}
