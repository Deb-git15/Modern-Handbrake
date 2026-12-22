// Folders, the log and the file dialogs.
use crate::system;
use serde_json::{json, Value};
use std::{
    io::Write,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

const VIDEO: [&str; 19] = ["mp4", "m4v", "mov", "mkv", "webm", "avi", "wmv", "flv", "ts", "m2ts", "mts", "mpg", "mpeg", "vob", "ogv", "3gp", "mxf", "divx", "asf"];

pub fn base() -> PathBuf {
    std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf)).unwrap_or_default()
}

// the portable version has a Data folder next to the program and keeps its settings and log there
pub fn app_data() -> PathBuf {
    let portable = base().join("Data");
    if portable.is_dir() { portable } else { dirs::data_local_dir().unwrap_or_default().join("HandBrakeModern") }
}

fn temp_root() -> PathBuf {
    std::env::temp_dir().join("HandBrakeModern")
}

pub fn temp() -> PathBuf {
    temp_root().join(std::process::id().to_string())
}

// folders left by a previous run that crashed
pub fn clean_temp() {
    let Ok(all) = std::fs::read_dir(temp_root()) else { return };
    for d in all.flatten().map(|d| d.path()).filter(|d| d.is_dir()) {
        let pid = d.file_name().and_then(|n| n.to_str()).and_then(|n| n.parse::<u32>().ok());
        if pid.is_none_or(|p| p == std::process::id() || !system::is_running(p)) {
            #[cfg(windows)]
            unlock(&d);
            remove(&d);
        }
    }
}

// a scan denies deletion in its folders and a killed app leaves that rule behind
#[cfg(windows)]
fn unlock(root: &Path) {
    for d in std::fs::read_dir(root).into_iter().flatten().flatten().filter(|d| d.path().is_dir()) {
        system::deny_delete(&d.path(), false);
    }
}

pub fn remove(path: &Path) {
    let _ = if path.is_dir() { std::fs::remove_dir_all(path) } else { std::fs::remove_file(path) };
}

// deletes a picture, a preview or a folder of pictures by its address in the page
pub fn forget(url: &str) {
    let name = url.strip_prefix(system::IMAGES).unwrap_or_default().trim_start_matches('/').split(['/', '#']).next().unwrap_or_default();
    let id = name.trim_end_matches(".mp4");
    if id.len() == 16 && id.bytes().all(|b| b.is_ascii_hexdigit()) {
        remove(&temp().join(name)); // only what unique() named
    }
}

// a name that no other file made by the app has
pub fn unique() -> String {
    static N: AtomicU64 = AtomicU64::new(0);
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos() as u64;
    let n = now.wrapping_mul(0x9E3779B97F4A7C15) ^ ((std::process::id() as u64) << 32) ^ N.fetch_add(0x1_0001, Ordering::SeqCst);
    format!("{n:016x}")
}

// ---------- log ----------
fn log_path() -> PathBuf {
    app_data().join("log.txt")
}

// the user name in paths does not belong in the log, which may be shared
fn hide_home(text: &str, home: &str) -> String {
    if home.is_empty() {
        return text.into();
    }
    // ASCII lowering keeps the byte positions, so they are valid in the original too
    let (mut out, low, find) = (String::new(), text.to_ascii_lowercase(), home.to_ascii_lowercase());
    let mut from = 0;
    while let Some(i) = low[from..].find(&find) {
        out.push_str(&text[from..from + i]);
        out.push('~');
        from += i + find.len();
    }
    out.push_str(&text[from..]);
    out
}

// the log must never stop anything, so failures are ignored
pub fn log(text: &str) {
    let home = dirs::home_dir().unwrap_or_default().to_string_lossy().into_owned();
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(log_path()) {
        let _ = f.write_all(format!("{}  {}\r\n", system::now().0, hide_home(text, &home)).as_bytes());
    }
}

