// Everything that talks to Linux directly; the counterpart of system.rs. GTK may be touched only from the main thread.
use crate::{send, Ev};
use gtk::{gio, glib, prelude::*};
use std::{
    cell::RefCell,
    cmp::Ordering,
    ffi::CString,
    io::{Read, Write},
    os::{fd::AsRawFd, unix::{ffi::OsStrExt, fs::MetadataExt, net::{UnixListener, UnixStream}, process::CommandExt}},
    path::{Path, PathBuf},
    process::{Child, Command},
    sync::{atomic::{AtomicU32, Ordering::SeqCst}, mpsc, Mutex},
};

pub const APP: &str = "handbrake-modern"; // also the name of the .desktop file, so the dock knows whose window it is

pub const IMAGES: &str = "hbm://app/img"; // the address of files::temp() for the page
pub const HIDDEN: [&str; 2] = ["Otevřeš ho kliknutím na ikonu aplikace, pravým tlačítkem na ní ho ukončíš.", "Click the app icon to open it, right-click the icon to quit."];

thread_local!(static WINDOW: RefCell<Option<gtk::ApplicationWindow>> = const { RefCell::new(None) });

// ---------- one instance per user ----------
// The first instance listens on a socket, the next ones hand over what they were asked for ("show", "quit" or files) and end.
// file names from the file manager, made valid for an instance running in another folder
pub fn launch_args() -> Vec<String> {
    std::env::args_os().skip(1).map(|a| {
        if a.as_bytes().starts_with(b"--") { a.to_string_lossy().into_owned() } else { std::path::absolute(&a).unwrap_or(a.into()).to_string_lossy().into_owned() }
    }).collect()
}

pub fn first_instance(args: &[String]) -> bool {
    let dir = std::env::var_os("XDG_RUNTIME_DIR").map_or_else(crate::files::app_data, PathBuf::from);
    let _ = std::fs::create_dir_all(&dir);
    let socket = dir.join(format!("{APP}.sock"));
    // the lock is released by the system even after a crash
    let lock = std::fs::File::create(dir.join(format!("{APP}.lock")));
    if let Ok(lock) = lock {
        if unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
            for _ in 0..50 {
                if let Ok(mut s) = UnixStream::connect(&socket) {
                    let _ = s.write_all(serde_json::json!(args).to_string().as_bytes());
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(100)); // it is only starting
            }
            return false;
        }
        std::mem::forget(lock);
    }
    let _ = std::fs::remove_file(&socket);
    if let Ok(listener) = UnixListener::bind(&socket) {
        std::thread::spawn(move || {
            for mut s in listener.incoming().flatten() {
                let _ = s.set_read_timeout(Some(std::time::Duration::from_secs(2)));
                let mut text = String::new();
                if s.read_to_string(&mut text).is_ok() {
                    send(Ev::Launch(serde_json::from_str(&text).unwrap_or_default()));
                }
            }
        });
    }
    true
}

// before GTK starts
pub fn prepare() {
    glib::set_prgname(Some(APP));
    glib::set_application_name("HandBrake Modern");
    // file dialogs of the desktop (with video thumbnails) instead of the plain GTK ones
    if std::env::var_os("GTK_USE_PORTAL").is_none() {
        std::env::set_var("GTK_USE_PORTAL", "1");
    }
}

pub fn watch(window: &gtk::ApplicationWindow) {
    WINDOW.with(|w| *w.borrow_mut() = Some(window.clone()));
    // logging out, shutting down or Ctrl+C
    for signal in [libc::SIGTERM, libc::SIGINT, libc::SIGHUP] {
        glib::unix_signal_add_local(signal, || {
            send(Ev::Quit);
            glib::ControlFlow::Continue
        });
    }
}

// Shows a dialog from any other thread and waits for the answer. `None` when the app is closing.
fn ask<D: IsA<glib::Object>, T: Send + 'static>(show: impl FnOnce(Option<gtk::ApplicationWindow>, mpsc::Sender<T>) -> D + Send + 'static) -> Option<T> {
    let (tx, rx) = mpsc::channel();
    glib::MainContext::default().invoke(move || {
        let window = WINDOW.with(|w| w.borrow().clone());
        show(window, tx);
    });
    rx.recv().ok()
}

