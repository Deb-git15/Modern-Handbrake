// Everything that talks to Windows directly. Its counterpart is linux.rs.
use crate::{send, Ev};
use std::{cmp::Ordering, path::Path, ptr::{null, null_mut}};
use windows_sys::Win32::{
    Foundation::*,
    Globalization::*,
    Graphics::Dwm::DwmSetWindowAttribute,
    Security::{Authorization::*, *},
    Storage::FileSystem::*,
    System::{Power::*, SystemInformation::{GetLocalTime, GetLogicalProcessorInformation, RelationProcessorCore, SYSTEM_LOGICAL_PROCESSOR_INFORMATION}, Threading::*},
    UI::{Shell::*, WindowsAndMessaging::*},
};

pub const IMAGES: &str = "https://img.hbm"; // the address of files::temp() for the page
pub const HIDDEN: [&str; 2] = ["Otevřeš ho ikonou vedle hodin, pravým tlačítkem ho ukončíš.", "Open it from the icon next to the clock, right-click to quit."];

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

// ---------- one instance per installation folder ----------
pub fn first_instance(on_second: fn()) -> bool {
    // FNV-1a: the name has to be the same in every process
    let key = crate::files::base().to_string_lossy().to_lowercase().bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3));
    unsafe {
        let event = CreateEventW(null(), 0, 0, wide(&format!("HandBrakeModern-{key:016x}")).as_ptr());
        if GetLastError() == ERROR_ALREADY_EXISTS {
            AllowSetForegroundWindow(u32::MAX);
            SetEvent(event);
            return false;
        }
        let event = event as isize;
        std::thread::spawn(move || {
            while WaitForSingleObject(event as _, INFINITE) == WAIT_OBJECT_0 {
                on_second();
            }
        });
    }
    true
}

pub fn message(hwnd: isize, text: &str, yes_no: bool) -> bool {
    let style = if yes_no { MB_YESNO | MB_ICONQUESTION } else { MB_OK | MB_ICONERROR };
    unsafe { MessageBoxW(hwnd as _, wide(text).as_ptr(), wide("HandBrake Modern").as_ptr(), style) == IDYES }
}

// ---------- window ----------
pub fn dark(hwnd: isize, on: bool) {
    let v: i32 = on as i32;
    unsafe { DwmSetWindowAttribute(hwnd as _, 20, &v as *const i32 as _, 4) };
}

pub fn restore(hwnd: isize) {
    unsafe {
        if IsIconic(hwnd as _) != 0 {
            ShowWindow(hwnd as _, SW_RESTORE); // also restores a maximised window
        }
        SetForegroundWindow(hwnd as _);
    }
}

// one of the app's windows (also a dialog) is in front
pub fn is_active() -> bool {
    unsafe {
        let mut pid = 0;
        GetWindowThreadProcessId(GetForegroundWindow(), &mut pid);
        pid == GetCurrentProcessId()
    }
}

// ---------- file dialogs ----------
fn dialog(hwnd: isize) -> rfd::FileDialog {
    rfd::FileDialog::new().set_parent(&Parent(hwnd))
}

fn text(p: std::path::PathBuf) -> String {
    p.to_string_lossy().into_owned()
}

pub fn pick_files(hwnd: isize, videos_name: &str, extensions: &[&str], all_name: &str) -> Option<Vec<String>> {
    let picked = dialog(hwnd).add_filter(videos_name, extensions).add_filter(all_name, &["*"]).pick_files()?;
    Some(picked.into_iter().map(text).collect())
}

pub fn pick_folder(hwnd: isize, title: &str, start: &str) -> Option<String> {
    let mut d = dialog(hwnd).set_title(title);
    if !start.is_empty() && Path::new(start).is_dir() {
        d = d.set_directory(start);
    }
    d.pick_folder().map(text)
}

// lets the dialogs know their owner window
struct Parent(pub isize);
impl raw_window_handle::HasWindowHandle for Parent {
    fn window_handle(&self) -> Result<raw_window_handle::WindowHandle<'_>, raw_window_handle::HandleError> {
        let h = raw_window_handle::Win32WindowHandle::new(std::num::NonZeroIsize::new(self.0).ok_or(raw_window_handle::HandleError::Unavailable)?);
        Ok(unsafe { raw_window_handle::WindowHandle::borrow_raw(h.into()) })
    }
}
impl raw_window_handle::HasDisplayHandle for Parent {
    fn display_handle(&self) -> Result<raw_window_handle::DisplayHandle<'_>, raw_window_handle::HandleError> {
        Ok(raw_window_handle::DisplayHandle::windows())
    }
}

