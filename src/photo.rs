// Photos: ImageMagick reads, edits and writes them, ExifTool carries the camera data over and an AI model (ai.rs) removes noise or enlarges.
// What to do with a photo is decided in photo.js, here the steps are only put in order and run.
use crate::{engine::{exec, fail, Job}, files, heif, lens::Lens, system, Ev};
use serde_json::{json, Value};
use std::{
    path::{Path, PathBuf},
    process::Command,
    sync::Mutex,
};

const PHOTO: [&str; 24] = ["jpg", "jpeg", "png", "webp", "avif", "heic", "heif", "tif", "tiff", "bmp", "jxl", "gif", "arw", "nef", "cr2", "cr3", "raf", "orf", "rw2", "pef", "dng", "srw", "nrw", "arq"];
const FIRST_RAW: usize = 12;

fn is_raw(path: &str) -> bool {
    Path::new(path).extension().is_some_and(|e| PHOTO[FIRST_RAW..].iter().any(|k| e.eq_ignore_ascii_case(k)))
}

fn home() -> PathBuf {
    files::app_data().join("photo")
}

// ---------- opening ----------
pub fn list(paths: &[String]) -> Value {
    files::tree(paths, &PHOTO, true)
}

pub fn pick(hwnd: isize, name: &str, all: &str) -> Value {
    files::pick(hwnd, name, &PHOTO, all).map_or(Value::Null, |p| list(&p))
}

// The tools get a copy with a plain name: a photo may be called "100%[1].jpg", which means something else to them. On the same disk it is only a second name of the same file.
struct Dir(PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        files::remove(&self.0);
    }
}

impl Dir {
    fn new() -> Result<Dir, String> {
        let dir = Dir(files::temp().join(files::unique()));
        std::fs::create_dir_all(&dir.0).map_err(|e| e.to_string())?;
        Ok(dir)
    }
    fn take(&self, path: &str) -> Result<String, String> {
        let ext = Path::new(path).extension().unwrap_or_default().to_string_lossy().to_lowercase();
        let name = format!("in.{ext}");
        let to = self.0.join(&name);
        if std::fs::hard_link(path, &to).is_err() {
            std::fs::copy(path, &to).map_err(|_| "Fotku nejde přečíst".to_string())?;
        }
        Ok(name)
    }
}

// the name the photo got in take()
fn dir_name(dir: &Path) -> String {
    std::fs::read_dir(dir).into_iter().flatten().flatten().map(|f| f.file_name().to_string_lossy().into_owned()).find(|n| n.starts_with("in.")).unwrap_or_default()
}

fn words(v: &Value) -> Vec<String> {
    v.as_array().into_iter().flatten().filter_map(|v| v.as_str()).map(String::from).collect()
}

fn magick(dir: &Path, args: &[String], job: &Job) -> Result<String, String> {
    let mut c = Command::new(home().join("magick").join("magick.exe"));
    let srgb = home().join("magick").join("sRGB.icc").to_string_lossy().into_owned();
    c.args(args.iter().map(|a| if a == "{srgb}" { &srgb } else { a })).current_dir(dir).env("MAGICK_TEMPORARY_PATH", dir);
    let mut out = String::new();
    let (code, log) = exec(c, |l| { out.push_str(l); out.push('\n'); }, job)?;
    if code != 0 && !job.stopped() {
        return Err(fail(&log));
    }
    Ok(out)
}

// One line of an argument file, whatever is in the text. On the command line Perl would lose letters outside the system code page.
fn line(arg: &str) -> String {
    format!("#[CSTR]{}\n", arg.replace('\\', "\\\\").replace('\n', "\\n").replace('\r', "\\r"))
}

fn exiftool(dir: &Path, args: &[String], job: &Job) -> Result<String, String> {
    std::fs::write(dir.join("args"), args.iter().map(|a| line(a)).collect::<String>()).map_err(|e| e.to_string())?;
    let tool = home().join("exiftool");
    let mut c = Command::new(tool.join("perl.exe"));
    c.arg(tool.join("exiftool.pl")).args(["-charset", "UTF8", "-@", "args"]).current_dir(dir);
    let mut out = String::new();
    let (code, log) = exec(c, |l| { out.push_str(l); out.push('\n'); }, job)?;
    if code != 0 && !job.stopped() {
        return Err(fail(&log));
    }
    Ok(out)
}

