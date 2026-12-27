// Runs HandBrakeCLI (and other programs before it) and keeps track of what is running.
use crate::{files, system, Ev};
use serde_json::{json, Value};
use std::{
    cell::Cell,
    collections::VecDeque,
    io::{BufReader, Read, Write},
    os::windows::{io::AsRawHandle, process::CommandExt},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{atomic::{AtomicBool, Ordering}, Arc, Mutex},
    thread::sleep,
    time::{Duration, Instant},
};

const CREATE_NO_WINDOW: u32 = 0x08000000;
const BELOW_NORMAL: u32 = 0x00004000; // so the computer stays usable while encoding

#[derive(Default)]
pub struct Job {
    child: Mutex<Option<Child>>,
    stopped: AtomicBool,
    paused: AtomicBool, // changed only while holding child, so every program is suspended exactly once
    pub done: AtomicBool,
    partial: Mutex<Option<PathBuf>>,
    kind: Kind,
}

#[derive(Default, PartialEq, Clone, Copy)]
enum Kind {
    #[default]
    Other,
    Sample,
    Download,
    Encode(i64),
}

impl Job {
    pub fn stopped(&self) -> bool {
        self.stopped.load(Ordering::SeqCst)
    }
    fn kill(&self) {
        self.stopped.store(true, Ordering::SeqCst);
        if let Some(c) = self.child.lock().unwrap().as_mut() {
            let _ = c.kill(); // fails only when it already ended by itself
        }
    }
}

#[derive(Default)]
pub struct Jobs(Mutex<Vec<Arc<Job>>>);

impl Jobs {
    fn add(&self, kind: Kind) -> Arc<Job> {
        let job = Arc::new(Job { kind, ..Default::default() });
        self.0.lock().unwrap().push(job.clone());
        job
    }
    pub fn add_encode(&self, run: i64) -> Arc<Job> {
        self.add(Kind::Encode(run))
    }
    pub fn add_sample(&self) -> Arc<Job> {
        self.add(Kind::Sample)
    }
    pub fn add_other(&self) -> Arc<Job> {
        self.add(Kind::Other)
    }
    pub fn remove(&self, job: &Arc<Job>) {
        let mut all = self.0.lock().unwrap();
        all.retain(|j| !Arc::ptr_eq(j, job));
        if !all.iter().any(|j| matches!(j.kind, Kind::Encode(_))) {
            system::keep_awake(false);
        }
    }
    fn matching(&self, f: impl Fn(Kind) -> bool) -> Vec<Arc<Job>> {
        self.0.lock().unwrap().iter().filter(|j| f(j.kind)).cloned().collect()
    }
    pub fn encoding(&self) -> usize {
        self.matching(|k| matches!(k, Kind::Encode(_))).len()
    }
    pub fn kill_samples(&self) {
        self.matching(|k| k == Kind::Sample).iter().for_each(|j| j.kill());
    }
    pub fn add_download(&self) -> Arc<Job> {
        self.add(Kind::Download)
    }
    pub fn kill_downloads(&self) {
        self.matching(|k| k == Kind::Download).iter().for_each(|j| j.kill());
    }
    // returns only after the run has cleaned up its unfinished file
    pub fn stop(&self, run: i64) {
        for job in self.matching(|k| k == Kind::Encode(run)) {
            job.kill();
            while !job.done.load(Ordering::SeqCst) {
                sleep(Duration::from_millis(20));
            }
        }
    }
    pub fn pause(&self, on: bool) {
        for job in self.matching(|k| matches!(k, Kind::Encode(_))) {
            let child = job.child.lock().unwrap();
            job.paused.store(on, Ordering::SeqCst);
            if let Some(c) = child.as_ref() {
                system::suspend(c.as_raw_handle() as _, on);
            }
        }
    }
    pub fn kill_all(&self) {
        let all = self.matching(|_| true);
        for job in &all {
            job.kill();
            if let Some(c) = job.child.lock().unwrap().as_mut() {
                let _ = c.wait();
            }
        }
        for job in &all {
            if let Some(p) = job.partial.lock().unwrap().as_ref() {
                files::remove(p);
            }
        }
    }
}