pub fn message(_: isize, text: &str, yes_no: bool) -> bool {
    let text = text.to_string();
    ask(move |window, tx| {
        let (kind, buttons) = if yes_no { (gtk::MessageType::Question, gtk::ButtonsType::YesNo) } else { (gtk::MessageType::Error, gtk::ButtonsType::Ok) };
        let d = gtk::MessageDialog::new(window.as_ref(), gtk::DialogFlags::MODAL, kind, buttons, &text);
        d.connect_response(move |d, r| {
            let _ = tx.send(r == gtk::ResponseType::Yes);
            d.close();
        });
        d.show_all();
        d
    }).unwrap_or(false)
}

// an error before there is any window
pub fn start_failed(text: &str) {
    eprintln!("HandBrake Modern: {text}");
    if gtk::init().is_ok() {
        gtk::MessageDialog::new(None::<&gtk::Window>, gtk::DialogFlags::MODAL, gtk::MessageType::Error, gtk::ButtonsType::Ok, text).run();
    }
}

// ---------- file dialogs ----------
fn choose(title: Option<String>, action: gtk::FileChooserAction, filters: Vec<(String, Vec<String>)>, start: String) -> Option<Vec<String>> {
    ask(move |window, tx| {
        let d = gtk::FileChooserNative::new(title.as_deref(), window.as_ref(), action, None, None);
        for (name, patterns) in &filters {
            let f = gtk::FileFilter::new();
            f.set_name(Some(name));
            patterns.iter().for_each(|p| f.add_pattern(p));
            d.add_filter(f);
        }
        d.set_select_multiple(action == gtk::FileChooserAction::Open);
        if Path::new(&start).is_dir() {
            d.set_current_folder(&start);
        }
        // the dialog lives as long as this closure, which holds it until the answer
        let keep = RefCell::new(Some(d.clone()));
        d.connect_response(move |d, r| {
            let picked = (r == gtk::ResponseType::Accept).then(|| d.filenames().iter().map(|p| p.to_string_lossy().into_owned()).collect::<Vec<_>>());
            let _ = tx.send(picked);
            keep.borrow_mut().take();
        });
        d.show();
        d
    }).flatten().filter(|p| !p.is_empty())
}

pub fn pick_files(_: isize, videos_name: &str, extensions: &[&str], all_name: &str) -> Option<Vec<String>> {
    let videos = extensions.iter().flat_map(|e| [format!("*.{e}"), format!("*.{}", e.to_uppercase())]).collect();
    choose(None, gtk::FileChooserAction::Open, vec![(videos_name.into(), videos), (all_name.into(), vec!["*".into()])], String::new())
}

pub fn pick_folder(_: isize, title: &str, start: &str) -> Option<String> {
    choose(Some(title.into()), gtk::FileChooserAction::SelectFolder, vec![], start.into())?.pop()
}

// ---------- window ----------
pub fn dark(_: isize, on: bool) {
    if let Some(s) = gtk::Settings::default() {
        s.set_gtk_application_prefer_dark_theme(on);
    }
}

pub fn restore(_: isize) {
    WINDOW.with(|w| {
        if let Some(w) = w.borrow().as_ref() {
            w.present();
        }
    });
}

// one of the app's windows (also a dialog) is in front
pub fn is_active() -> bool {
    gtk::Window::list_toplevels().iter().any(|w| w.downcast_ref::<gtk::Window>().is_some_and(|w| w.is_active()))
}

// ---------- the desktop: notifications, sleep, file manager ----------
fn bus() -> Option<gio::DBusConnection> {
    gio::bus_get_sync(gio::BusType::Session, gio::Cancellable::NONE).ok()
}

fn call(name: &str, path: &str, interface: &str, method: &str, args: &glib::Variant) -> Option<glib::Variant> {
    bus()?.call_sync(Some(name), path, interface, method, Some(args), None, gio::DBusCallFlags::NONE, 3000, gio::Cancellable::NONE)
        .map_err(|e| crate::files::log(&format!("{method}: {e}"))).ok()
}

static NOTE: AtomicU32 = AtomicU32::new(0); // the shown notification, so the next one replaces it