pub fn info(m: &Value, job: &Job) -> Result<Value, String> {
    let dir = Dir::new()?;
    let mut args = words(&m["args"]);
    args.push(dir.take(m["path"].as_str().unwrap_or_default())?);
    let unreadable = || "Fotku nejde přečíst".to_string();
    let mut all: Value = exiftool(&dir.0, &args, job).ok().and_then(|t| serde_json::from_str(&t).ok()).ok_or_else(unreadable)?;
    // the size after developing, a RAW file states a slightly larger one
    let name = args.pop().unwrap_or_default();
    let size = magick(&dir.0, &["-ping".into(), format!("{name}[0]"), "-format".into(), "%w %h %[orientation]".into(), "info:-".into()], job).map_err(|_| unreadable())?;
    let way = size.split_whitespace().last().unwrap_or_default().to_string();
    let size: Vec<u32> = size.split_whitespace().filter_map(|n| n.parse().ok()).collect();
    if size.len() != 2 {
        return Err(unreadable());
    }
    // ImageMagick is the one who turns the photo. A HEIC is already turned when it is read, although its camera data still ask for it; a WebP reveals nothing here
    all[0]["turned"] = json!(if way == "Undefined" { all[0]["Orientation"].as_i64().is_some_and(|o| o > 4) } else { way.starts_with("Left") || way.starts_with("Right") });
    all[0]["size"] = json!(size);
    Ok(all[0].clone())
}

// ---------- previews ----------
// A RAW file holds a finished JPEG for the camera's display, which is much faster than developing the photo. Returns it with the orientation.
fn embedded(path: &Path) -> Option<(Vec<u8>, u16)> {
    use std::io::{Read, Seek, SeekFrom};
    let mut f = std::fs::File::open(path).ok()?;
    let size = f.metadata().ok()?.len();
    let mut read = |at: u64, n: usize| -> Option<Vec<u8>> {
        if at + n as u64 > size {
            return None;
        }
        let mut b = vec![0; n];
        f.seek(SeekFrom::Start(at)).ok()?;
        f.read_exact(&mut b).ok()?;
        Some(b)
    };
    let head = read(0, 8)?;
    let little = match &head[..2] { b"II" => true, b"MM" => false, _ => return None };
    let n16 = |b: &[u8]| if little { u16::from_le_bytes([b[0], b[1]]) } else { u16::from_be_bytes([b[0], b[1]]) };
    let n32 = |b: &[u8]| { let a = [b[0], b[1], b[2], b[3]]; if little { u32::from_le_bytes(a) } else { u32::from_be_bytes(a) } };
    let (mut next, mut best, mut turned) = (vec![n32(&head[4..]) as u64], (0u64, 0u64), 1);
    let mut seen = 0;
    while let Some(at) = next.pop() {
        seen += 1;
        if at == 0 || seen > 16 {
            continue;
        }
        let Some(count) = read(at, 2).map(|b| n16(&b) as usize) else { continue };
        let Some(table) = read(at + 2, count * 12 + 4) else { continue };
        let (mut place, mut length) = (0, 0);
        for e in table[..count * 12].chunks(12) {
            let (tag, items, value) = (n16(e), n32(&e[4..]) as usize, n32(&e[8..]) as u64);
            match tag {
                0x112 if seen == 1 => turned = n16(&e[8..]),
                0x201 => place = value,
                0x202 => length = value,
                0x14a if items == 1 => next.push(value),
                0x14a if items < 9 => next.extend(read(value, items * 4).unwrap_or_default().chunks(4).map(|b| n32(b) as u64)),
                _ => {}
            }
        }
        next.push(n32(&table[count * 12..]) as u64);
        // big enough to look at, but not the full size one
        if length > best.1 && (best.1 == 0 || length < 4_000_000) {
            best = (place, length);
        }
    }
    let jpeg = read(best.0, best.1 as usize).filter(|b| b.starts_with(&[0xff, 0xd8]))?;
    Some((jpeg, turned))
}