// a line ends with \n, \r\n, or a lone \r, which programs use to rewrite their progress
fn lines(from: impl Read, mut each: impl FnMut(&str)) {
    let (mut buf, mut cr) = (Vec::new(), false);
    for b in BufReader::new(from).bytes().map_while(Result::ok) {
        if b == b'\n' && cr {
            cr = false; // the second half of \r\n
        } else if b == b'\n' || b == b'\r' {
            each(&String::from_utf8_lossy(&buf));
            buf.clear();
            cr = b == b'\r';
        } else {
            buf.push(b);
            cr = false;
        }
    }
    if !buf.is_empty() {
        each(&String::from_utf8_lossy(&buf));
    }
}

// Output arrives line by line; returns the exit code and the end of the log.
fn run(args: &[String], line: impl FnMut(&str), temp: Option<&Path>, job: &Job) -> Result<(i32, String), String> {
    let mut command = Command::new(files::base().join("HandBrakeCLI.exe"));
    command.args(args);
    if let Some(t) = temp {
        command.env("TEMP", t).env("TMP", t);
    }
    exec(command, line, job)
}

pub fn exec(command: Command, line: impl FnMut(&str), job: &Job) -> Result<(i32, String), String> {
    exec_with(command, None, 40, line, |_| {}, job)
}

// input goes to the program, keep is how many last lines of its log are returned
fn exec_with(mut command: Command, input: Option<&str>, keep: usize, line: impl FnMut(&str), mut log_line: impl FnMut(&str) + Send + 'static, job: &Job) -> Result<(i32, String), String> {
    command.stdin(if input.is_some() { Stdio::piped() } else { Stdio::null() }).stdout(Stdio::piped()).stderr(Stdio::piped()).creation_flags(CREATE_NO_WINDOW | BELOW_NORMAL);
    let mut child = command.spawn().map_err(|e| {
        files::log(&format!("Motor nejde spustit: {e}"));
        "Motor nejde spustit"
    })?;
    let (out, err) = (child.stdout.take().unwrap(), child.stderr.take().unwrap());
    if let (Some(mut pipe), Some(text)) = (child.stdin.take(), input) {
        let _ = pipe.write_all(text.as_bytes()); // a program that ended early reports it by its exit code
    }
    {
        let mut now = job.child.lock().unwrap();
        if job.paused.load(Ordering::SeqCst) {
            system::suspend(child.as_raw_handle() as _, true); // the pause came between two programs
        }
        *now = Some(child);
    }
    if job.stopped() {
        job.kill(); // the stop came before the engine started
    }
    let errors = std::thread::spawn(move || {
        let mut log = VecDeque::new();
        let mut bad_filter = false;
        lines(err, |l| {
            bad_filter |= l.contains("avfilter_graph_parse2 failed");
            log_line(l);
            log.push_back(l.to_string());
            if log.len() > keep {
                log.pop_front();
            }
        });
        (bad_filter, Vec::from(log).join("\n"))
    });
    lines(out, line);
    let (bad_filter, log) = errors.join().unwrap_or_default();
    // not while holding the lock for long: the output is closed, so the process is ending
    let code = loop {
        match job.child.lock().unwrap().as_mut().map(|c| c.try_wait()) {
            Some(Ok(Some(status))) => break status.code().unwrap_or(-1),
            Some(Ok(None)) => {}
            _ => break -1,
        }
        sleep(Duration::from_millis(10));
    };
    *job.child.lock().unwrap() = None;
    Ok((if bad_filter { -1 } else { code }, log)) // the engine only logs a broken filter and carries on without it
}

// The engine writes blocks from "Name: {" to "}" at the start of a line.
fn blocks(mut each: impl FnMut(&str, &str)) -> impl FnMut(&str) {
    let (mut name, mut body) = (None::<String>, String::new());
    move |l| match &name {
        None => {
            if let Some(n) = l.strip_suffix(": {") {
                name = Some(n.to_string());
                body = "{".into();
            }
        }
        Some(n) => {
            body.push_str(l);
            if l == "}" {
                each(n, &body);
                name = None;
            }
        }
    }
}

