// Runs HandBrakeCLI and keeps track of what is running.
use crate::{files, system, tag, Ev};
use serde_json::{json, Value};
use std::{
    collections::VecDeque,
    io::{BufRead, BufReader, Read},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{atomic::{AtomicBool, Ordering}, Arc, Mutex},
    thread::sleep,
    time::Duration,
};

// next to the program, or the one installed in the system
fn program() -> PathBuf {
    let own = files::base().join(format!("HandBrakeCLI{}", std::env::consts::EXE_SUFFIX));
    if own.is_file() { own } else { "HandBrakeCLI".into() }
}

#[derive(Default)]
pub struct Job {
    child: Mutex<Option<Child>>,
    stopped: AtomicBool,
    pub done: AtomicBool,
    partial: Mutex<Option<PathBuf>>,
    kind: Kind,
    on_cpu: bool, // encodes on the processor, so the limit applies
}

#[derive(Default, PartialEq, Clone, Copy)]
enum Kind {
    #[default]
    Other,
    Sample,
    Encode(i64),
}

impl Job {
    fn stopped(&self) -> bool {
        self.stopped.load(Ordering::SeqCst)
    }
    fn kill(&self) {
        self.stopped.store(true, Ordering::SeqCst);
        if let Some(c) = self.child.lock().unwrap().as_mut() {
            let _ = c.kill(); // fails only when it already ended by itself
        }
    }
}

// the processors that encoding may use, None = all
static CPUS: Mutex<Option<Vec<usize>>> = Mutex::new(None);

// "cores": whole cores, "pct": percent of all processors, rounded, at least one
fn choose(cores: &[Vec<usize>], m: &Value) -> Option<Vec<usize>> {
    let all: Vec<usize> = cores.concat();
    let n = if let Some(n) = m["cores"].as_u64() {
        cores.iter().take((n as usize).max(1)).map(Vec::len).sum()
    } else {
        ((all.len() as f64 * m["pct"].as_f64()? / 100.0).round() as usize).max(1)
    };
    (n < all.len()).then(|| all[..n].to_vec())
}

#[derive(Default)]
pub struct Jobs(Mutex<Vec<Arc<Job>>>);