fn show(file: &Path) -> Value {
    let at = file.strip_prefix(files::temp()).unwrap_or(file).to_string_lossy().replace('\\', "/");
    json!(format!("https://img.hbm/{at}"))
}

// quick pictures for the list and the first look; the original pixels are not needed
pub fn thumb(m: &Value, job: &Job) -> Result<Value, String> {
    let (path, side) = (m["path"].as_str().unwrap_or_default(), m["side"].as_u64().unwrap_or(200));
    let dir = Dir::new()?;
    let mut args: Vec<String> = vec!["-define".into(), format!("jpeg:size={0}x{0}", side * 2)];
    match embedded(Path::new(path)).filter(|_| is_raw(path)) {
        Some((jpeg, turned)) => {
            std::fs::write(dir.0.join("in.jpg"), jpeg).map_err(|e| e.to_string())?;
            let turn = ["TopLeft", "TopRight", "BottomRight", "BottomLeft", "LeftTop", "RightTop", "RightBottom", "LeftBottom"][(turned.clamp(1, 8) - 1) as usize];
            args.extend(["in.jpg".into(), "-orient".into(), turn.into()]);
        }
        None => args.push(dir.take(path)? + "[0]"),
    }
    let name = format!("{}.jpg", files::unique());
    args.extend(["-auto-orient", "-resize"].map(String::from));
    args.extend([format!("{side}x{side}>"), "-background".into(), "white".into(), "-flatten".into(), "-quality".into(), "88".into(), format!("../{name}")]);
    magick(&dir.0, &args, job)?;
    Ok(show(&files::temp().join(name)))
}

// ---------- the steps ----------
struct Ready {
    dir: Dir,
    key: String,
}

// the last few developed photos for the Filters tab, so moving a slider does not develop and denoise again
static KEPT: Mutex<Vec<Ready>> = Mutex::new(Vec::new());

pub fn forget_all() {
    KEPT.lock().unwrap().clear();
}

fn tell(m: &Value, part: f64) {
    if m["run"].is_i64() {
        crate::send(Ev::Post(json!({ "run": m["run"], "progress": { "Progress": part } }).to_string()));
    }
}

// Runs the AI models one after another. Returns the file with the raw pixels and its size.
fn models(m: &Value, dir: &Path, mut size: (usize, usize), job: &Job) -> Result<(String, usize, usize), String> {
    let mut from = "ai0.raw".to_string();
    let all = m["ai"].as_array().cloned().unwrap_or_default();
    for (i, a) in all.iter().enumerate() {
        let n = |k: &str, d: u64| a[k].as_u64().unwrap_or(d) as usize;
        let (grow, shrink) = (n("grow", 1), n("shrink", 1));
        let to = format!("ai{}.raw", i + 1);
        if !dir.join(&to).is_file() {
            let part = format!("{to}.part");
            let mut last = String::new();
            for cpu in ["0", "1"] {
                let mut c = Command::new(std::env::current_exe().map_err(|e| e.to_string())?);
                c.arg("--ai").arg(home().join("onnxruntime.dll")).arg(home().join(a["model"].as_str().unwrap_or_default()));
                c.args([&from, &size.0.to_string(), &size.1.to_string(), &part, &grow.to_string(), &shrink.to_string(), &n("tile", 384).to_string(), &n("turns", 1).to_string(), cpu]).current_dir(dir);
                let (code, log) = exec(c, |l| {
                    if let Some(p) = l.strip_prefix("part ").and_then(|p| p.parse::<f64>().ok()) {
                        tell(m, (i as f64 + p) / all.len() as f64);
                    }
                }, job)?;
                if job.stopped() {
                    return Ok((from, 0, 0));
                }
                last = log;
                if code == 0 && dir.join(&part).is_file() {
                    last.clear();
                    break;
                }
                files::log(&format!("AI {} na {}: kód {code} {last}", a["model"], if cpu == "0" { "grafice" } else { "procesoru" }));
            }
            if !last.is_empty() || !dir.join(&part).is_file() {
                return Err("AI model skončil s chybou".into());
            }
            std::fs::rename(dir.join(&part), dir.join(&to)).map_err(|e| e.to_string())?;
        }
        size = (size.0 * grow / shrink, size.1 * grow / shrink);
        let part = a["strength"].as_f64().unwrap_or(1.0);
        from = if part < 1.0 { mix(dir, &from, &to, part)? } else { to };
    }
    Ok((from, size.0, size.1))
}

