// The page in WebView2 (Windows).
use crate::{files, send, system, Ev};
use serde_json::Value;
use tao::{event_loop::EventLoop, platform::windows::{IconExtWindows, WindowExtWindows}, window::{Icon, Window, WindowBuilder}};
use webview2_com::{take_pwstr, ExecuteScriptCompletedHandler, Microsoft::Web::WebView2::Win32::*, NewWindowRequestedEventHandler, WebMessageReceivedEventHandler};
use windows_core::{Interface, HSTRING, PWSTR};
use wry::{WebContext, WebViewBuilder, WebViewBuilderExtWindows, WebViewExtWindows};

const PAGE: &str = "https://app.hbm/";

pub struct View {
    core: ICoreWebView2,
    webview: wry::WebView,
}

pub fn window(events: &EventLoop<Ev>, builder: WindowBuilder) -> Result<Window, Box<dyn std::error::Error>> {
    let window = builder.with_window_icon(Icon::from_resource(1, None).ok()).build(events)?;
    system::watch(window.hwnd() as _);
    Ok(window)
}

pub fn handle(window: &Window) -> isize {
    window.hwnd() as isize
}

impl View {
    pub fn new(window: &Window) -> Result<Self, Box<dyn std::error::Error>> {
        // the same data folder and the same address as before, so settings and learned estimates stay
        let mut context = WebContext::new(Some(files::app_data()));
        let webview = WebViewBuilder::new_with_web_context(&mut context)
            .with_browser_accelerator_keys(false) // F5 would wipe the queue
            .with_hotkeys_zoom(true) // Ctrl + wheel enlarges the page
            .with_navigation_handler(|url| url.starts_with(PAGE) || url == "about:blank")
            .build(window)?;
        let core = unsafe { webview.controller().CoreWebView2()? };
        unsafe { setup(&core)? };
        Ok(View { core, webview })
    }

    pub fn focus(&self) {
        let _ = self.webview.focus();
    }

    pub fn post(&self, text: &str) {
        let _ = unsafe { self.core.PostWebMessageAsJson(&HSTRING::from(text)) };
    }

    // runs the script and sends its result as the answer to the question number n
    pub fn ask(&self, script: &str, n: u64) {
        let done = ExecuteScriptCompletedHandler::create(Box::new(move |_, answer| {
            send(Ev::CloseAnswer(n, answer));
            Ok(())
        }));
        if unsafe { self.core.ExecuteScript(&HSTRING::from(script), &done) }.is_err() {
            send(Ev::CloseAnswer(n, String::new()));
        }
    }
}

unsafe fn setup(core: &ICoreWebView2) -> Result<(), Box<dyn std::error::Error>> {
    let folders: ICoreWebView2_3 = core.cast()?;
    folders.SetVirtualHostNameToFolderMapping(
        &HSTRING::from("app.hbm"), &HSTRING::from(files::base().as_os_str()), COREWEBVIEW2_HOST_RESOURCE_ACCESS_KIND_DENY)?;
    folders.SetVirtualHostNameToFolderMapping(
        &HSTRING::from("img.hbm"), &HSTRING::from(files::temp().as_os_str()), COREWEBVIEW2_HOST_RESOURCE_ACCESS_KIND_DENY_CORS)?;
    let settings = core.Settings()?;
    settings.SetAreDefaultContextMenusEnabled(false)?;
    settings.SetIsStatusBarEnabled(false)?;

    let mut token = 0;
    core.add_NewWindowRequested(
        &NewWindowRequestedEventHandler::create(Box::new(|_, args| {
            if let Some(a) = args {
                a.SetHandled(true)?;
                let mut uri = PWSTR::null();
                a.Uri(&mut uri)?;
                let uri = take_pwstr(uri);
                if uri.starts_with("https://") {
                    system::open(&uri);
                }
            }
            Ok(())
        })),
        &mut token,
    )?;
    core.add_WebMessageReceived(
        &WebMessageReceivedEventHandler::create(Box::new(|_, args| {
            let Some(a) = args else { return Ok(()) };
            let mut raw = PWSTR::null();
            a.WebMessageAsJson(&mut raw)?;
            let Ok(m) = serde_json::from_str::<Value>(&take_pwstr(raw)) else { return Ok(()) };
            if m["cmd"].is_string() {
                let dropped = dropped(&a).unwrap_or_default();
                send(Ev::Message(m, dropped));
            }
            Ok(())
        })),
        &mut token,
    )?;
    core.Navigate(&HSTRING::from(format!("{PAGE}app.html")))?;
    Ok(())
}

unsafe fn dropped(a: &ICoreWebView2WebMessageReceivedEventArgs) -> windows_core::Result<Vec<String>> {
    let objects = a.cast::<ICoreWebView2WebMessageReceivedEventArgs2>()?.AdditionalObjects()?;
    let mut count = 0;
    objects.Count(&mut count)?;
    let mut out = Vec::new();
    for i in 0..count {
        let file: ICoreWebView2File = objects.GetValueAtIndex(i)?.cast()?;
        let mut path = PWSTR::null();
        file.Path(&mut path)?;
        out.push(take_pwstr(path));
    }
    Ok(out)
}