// ---------- tray icon ----------
const TRAY: u32 = WM_APP + 1;
pub const CLICK: u32 = WM_LBUTTONUP;
pub const RIGHT_CLICK: u32 = WM_RBUTTONUP;
pub const BALLOON_CLICK: u32 = 0x405; // NIN_BALLOONUSERCLICK
pub const BALLOON_END: u32 = 0x404; // NIN_BALLOONTIMEOUT

static SHOWN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

unsafe extern "system" fn watcher(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM, _: usize, taskbar: usize) -> LRESULT {
    match msg {
        TRAY => send(Ev::Tray(l as u32)),
        WM_ACTIVATE if (w & 0xffff) != 0 => send(Ev::Activated),
        WM_ENDSESSION if w != 0 => crate::session_end(),
        // Explorer restarted and forgot the icon
        _ if msg as usize == taskbar && SHOWN.load(std::sync::atomic::Ordering::SeqCst) => {
            SHOWN.store(false, std::sync::atomic::Ordering::SeqCst);
            tray_add(hwnd as isize);
        }
        _ => {}
    }
    DefSubclassProc(hwnd, msg, w, l)
}

// The event loop gets its events through a hidden window of tao. Task Manager, taskkill or an installer
// may tell it to close like any other window of the process; without it the app stays open and ignores everything.
unsafe extern "system" fn keep_open(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM, _: usize, _: usize) -> LRESULT {
    if msg == WM_CLOSE {
        return 0;
    }
    DefSubclassProc(hwnd, msg, w, l)
}

unsafe extern "system" fn guard_events(hwnd: HWND, _: LPARAM) -> i32 {
    let mut class = [0u16; 64];
    let n = GetClassNameW(hwnd, class.as_mut_ptr(), class.len() as i32);
    if String::from_utf16_lossy(&class[..n as usize]) == "Tao Thread Event Target" {
        SetWindowSubclass(hwnd, Some(keep_open), 2, 0);
    }
    1
}

pub fn watch(hwnd: isize) {
    unsafe {
        let taskbar = RegisterWindowMessageW(wide("TaskbarCreated").as_ptr());
        SetWindowSubclass(hwnd as _, Some(watcher), 1, taskbar as usize);
        EnumThreadWindows(GetCurrentThreadId(), Some(guard_events), 0);
    }
}

fn icon_data(hwnd: isize) -> NOTIFYICONDATAW {
    let mut d: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
    d.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
    d.hWnd = hwnd as _;
    d.uID = 1;
    d
}

fn fill(to: &mut [u16], text: &str) {
    let mut n = 0;
    for c in text.encode_utf16().take(to.len() - 1) {
        to[n] = c;
        n += 1;
    }
    to[n] = 0;
}

pub fn tray_add(hwnd: isize) {
    if SHOWN.swap(true, std::sync::atomic::Ordering::SeqCst) {
        return;
    }
    let mut d = icon_data(hwnd);
    d.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    d.uCallbackMessage = TRAY;
    unsafe { d.hIcon = SendMessageW(hwnd as _, WM_GETICON, ICON_SMALL as usize, 0) as _ };
    if d.hIcon.is_null() {
        unsafe { d.hIcon = LoadIconW(windows_sys::Win32::System::LibraryLoader::GetModuleHandleW(null()), 1 as *const u16) };
    }
    fill(&mut d.szTip, "HandBrake Modern");
    unsafe { Shell_NotifyIconW(NIM_ADD, &d) };
}

pub fn tray_remove(hwnd: isize) {
    if SHOWN.swap(false, std::sync::atomic::Ordering::SeqCst) {
        unsafe { Shell_NotifyIconW(NIM_DELETE, &icon_data(hwnd)) };
    }
}

pub fn balloon(hwnd: isize, title: &str, text: &str) {
    let mut d = icon_data(hwnd);
    d.uFlags = NIF_INFO;
    fill(&mut d.szInfoTitle, title);
    fill(&mut d.szInfo, text);
    unsafe { Shell_NotifyIconW(NIM_MODIFY, &d) };
}

pub fn tray_menu(hwnd: isize, items: [&str; 2]) {
    unsafe {
        let menu = CreatePopupMenu();
        for (i, text) in items.iter().enumerate() {
            AppendMenuW(menu, MF_STRING, i + 1, wide(text).as_ptr());
        }
        let mut at = POINT { x: 0, y: 0 };
        GetCursorPos(&mut at);
        SetForegroundWindow(hwnd as _); // otherwise the menu does not close by itself
        let picked = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON, at.x, at.y, 0, hwnd as _, null());
        DestroyMenu(menu);
        if picked != 0 {
            send(Ev::Menu(picked as u32));
        }
    }
}