// some of the original grain comes back
fn mix(dir: &Path, old: &str, new: &str, part: f64) -> Result<String, String> {
    let read = |n: &str| std::fs::read(dir.join(n)).map_err(|e| e.to_string());
    let (a, mut b) = (read(old)?, read(new)?);
    let share = (part * 65536.0) as u64;
    for (o, n) in a.chunks_exact(2).zip(b.chunks_exact_mut(2)) {
        let (x, y) = (u16::from_le_bytes([o[0], o[1]]) as u64, u16::from_le_bytes([n[0], n[1]]) as u64);
        n.copy_from_slice(&(((x * (65536 - share) + y * share) >> 16) as u16).to_le_bytes());
    }
    std::fs::write(dir.join("mix.raw"), b).map_err(|e| e.to_string())?;
    Ok("mix.raw".into())
}

fn size_of(out: &str, job: &Job) -> Result<(usize, usize), String> {
    let mut n = out.split_whitespace().filter_map(|n| n.parse().ok());
    match (n.next(), n.next()) {
        (Some(w), Some(h)) => Ok((w, h)),
        _ if job.stopped() => Ok((0, 0)),
        _ => Err("Fotku nejde přečíst".into()),
    }
}

// the arguments that read the photo; with numbers for the lens it is developed and straightened first
fn source(m: &Value, dir: &Dir, job: &Job) -> Result<Vec<String>, String> {
    let name = dir.take(m["path"].as_str().unwrap_or_default())? + "[0]";
    let Some(lens) = Lens::new(&m["lens"]) else { return Ok(vec![name]) };
    let raw = is_raw(m["path"].as_str().unwrap_or_default());
    let mut args: Vec<String> = [&name, "-auto-orient", "-colorspace", "sRGB", "-depth", "16", "-format", "%w %h", "-write", "info:-"].map(String::from).into();
    if !raw {
        args.extend(["-write", "base.miff"].map(String::from));
    }
    args.extend(["-alpha", "off", "rgb:lens.raw"].map(String::from));
    let (w, h) = size_of(&magick(&dir.0, &args, job)?, job)?;
    if !job.stopped() {
        let file = dir.0.join("lens.raw");
        let pixels = std::fs::read(&file).map_err(|e| e.to_string())?;
        if pixels.len() != w * h * 6 {
            return Err("Fotku nejde přečíst".into());
        }
        std::fs::write(&file, lens.apply(&pixels, w, h)).map_err(|e| e.to_string())?;
    }
    if raw {
        return Ok(["-size", &format!("{w}x{h}"), "-depth", "16", "rgb:lens.raw"].map(String::from).into());
    }
    // laid over the original, which keeps the colour profile and transparency
    Ok(["base.miff", "(", "-size", &format!("{w}x{h}"), "-depth", "16", "rgb:lens.raw", ")", "-compose", "SrcIn", "-composite", "-compose", "Over"].map(String::from).into())
}

// developed, turned and cropped photo in full precision and its size
fn develop(m: &Value, dir: &Dir, job: &Job) -> Result<(usize, usize), String> {
    let mut args = source(m, dir, job)?;
    if job.stopped() {
        return Ok((0, 0));
    }
    args.extend(words(&m["dev"]));
    args.extend(["-depth", "16", "-format", "%w %h\n", "-write", "info:-", "-write", "dev.miff", "-alpha", "off", "rgb:ai0.raw"].map(String::from));
    size_of(&magick(&dir.0, &args, job)?, job)
}

// the arguments that put the result of a model back on the photo, with its transparency and colour profile
fn laid(raw: &str, w: usize, h: usize) -> Vec<String> {
    ["dev.miff", "-resize", &format!("{w}x{h}!"), "(", "-size", &format!("{w}x{h}"), "-depth", "16", &format!("rgb:{raw}"), ")", "-compose", "SrcIn", "-composite", "-compose", "Over"].map(String::from).into()
}