pub fn start_log() {
    let _ = std::fs::create_dir_all(app_data());
    // so it does not grow forever
    if std::fs::metadata(log_path()).is_ok_and(|m| m.len() > 1_000_000) {
        if let Ok(all) = std::fs::read(log_path()) {
            let all = String::from_utf8_lossy(&all);
            let lines: Vec<&str> = all.lines().collect();
            let _ = std::fs::write(log_path(), lines[lines.len().saturating_sub(2000)..].join("\r\n") + "\r\n");
        }
    }
    log(&format!("--- Start, verze {}, {}", env!("CARGO_PKG_VERSION"), system::os()));
}

pub fn log_file(what: &str) -> Result<(), String> {
    let path = log_path();
    if !path.is_file() {
        return Err("Log je prázdný".into());
    }
    match what {
        "open" => system::open(&path.to_string_lossy()),
        "find" => system::show(&path.to_string_lossy()),
        _ => std::fs::remove_file(path).map_err(|e| e.to_string())?,
    }
    Ok(())
}

// ---------- file dialogs ----------
pub fn pick_files(hwnd: isize, videos_name: &str, all_name: &str) -> Value {
    json!(system::pick_files(hwnd, videos_name, &VIDEO, all_name))
}

pub fn pick_folder(hwnd: isize, title: &str, start: &str) -> Option<String> {
    system::pick_folder(hwnd, title, start)
}

pub fn pick_disc(hwnd: isize, title: &str) -> Value {
    let discs = system::discs();
    let path = if discs.len() == 1 { Some(discs[0].clone()) } else { pick_folder(hwnd, title, "") };
    path.map_or(Value::Null, |p| json!([p]))
}

// files the app was started with, the page asks for them once it is ready
#[cfg(target_os = "linux")]
static LATER: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());
#[cfg(target_os = "linux")]
pub fn open_later(paths: Vec<String>) {
    *LATER.lock().unwrap() = paths;
}
pub fn to_open() -> Vec<String> {
    #[cfg(target_os = "linux")]
    return std::mem::take(&mut LATER.lock().unwrap());
    #[cfg(windows)]
    Vec::new()
}

pub fn videos(paths: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for p in paths {
        let path = Path::new(p);
        if !path.is_dir() || is_disc(path) {
            out.push(p.clone());
            continue;
        }
        let mut found: Vec<String> = std::fs::read_dir(path).into_iter().flatten().flatten().map(|e| e.path())
            .filter(|f| f.is_file() && f.extension().is_some_and(|e| VIDEO.iter().any(|v| e.eq_ignore_ascii_case(v))))
            .map(|f| f.to_string_lossy().into_owned())
            .collect();
        found.sort_by(|a, b| system::compare(a, b));
        out.extend(found);
    }
    out
}

fn is_disc(p: &Path) -> bool {
    p.file_name().is_some_and(|n| n.eq_ignore_ascii_case("VIDEO_TS") || n.eq_ignore_ascii_case("BDMV"))
        || p.join("VIDEO_TS").is_dir() || p.join("BDMV").is_dir()
}

#[cfg(test)]
mod tests {
    #[test]
    fn hides_the_user_name() {
        let home = r"C:\Users\Jan";
        assert_eq!(super::hide_home(r"a c:\users\jan\v.mp4 Č C:\Users\Jan\x", home), r"a ~\v.mp4 Č ~\x");
        assert_eq!(super::hide_home("nothing", home), "nothing");
    }

    #[test]
    fn forgets_only_its_own_files() {
        let t = super::temp();
        std::fs::create_dir_all(t.join("0123456789abcdef/x")).unwrap();
        std::fs::write(t.join("fedcba9876543210.mp4"), b"").unwrap();
        std::fs::write(t.join("keep.mp4"), b"").unwrap();
        let img = crate::system::IMAGES;
        super::forget(&format!("{img}/0123456789abcdef/x/0_1_"));
        super::forget(&format!("{img}/fedcba9876543210.mp4#t=0.05"));
        super::forget(&format!("{img}/keep.mp4"));
        super::forget(&format!("{img}/../0123456789abcdef"));
        super::forget("");
        assert!(!t.join("0123456789abcdef").exists() && !t.join("fedcba9876543210.mp4").exists() && t.join("keep.mp4").exists());
        super::remove(&t);
    }
}