// ---------- processes, power, time ----------
pub fn prepare_engine(command: &mut std::process::Command) {
    use std::os::windows::process::CommandExt;
    command.creation_flags(CREATE_NO_WINDOW | BELOW_NORMAL_PRIORITY_CLASS); // so the computer stays usable while encoding
}

pub fn suspend(child: &std::process::Child, on: bool) {
    use std::os::windows::io::AsRawHandle;
    let process = child.as_raw_handle() as HANDLE;
    #[link(name = "ntdll")]
    extern "system" {
        fn NtSuspendProcess(process: HANDLE) -> i32;
        fn NtResumeProcess(process: HANDLE) -> i32;
    }
    unsafe { if on { NtSuspendProcess(process) } else { NtResumeProcess(process) } };
}

// the processors of each core, on computers with more than 64 only those of one group
pub fn cores() -> Vec<Vec<usize>> {
    let one = size_of::<SYSTEM_LOGICAL_PROCESSOR_INFORMATION>();
    let mut bytes = 0;
    unsafe { GetLogicalProcessorInformation(null_mut(), &mut bytes) };
    let mut all: Vec<SYSTEM_LOGICAL_PROCESSOR_INFORMATION> = vec![unsafe { std::mem::zeroed() }; bytes as usize / one];
    if all.is_empty() || unsafe { GetLogicalProcessorInformation(all.as_mut_ptr(), &mut bytes) } == 0 {
        return (0..std::thread::available_parallelism().map_or(1, |n| n.get())).map(|n| vec![n]).collect();
    }
    let mut cores: Vec<Vec<usize>> = all.iter().filter(|i| i.Relationship == RelationProcessorCore)
        .map(|i| (0..usize::BITS as usize).filter(|n| i.ProcessorMask >> n & 1 == 1).collect()).collect();
    cores.sort();
    cores
}

// lets the engine run only on these processors, also when it is already running
pub fn limit(child: &std::process::Child, cpus: &[usize]) {
    use std::os::windows::io::AsRawHandle;
    let mask = cpus.iter().filter(|n| **n < usize::BITS as usize).fold(0usize, |m, n| m | 1 << n);
    unsafe { SetProcessAffinityMask(child.as_raw_handle() as HANDLE, mask) };
}

pub fn keep_awake(on: bool) {
    // the flag holds only while its thread lives, so one thread sets it all
    static TO: std::sync::OnceLock<std::sync::Mutex<std::sync::mpsc::Sender<bool>>> = std::sync::OnceLock::new();
    let to = TO.get_or_init(|| {
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            for on in rx {
                unsafe { SetThreadExecutionState(if on { ES_CONTINUOUS | ES_SYSTEM_REQUIRED } else { ES_CONTINUOUS }) };
            }
        });
        std::sync::Mutex::new(tx)
    });
    let _ = to.lock().unwrap().send(on);
}

pub fn is_running(pid: u32) -> bool {
    unsafe {
        let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if p.is_null() {
            return GetLastError() == ERROR_ACCESS_DENIED;
        }
        let mut code = 0;
        let ok = GetExitCodeProcess(p, &mut code);
        CloseHandle(p);
        ok != 0 && code == STILL_ACTIVE as u32
    }
}

// ("2026-01-31 12:34:56", "123456")
pub fn now() -> (String, String) {
    let t = unsafe {
        let mut t = std::mem::zeroed();
        GetLocalTime(&mut t);
        t
    };
    (
        format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}", t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond),
        format!("{:02}{:02}{:02}", t.wHour, t.wMinute, t.wSecond),
    )
}

// ---------- computer ----------
pub fn os() -> String {
    let k = winreg::RegKey::predef(winreg::enums::HKEY_LOCAL_MACHINE).open_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion");
    let build: String = k.and_then(|k| k.get_value("CurrentBuild")).unwrap_or_default();
    format!("Windows, sestavení {build}")
}

// processor and graphics cards
pub fn hardware() -> (Option<String>, Vec<String>) {
    let root = winreg::RegKey::predef(winreg::enums::HKEY_LOCAL_MACHINE);
    let cpu = root.open_subkey(r"HARDWARE\DESCRIPTION\System\CentralProcessor\0").and_then(|k| k.get_value::<String, _>("ProcessorNameString")).ok().map(|s| s.trim().to_string());
    let mut gpus = Vec::new();
    if let Ok(video) = root.open_subkey(r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}") {
        for k in video.enum_keys().flatten().filter(|n| n.chars().all(|c| c.is_ascii_digit())) {
            if let Ok(name) = video.open_subkey(k).and_then(|g| g.get_value::<String, _>("DriverDesc")) {
                gpus.push(name);
            }
        }
    }
    (cpu, gpus)
}

