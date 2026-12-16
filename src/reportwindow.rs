//! A window of our own for reports, lists and blank forms, with the computer's own web view in it,
//! like the photo book's window (bookwindow.rs), and started the same way.
//!
//! The page is read once, when the window opens, so several can be open side by side. It is shown
//! under an address of our own, which can give it the pictures the page names and nothing else.

pub(crate) const WORD: &str = "--report-window";

#[derive(serde::Deserialize)]
struct Ask {
    page: std::path::PathBuf,
    browser: String,
}

/// When this copy of the program was started to be a report window, be one, and never return.
pub(crate) fn run_if_asked() {
    if !std::env::args().skip(1).any(|a| a == WORD) {
        return;
    }
    let mut line = String::new();
    let _ = std::io::stdin().read_line(&mut line);
    let Ok(ask) = serde_json::from_str::<Ask>(&line) else { std::process::exit(2) };
    let Ok(html) = std::fs::read_to_string(&ask.page) else { std::process::exit(2) };
    show(ask, html);
    std::process::exit(3);
}

/// The page with its pictures at addresses of our own, and the files they stand for.
#[cfg_attr(not(any(target_os = "macos", windows, feature = "linux-book-window")), allow(dead_code))]
fn pictures(html: &str) -> (String, Vec<String>) {
    const MARK: &str = "src=\"file://";
    let (mut out, mut files) = (String::with_capacity(html.len()), Vec::new());
    let mut rest = html;
    while let Some(i) = rest.find(MARK) {
        let from = i + MARK.len() - "file://".len();
        let Some(end) = rest[from..].find('"') else { break };
        out.push_str(&rest[..from]);
        out.push_str(&format!("picture/{}", files.len()));
        files.push(crate::ged7::url_to_path(&rest[from..from + end].replace("&amp;", "&")));
        rest = &rest[from + end..];
    }
    out.push_str(rest);
    (out, files)
}

#[cfg_attr(not(any(target_os = "macos", windows, feature = "linux-book-window")), allow(dead_code))]
fn title_of(html: &str) -> String {
    let t = html.split_once("<title>").and_then(|r| r.1.split_once("</title>")).map_or("", |r| r.0);
    let t = t.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&amp;", "&");
    if t.trim().is_empty() { "Gilded Roots".to_string() } else { t }
}

#[cfg(not(any(target_os = "macos", windows, feature = "linux-book-window")))]
fn show(ask: Ask, _html: String) {
    let _ = ask.browser;
}

