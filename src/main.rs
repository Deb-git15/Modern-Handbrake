// The window shows app.html and runs HandBrakeCLI.exe at its request. Codec settings are put together in app.html.
// Linux is planned: decisions and texts belong in app.html, here is only what the system has to do (window, file dialogs, tray icon, notifications).
#![windows_subsystem = "windows"]

mod ai;
mod engine;
mod files;
mod heif;
mod lens;
mod photo;
mod system;

use engine::{Job, Jobs};
use serde_json::{json, Value};
use std::{path::Path, sync::{atomic::Ordering, Arc, Mutex, OnceLock}, time::Duration};
use tao::{
    dpi::{LogicalSize, PhysicalPosition},
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy},
    platform::windows::{IconExtWindows, WindowExtWindows},
    window::{Icon, Window, WindowBuilder},
};
use webview2_com::{take_pwstr, ExecuteScriptCompletedHandler, Microsoft::Web::WebView2::Win32::*, NewWindowRequestedEventHandler, WebMessageReceivedEventHandler};
use windows_core::{Interface, HSTRING, PWSTR};
use wry::{WebContext, WebViewBuilder, WebViewBuilderExtWindows, WebViewExtWindows};

const PAGE: &str = "https://app.hbm/";

pub enum Ev {
    Message(Value, Vec<String>), // from the page, with the paths of dropped files
    Post(String),                // to the page
    Reveal,
    Quit,
    Activated,
    Tray(u32),
    Menu(u32),
    CloseAnswer(u64, String),
}

static JOBS: OnceLock<Arc<Jobs>> = OnceLock::new();

// Windows is shutting down and may end the process as soon as this returns, so it cannot wait for the event loop.
pub fn session_end() {
    if let Some(jobs) = JOBS.get() {
        files::log("Konec, vypínání Windows");
        jobs.kill_all();
        files::remove(&files::temp());
    }
}

static PROXY: OnceLock<Mutex<EventLoopProxy<Ev>>> = OnceLock::new();
pub fn send(e: Ev) {
    if let Some(p) = PROXY.get() {
        let _ = p.lock().unwrap().send_event(e);
    }
}

struct App {
    window: Window,
    core: ICoreWebView2,
    webview: wry::WebView,
    jobs: Arc<Jobs>,
    en: bool,
    told: bool,
    quitting: bool,
    asked: u64, // the number of the pending "may I close?" question, 0 = none
    asks: u64,
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|a| a == "--ai") {
        std::process::exit(ai::main(&args[1..]));
    }
    // a second launch only shows the window already running, even when hidden in the background
    if !system::first_instance(|| send(Ev::Reveal)) {
        return;
    }
    std::panic::set_hook(Box::new(|p| files::log(&format!("PÁD {p}"))));
    if let Err(e) = run() {
        files::log(&format!("CHYBA start: {e}"));
        system::message(0, &e.to_string(), false);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    files::start_log();
    files::clean_temp();
    std::fs::create_dir_all(files::temp())?;

    let events = EventLoopBuilder::<Ev>::with_user_event().build();
    let _ = PROXY.set(Mutex::new(events.create_proxy()));
    let icon = Icon::from_resource(1, None).ok();
    let window = WindowBuilder::new()
        .with_title("HandBrake Modern Experiment")
        .with_inner_size(LogicalSize::new(1280.0, 800.0))
        .with_min_inner_size(LogicalSize::new(420.0, 480.0))
        .with_window_icon(icon)
        .with_visible(false)
        .build(&events)?;
    if let Some(m) = window.current_monitor() {
        let (screen, size, at) = (m.size(), window.outer_size(), m.position());
        window.set_outer_position(PhysicalPosition::new(
            at.x + (screen.width as i32 - size.width as i32) / 2,
            at.y + (screen.height as i32 - size.height as i32).max(0) / 2,
        ));
    }
    system::watch(window.hwnd() as _);

    // the same data folder and the same address as before, so settings and learned estimates stay
    let mut context = WebContext::new(Some(files::app_data()));
    let webview = WebViewBuilder::new_with_web_context(&mut context)
        .with_browser_accelerator_keys(false) // F5 would wipe the queue
        .with_hotkeys_zoom(true) // Ctrl + wheel enlarges the page
        .with_navigation_handler(|url| url.starts_with(PAGE) || url == "about:blank")
        .build(&window)?;
    let core = unsafe { webview.controller().CoreWebView2()? };
    unsafe { setup(&core)? };
    window.set_visible(true);
    let _ = webview.focus();

    let mut app = App { window, core, webview, jobs: JOBS.get_or_init(Arc::default).clone(), en: false, told: false, quitting: false, asked: 0, asks: 0 };

    events.run(move |event, _, flow| {
        *flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => app.ask_page(false),
            Event::UserEvent(e) => app.on(e),
            _ => {}
        }
        if app.quitting {
            app.shut_down();
            *flow = ControlFlow::Exit;
        }
    })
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