// GNOME has no tray icons, so the app icon itself opens the hidden window and has Quit in its menu (see the .desktop file)
pub fn tray_add(_: isize) {}
pub fn tray_remove(_: isize) {}

pub fn balloon(_: isize, title: &str, text: &str) {
    const NAME: &str = "org.freedesktop.Notifications";
    const PATH: &str = "/org/freedesktop/Notifications";
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        if let Some(bus) = bus() {
            // a click opens the window
            let _ = bus.signal_subscribe(None, Some(NAME), Some("ActionInvoked"), Some(PATH), None, gio::DBusSignalFlags::NONE, |_, _, _, _, _, args| {
                if args.try_child_value(0).and_then(|v| v.get::<u32>()) == Some(NOTE.load(SeqCst)) {
                    send(Ev::Reveal);
                }
            });
        }
    });
    let hints = glib::VariantDict::new(None);
    hints.insert("desktop-entry", APP);
    // the text may contain simple markup, so a file name must not look like one
    let args = glib::Variant::tuple_from_iter([
        "HandBrake Modern".to_variant(), NOTE.load(SeqCst).to_variant(), APP.to_variant(), title.to_variant(),
        glib::markup_escape_text(text).as_str().to_variant(), ["default", ""].to_variant(), hints.end(), (-1i32).to_variant(),
    ]);
    // a desktop without notifications must not hold up the window
    std::thread::spawn(move || {
        if let Some(id) = call(NAME, PATH, NAME, "Notify", &args).and_then(|r| r.try_child_value(0)).and_then(|v| v.get::<u32>()) {
            NOTE.store(id, SeqCst);
        }
    });
}

pub fn keep_awake(on: bool) {
    // GNOME asks its own session manager, the others ask systemd
    const NAME: &str = "org.gnome.SessionManager";
    const PATH: &str = "/org/gnome/SessionManager";
    static HELD: Mutex<Option<Child>> = Mutex::new(None);
    static COOKIE: Mutex<Option<u32>> = Mutex::new(None);
    let mut cookie = COOKIE.lock().unwrap();
    if std::env::var("XDG_CURRENT_DESKTOP").is_ok_and(|d| d.contains("GNOME")) {
        if on && cookie.is_none() {
            *cookie = call(NAME, PATH, NAME, "Inhibit", &(APP, 0u32, "Encoding", 4u32).to_variant()).and_then(|r| r.try_child_value(0)).and_then(|v| v.get());
        } else if !on {
            if let Some(c) = cookie.take() {
                call(NAME, PATH, NAME, "Uninhibit", &(c,).to_variant());
            }
        }
        return;
    }
    let mut held = HELD.lock().unwrap();
    if on && held.is_none() {
        // "idle" is about the computer going to sleep by itself, choosing Suspend in the menu still works
        let mut c = Command::new("systemd-inhibit");
        c.args(["--what=idle", "--mode=block", "--who=HandBrake Modern", "--why=Encoding", "cat"]);
        // cat ends together with the app, because its input closes
        *held = c.stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn().ok();
    } else if !on {
        if let Some(mut c) = held.take() {
            drop(c.stdin.take());
            let _ = c.wait();
        }
    }
}

fn uri(path: &str) -> String {
    gio::File::for_path(path).uri().into()
}

// false when there is no program for it, for example in a container
pub fn open(what: &str) -> bool {
    let to = if what.starts_with("https://") { what.to_string() } else { uri(what) };
    let opened = gio::AppInfo::launch_default_for_uri(&to, gio::AppLaunchContext::NONE);
    if let Err(e) = &opened {
        crate::files::log(&format!("Nejde otevřít: {e}"));
    }
    opened.is_ok()
}

pub fn show(path: &str) {
    if !Path::new(path).is_file() {
        return;
    }
    let path = path.to_string();
    std::thread::spawn(move || {
        const NAME: &str = "org.freedesktop.FileManager1";
        let args = (vec![uri(&path)], "").to_variant();
        if call(NAME, "/org/freedesktop/FileManager1", NAME, "ShowItems", &args).is_none() {
            if let Some(dir) = Path::new(&path).parent() {
                open(&dir.to_string_lossy());
            }
        }
    });
}