fn reason(log: &str) -> String {
    if log.contains("No space left") {
        return "Na disku není dost místa".into();
    }
    if log.contains("Failed to initialize job") {
        return "Motor toto nastavení nepřijal, zkontroluj hlavně ořez a rozměry".into();
    }
    let bad = |l: &&str| {
        let l = l.to_lowercase();
        ["error", "invalid", "fail", "unsupported"].iter().any(|w| l.contains(w))
    };
    match log.lines().filter(bad).last() {
        Some(l) => strip_time(l).to_string(),
        None => "Motor skončil s chybou".into(),
    }
}

// "[12:34:56] text" -> "text"
fn strip_time(l: &str) -> &str {
    match l.strip_prefix('[').and_then(|r| r.split_once(']')) {
        Some((time, rest)) if !time.is_empty() && time.chars().all(|c| c.is_ascii_digit() || c == ':') => rest.trim_start(),
        _ => l,
    }
}

pub fn fail(log: &str) -> String {
    files::log(&format!("Výpis motoru:\r\n{log}"));
    reason(log)
}

pub fn hello(jobs: &Jobs) -> Result<Value, String> {
    let job = jobs.add_other();
    let mut help = String::new();
    let result = run(&["--help".into()], |l| { help.push_str(l); help.push('\n'); }, None, &job);
    jobs.remove(&job);
    result?;
    let list = help.split_once("Select video encoder:").and_then(|(_, r)| r.split_once("--encoder-preset")).map(|(l, _)| l).unwrap_or_default();
    let (cpu, gpus) = system::hardware();
    files::log(&format!("Procesor: {} | grafika: {}", cpu.as_deref().unwrap_or(""), gpus.join(", ")));
    Ok(json!({
        "encoders": list.split_whitespace().collect::<Vec<_>>(),
        "cpu": cpu,
        "gpus": gpus,
        "dir": format!("{}\\", dirs::video_dir().unwrap_or_default().display()),
        "pics": format!("{}\\", dirs::picture_dir().unwrap_or_default().display()),
    }))
}

pub fn scan(jobs: &Jobs, path: &str, previews: u32) -> Result<Value, String> {
    let name = files::unique();
    let dir = files::temp().join(&name);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    // the engine deletes its previews when it finishes, denying deletion in the folder prevents that
    system::deny_delete(&dir, true);
    let job = jobs.add_other();
    let mut titles = Value::Null;
    let args: Vec<String> = ["--json", "--scan", "-t", "0", "--previews", &format!("{previews}:1"), "-i", path].map(String::from).into();
    let result = run(&args, blocks(|n, j| {
        if n == "JSON Title Set" {
            titles = serde_json::from_str(j).unwrap_or_default();
        }
    }), Some(&dir), &job);
    jobs.remove(&job);
    system::deny_delete(&dir, false);
    result?;
    if titles["TitleList"].as_array().is_none_or(|l| l.is_empty()) {
        files::remove(&dir);
        return Err("Soubor nejde otevřít jako video".into());
    }
    let pics = std::fs::read_dir(&dir).ok().and_then(|d| d.flatten().find(|e| e.path().is_dir()))
        .map(|p| format!("https://img.hbm/{name}/{}/0_", p.file_name().to_string_lossy()));
    let size = std::fs::metadata(path).ok().filter(|m| m.is_file()).map_or(0, |m| m.len());
    Ok(json!({ "titles": titles["TitleList"], "main": titles["MainFeature"], "path": path, "size": size, "pics": pics, "count": previews }))
}

fn args(m: &Value, output: &Path) -> Vec<String> {
    let title = m["title"].as_str().map_or_else(|| m["title"].to_string(), String::from);
    let mut a: Vec<String> = ["--json", "-i", m["path"].as_str().unwrap_or_default(), "-t", &title, "-o"].map(String::from).into();
    a.push(output.to_string_lossy().into_owned());
    a.extend(m["args"].as_array().into_iter().flatten().filter_map(|v| v.as_str()).map(String::from));
    a
}