impl App {
    fn t<'a>(&self, cs: &'a str, english: &'a str) -> &'a str {
        if self.en { english } else { cs }
    }

    fn post(&self, text: &str) {
        let _ = unsafe { self.core.PostWebMessageAsJson(&HSTRING::from(text)) };
    }

    fn on(&mut self, e: Ev) {
        let hwnd = self.window.hwnd() as isize;
        match e {
            Ev::Message(m, dropped) => self.command(m, dropped),
            Ev::Post(text) => self.post(&text),
            Ev::Reveal => self.reveal(),
            Ev::Quit => self.quitting = true,
            Ev::Activated => {
                system::tray_remove(hwnd);
                let _ = self.webview.focus();
            }
            Ev::Tray(event) => match event {
                system::CLICK | system::BALLOON_CLICK => self.reveal(),
                system::BALLOON_END if self.window.is_visible() => system::tray_remove(hwnd),
                system::RIGHT_CLICK => system::tray_menu(hwnd, [self.t("Otevřít", "Open"), self.t("Ukončit", "Quit")]),
                _ => {}
            },
            Ev::Menu(1) => self.reveal(),
            Ev::Menu(2) => self.ask_page(true),
            Ev::Menu(_) => {}
            Ev::CloseAnswer(n, answer) => {
                if n == self.asked {
                    self.asked = 0;
                    self.close_answer(&answer);
                }
            }
        }
    }

    // ---------- closing, background and notifications ----------
    // The page decides about closing. If it does not answer, the window can be closed without it.
    fn ask_page(&mut self, force: bool) {
        self.asks += 1;
        let n = self.asks;
        self.asked = n;
        let done = ExecuteScriptCompletedHandler::create(Box::new(move |_, answer| {
            send(Ev::CloseAnswer(n, answer));
            Ok(())
        }));
        let script = HSTRING::from(format!("closeAsked({force})"));
        if unsafe { self.core.ExecuteScript(&script, &done) }.is_err() {
            send(Ev::CloseAnswer(n, String::new()));
        }
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs(3));
            send(Ev::CloseAnswer(n, String::new()));
        });
    }

    fn close_answer(&mut self, answer: &str) {
        match answer {
            "\"hide\"" => self.background(),
            "\"ask\"" => self.reveal(),
            "\"quit\"" => self.quitting = true,
            _ if self.jobs.encoding() == 0 => self.quitting = true,
            _ => {
                let hwnd = self.window.hwnd() as isize;
                let question = self.t("Video se ještě kóduje. Opravdu zavřít? Rozdělaný soubor se smaže.", "A video is still encoding. Close anyway? The unfinished file will be deleted.").to_string();
                std::thread::spawn(move || {
                    if system::message(hwnd, &question, true) {
                        send(Ev::Quit);
                    }
                });
            }
        }
    }

    fn background(&mut self) {
        let hwnd = self.window.hwnd() as isize;
        self.window.set_visible(false);
        system::tray_add(hwnd);
        if !self.told {
            self.told = true;
            system::balloon(hwnd,
                self.t("HandBrake Modern běží dál na pozadí", "HandBrake Modern is still running"),
                self.t("Otevřeš ho ikonou vedle hodin, pravým tlačítkem ho ukončíš.", "Open it from the icon next to the clock, right-click to quit."));
        }
    }

    fn reveal(&mut self) {
        self.window.set_visible(true);
        system::restore(self.window.hwnd() as isize);
        self.window.set_focus();
        let _ = self.webview.focus();
        system::tray_remove(self.window.hwnd() as isize);
    }

    fn shut_down(&mut self) {
        system::tray_remove(self.window.hwnd() as isize);
        let n = self.jobs.encoding();
        files::log(&if n > 0 { format!("Konec, nedokončená kódování: {n}") } else { "Konec".into() });
        self.jobs.kill_all();
        photo::forget_all();
        files::remove(&files::temp());
    }

    // ---------- commands from the page ----------
    fn command(&mut self, m: Value, dropped: Vec<String>) {
        let id = m["id"].clone();
        let cmd = m["cmd"].as_str().unwrap_or_default().to_string();
        let hwnd = self.window.hwnd() as isize;
        let en = self.en;
        // quick things answer here, everything that can take long gets its own thread
        let quick: Option<Result<Value, String>> = match cmd.as_str() {
            "pause" => {
                self.jobs.pause(m["on"].as_bool() == Some(true));
                Some(Ok(Value::Null))
            }
            "dark" => {
                system::dark(hwnd, m["on"].as_bool() == Some(true));
                Some(Ok(Value::Null))
            }
            "lang" => {
                self.en = m["en"].as_bool() == Some(true);
                Some(Ok(Value::Null))
            }
            "log" => {
                files::log(m["text"].as_str().unwrap_or_default());
                Some(Ok(Value::Null))
            }
            "logfile" => Some(files::log_file(m["do"].as_str().unwrap_or_default()).map(|_| Value::Null)),
            "notify" => {
                if !system::is_active() {
                    system::tray_add(hwnd);
                    system::balloon(hwnd, m["title"].as_str().unwrap_or_default(), m["text"].as_str().unwrap_or_default());
                }
                Some(Ok(Value::Null))
            }
            "show" => {
                system::show(m["path"].as_str().unwrap_or_default());
                Some(Ok(Value::Null))
            }
            "quit" => {
                self.post(&json!({ "id": id, "data": null }).to_string());
                send(Ev::Quit);
                return;
            }
            _ => None,
        };
        if let Some(result) = quick {
            self.post(&reply(&id, &cmd, &m, result));
            return;
        }
        // registered right away, so that a stop arriving next already finds it
        let jobs = self.jobs.clone();
        let job: Option<Arc<Job>> = match cmd.as_str() {
            "download" => Some(jobs.add_download()),
            "encode" | "tool" | "photo" => Some(jobs.add_encode(m["run"].as_i64().unwrap_or_default())),
            "sample" => {
                if m["first"].as_bool() == Some(true) {
                    jobs.kill_samples(); // nobody wants the older preview any more
                }
                Some(jobs.add_sample())
            }
            "photoview" => {
                jobs.kill_samples();
                Some(jobs.add_sample())
            }
            "clip" | "photoinfo" | "photothumb" => Some(jobs.add_other()),
            _ => None,
        };
        std::thread::spawn(move || {
            let work = std::panic::AssertUnwindSafe(|| work(&cmd, &m, dropped, &jobs, job.as_ref(), hwnd, en));
            let result = std::panic::catch_unwind(work).unwrap_or_else(|_| Err("Vnitřní chyba aplikace".into()));
            if let Some(job) = &job {
                job.done.store(true, Ordering::SeqCst);
                jobs.remove(job);
            }
            send(Ev::Post(reply(&id, &cmd, &m, result)));
        });
    }
}