// before and after for the Filters tab
pub fn view(m: &Value, job: &Job) -> Result<Value, String> {
    let key = m["key"].as_str().unwrap_or_default().to_string();
    let found = { let mut all = KEPT.lock().unwrap(); all.iter().position(|r| r.key == key).map(|i| all.remove(i)) };
    let kept = match found {
        Some(k) => k,
        None => {
            let kept = Ready { dir: Dir::new()?, key };
            let (w, h) = develop(m, &kept.dir, job)?;
            if job.stopped() {
                return Ok(Value::Null);
            }
            std::fs::write(kept.dir.0.join("size"), format!("{w} {h}")).map_err(|e| e.to_string())?;
            kept
        }
    };
    let result = (|| {
        let dir = &kept.dir.0;
        let size = std::fs::read_to_string(dir.join("size")).map_err(|e| e.to_string())?;
        let (w, h) = size.split_once(' ').and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?))).ok_or("size")?;
        let small = || ["-resize", "2400x2400>", "-background", "white", "-alpha", "remove", "-quality", "93"].map(String::from);
        if !dir.join("before.jpg").is_file() {
            // the lens has its own view, where the photo before it is needed
            let mut args = vec!["dev.miff".to_string()];
            if m["plain"] == true {
                args = vec![dir_name(dir) + "[0]"];
                args.extend(words(&m["dev"]));
            }
            args.extend(small());
            args.push("jpg:before.part".into());
            magick(dir, &args, job)?;
            if job.stopped() {
                return Ok(Value::Null); // an unfinished picture must not stay for the next time
            }
            std::fs::rename(dir.join("before.part"), dir.join("before.jpg")).map_err(|e| e.to_string())?;
        }
        let mut args = vec!["dev.miff".to_string()];
        if m["ai"].as_array().is_some_and(|a| !a.is_empty()) {
            let (raw, w, h) = models(m, dir, (w, h), job)?;
            args = laid(&raw, w, h);
        }
        if job.stopped() {
            return Ok(Value::Null);
        }
        let after = format!("{}.jpg", files::unique());
        args.extend(words(&m["fin"]));
        args.extend(small());
        args.push(after.clone());
        magick(dir, &args, job)?;
        Ok(if job.stopped() { Value::Null } else { json!({ "before": show(&dir.join("before.jpg")), "after": show(&dir.join(after)), "w": w, "h": h }) })
    })();
    let mut all = KEPT.lock().unwrap();
    all.push(kept);
    while all.len() > 3 {
        all.remove(0); // a developed photo takes hundreds of megabytes
    }
    result
}

const HEIC_MOST: usize = 35_651_584; // the largest picture ordinary HEVC decoders accept

fn heic(m: &Value, q: &str, dir: &Path, job: &Job) -> Result<(), String> {
    let size = std::fs::read_to_string(dir.join("size.txt")).map_err(|e| e.to_string())?;
    let (w, h): (usize, usize) = size.trim().split_once(' ').and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?))).ok_or("size")?;
    if w * h > HEIC_MOST {
        return Err("Fotka je na HEIC moc velká, vejde se do něj nejvýš 35 Mpx".into());
    }
    let mut c = Command::new(files::ffmpeg());
    c.args(words(&m["heic"]).iter().map(|a| if a == "{q}" { q } else { a })).current_dir(dir);
    let (code, log) = exec(c, |_| {}, job)?;
    if job.stopped() {
        return Ok(());
    }
    if code != 0 {
        return Err(fail(&log));
    }
    // a photo without a colour profile is not an error
    let _ = magick(dir, &["one.miff".into(), "one.icc".into()], job);
    let icc = std::fs::read(dir.join("one.icc")).ok();
    let stream = std::fs::read(dir.join("out.hevc")).map_err(|e| e.to_string())?;
    let file = heif::heic(&stream, w as u32, h as u32, icc.as_deref()).ok_or("HEIC se nepovedlo složit")?;
    std::fs::write(dir.join("out.heic"), file).map_err(|e| e.to_string())
}