// one frame after filtering: encodes a tenth of a second and the window shows a frame from it
pub fn sample(m: &Value, job: &Arc<Job>) -> Result<Value, String> {
    let name = format!("{}.mp4", files::unique());
    let file = files::temp().join(&name);
    let (code, log) = run(&args(m, &file), |_| {}, None, job)?;
    if job.stopped() {
        files::remove(&file);
        return Ok(Value::Null);
    }
    if code != 0 || !file.is_file() {
        files::remove(&file);
        return Err(fail(&log));
    }
    Ok(json!(format!("https://img.hbm/{name}#t=0.05")))
}

// ---------- before the engine ----------
// The engine cannot stabilize or enlarge with AI. Other programs write a copy of the video that has it, and the engine then reads that copy.
struct Prepared {
    dir: PathBuf,
    m: Value,
    steps: i64,
}

impl Drop for Prepared {
    fn drop(&mut self) {
        files::remove(&self.dir);
    }
}

// "[12.3%] 99/301 frames: 33.31 fps, ..." -> frames and speed; the percentage is not reliable
fn nvencc_progress(l: &str) -> Option<(f64, f64)> {
    let (count, rest) = l.split_once("%] ")?.1.split_once(" frames: ")?;
    Some((count.split('/').next()?.parse().ok()?, rest.split_once(" fps")?.0.trim().parse().ok()?))
}

// "Encoding: task 1 of 1, 12.34 % (99.00 fps, ..." -> percent and speed, the speed comes later
fn engine_progress(l: &str) -> Option<(f64, f64)> {
    let (p, rest) = l.strip_prefix("Encoding: task ")?.split_once(", ")?.1.split_once(" %")?;
    Some((p.trim().parse().ok()?, rest.trim_start_matches(" (").split_once(" fps").and_then(|(f, _)| f.parse().ok()).unwrap_or(0.0)))
}

// The page sends the programs with their arguments. File names in them are relative to the temporary folder, so paths need no escaping in filters.
fn prepare(m: &Value, job: &Job) -> Result<Option<Prepared>, String> {
    let Some(steps) = m["before"]["steps"].as_array() else { return Ok(None) };
    let dir = files::temp().join(files::unique());
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let file = dir.join(m["before"]["file"].as_str().unwrap_or_default());
    let mut new = m.clone();
    new["path"] = json!(file.to_string_lossy());
    new["title"] = json!(1);
    let ready = Prepared { dir, m: new, steps: steps.len() as i64 };
    let count = ready.steps + 1;
    for (i, step) in steps.iter().enumerate() {
        let exe = step["exe"].as_str().unwrap_or_default();
        let mut command = Command::new(if exe == "HandBrakeCLI.exe" { files::base().join(exe) } else { inside(exe)? });
        command.args(step["args"].as_array().into_iter().flatten().filter_map(|v| v.as_str())).current_dir(&ready.dir);
        let (start, run) = (Instant::now(), m["run"].clone());
        let (secs, frames) = (step["secs"].as_f64().unwrap_or(1.0).max(0.1), step["frames"].as_f64().unwrap_or(1.0).max(1.0));
        let tell = move |done: f64, fps: f64| {
            let done = done.clamp(0.0, 1.0);
            if done > 0.0 && run.is_i64() {
                let left = start.elapsed().as_secs_f64() * (1.0 - done) / done;
                crate::send(Ev::Post(json!({ "run": run, "progress": { "Progress": done, "Rate": fps, "Pass": i + 1, "PassCount": count, "ETASeconds": left } }).to_string()));
            }
        };
        let tell_log = tell.clone();
        let mut fps = 0.0;
        let (code, log) = exec_with(command, None, 40, |l| {
            if let Some(v) = l.strip_prefix("fps=") {
                fps = v.trim().parse().unwrap_or(0.0);
            }
            if let Some(at) = l.strip_prefix("out_time_us=").and_then(|v| v.parse::<f64>().ok()) {
                tell(at / 1e6 / secs, fps);
            }
            if let Some((p, fps)) = engine_progress(l) {
                tell(p / 100.0, fps);
            }
        }, move |l| {
            if let Some((n, fps)) = nvencc_progress(l) {
                tell_log(n / frames, fps);
            }
        }, job)?;
        if job.stopped() {
            return Ok(Some(ready));
        }
        if code != 0 {
            return Err(fail(&log));
        }
    }
    if !file.is_file() {
        return Err("Motor skončil s chybou".into());
    }
    Ok(Some(ready))
}