// ---------- processes and time ----------
// Only system calls are allowed between fork and exec, so everything is prepared before.
pub fn prepare_engine(command: &mut Command) {
    let parent = std::process::id() as libc::pid_t;
    unsafe {
        command.pre_exec(move || {
            // the engine must not go on alone when the app is killed
            libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL);
            if libc::getppid() != parent {
                return Err(std::io::Error::from_raw_os_error(libc::ESRCH));
            }
            libc::setpriority(libc::PRIO_PROCESS, 0, 10); // so the computer stays usable while encoding
            Ok(())
        })
    };
}

// The engine deletes its previews when it finishes. Landlock takes away its right to delete files and nothing else.
pub fn deny_delete(command: &mut Command) {
    const REMOVE_DIR: u64 = 1 << 4;
    const REMOVE_FILE: u64 = 1 << 5;
    unsafe {
        command.pre_exec(|| {
            let rules: u64 = REMOVE_DIR | REMOVE_FILE;
            let fd = libc::syscall(libc::SYS_landlock_create_ruleset, &rules, std::mem::size_of::<u64>(), 0);
            if fd >= 0 {
                libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0);
                libc::syscall(libc::SYS_landlock_restrict_self, fd, 0);
                libc::close(fd as i32);
            }
            Ok(()) // without Landlock there are only no pictures
        })
    };
}

pub fn suspend(child: &Child, on: bool) {
    unsafe { libc::kill(child.id() as i32, if on { libc::SIGSTOP } else { libc::SIGCONT }) };
}

// the processors of each core that the app may use
pub fn cores() -> Vec<Vec<usize>> {
    let mut set: libc::cpu_set_t = unsafe { std::mem::zeroed() };
    unsafe { libc::sched_getaffinity(0, size_of_val(&set), &mut set) };
    let mut cores = std::collections::BTreeMap::<String, Vec<usize>>::new();
    for n in (0..libc::CPU_SETSIZE as usize).filter(|n| unsafe { libc::CPU_ISSET(*n, &set) }) {
        let same = std::fs::read_to_string(format!("/sys/devices/system/cpu/cpu{n}/topology/thread_siblings_list"));
        cores.entry(same.unwrap_or_else(|_| n.to_string())).or_default().push(n);
    }
    let mut cores: Vec<_> = cores.into_values().collect();
    cores.sort();
    cores
}

// lets the engine run only on these processors, also when it is already running
pub fn limit(child: &Child, cpus: &[usize]) {
    let mut set: libc::cpu_set_t = unsafe { std::mem::zeroed() };
    cpus.iter().for_each(|n| unsafe { libc::CPU_SET(*n, &mut set) });
    // every thread has its own setting; new ones take it from the thread that starts them, so go on until there are no more
    let mut done = std::collections::HashSet::new();
    loop {
        let all = std::fs::read_dir(format!("/proc/{}/task", child.id())).into_iter().flatten().flatten();
        let new: Vec<i32> = all.filter_map(|t| t.file_name().to_str()?.parse().ok()).filter(|t| !done.contains(t)).collect();
        if new.is_empty() {
            break;
        }
        for t in new {
            unsafe { libc::sched_setaffinity(t, size_of_val(&set), &set) };
            done.insert(t);
        }
    }
}

pub fn is_running(pid: u32) -> bool {
    // the number may belong to somebody else by now, then the folder is ours to delete
    std::fs::read_link(format!("/proc/{pid}/exe")).is_ok_and(|e| e.to_string_lossy().contains(APP))
}

// ("2026-01-31 12:34:56", "123456")
pub fn now() -> (String, String) {
    let t = glib::DateTime::now_local().and_then(|t| Ok((t.format("%Y-%m-%d %H:%M:%S")?, t.format("%H%M%S")?)));
    t.map(|(a, b)| (a.into(), b.into())).unwrap_or_default()
}

// ---------- computer ----------
pub fn os() -> String {
    let name = glib::os_info("PRETTY_NAME").unwrap_or_else(|| "Linux".into());
    format!("{name}, {}", std::env::var("XDG_SESSION_TYPE").unwrap_or_default())
}

