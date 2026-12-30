// The window shows app.html and runs HandBrakeCLI at its request. Codec settings are put together in app.html.
// Decisions and texts belong in app.html, here is only what the system has to do (window, file dialogs, tray icon, notifications).
// Windows: system.rs and view.rs. Linux: linux.rs and view_linux.rs, with the same functions.
#![windows_subsystem = "windows"]

mod engine;
mod files;
mod tag;
#[cfg_attr(target_os = "linux", path = "linux.rs")]
mod system;
#[cfg_attr(target_os = "linux", path = "view_linux.rs")]
mod view;

use engine::{Job, Jobs};
use serde_json::{json, Value};
use std::{path::Path, sync::{atomic::Ordering, Arc, Mutex, OnceLock}, time::Duration};
use tao::{
    dpi::LogicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy},
    window::{Window, WindowBuilder},
};
use view::View;

pub enum Ev {
    Message(Value, Vec<String>), // from the page, with the paths of dropped files
    Post(String),                // to the page
    Reveal,
    Quit,
    #[cfg(windows)]
    Activated,
    #[cfg(windows)]
    Tray(u32),
    #[cfg(windows)]
    Menu(u32),
    #[cfg(target_os = "linux")]
    Launch(Vec<String>), // started again: files to open or --quit
    CloseAnswer(u64, String),
}

static JOBS: OnceLock<Arc<Jobs>> = OnceLock::new();

// Windows is shutting down and may end the process as soon as this returns, so it cannot wait for the event loop.
#[cfg(windows)]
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
    view: View,
    jobs: Arc<Jobs>,
    en: bool,
    told: bool,
    quitting: bool,
    closed: bool,
    asked: u64, // the number of the pending "may I close?" question, 0 = none
    asks: u64,
}

fn main() {
    // a second launch only shows the window already running, even when hidden in the background
    #[cfg(windows)]
    if !system::first_instance(|| send(Ev::Reveal)) {
        return;
    }
    #[cfg(target_os = "linux")]
    {
        let args = system::launch_args();
        if !system::first_instance(&args) || args.iter().any(|a| a == "--quit") {
            return;
        }
        files::open_later(args);
        system::prepare();
    }
    std::panic::set_hook(Box::new(|p| files::log(&format!("PÁD {p}"))));
    if let Err(e) = run() {
        files::log(&format!("CHYBA start: {e}"));
        #[cfg(windows)]
        system::message(0, &e.to_string(), false);
        #[cfg(target_os = "linux")]
        system::start_failed(&e.to_string());
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    files::start_log();
    files::clean_temp();
    files::make_temp()?;

    let events = EventLoopBuilder::<Ev>::with_user_event().build();
    let _ = PROXY.set(Mutex::new(events.create_proxy()));
    let window = view::window(&events, WindowBuilder::new()
        .with_title("HandBrake Modern")
        .with_inner_size(LogicalSize::new(1280.0, 800.0))
        .with_min_inner_size(LogicalSize::new(420.0, 480.0))
        .with_visible(false))?;
    #[cfg(windows)] // on Linux the desktop places the window
    if let Some(m) = window.current_monitor() {
        let (screen, size, at) = (m.size(), window.outer_size(), m.position());
        window.set_outer_position(tao::dpi::PhysicalPosition::new(
            at.x + (screen.width as i32 - size.width as i32) / 2,
            at.y + (screen.height as i32 - size.height as i32).max(0) / 2,
        ));
    }
    let view = View::new(&window)?;
    window.set_visible(true);
    view.focus();

    let mut app = App { window, view, jobs: JOBS.get_or_init(Arc::default).clone(), en: false, told: false, quitting: false, closed: false, asked: 0, asks: 0 };

    events.run(move |event, _, flow| {
        *flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => app.ask_page(false),
            Event::UserEvent(e) => app.on(e),
            _ => {}
        }
        if app.quitting {
            if !app.closed {
                app.closed = true; // more events may still come on Linux
                app.shut_down();
            }
            *flow = ControlFlow::Exit;
        }
    })
}

impl App {
    fn t<'a>(&self, cs: &'a str, english: &'a str) -> &'a str {
        if self.en { english } else { cs }
    }

    fn post(&self, text: &str) {
        self.view.post(text);
    }