// ---------- programs and models that are not part of the app ----------
// A path inside the data folder. The page knows what to download, this only refuses to leave the folder.
fn inside(name: &str) -> Result<PathBuf, String> {
    let path = Path::new(name);
    if name.is_empty() || !path.components().all(|c| matches!(c, std::path::Component::Normal(_))) {
        return Err("Neplatný název".into());
    }
    Ok(files::app_data().join(path))
}

pub fn have(m: &Value) -> Value {
    m["list"].as_array().into_iter().flatten().map(|n| inside(n.as_str().unwrap_or_default()).is_ok_and(|p| p.exists())).collect()
}

pub fn forget(m: &Value) -> Result<Value, String> {
    files::remove(&inside(m["to"].as_str().unwrap_or_default())?);
    Ok(Value::Null)
}

fn windows_tool(name: &str) -> Command {
    Command::new(PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_default()).join("System32").join(name))
}

// Downloads with the tools Windows already has. A stopped download continues where it ended, and the file is used only after its checksum is verified.
pub fn download(m: &Value, job: &Job) -> Result<Value, String> {
    let text = |k: &str| m[k].as_str().unwrap_or_default();
    let (to, size) = (inside(text("to"))?, m["size"].as_u64().unwrap_or_default());
    let part = PathBuf::from(format!("{}.part", to.display()));
    let dir = to.parent().unwrap_or(Path::new("")).to_path_buf();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let failed = |log: &str| {
        files::log(&format!("Stažení {}: {log}", text("to")));
        Err(if log.contains("No space") || log.contains("Failure writing") { "Na disku není dost místa" } else { "Stažení se nepovedlo, zkus to znovu" }.to_string())
    };
    // the tar of older Windows cannot read a 7z archive, better to say it before the download
    if text("url").ends_with(".7z") {
        let (mut tar, mut can) = (windows_tool("tar.exe"), false);
        tar.arg("--version");
        exec(tar, |l| can |= l.contains("liblzma"), job)?;
        if !can && !job.stopped() {
            return Err("Tohle umí rozbalit jen Windows 11".into());
        }
    }
    let got = || std::fs::metadata(&part).map_or(0, |m| m.len());
    if got() > size {
        files::remove(&part);
    }
    if got() < size {
        let over = AtomicBool::new(false);
        let (code, log) = std::thread::scope(|s| {
            s.spawn(|| {
                while !over.load(Ordering::SeqCst) {
                    crate::send(Ev::Post(json!({ "fetch": got() }).to_string()));
                    sleep(Duration::from_millis(300));
                }
            });
            let mut curl = windows_tool("curl.exe");
            curl.args(["-q", "-sSfL", "--retry", "5", "-C", "-", "-o"]).arg(&part).arg(text("url"));
            let result = exec(curl, |_| {}, job);
            over.store(true, Ordering::SeqCst);
            result
        })?;
        if job.stopped() {
            return Ok(json!({ "stopped": true }));
        }
        if code != 0 {
            return failed(&log);
        }
    }
    let mut same = false;
    let mut hash = windows_tool("certutil.exe");
    hash.arg("-hashfile").arg(&part).arg("SHA256");
    exec(hash, |l| same |= l.replace(' ', "").eq_ignore_ascii_case(text("sha")), job)?;
    if job.stopped() {
        return Ok(json!({ "stopped": true }));
    }
    if !same {
        files::remove(&part);
        return failed("nesedí kontrolní součet");
    }
    // under its final name only when complete
    let mut ready = part.clone();
    let new = PathBuf::from(format!("{}.new", to.display()));
    if let Some(strip) = m["strip"].as_u64() {
        files::remove(&new);
        std::fs::create_dir_all(&new).map_err(|e| e.to_string())?;
        let mut tar = windows_tool("tar.exe");
        tar.arg("-xf").arg(&part).arg("-C").arg(&new).args(["--strip-components", &strip.to_string()]).args(m["only"].as_str());
        let (code, log) = exec(tar, |_| {}, job)?;
        if job.stopped() {
            files::remove(&new);
            return Ok(json!({ "stopped": true }));
        }
        if code != 0 {
            files::remove(&new);
            return failed(&log);
        }
        ready = if m["only"].is_string() { new.join(to.file_name().unwrap_or_default()) } else { new.clone() };
    }
    let moved = system::rename(&ready, &to);
    files::remove(&new);
    if m["strip"].is_u64() {
        files::remove(&part);
    }
    moved.map(|_| Value::Null).or_else(|e| failed(&e.to_string()))
}

