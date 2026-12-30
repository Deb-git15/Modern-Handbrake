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
    // on Linux all users share one temporary folder and only the owner may write to what is in it
    #[cfg(target_os = "linux")]
    return std::env::temp_dir().join(format!("HandBrakeModern-{}", unsafe { libc::getuid() }));
    #[cfg(windows)]
    std::env::temp_dir().join("HandBrakeModern")
}

pub fn temp() -> PathBuf {
    temp_root().join(std::process::id().to_string())
}

pub fn make_temp() -> std::io::Result<()> {
    std::fs::create_dir_all(temp())?;
    // previews of the videos are nobody else's business
    #[cfg(target_os = "linux")]
    std::fs::set_permissions(temp(), std::os::unix::fs::PermissionsExt::from_mode(0o700))?;
    Ok(())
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
        "open" => {
            if !system::open(&path.to_string_lossy()) {
                return Err("Log nejde otevřít".into());
            }
        }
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
pub fn to_open() -> Vec<Value> {
    #[cfg(target_os = "linux")]
    return videos(&std::mem::take(&mut *LATER.lock().unwrap()));
    #[cfg(windows)]
    Vec::new()
}

// files stay as they are, a video found in a folder comes with that folder and the place for its converted copy, so that the page can keep the subfolders
pub fn videos(paths: &[String]) -> Vec<Value> {
    let mut out = Vec::new();
    for p in paths {
        let path = Path::new(p);
        if !path.is_dir() || is_disc(path) {
            out.push(json!(p));
        } else {
            let mut found = Vec::new();
            let to = place(path);
            // a copy made inside the folder must not be converted again with it
            search(path, &|d| to == path && is_copy(d, path), &mut found);
            let to = to.join("").to_string_lossy().into_owned(); // ends with a separator
            out.extend(found.into_iter().map(|f| json!({ "path": f, "root": p, "to": to })));
        }
    }
    out
}

// The converted copy goes next to the folder. A whole drive or a volume of a container has nothing next to it
// (or another disk, where the copy would be lost with the container), so there the copy goes inside.
fn place(folder: &Path) -> PathBuf {
    let beside = folder.parent().filter(|p| {
        #[cfg(target_os = "linux")]
        {
            use std::os::unix::fs::MetadataExt;
            let disk = |p: &Path| p.metadata().map(|m| m.dev()).ok();
            if disk(p) != disk(folder) {
                return false;
            }
        }
        let trial = p.join(format!(".{}", unique()));
        std::fs::create_dir(&trial).and_then(|_| std::fs::remove_dir(&trial)).is_ok()
    });
    beside.unwrap_or(folder).to_path_buf()
}

// a folder named by treeOut in app.html, such as "Videos AV1-30" or "Videos H265-4000k"
fn is_copy(dir: &Path, folder: &Path) -> bool {
    let name = |p: &Path| p.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let (dir, folder) = (name(dir), name(folder));
    let Some((codec, quality)) = dir.strip_prefix(&folder).and_then(|r| r.trim_start().split_once('-')) else { return false };
    let quality = quality.strip_suffix('k').unwrap_or(quality);
    ["AV1", "H265", "H264", "VP9"].contains(&codec) && !quality.is_empty() && quality.bytes().all(|b| b.is_ascii_digit())
}

// the videos of a folder first, then its subfolders; hidden ones, unfinished copies and links to folders are left out
fn search(dir: &Path, skip: &dyn Fn(&Path) -> bool, out: &mut Vec<String>) {
    let (mut files, mut dirs) = (Vec::new(), Vec::new());
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let (path, link) = (e.path(), e.file_type().is_ok_and(|t| t.is_symlink()));
        let name = path.to_string_lossy().into_owned();
        if system::hidden(&e) || path.file_stem().is_some_and(|n| n.to_string_lossy().ends_with(".cast")) {
            continue;
        }
        if path.is_dir() {
            if is_disc(&path) {
                files.push(name);
            } else if !link && !skip(&path) {
                dirs.push(name);
            }
        } else if path.is_file() && path.extension().is_some_and(|e| VIDEO.iter().any(|v| e.eq_ignore_ascii_case(v))) {
            files.push(name);
        }
    }
    files.sort_by(|a, b| system::compare(a, b));
    dirs.sort_by(|a, b| system::compare(a, b));
    out.append(&mut files);
    for d in dirs {
        search(Path::new(&d), &|_| false, out);
    }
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
    fn finds_videos_in_subfolders() {
        let t = std::env::temp_dir().join(format!("hbm-find-{}", std::process::id()));
        for f in ["b.mp4", "a.MKV", "note.txt", "Lan/x.mp4", "Lan/deep/y.mov", ".hidden/z.mp4", ".part.mp4", "empty/n.txt", "disc/VIDEO_TS/v.vob", "b.1a2b3c.cast.mp4"] {
            std::fs::create_dir_all(t.join(f).parent().unwrap()).unwrap();
            std::fs::write(t.join(f), b"").unwrap();
        }
        // the recycle bin of a drive is only marked as hidden
        #[cfg(windows)]
        {
            std::fs::create_dir(t.join("$BIN")).unwrap();
            std::fs::write(t.join("$BIN/deleted.mp4"), b"").unwrap();
            assert!(std::process::Command::new("attrib").arg("+h").arg(t.join("$BIN")).status().unwrap().success());
        }
        let root = t.to_string_lossy().into_owned();
        let one = t.join("b.mp4").to_string_lossy().into_owned();
        let got = super::videos(&[root.clone(), one.clone()]);
        super::remove(&t);
        let want: Vec<_> = ["a.MKV", "b.mp4", "disc", "Lan/x.mp4", "Lan/deep/y.mov"].iter()
            .map(|f| serde_json::json!({ "path": f.split('/').fold(t.clone(), |p, s| p.join(s)).to_string_lossy(), "root": root, "to": std::env::temp_dir().join("").to_string_lossy() }))
            .chain([serde_json::json!(one)]).collect();
        assert_eq!(got, want);
    }

    #[test]
    fn knows_its_own_copies() {
        let is = |d: &str, f: &str| super::is_copy(std::path::Path::new(d), std::path::Path::new(f));
        assert!(is("/v/v AV1-30", "/v") && is("/v/v H265-4000k", "/v") && is("/AV1-30", "/"));
        assert!(!is("/v/v 2024-05", "/v") && !is("/v/AV1", "/v") && !is("/v/v AV1-", "/v") && !is("/v/other AV1-30", "/v"));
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