// Finds the best of the levels (worst first) whose file is not larger than most. make returns the size of the file it made for a level.
// Returns the level and whether it fits; when none does, it is the worst one, made last.
fn fit(levels: usize, most: u64, mut make: impl FnMut(usize) -> Result<u64, String>) -> Result<(usize, bool), String> {
    let (mut fits, mut over): (Option<(usize, f64)>, (usize, f64)) = (None, (levels, 0.0));
    let mut step = 5.0 * 2f64.ln() / levels as f64; // how much one level adds to the logarithm of the size
    let mut next = levels - 1;
    for tries in 0.. {
        let size = make(next)? as f64;
        let near = fits.unwrap_or(over);
        if near.1 > 0.0 {
            step = (size / near.1).ln() / (next as f64 - near.0 as f64);
        }
        if size <= most as f64 {
            fits = Some((next, size));
        } else {
            over = (next, size);
        }
        let low = fits.map_or(0, |f| f.0 + 1);
        if low >= over.0 {
            break;
        }
        // sizes grow about evenly on a logarithmic scale, so a guess needs fewer tries than halving
        let back = ((over.1 / most as f64).ln() / step).ceil().max(1.0) as usize;
        next = if tries < 5 { over.0.saturating_sub(back).max(low) } else { (low + over.0) / 2 };
    }
    Ok(fits.map_or((0, false), |f| (f.0, true)))
}