// ---------- speech to text ----------
// The page puts the steps together, this runs them one by one in a folder that belongs to one video.
// Models lie next to that folder and all names are relative, because some of the programs cannot read a path with accents.
fn work(m: &Value) -> PathBuf {
    files::speech().join(format!("work-{}", m["run"].as_i64().unwrap_or_default()))
}

pub fn tool(m: &Value, job: &Job) -> Result<Value, String> {
    system::keep_awake(true);
    let dir = work(m);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let exe = m["exe"].as_str().unwrap_or_default();
    let mut command = if exe == "curl" { windows_tool("curl.exe") } else { Command::new(inside(exe)?) };
    command.args(m["args"].as_array().into_iter().flatten().filter_map(|v| v.as_str())).current_dir(&dir);
    let run = m["run"].clone();
    let tell = move |l: &str| crate::send(Ev::Post(json!({ "run": run, "line": l }).to_string()));
    let tell_log = tell.clone();
    let mut out = String::new();
    let (code, log) = exec_with(command, m["input"].as_str(), usize::MAX, |l| {
        if l.starts_with('[') {
            tell(l); // a finished sentence with its time
        }
        out.push_str(l);
        out.push('\n');
    }, move |l| {
        if l.contains("reading audio data from") {
            tell_log(l);
        }
    }, job)?;
    if job.stopped() {
        return Ok(json!({ "stopped": true }));
    }
    if code != 0 {
        let end = log.lines().rev().take(40).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join("\n");
        return Err(fail(&end));
    }
    let mut texts = serde_json::Map::new();
    if let Some(ext) = m["read"].as_str() {
        for f in std::fs::read_dir(&dir).into_iter().flatten().flatten().map(|f| f.path()).filter(|f| f.extension().is_some_and(|e| e == ext)) {
            let text = std::fs::read(&f).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
            texts.insert(f.file_name().unwrap_or_default().to_string_lossy().into_owned(), json!(text));
        }
    }
    Ok(json!({ "out": out, "log": log, "texts": texts }))
}

// Subtitles for the engine go to the work folder. With "beside" they are saved next to that video, never over an existing file.
pub fn subtitles(m: &Value) -> Result<Value, String> {
    let mut to = work(m).join("titulky.srt");
    if let Some(video) = m["beside"].as_str() {
        let name = Path::new(video).with_extension("");
        to = PathBuf::from(format!("{}.srt", name.display()));
        let mut i = 2;
        while to.exists() {
            to = PathBuf::from(format!("{} ({i}).srt", name.display()));
            i += 1;
        }
    }
    std::fs::create_dir_all(work(m)).map_err(|e| e.to_string())?;
    std::fs::write(&to, m["text"].as_str().unwrap_or_default()).map_err(|_| "Titulky nejde uložit".to_string())?;
    Ok(json!(to.to_string_lossy()))
}

pub fn clean(m: &Value) -> Value {
    files::remove(&work(m));
    Value::Null
}