// processor and graphics cards
pub fn hardware() -> (Option<String>, Vec<String>) {
    let info = std::fs::read_to_string("/proc/cpuinfo").unwrap_or_default();
    let value = |text: &str, key: &str| text.lines().find(|l| l.starts_with(key)).and_then(|l| l.split_once(':')).map(|(_, v)| v.trim().to_string());
    let list = |dir: &str| std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).collect::<Vec<_>>();
    // nothing can be encoded on NVIDIA without its own driver, which also knows the name
    let mut gpus: Vec<String> = list("/proc/driver/nvidia/gpus").iter()
        .filter_map(|d| value(&std::fs::read_to_string(d.join("information")).ok()?, "Model"))
        .map(|n| if n.contains("NVIDIA") { n } else { format!("NVIDIA {n}") }).collect();
    let mut others: Vec<String> = list("/sys/class/drm").iter().filter_map(|d| {
        match std::fs::read_to_string(d.join("device/vendor")).ok()?.trim() {
            "0x1002" => Some("AMD Radeon".into()),
            "0x8086" => Some("Intel".into()),
            _ => None,
        }
    }).collect();
    others.sort();
    others.dedup();
    gpus.extend(others);
    (value(&info, "model name"), gpus)
}

// mounted DVD and Blu-ray discs
pub fn discs() -> Vec<String> {
    let mounts = std::fs::read_to_string("/proc/self/mounts").unwrap_or_default();
    mounts.lines().filter_map(|l| {
        let mut p = l.split(' ');
        let (_, dir, kind) = (p.next()?, p.next()?, p.next()?);
        matches!(kind, "iso9660" | "udf").then(|| dir.replace("\\040", " "))
    }).filter(|d| Path::new(d).join("VIDEO_TS").is_dir() || Path::new(d).join("BDMV").is_dir()).collect()
}

// the order the user knows from the file manager
pub fn compare(a: &str, b: &str) -> Ordering {
    glib::FilenameCollationKey::from(a).cmp(&glib::FilenameCollationKey::from(b))
}

// ---------- files ----------
pub fn hidden(e: &std::fs::DirEntry) -> bool {
    e.file_name().as_bytes().starts_with(b".")
}

// unlike std::fs::rename this never replaces an existing file
pub fn rename(from: &Path, to: &Path) -> std::io::Result<()> {
    let c = |p: &Path| CString::new(p.as_os_str().as_bytes()).map_err(std::io::Error::other);
    let (a, b) = (c(from)?, c(to)?);
    if unsafe { libc::renameat2(libc::AT_FDCWD, a.as_ptr(), libc::AT_FDCWD, b.as_ptr(), libc::RENAME_NOREPLACE) } == 0 {
        return Ok(());
    }
    let e = std::io::Error::last_os_error();
    // some network and USB drives do not know the safe way
    if !matches!(e.raw_os_error(), Some(libc::EINVAL | libc::ENOSYS | libc::EOPNOTSUPP)) {
        return Err(e);
    }
    if to.symlink_metadata().is_ok_and(|m| m.nlink() > 0) {
        return Err(std::io::ErrorKind::AlreadyExists.into());
    }
    std::fs::rename(from, to)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn engine_cannot_delete() {
        let f = std::env::temp_dir().join(format!("hbm-test-{}", std::process::id()));
        std::fs::write(&f, "x").unwrap();
        let mut c = Command::new("rm");
        c.arg("-f").arg(&f).stderr(std::process::Stdio::null());
        prepare_engine(&mut c);
        deny_delete(&mut c);
        assert!(!c.status().unwrap().success());
        std::fs::remove_file(&f).unwrap();
    }

    #[test]
    fn rename_never_replaces() {
        let dir = std::env::temp_dir().join(format!("hbm-ren-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("a"), "1").unwrap();
        std::fs::write(dir.join("b"), "2").unwrap();
        assert!(rename(&dir.join("a"), &dir.join("b")).is_err());
        assert!(rename(&dir.join("a"), &dir.join("c")).is_ok());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn sorts_numbers_like_the_file_manager() {
        assert_eq!(compare("a 2.mp4", "a 10.mp4"), Ordering::Less);
    }
}