impl Jobs {
    fn add(&self, kind: Kind, on_cpu: bool) -> Arc<Job> {
        let job = Arc::new(Job { kind, on_cpu, ..Default::default() });
        self.0.lock().unwrap().push(job.clone());
        job
    }
    pub fn add_encode(&self, run: i64, on_cpu: bool) -> Arc<Job> {
        self.add(Kind::Encode(run), on_cpu)
    }
    pub fn add_sample(&self) -> Arc<Job> {
        self.add(Kind::Sample, false)
    }
    pub fn add_other(&self) -> Arc<Job> {
        self.add(Kind::Other, false)
    }
    pub fn add_clip(&self, on_cpu: bool) -> Arc<Job> {
        self.add(Kind::Other, on_cpu)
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
    // returns only after the run has cleaned up its unfinished file
    pub fn stop(&self, run: i64) {
        for job in self.matching(|k| k == Kind::Encode(run)) {
            job.kill();
            while !job.done.load(Ordering::SeqCst) {
                sleep(Duration::from_millis(20));
            }
        }
    }
    pub fn limit(&self, m: &Value) {
        let cores = system::cores();
        let mut cpus = CPUS.lock().unwrap(); // held until the end, so that a job starting now does not miss it
        *cpus = choose(&cores, m);
        let now = cpus.clone().unwrap_or_else(|| cores.concat());
        for job in self.matching(|_| true).iter().filter(|j| j.on_cpu) {
            if let Some(c) = job.child.lock().unwrap().as_ref() {
                system::limit(c, &now);
            }
        }
    }
    pub fn pause(&self, on: bool) {
        for job in self.matching(|k| matches!(k, Kind::Encode(_))) {
            if let Some(c) = job.child.lock().unwrap().as_ref() {
                system::suspend(c, on);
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

fn lines(from: impl Read, mut each: impl FnMut(&str)) {
    let mut from = BufReader::new(from);
    let mut buf = Vec::new();
    while matches!(from.read_until(b'\n', &mut buf), Ok(n) if n > 0) {
        each(String::from_utf8_lossy(&buf).trim_end_matches(['\r', '\n']));
        buf.clear();
    }
}

// Output arrives line by line; returns the exit code and the end of the log.
fn run(args: &[String], line: impl FnMut(&str), temp: Option<&Path>, job: &Job) -> Result<(i32, String), String> {
    let mut command = Command::new(program());
    command.args(args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    system::prepare_engine(&mut command);
    #[cfg(target_os = "linux")]
    {
        command.env("TMPDIR", temp.unwrap_or(&files::temp()));
        if temp.is_some() {
            system::deny_delete(&mut command);
        }
    }
    if let Some(t) = temp {
        command.env("TEMP", t).env("TMP", t);
    }
    let mut child = command.spawn().map_err(|e| {
        files::log(&format!("Motor nejde spustit: {e}"));
        "Motor nejde spustit"
    })?;
    let (out, err) = (child.stdout.take().unwrap(), child.stderr.take().unwrap());
    {
        let cpus = CPUS.lock().unwrap();
        if let Some(cpus) = cpus.as_ref().filter(|_| job.on_cpu) {
            system::limit(&child, cpus);
        }
        *job.child.lock().unwrap() = Some(child);
    }
    if job.stopped() {
        job.kill(); // the stop came before the engine started
    }
    let errors = std::thread::spawn(move || {
        let mut log = VecDeque::new();
        let mut bad_filter = false;
        lines(err, |l| {
            bad_filter |= l.contains("avfilter_graph_parse2 failed");
            log.push_back(l.to_string());
            if log.len() > 40 {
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

fn fail(log: &str) -> String {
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
        "cores": system::cores().len(),
        "dir": format!("{}{}", dirs::video_dir().or_else(dirs::home_dir).unwrap_or_default().display(), std::path::MAIN_SEPARATOR),
        "open": files::to_open(),
    }))
}

pub fn scan(jobs: &Jobs, path: &str, previews: u32) -> Result<Value, String> {
    let job = jobs.add_other();
    let result = scan_with(path, previews, &job);
    jobs.remove(&job);
    result
}

fn scan_with(path: &str, previews: u32, job: &Job) -> Result<Value, String> {
    let name = files::unique();
    let dir = files::temp().join(&name);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    // the engine deletes its previews when it finishes, denying deletion in the folder prevents that
    #[cfg(windows)]
    system::deny_delete(&dir, true);
    let mut titles = Value::Null;
    let args: Vec<String> = ["--json", "--scan", "-t", "0", "--previews", &format!("{previews}:1"), "-i", path].map(String::from).into();
    let result = run(&args, blocks(|n, j| {
        if n == "JSON Title Set" {
            titles = serde_json::from_str(j).unwrap_or_default();
        }
    }), Some(&dir), job);
    #[cfg(windows)]
    system::deny_delete(&dir, false);
    if let Err(e) = result {
        files::remove(&dir);
        return Err(e);
    }
    if titles["TitleList"].as_array().is_none_or(|l| l.is_empty()) {
        files::remove(&dir);
        return Err("Soubor nejde otevřít jako video".into());
    }
    let pics = std::fs::read_dir(&dir).ok().and_then(|d| d.flatten().find(|e| e.path().is_dir()))
        .map(|p| format!("{}/{name}/{}/0_", system::IMAGES, p.file_name().to_string_lossy()));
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
    #[cfg(target_os = "linux")]
    {
        let r = scan_with(&file.to_string_lossy(), 1, job); // its only preview is from the middle
        files::remove(&file);
        if job.stopped() {
            files::forget(r.as_ref().ok().and_then(|r| r["pics"].as_str()).unwrap_or_default());
            return Ok(Value::Null);
        }
        let r = r?;
        let (pics, title) = (r["pics"].as_str().ok_or("Náhled se nepovedl")?, &r["titles"][0]["Index"]);
        return Ok(json!(format!("{pics}{title}_0.jpg")));
    }
    #[cfg(windows)]
    Ok(json!(format!("{}/{name}#t=0.05", system::IMAGES)))
}

pub fn clip(m: &Value, job: &Arc<Job>) -> Result<Value, String> {
    let file = files::temp().join(format!("ukazka-{}.{}", system::now().1, m["ext"].as_str().unwrap_or_default()));
    let (code, log) = run(&args(m, &file), |_| {}, None, job)?;
    if code != 0 || !file.is_file() {
        return Err(fail(&log));
    }
    if !system::open(&file.to_string_lossy()) {
        return Err("V systému není program, který by video přehrál".into());
    }
    Ok(Value::Null)
}

// A name may have 255 bytes, on Windows 255 characters. This leaves room for what is added to it.
fn cut(name: &str, room: usize) -> &str {
    let mut left = 255usize.saturating_sub(room);
    let end = name.char_indices().find(|(_, c)| {
        let n = if cfg!(windows) { c.len_utf16() } else { c.len_utf8() };
        left.checked_sub(n).map(|l| left = l).is_none()
    });
    name[..end.map_or(name.len(), |(i, _)| i)].trim_end()
}

pub fn encode(m: &Value, job: &Arc<Job>) -> Result<Value, String> {
    let id = m["run"].as_i64().unwrap_or_default();
    let want = std::path::absolute(m["out"].as_str().unwrap_or_default()).map_err(|e| e.to_string())?;
    let dir = want.parent().unwrap_or(Path::new("")).to_path_buf();
    std::fs::create_dir_all(&dir).map_err(|_| format!("Do složky nejde ukládat: {}", dir.display()))?;
    let ext = want.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
    let name = want.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    let name = if cut(&name, ext.len()) == name { name } else { cut(&name, ext.len() + 6).to_string() }; // 6: " (999)"
    let want = dir.join(format!("{name}{ext}"));
    let partial = dir.join(format!("{}.{}.cast{ext}", cut(&name, ext.len() + 12), &files::unique()[..6]));
    *job.partial.lock().unwrap() = Some(partial.clone());

    system::keep_awake(true); // the computer does not sleep while encoding
    let mut error = 0;
    let result = run(&args(m, &partial), blocks(|n, j| {
        if n != "Progress" {
            return;
        }
        let Ok(s) = serde_json::from_str::<Value>(j) else { return };
        if !s["Working"].is_null() {
            crate::send(Ev::Post(json!({ "run": id, "progress": s["Working"] }).to_string()));
        }
        if let Some(e) = s["WorkDone"]["Error"].as_i64() {
            error = e;
        }
    }), None, job);

    let finished = (|| {
        let (code, log) = result?;
        if job.stopped() {
            return Ok(json!({ "stopped": true }));
        }
        if code != 0 || error != 0 || !partial.is_file() {
            return Err(fail(&log));
        }
        if let Some(text) = m["tag"].as_str() {
            match tag::write(&partial, text, || job.stopped()) {
                Ok(true) => {}
                Ok(false) => files::log("Zápis do metadat vynechán, soubor má neznámou stavbu"),
                Err(_) if job.stopped() => return Ok(json!({ "stopped": true })),
                Err(e) if e.kind() == std::io::ErrorKind::StorageFull => return Err("Na disku není dost místa".into()),
                Err(e) => return Err(e.to_string()),
            }
        }
        // never overwrite an existing file
        let free = || {
            let mut f = want.clone();
            let mut i = 2;
            while f.exists() {
                f = dir.join(format!("{} ({i}){ext}", cut(&name, ext.len() + 6)));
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
        Ok(json!({ "out": to.to_string_lossy(), "size": size }))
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
    fn chooses_processors() {
        let cores = [vec![0, 4], vec![1, 5], vec![2, 6], vec![3, 7]];
        let get = |m| choose(&cores, &m);
        assert_eq!(get(json!({ "cores": 2 })), Some(vec![0, 4, 1, 5]));
        assert_eq!(get(json!({ "pct": 40 })), Some(vec![0, 4, 1]));
        assert_eq!(get(json!({ "pct": 1 })), Some(vec![0]));
        assert_eq!((get(json!({ "cores": 4 })), get(json!({ "pct": 100 })), get(json!({}))), (None, None, None));
    }

    #[test]
    fn cuts_long_names() {
        let long = "ř".repeat(300);
        assert_eq!(cut("short", 4), "short");
        assert_eq!(cut(&long, 4).chars().count(), if cfg!(windows) { 251 } else { 125 });
        assert_eq!(cut("a b", 253), "a"); // no space at the end
    }

    #[test]
    fn explains_failures() {
        assert_eq!(reason("x\n[10:00:00] encoder error 5\nbye"), "encoder error 5");
        assert_eq!(reason("No space left on device"), "Na disku není dost místa");
        assert_eq!(reason("all fine"), "Motor skončil s chybou");
    }
}