fn reply(id: &Value, cmd: &str, m: &Value, result: Result<Value, String>) -> String {
    match result {
        Ok(data) => json!({ "id": id, "data": data }),
        Err(error) => {
            if cmd != "logfile" {
                let name = m["path"].as_str().and_then(|p| Path::new(p).file_name()).unwrap_or_default().to_string_lossy().into_owned();
                files::log(&format!("CHYBA {cmd} {name}: {error}"));
            }
            json!({ "id": id, "error": error })
        }
    }
    .to_string()
}

fn work(cmd: &str, m: &Value, dropped: Vec<String>, jobs: &Jobs, job: Option<&Arc<Job>>, hwnd: isize, en: bool) -> Result<Value, String> {
    let t = |cs: &'static str, english: &'static str| if en { english } else { cs };
    let text = |key: &str| m[key].as_str().unwrap_or_default();
    Ok(match cmd {
        "hello" => engine::hello(jobs)?,
        "have" => engine::have(m),
        "forget" => engine::forget(m)?,
        "download" => engine::download(m, job.ok_or("download")?)?,
        "tool" => engine::tool(m, job.ok_or("tool")?)?,
        "subtitles" => engine::subtitles(m)?,
        "clean" => engine::clean(m),
        "stopdownload" => {
            jobs.kill_downloads();
            Value::Null
        }
        "files" => files::pick_files(hwnd, t("Videa", "Videos"), t("Všechny soubory", "All files")),
        "folder" => match files::pick_folder(hwnd, t("Vybrat složku", "Choose folder"), "") {
            Some(d) => files::videos(&[d]),
            None => Value::Null,
        },
        "disc" => files::pick_disc(hwnd, t("Vybrat složku", "Choose folder")),
        "dir" => json!(files::pick_folder(hwnd, t("Vybrat složku", "Choose folder"), text("dir"))),
        "drop" => files::videos(&dropped),
        "photofiles" => photo::pick(hwnd, t("Fotky", "Photos"), t("Všechny soubory", "All files")),
        "photofolder" => files::pick_folder(hwnd, t("Vybrat složku", "Choose folder"), "").map_or(Value::Null, |d| photo::list(&[d])),
        "photodrop" => photo::list(&dropped),
        "photoinfo" => photo::info(m, job.ok_or("photoinfo")?)?,
        "photothumb" => photo::thumb(m, job.ok_or("photothumb")?)?,
        "photoview" => photo::view(m, job.ok_or("photoview")?)?,
        "photo" => photo::convert(m, job.ok_or("photo")?)?,
        "scan" => engine::scan(jobs, text("path"), if !m["few"].is_null() && Path::new(text("path")).is_file() { 10 } else { 30 })?,
        "sample" => engine::sample(m, job.ok_or("sample")?)?,
        "clip" => engine::clip(m, job.ok_or("clip")?)?,
        "encode" => engine::encode(m, job.ok_or("encode")?)?,
        "stop" => {
            jobs.stop(m["run"].as_i64().unwrap_or_default());
            Value::Null
        }
        _ => return Err(format!("Neznámý příkaz {cmd}")),
    })
}