#[cfg(any(target_os = "macos", windows, feature = "linux-book-window"))]
fn show(ask: Ask, html: String) {
    use tao::event::{Event, WindowEvent};
    use tao::event_loop::{ControlFlow, EventLoopBuilder};
    enum Say {
        Gone,
        Print,
        Browser,
    }
    let wide = html.contains("<body class=\"land");
    let events = EventLoopBuilder::<Say>::with_user_event().build();
    let (tell, said) = (events.create_proxy(), events.create_proxy());
    std::thread::spawn(move || {
        // nothing more is ever sent: this returns when Gilded Roots closes its end
        let _ = std::io::copy(&mut std::io::stdin(), &mut std::io::sink());
        let _ = tell.send_event(Say::Gone);
    });
    #[cfg(target_os = "macos")]
    let _menu = crate::bookwindow::mac_menu("Gilded Roots");
    let size = if wide { (1160.0, 860.0) } else { (900.0, 900.0) };
    let window = match tao::window::WindowBuilder::new()
        .with_title(title_of(&html))
        .with_inner_size(tao::dpi::LogicalSize::new(size.0, size.1))
        .with_min_inner_size(tao::dpi::LogicalSize::new(420.0, 360.0))
        .build(&events)
    {
        Ok(w) => w,
        Err(_) => return,
    };
    let (page, files) = pictures(&html);
    // a Mac web view does nothing when a page asks to print, so the window is asked instead
    let script = format!(
        "window.GRwindow=true;\
         (function(){{\
         var say=function(w){{window.ipc.postMessage(w)}};\
         if({mac})window.print=function(){{say('print')}};\
         document.addEventListener('keydown',function(e){{if((e.metaKey||e.ctrlKey)&&e.key==='p'){{e.preventDefault();window.print()}}}});\
         document.addEventListener('DOMContentLoaded',function(){{\
         var s=document.createElement('style');s.textContent='#grSafari{{display:none!important}}';document.head.appendChild(s);\
         var n=document.querySelector('.noprint');if(!n)return;\
         var b=document.createElement('button');b.textContent={label};b.style.marginLeft='8px';b.onclick=function(){{say('browser')}};\
         var p=n.querySelector('button');if(p)p.after(b);else n.appendChild(b);\
         }})}})();",
        mac = cfg!(target_os = "macos"),
        label = serde_json::to_string(&ask.browser).unwrap_or_else(|_| "\"\"".into()).replace('<', "\\u003c"),
    );
    let mut place = wry::WebContext::new(Some(std::env::temp_dir().join("gilded-roots-report")));
    let builder = wry::WebViewBuilder::new_with_web_context(&mut place)
        .with_custom_protocol("gildedroots".into(), move |_, ask| {
            let path = ask.uri().path();
            let (kind, body) = match path.strip_prefix("/picture/") {
                _ if path == "/" => ("text/html; charset=utf-8", Some(page.clone().into_bytes())),
                Some(n) => {
                    let f = n.parse::<usize>().ok().and_then(|n| files.get(n));
                    let kind = match f.map(|f| crate::ext_of(f)).as_deref() {
                        Some("png") => "image/png",
                        Some("gif") => "image/gif",
                        Some("webp") => "image/webp",
                        Some("bmp") => "image/bmp",
                        _ => "image/jpeg",
                    };
                    (kind, f.and_then(|f| std::fs::read(f).ok()))
                }
                None => ("text/plain", None),
            };
            let code = if body.is_some() { 200 } else { 404 };
            wry::http::Response::builder().status(code).header("Content-Type", kind).body(body.unwrap_or_default().into()).unwrap_or_default()
        })
        .with_url("gildedroots://localhost/")
        .with_initialization_script(script)
        .with_ipc_handler(move |m| {
            let _ = said.send_event(match m.body().as_str() {
                "print" => Say::Print,
                "browser" => Say::Browser,
                _ => return,
            });
        })
        // a web address in a source opens in the browser; this window only shows the report
        .with_navigation_handler(|to| {
            let ours = to.starts_with("gildedroots://localhost") || to.starts_with("http://gildedroots.localhost") || to == "about:blank";
            if !ours && (to.starts_with("https://") || to.starts_with("http://")) {
                crate::photobook::open_url(&to);
            }
            ours
        })
        .with_new_window_req_handler(|to, _| {
            if to.starts_with("https://") || to.starts_with("http://") {
                crate::photobook::open_url(&to);
            }
            wry::NewWindowResponse::Deny
        });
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
    let Ok(view) = view else { return };
    let _ = view.focus();
    events.run(move |e, _, flow| {
        *flow = ControlFlow::Wait;
        match e {
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } | Event::UserEvent(Say::Gone) => *flow = ControlFlow::Exit,
            Event::UserEvent(Say::Print) => print(&view, wide),
            Event::UserEvent(Say::Browser) => {
                // another report may have been made since: put this one back first
                if std::fs::write(&ask.page, &html).is_ok() {
                    crate::open_path(&ask.page);
                }
            }
            _ => {}
        }
    });
}

/// The Mac's print window, with the paper already turned the right way. The margins are the same
/// 12 mm that the pages ask a browser for.
#[cfg(target_os = "macos")]
fn print(view: &wry::WebView, wide: bool) {
    use objc2_app_kit::{NSPaperOrientation, NSPrintInfo};
    use wry::WebViewExtMacOS;
    let info = NSPrintInfo::sharedPrintInfo();
    info.setOrientation(if wide { NSPaperOrientation::Landscape } else { NSPaperOrientation::Portrait });
    info.setHorizontallyCentered(false);
    info.setVerticallyCentered(false);
    let m = 34.0;
    let _ = view.print_with_options(&wry::PrintOptions { margins: wry::PrintMargin { top: m, right: m, bottom: m, left: m } });
}

#[cfg(any(windows, all(target_os = "linux", feature = "linux-book-window")))]
fn print(view: &wry::WebView, _wide: bool) {
    let _ = view.print();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pictures_get_addresses_of_our_own() {
        let (p, f) = pictures("<img src=\"file:///a/Gilded%20Roots/x.jpg\" style=\"w\"><img src=\"data:x\"><img src=\"file:///b.png\">");
        assert_eq!(p, "<img src=\"picture/0\" style=\"w\"><img src=\"data:x\"><img src=\"picture/1\">");
        assert_eq!(f, ["/a/Gilded Roots/x.jpg", "/b.png"]);
        assert_eq!(title_of("<html><title>Smith &amp; Jones</title>"), "Smith & Jones");
    }
}
