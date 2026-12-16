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
    }
    let events = EventLoopBuilder::<Say>::with_user_event().build();
    let tell = events.create_proxy();
    let later = events.create_proxy();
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
            Event::UserEvent(Say::Gone) => *flow = ControlFlow::Exit,
            _ => {}
        }
    });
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
    fn a_book_window_only_opens_our_own_book() {
        assert!(super::ours("http://127.0.0.1:50123/0123456789abcdef0123456789abcdef/"));
        for bad in ["", "http://example.com/0123456789abcdef0123456789abcdef/", "http://127.0.0.1:80@example.com/0123456789abcdef0123456789", "file:///etc/passwd", "http://127.0.0.1:50123/"] {
            assert!(!super::ours(bad), "{}", bad);
        }
    }
}