pub fn clip(m: &Value, job: &Arc<Job>) -> Result<Value, String> {
    let ready = prepare(m, job)?;
    let m = ready.as_ref().map_or(m, |r| &r.m);
    let file = files::temp().join(format!("ukazka-{}.{}", system::now().1, m["ext"].as_str().unwrap_or_default()));
    let (code, log) = run(&args(m, &file), |_| {}, None, job)?;
    if code != 0 || !file.is_file() {
        return Err(fail(&log));
    }
    system::open(&file.to_string_lossy());
    Ok(Value::Null)
}

// a lower bitrate for a file over the limit, None when it fits or when there is nothing left to take from the picture
fn less(args: &[String], size: f64, most: f64, secs: f64) -> Option<i64> {
    let now: f64 = args.get(args.iter().position(|a| a == "-b")? + 1)?.parse().ok()?;
    let new = now - ((size - most) * 1.1 + most * 0.01) * 0.008 / secs;
    (size > most && new >= 50.0).then_some(new as i64)
}

fn set_bitrate(args: &mut [String], to: i64) {
    let Some(i) = args.iter().position(|a| a == "-b") else { return };
    args[i + 1] = to.to_string();
    if let Some(a) = args.iter_mut().find(|a| a.starts_with("maxrate=")) {
        *a = format!("maxrate={to}000");
    }
}