// drives with a disc in them
pub fn discs() -> Vec<String> {
    let mask = unsafe { GetLogicalDrives() };
    (0..26).filter(|i| mask & (1 << i) != 0)
        .map(|i| format!("{}:\\", (b'A' + i) as char))
        .filter(|d| unsafe { GetDriveTypeW(wide(d).as_ptr()) } == 5 /* CD-ROM */ && std::fs::read_dir(d).is_ok())
        .collect()
}

// the order the user knows from their language
pub fn compare(a: &str, b: &str) -> Ordering {
    let (a, b) = (wide(a), wide(b));
    let r = unsafe { CompareStringEx(null(), LINGUISTIC_IGNORECASE, a.as_ptr(), -1, b.as_ptr(), -1, null(), null(), 0) };
    r.cmp(&2)
}

// ---------- files ----------
// also the recycle bin of a drive, which holds deleted videos
pub fn hidden(e: &std::fs::DirEntry) -> bool {
    use std::os::windows::fs::MetadataExt;
    e.file_name().to_string_lossy().starts_with('.') || e.metadata().is_ok_and(|m| m.file_attributes() & FILE_ATTRIBUTE_HIDDEN != 0)
}

pub fn rename(from: &Path, to: &Path) -> std::io::Result<()> {
    // unlike std::fs::rename this never replaces an existing file
    let (from, to) = (wide(&from.to_string_lossy()), wide(&to.to_string_lossy()));
    if unsafe { MoveFileExW(from.as_ptr(), to.as_ptr(), 0) } == 0 { Err(std::io::Error::last_os_error()) } else { Ok(()) }
}

fn user_sid() -> Option<String> {
    unsafe {
        let mut token = null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return None;
        }
        let mut buf = [0u64; 32];
        let mut len = 0;
        let ok = GetTokenInformation(token, TokenUser, buf.as_mut_ptr() as _, std::mem::size_of_val(&buf) as u32, &mut len);
        CloseHandle(token);
        let mut text = null_mut();
        if ok == 0 || ConvertSidToStringSidW((*(buf.as_ptr() as *const TOKEN_USER)).User.Sid, &mut text) == 0 {
            return None;
        }
        let n = (0..).take_while(|&i| *text.add(i) != 0).count();
        let sid = String::from_utf16_lossy(std::slice::from_raw_parts(text, n));
        LocalFree(text as _);
        Some(sid)
    }
}

// Forbids (or allows again) deleting what gets created inside the folder.
pub fn deny_delete(dir: &Path, on: bool) {
    let Some(sid) = user_sid() else { return };
    let deny = if on { format!("(D;OICIIO;0x10040;;;{sid})") /* DELETE and FILE_DELETE_CHILD */ } else { String::new() };
    let rules = format!("D:{deny}(A;OICI;FA;;;{sid})(A;OICI;FA;;;SY)(A;OICI;FA;;;BA)");
    unsafe {
        let (mut descriptor, mut acl, mut present, mut by_default) = (null_mut(), null_mut(), 0, 0);
        if ConvertStringSecurityDescriptorToSecurityDescriptorW(wide(&rules).as_ptr(), 1, &mut descriptor, null_mut()) == 0 {
            return;
        }
        if GetSecurityDescriptorDacl(descriptor, &mut present, &mut acl, &mut by_default) != 0 {
            // this call also passes the rules on to everything already inside
            SetNamedSecurityInfoW(wide(&dir.to_string_lossy()).as_ptr(), SE_FILE_OBJECT, DACL_SECURITY_INFORMATION, null_mut(), null_mut(), acl, null());
        }
        LocalFree(descriptor as _);
    }
}

// ---------- open in other programs ----------
// false when there is no program for it
pub fn open(what: &str) -> bool {
    unsafe { ShellExecuteW(null_mut(), wide("open").as_ptr(), wide(what).as_ptr(), null(), null(), SW_SHOWNORMAL) as usize > 32 }
}

pub fn show(path: &str) {
    use std::os::windows::process::CommandExt;
    if Path::new(path).is_file() {
        let _ = std::process::Command::new("explorer.exe").raw_arg(format!("/select,\"{path}\"")).spawn();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn denies_and_allows_deleting() {
        let dir = std::env::temp_dir().join(format!("hbm-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        deny_delete(&dir, true);
        std::fs::create_dir(dir.join("sub")).unwrap();
        std::fs::write(dir.join("sub").join("a.jpg"), "x").unwrap();
        assert!(std::fs::remove_file(dir.join("sub").join("a.jpg")).is_err());
        deny_delete(&dir, false);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn rename_never_replaces() {
        let dir = std::env::temp_dir().join(format!("hbm-ren-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("a"), "1").unwrap();
        std::fs::write(dir.join("b"), "2").unwrap();
        assert!(rename(&dir.join("a"), &dir.join("b")).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