pub fn convert(m: &Value, job: &Job) -> Result<Value, String> {
    let stopped = || Ok(json!({ "stopped": true }));
    let (path, out) = (m["path"].as_str().unwrap_or_default(), PathBuf::from(m["out"].as_str().unwrap_or_default()));
    let ext = out.extension().unwrap_or_default().to_string_lossy().into_owned();
    let to = out.parent().unwrap_or(Path::new(""));
    std::fs::create_dir_all(to).map_err(|_| format!("Do složky nejde ukládat: {}", to.display()))?;
    system::keep_awake(true);
    let dir = Dir::new()?;
    let d = &dir.0;
    let mut args;
    if m["ai"].as_array().is_some_and(|a| !a.is_empty()) {
        let size = develop(m, &dir, job)?;
        if job.stopped() {
            return stopped();
        }
        let (raw, w, h) = models(m, d, size, job)?;
        args = laid(&raw, w, h);
    } else {
        args = source(m, &dir, job)?;
        args.extend(words(&m["dev"]));
    }
    if job.stopped() {
        return stopped();
    }
    args.extend(words(&m["fin"]));
    let done = format!("out.{ext}");
    // with a limit of the size only the last step is repeated
    let levels = words(&m["levels"]);
    if ext == "heic" {
        args.extend(["-format", "%w %h", "-write", "info:size.txt", "-write", "one.ppm", "-crop", "1x1+0+0", "+repage", "one.miff"].map(String::from));
    } else if !levels.is_empty() {
        args.push("one.miff".into());
    } else {
        args.push(if ext == "dng" { format!("tif:{done}") } else { done.clone() });
    }
    magick(d, &args, job)?;
    let meta = words(&m["meta"]);
    // says whether everything got written
    let camera = || {
        if job.stopped() || meta.is_empty() {
            return true;
        }
        let source = dir_name(d);
        let args: Vec<String> = meta.iter().map(|a| if a == "{in}" { source.clone() } else { a.clone() }).chain([done.clone()]).collect();
        // the photo itself is fine even when its camera data cannot be written
        let done = exiftool(d, &args, job);
        if let Err(e) = &done {
            files::log(&format!("Údaje z foťáku se nepřenesly: {} {e}", Path::new(path).file_name().unwrap_or_default().to_string_lossy()));
        }
        done.is_ok()
    };
    let (mut over, mut level, mut whole) = (false, String::new(), true);
    if levels.is_empty() {
        if !job.stopped() && ext == "heic" {
            heic(m, "", d, job)?;
        }
        whole = camera();
    } else {
        let most = m["most"].as_u64().unwrap_or(u64::MAX);
        let weigh = || std::fs::metadata(d.join(&done)).map(|m| m.len()).map_err(|e| e.to_string());
        let found = fit(levels.len(), most, |i| {
            if job.stopped() {
                return Ok(0); // ends the search
            }
            if ext == "heic" {
                heic(m, &levels[i], d, job)?;
            } else {
                let save = words(&m["save"]).iter().map(|a| a.replace("{q}", &levels[i])).collect();
                magick(d, &[vec!["one.miff".into()], save, vec![done.clone()]].concat(), job)?;
            }
            if job.stopped() {
                return Ok(0);
            }
            let bare = weigh()?;
            if bare > most && i > 0 {
                return Ok(bare);
            }
            let all = camera(); // belongs to the size as well
            let size = weigh()?;
            if size <= most || i == 0 {
                whole = all;
                std::fs::rename(d.join(&done), d.join("best")).map_err(|e| e.to_string())?;
            }
            Ok(size)
        })?;
        if job.stopped() {
            return stopped();
        }
        (over, level) = (!found.1, levels[found.0].clone());
        std::fs::rename(d.join("best"), d.join(&done)).map_err(|e| e.to_string())?;
        files::log(&format!("{}: úroveň {}, {} B z {most}", out.file_name().unwrap_or_default().to_string_lossy(), level, weigh()?));
    }
    // a DNG is a TIFF with a few more numbers, without them it would not open as one
    let dng = words(&m["dng"]);
    if !job.stopped() && !dng.is_empty() {
        exiftool(d, &[dng, vec![done.clone()]].concat(), job)?;
    }
    if job.stopped() {
        return stopped();
    }
    let (made, name) = (d.join(&done), out.file_stem().unwrap_or_default().to_string_lossy().into_owned());
    // the same time as the original, so folders keep their order
    if let (Ok(time), Ok(f)) = (std::fs::metadata(path).and_then(|m| m.modified()), std::fs::OpenOptions::new().write(true).open(&made)) {
        let _ = f.set_modified(time);
    }
    // copied under a temporary name next to the target, never over an existing file
    let partial = to.join(format!("{name}.{}.cast.{ext}", &files::unique()[..6]));
    let kept = std::fs::copy(&made, &partial).map_err(|e| if e.raw_os_error() == Some(112) { "Na disku není dost místa".to_string() } else { format!("Do složky nejde ukládat: {}", to.display()) });
    if let Err(e) = kept {
        files::remove(&partial);
        return Err(e);
    }
    let mut last = out.clone();
    for i in 2.. {
        match system::rename(&partial, &last) {
            Ok(()) => break,
            Err(_) if last.exists() => last = to.join(format!("{name} ({i}).{ext}")),
            Err(e) => {
                files::remove(&partial);
                return Err(e.to_string());
            }
        }
    }
    let size = std::fs::metadata(&last).map_or(0, |m| m.len());
    Ok(json!({ "out": last.to_string_lossy(), "size": size, "over": over, "level": level, "whole": whole }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn any_text_is_one_argument() {
        assert_eq!(line("-Artist#=-Ř \\n\r\n#1"), "#[CSTR]-Artist#=-Ř \\\\n\\r\\n#1\n");
    }

    #[test]
    fn finds_the_best_that_fits() {
        for levels in [1, 2, 34, 56] {
            for most in [1, 90, 100, 1000, 5000, 1 << 40] {
                // steeper at the top, as real sizes are
                let size = |i: usize| (100.0 * 1.07f64.powi(i as i32) * if i > 45 { 1.6 } else { 1.0 }) as u64;
                let mut tries = 0;
                let (best, fits) = fit(levels, most, |i| { tries += 1; Ok(size(i)) }).unwrap();
                assert_eq!(fits, size(0) <= most);
                assert!(!fits || size(best) <= most);
                assert!(best + 1 == levels || size(best + 1) > most);
                assert!(tries <= 10, "{levels} {most} {tries}");
            }
        }
    }

    #[test]
    fn returns_some_of_the_grain() {
        let dir = std::env::temp_dir().join(format!("hbm-mix-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("a"), 1000u16.to_le_bytes()).unwrap();
        std::fs::write(dir.join("b"), 3000u16.to_le_bytes()).unwrap();
        mix(&dir, "a", "b", 0.5).unwrap();
        let got = std::fs::read(dir.join("mix.raw")).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(got, 2000u16.to_le_bytes());
    }
}