    fn on(&mut self, e: Ev) {
        #[cfg(windows)]
        let hwnd = view::handle(&self.window);
        match e {
            Ev::Message(m, dropped) => self.command(m, dropped),
            Ev::Post(text) => self.post(&text),
            Ev::Reveal => self.reveal(),
            Ev::Quit => self.quitting = true,
            #[cfg(target_os = "linux")]
            Ev::Launch(args) if args.iter().any(|a| a == "--quit") => self.ask_page(true),
            #[cfg(target_os = "linux")]
            Ev::Launch(args) => {
                self.reveal();
                // going through a large folder takes a while
                std::thread::spawn(move || {
                    let found = files::videos(&args);
                    send(Ev::Post(json!({ "open": found, "none": found.is_empty() && !args.is_empty() }).to_string()));
                });
            }
            #[cfg(windows)]
            Ev::Activated => {
                system::tray_remove(hwnd);
                self.view.focus();
            }
            #[cfg(windows)]
            Ev::Tray(event) => match event {
                system::CLICK | system::BALLOON_CLICK => self.reveal(),
                system::BALLOON_END if self.window.is_visible() => system::tray_remove(hwnd),
                system::RIGHT_CLICK => system::tray_menu(hwnd, [self.t("Otevřít", "Open"), self.t("Ukončit", "Quit")]),
                _ => {}
            },
            #[cfg(windows)]
            Ev::Menu(1) => self.reveal(),
            #[cfg(windows)]
            Ev::Menu(2) => self.ask_page(true),
            #[cfg(windows)]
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
        self.view.ask(&format!("closeAsked({force})"), n);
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
                let hwnd = view::handle(&self.window);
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
        let hwnd = view::handle(&self.window);
        self.window.set_visible(false);
        system::tray_add(hwnd);
        if !self.told {
            self.told = true;
            system::balloon(hwnd,
                self.t("HandBrake Modern běží dál na pozadí", "HandBrake Modern is still running"),
                self.t(system::HIDDEN[0], system::HIDDEN[1]));
        }
    }

    fn reveal(&mut self) {
        self.window.set_visible(true);
        system::restore(view::handle(&self.window));
        self.window.set_focus();
        self.view.focus();
        system::tray_remove(view::handle(&self.window));
    }

    fn shut_down(&mut self) {
        system::tray_remove(view::handle(&self.window));
        let n = self.jobs.encoding();
        files::log(&if n > 0 { format!("Konec, nedokončená kódování: {n}") } else { "Konec".into() });
        self.jobs.kill_all();
        files::remove(&files::temp());
    }

    // ---------- commands from the page ----------
    fn command(&mut self, m: Value, dropped: Vec<String>) {
        let id = m["id"].clone();
        let cmd = m["cmd"].as_str().unwrap_or_default().to_string();
        let hwnd = view::handle(&self.window);
        let en = self.en;
        // quick things answer here, everything that can take long gets its own thread
        let quick: Option<Result<Value, String>> = match cmd.as_str() {
            "pause" => {
                self.jobs.pause(m["on"].as_bool() == Some(true));
                Some(Ok(Value::Null))
            }
            "limit" => {
                self.jobs.limit(&m);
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
            #[cfg(target_os = "linux")]
            "zoom" => {
                self.view.zoom(m["to"].as_f64().unwrap_or(1.0));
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
            "encode" => Some(jobs.add_encode(m["run"].as_i64().unwrap_or_default(), m["cpu"] == true)),
            "sample" => {
                if m["first"].as_bool() == Some(true) {
                    jobs.kill_samples(); // nobody wants the older preview any more
                }
                Some(jobs.add_sample())
            }
            "clip" => Some(jobs.add_clip(m["cpu"] == true)),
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
        "files" => files::pick_files(hwnd, t("Videa", "Videos"), t("Všechny soubory", "All files")),
        "folder" => match files::pick_folder(hwnd, t("Vybrat složku", "Choose folder"), "") {
            Some(d) => json!(files::videos(&[d])),
            None => Value::Null,
        },
        "disc" => files::pick_disc(hwnd, t("Vybrat složku", "Choose folder")),
        "dir" => json!(files::pick_folder(hwnd, t("Vybrat složku", "Choose folder"), text("dir"))),
        "drop" => json!(files::videos(&dropped)),
        "scan" => engine::scan(jobs, text("path"), if !m["few"].is_null() && Path::new(text("path")).is_file() { 10 } else { 30 })?,
        "sample" => engine::sample(m, job.ok_or("sample")?)?,
        "clip" => engine::clip(m, job.ok_or("clip")?)?,
        "encode" => engine::encode(m, job.ok_or("encode")?)?,
        "forget" => {
            files::forget(text("url"));
            Value::Null
        }
        "stop" => {
            jobs.stop(m["run"].as_i64().unwrap_or_default());
            Value::Null
        }
        _ => return Err(format!("Neznámý příkaz {cmd}")),
    })
}
