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

// downloaded when stabilization or speech to text is first used
pub fn ffmpeg() -> PathBuf {
    app_data().join("ffmpeg.exe")
}

pub fn speech() -> PathBuf {
    app_data().join("speech")
}

fn temp_root() -> PathBuf {
    std::env::temp_dir().join("HandBrakeModern")
}

pub fn temp() -> PathBuf {
    temp_root().join(std::process::id().to_string())
}

// folders left by a previous run that crashed
pub fn clean_temp() {
    // only one instance uses the data folder of an installation
    for d in std::fs::read_dir(speech()).into_iter().flatten().flatten().filter(|d| d.file_name().to_string_lossy().starts_with("work-")) {
        remove(&d.path());
    }
    let Ok(all) = std::fs::read_dir(temp_root()) else { return };
    for d in all.flatten().map(|d| d.path()).filter(|d| d.is_dir()) {
        let pid = d.file_name().and_then(|n| n.to_str()).and_then(|n| n.parse::<u32>().ok());
        if pid.is_none_or(|p| p == std::process::id() || !system::is_running(p)) {
            unlock(&d);
            remove(&d);
        }
    }
}

// a scan denies deletion in its folders and a killed app leaves that rule behind
fn unlock(root: &Path) {
    for d in std::fs::read_dir(root).into_iter().flatten().flatten().filter(|d| d.path().is_dir()) {
        system::deny_delete(&d.path(), false);
    }
}

