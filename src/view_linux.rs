// The page in WebKitGTK (Linux).
use crate::{files, send, system, Ev};
use gtk::prelude::*;
use std::{borrow::Cow, path::Path};
use tao::{event_loop::EventLoop, platform::unix::WindowExtUnix, window::{Window, WindowBuilder}};
use wry::{http::Response, DragDropEvent, NewWindowResponse, WebContext, WebViewBuilder, WebViewBuilderExtUnix};

const PAGE: &str = "hbm://app/";

// Gives the page the same interface that WebView2 has, and zooming with Ctrl.
const BRIDGE: &str = r#"
(() => {
  let heard = [], zoom = 1;
  const send = m => window.ipc.postMessage(JSON.stringify(m));
  window.chrome = { webview: { linux: true, postMessage: send, addEventListener: (_, f) => heard.push(f) } };
  window.hbmPost = data => heard.forEach(f => f({ data }));
  const to = z => send({ cmd: 'zoom', to: zoom = Math.min(3, Math.max(.5, z)) });
  addEventListener('wheel', e => { if (e.ctrlKey) { e.preventDefault(); to(zoom * (e.deltaY < 0 ? 1.1 : 1 / 1.1)) } }, { passive: false });
  addEventListener('keydown', e => {
    if (!e.ctrlKey || e.altKey) return;
    const z = { '+': zoom * 1.1, '=': zoom * 1.1, '-': zoom / 1.1, '0': 1 }[e.key];
    if (z) { e.preventDefault(); to(z) }
  });
  addEventListener('contextmenu', e => e.preventDefault());
})();
"#;

pub struct View {
    webview: wry::WebView,
    _context: WebContext, // holds the storage of the page
}

pub fn window(events: &EventLoop<Ev>, builder: WindowBuilder) -> Result<Window, Box<dyn std::error::Error>> {
    gtk::Window::set_default_icon_name(system::APP);
    let window = builder.build(events)?;
    window.gtk_window().set_position(gtk::WindowPosition::Center); // Wayland desktops decide by themselves
    system::watch(window.gtk_window());
    Ok(window)
}

pub fn handle(_: &Window) -> isize {
    0 // linux.rs remembers the window by itself
}

// hbm://app/... are the files of the app, hbm://app/img/... the pictures from the engine
fn serve(path: &str) -> Response<Cow<'static, [u8]>> {
    let (root, name) = match path.strip_prefix("/img/") {
        Some(name) => (files::temp(), name),
        None => (files::base(), path.trim_start_matches('/')),
    };
    let kind = match Path::new(name).extension().and_then(|e| e.to_str()).unwrap_or_default() {
        "html" => "text/html; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "woff2" => "font/woff2",
        "jpg" => "image/jpeg",
        _ => "",
    };
    let body = if kind.is_empty() || name.split('/').any(|p| p == "..") { None } else { std::fs::read(root.join(name)).ok() };
    let status = if body.is_some() { 200 } else { 404 };
    Response::builder().status(status).header("Content-Type", kind).body(Cow::from(body.unwrap_or_default())).unwrap_or_default()
}

impl View {
    pub fn new(window: &Window) -> Result<Self, Box<dyn std::error::Error>> {
        let mut context = WebContext::new(Some(files::app_data()));
        let webview = WebViewBuilder::new_with_web_context(&mut context)
            .with_asynchronous_custom_protocol("hbm".into(), |_, request, answer| {
                let path = request.uri().path().to_string();
                std::thread::spawn(move || answer.respond(serve(&path)));
            })
            .with_initialization_script(BRIDGE)
            .with_ipc_handler(|request| {
                if let Ok(m) = serde_json::from_str::<serde_json::Value>(request.body()) {
                    if m["cmd"].is_string() {
                        send(Ev::Message(m, Vec::new()));
                    }
                }
            })
            .with_drag_drop_handler(|e| {
                if let DragDropEvent::Drop { paths, .. } = e {
                    send(Ev::Launch(paths.iter().map(|p| p.to_string_lossy().into_owned()).collect()));
                }
                true
            })
            .with_navigation_handler(|url| url.starts_with(PAGE) || url == "about:blank")
            .with_new_window_req_handler(|url, _| {
                if url.starts_with("https://") {
                    system::open(&url);
                }
                NewWindowResponse::Deny
            })
            .with_url(format!("{PAGE}app.html"))
            .build_gtk(window.default_vbox().ok_or("GTK")?)?;
        window.gtk_window().show_all();
        Ok(View { webview, _context: context })
    }

    pub fn focus(&self) {
        let _ = self.webview.focus();
    }

    pub fn zoom(&self, to: f64) {
        let _ = self.webview.zoom(to);
    }

    pub fn post(&self, text: &str) {
        let _ = self.webview.evaluate_script(&format!("hbmPost({text})"));
    }

    // runs the script and sends its result as the answer to the question number n
    pub fn ask(&self, script: &str, n: u64) {
        if self.webview.evaluate_script_with_callback(script, move |answer| send(Ev::CloseAnswer(n, answer))).is_err() {
            send(Ev::CloseAnswer(n, String::new()));
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn serves_only_its_own_files() {
        assert_eq!(super::serve("/../../etc/x.html").status(), 404);
        assert_eq!(super::serve("/img/../a.jpg").status(), 404);
    }
}