pub fn encode(m: &Value, job: &Arc<Job>) -> Result<Value, String> {
    let id = m["run"].as_i64().unwrap_or_default();
    let want = std::path::absolute(m["out"].as_str().unwrap_or_default()).map_err(|e| e.to_string())?;
    let dir = want.parent().unwrap_or(Path::new("")).to_path_buf();
    std::fs::create_dir_all(&dir).map_err(|_| format!("Do složky nejde ukládat: {}", dir.display()))?;
    let name = want.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    let ext = want.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
    system::keep_awake(true); // the computer does not sleep while encoding
    let ready = prepare(m, job)?;
    if job.stopped() {
        return Ok(json!({ "stopped": true }));
    }
    let m = ready.as_ref().map_or(m, |r| &r.m);
    let partial = dir.join(format!("{name}.{}.cast{ext}", &files::unique()[..6]));
    *job.partial.lock().unwrap() = Some(partial.clone());

    let (error, count) = (Cell::new(0), Cell::new(1));
    let go = |args: &[String], shift: i64| run(args, blocks(|n, j| {
        if n != "Progress" {
            return;
        }
        let Ok(mut s) = serde_json::from_str::<Value>(j) else { return };
        if !s["Working"].is_null() {
            count.set(s["Working"]["PassCount"].as_i64().unwrap_or(1));
            if shift > 0 {
                for k in ["Pass", "PassCount"] {
                    s["Working"][k] = json!(s["Working"][k].as_i64().unwrap_or(1) + shift);
                }
            }
            crate::send(Ev::Post(json!({ "run": id, "progress": s["Working"] }).to_string()));
        }
        if let Some(e) = s["WorkDone"]["Error"].as_i64() {
            error.set(e);
        }
    }), None, job);
    let shift = ready.as_ref().map_or(0, |r| r.steps);
    let mut all = args(m, &partial);
    let mut result = go(&all, shift);
    // larger than the limit: once more with a bitrate lower by what is over, the new file replaces the first one
    let lower = match (&result, m["most"].as_f64(), std::fs::metadata(&partial)) {
        (Ok((0, _)), Some(most), Ok(f)) if error.get() == 0 && !job.stopped() => less(&all, f.len() as f64, most, m["secs"].as_f64().unwrap_or(1.0)),
        _ => None,
    }
    // an antivirus may hold the first file for a while and the engine could not write over it; when it stays held, the first file is the result
    .filter(|_| (0..10).any(|_| job.stopped() || std::fs::remove_file(&partial).is_ok() || { sleep(Duration::from_millis(500)); false }));
    let again = lower.is_some();
    if let Some(l) = lower {
        files::log(&format!("Soubor je větší než limit, kóduji ho ještě jednou s bitrate {l} kb/s"));
        set_bitrate(&mut all, l);
        result = go(&all, shift + count.get());
    }

    let finished = (|| {
        let (code, log) = result?;
        if job.stopped() {
            return Ok(json!({ "stopped": true }));
        }
        if code != 0 || error.get() != 0 || !partial.is_file() {
            return Err(fail(&log));
        }
        // never overwrite an existing file
        let free = || {
            let mut f = want.clone();
            let mut i = 2;
            while f.exists() {
                f = dir.join(format!("{name} ({i}){ext}"));
                i += 1;
            }
            f
        };
        let mut to = free();
        let mut keep = false;
        // an antivirus may hold the finished file for a while; if it cannot be renamed it keeps its temporary name, so the work is not lost
        for i in 0.. {
            let Err(e) = system::rename(&partial, &to) else { break };
            if job.stopped() {
                return Ok(json!({ "stopped": true }));
            }
            if i == 10 {
                files::log(&format!("Hotový soubor nejde přejmenovat, zůstává jako {}: {e}", partial.display()));
                to = partial.clone();
                keep = true;
                break;
            }
            sleep(Duration::from_millis(500));
            to = free();
        }
        if keep {
            *job.partial.lock().unwrap() = None;
        }
        let size = std::fs::metadata(&to).map_err(|e| e.to_string())?.len();
        Ok(json!({ "out": to.to_string_lossy(), "size": size, "again": again }))
    })();
    if let Some(p) = job.partial.lock().unwrap().take() {
        files::remove(&p);
    }
    finished
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_blocks() {
        let mut got = Vec::new();
        let mut read = blocks(|n, j| got.push((n.to_string(), j.to_string())));
        for l in ["noise", "Progress: {", "  \"A\": {", "  }", "}", "after"] {
            read(l);
        }
        drop(read);
        assert_eq!(got, [("Progress".into(), "{  \"A\": {  }}".into())]);
    }

    #[test]
    fn splits_lines() {
        let mut got = Vec::new();
        lines(&b"a\r\n\r\nb\rc\r[1.0%] 99/301 frames: 33.31 fps, x\n\nend"[..], |l| got.push(l.to_string()));
        assert_eq!(got, ["a", "", "b", "c", "[1.0%] 99/301 frames: 33.31 fps, x", "", "end"]);
        assert_eq!(nvencc_progress(&got[4]), Some((99.0, 33.31)));
        assert_eq!(nvencc_progress("[100.0%] 214 frames: 229.37 fps, 1"), Some((214.0, 229.37)));
        assert_eq!(engine_progress("Encoding: task 1 of 1, 12.34 % (99.50 fps, avg 98.00 fps, ETA 00h00m01s)"), Some((12.34, 99.5)));
        assert_eq!(engine_progress("Encoding: task 1 of 1, 0.10 %"), Some((0.1, 0.0)));
        assert_eq!(nvencc_progress("encoded 239 frames, 1 fps"), None);
    }

    #[test]
    fn lowers_the_bitrate_over_the_limit() {
        let mut a: Vec<String> = ["-w", "1000", "-b", "1000", "-B", "1000", "-x", "maxrate=1000000"].map(String::from).into();
        assert_eq!(less(&a, 1e6, 1e6, 10.0), None);
        assert_eq!(less(&a, 1.1e6, 1e6, 10.0), Some(904));
        assert_eq!(less(&a, 3e6, 1e6, 10.0), None);
        assert_eq!(less(&["-q".into(), "20".into()], 3e6, 1e6, 10.0), None);
        set_bitrate(&mut a, 904);
        assert_eq!(a, ["-w", "1000", "-b", "904", "-B", "1000", "-x", "maxrate=904000"]);
    }

    #[test]
    fn explains_failures() {
        assert_eq!(reason("x\n[10:00:00] encoder error 5\nbye"), "encoder error 5");
        assert_eq!(reason("No space left on device"), "Na disku není dost místa");
        assert_eq!(reason("all fine"), "Motor skončil s chybou");
    }
}