pub fn remove(path: &Path) {
    let _ = if path.is_dir() { std::fs::remove_dir_all(path) } else { std::fs::remove_file(path) };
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
fn dialog(hwnd: isize) -> rfd::FileDialog {
    rfd::FileDialog::new().set_parent(&system::Parent(hwnd))
}

pub fn pick(hwnd: isize, name: &str, kinds: &[&str], all_name: &str) -> Option<Vec<String>> {
    let picked = dialog(hwnd).add_filter(name, kinds).add_filter(all_name, &["*"]).pick_files()?;
    Some(picked.iter().map(|p| p.to_string_lossy().into_owned()).collect())
}

pub fn pick_files(hwnd: isize, videos_name: &str, all_name: &str) -> Value {
    pick(hwnd, videos_name, &VIDEO, all_name).map_or(Value::Null, |p| videos(&p))
}

pub fn pick_folder(hwnd: isize, title: &str, start: &str) -> Option<String> {
    let mut d = dialog(hwnd).set_title(title);
    if !start.is_empty() && Path::new(start).is_dir() {
        d = d.set_directory(start);
    }
    d.pick_folder().map(|p| p.to_string_lossy().into_owned())
}

pub fn pick_disc(hwnd: isize, title: &str) -> Value {
    let discs = system::discs();
    let path = if discs.len() == 1 { Some(discs[0].clone()) } else { pick_folder(hwnd, title, "") };
    path.map_or(Value::Null, |p| videos(&[p]))
}

pub fn videos(paths: &[String]) -> Value {
    tree(paths, &VIDEO, false)
}

// Everything in the folders and their subfolders: { root, name, files }. The part of a path after the root is kept when the results are saved into "Upraveno (name)".
pub fn tree(paths: &[String], kinds: &[&str], photos: bool) -> Value {
    let mut out = Vec::new();
    for p in paths {
        let path = Path::new(p);
        if path.is_dir() && (photos || !is_disc(path)) { walk(path, kinds, photos, &mut out) } else if !photos || of_kind(path, kinds) { out.push(p.clone()) }
    }
    let root = match paths {
        [one] if Path::new(one).is_dir() => PathBuf::from(one),
        _ => common(paths),
    };
    // the root of a drive has no name, its letter is used
    let name = root.file_name().map_or_else(|| root.to_string_lossy().chars().filter(|c| c.is_alphanumeric()).collect(), |n| n.to_string_lossy().into_owned());
    json!({ "root": root.to_string_lossy(), "name": name, "files": out.iter().map(|p| json!({ "path": p, "size": std::fs::metadata(p).map_or(0, |m| m.len()) })).collect::<Vec<_>>() })
}

fn of_kind(f: &Path, kinds: &[&str]) -> bool {
    f.extension().is_some_and(|e| kinds.iter().any(|k| e.eq_ignore_ascii_case(k)))
}

fn walk(dir: &Path, kinds: &[&str], photos: bool, out: &mut Vec<String>) {
    let mut all: Vec<std::fs::DirEntry> = std::fs::read_dir(dir).into_iter().flatten().flatten().collect();
    all.sort_by(|a, b| system::compare(&a.file_name().to_string_lossy(), &b.file_name().to_string_lossy()));
    let is_dir = |e: &std::fs::DirEntry| e.file_type().is_ok_and(|t| t.is_dir()); // links to other folders are not followed
    out.extend(all.iter().filter(|e| !is_dir(e) && of_kind(&e.path(), kinds)).map(|e| e.path().to_string_lossy().into_owned()));
    for e in all.iter().filter(|e| is_dir(e)) {
        let name = e.file_name().to_string_lossy().into_owned();
        // results of the app, system folders, and small pictures that Sony cameras keep for their videos
        if name.starts_with("Upraveno (") || name.starts_with("Edited (") || name.starts_with(['$', '.']) || photos && name.eq_ignore_ascii_case("THMBNL") {
            continue;
        }
        if !photos && is_disc(&e.path()) { out.push(e.path().to_string_lossy().into_owned()) } else { walk(&e.path(), kinds, photos, out) }
    }
}

// the deepest folder that holds all of them
fn common(paths: &[String]) -> PathBuf {
    let mut all = paths.iter().map(|p| Path::new(p).parent().unwrap_or(Path::new("")));
    let mut root = all.next().unwrap_or(Path::new("")).to_path_buf();
    for p in all {
        while !p.starts_with(&root) {
            if !root.pop() {
                return PathBuf::new(); // on different drives
            }
        }
    }
    root
}

fn is_disc(p: &Path) -> bool {
    p.file_name().is_some_and(|n| n.eq_ignore_ascii_case("VIDEO_TS") || n.eq_ignore_ascii_case("BDMV"))
        || p.join("VIDEO_TS").is_dir() || p.join("BDMV").is_dir()
}

#[cfg(test)]
mod tests {
    #[test]
    fn walks_a_memory_card() {
        let card = std::env::temp_dir().join(format!("hbm-tree-{}", std::process::id())).join("Výlet");
        for f in ["100MSDCF/a.ARW", "100MSDCF/a.jpg", "100MSDCF 2. card/b.jpg", "M4ROOT/CLIP/C0001.MP4", "M4ROOT/THMBNL/C0001T01.JPG", "Upraveno (Výlet)/100MSDCF/a.jpg", "note.txt"] {
            let f = card.join(f);
            std::fs::create_dir_all(f.parent().unwrap()).unwrap();
            std::fs::write(f, "x").unwrap();
        }
        let text = card.to_string_lossy().into_owned();
        let names = |v: &serde_json::Value| v["files"].as_array().unwrap().iter().map(|f| f["path"].as_str().unwrap()[text.len() + 1..].replace('\\', "/")).collect::<Vec<_>>();
        let photos = super::tree(&[text.clone()], &["jpg", "arw"], true);
        let videos = super::videos(&[text.clone()]);
        let two = super::tree(&["100MSDCF", "M4ROOT"].map(|d| card.join(d).to_string_lossy().into_owned()), &["jpg"], true);
        let one = super::tree(&[card.join("100MSDCF").join("a.jpg").to_string_lossy().into_owned()], &["jpg"], true);
        std::fs::remove_dir_all(card.parent().unwrap()).unwrap();
        let mut got = names(&photos);
        got.sort();
        assert_eq!(got, ["100MSDCF 2. card/b.jpg", "100MSDCF/a.ARW", "100MSDCF/a.jpg"]);
        assert_eq!(names(&videos), ["M4ROOT/CLIP/C0001.MP4"]);
        assert_eq!([&photos["name"], &videos["name"], &two["name"], &one["name"]], ["Výlet", "Výlet", "Výlet", "100MSDCF"]);
        assert_eq!(super::common(&["E:\\a.jpg".into(), "D:\\b.jpg".into()]).to_string_lossy(), "");
        assert_eq!(super::tree(&["Q:\\a.jpg".into()], &["jpg"], true)["name"], "Q");
    }

    #[test]
    fn hides_the_user_name() {
        let home = r"C:\Users\Jan";
        assert_eq!(super::hide_home(r"a c:\users\jan\v.mp4 Č C:\Users\Jan\x", home), r"a ~\v.mp4 Č ~\x");
        assert_eq!(super::hide_home("nothing", home), "nothing");
    }
}
