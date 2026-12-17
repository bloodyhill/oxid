//! A diary to look into a fault afterwards: `%LOCALAPPDATA%\Oxid\diary.txt` (the user's own folder: the bar writes
//! it with an administrator's rights and with normal ones, and a file one of them makes under ProgramData is closed
//! to the other). Windows keeps no record of a
//! Rust program that stops itself, nor of what takes the screen from a full-screen game, so the bar writes down:
//! when it started and when it ended as it should; what stopped it when it stopped by itself (a panic's text and
//! place, an exception's code and address); and, while a full-screen app is in front and for a moment after, every
//! window that came on screen or to the front, with its program. A start with no end before it means the bar was
//! ended from outside. Nothing else is written, nothing leaves the computer, and the file is kept short.
use super::*;

const CAP: usize = 96 * 1024;
/// How long after a full-screen app left the front its diary goes on: what took the screen comes just before or after.
const AFTER_MS: u64 = 3000;

thread_local! { static FS_END: Cell<u64> = const { Cell::new(0) }; }

fn file() -> Option<std::path::PathBuf> {
    if cfg!(test) && std::env::var_os("OXID_DIARY_STOP").is_none() {
        return None; // the tests leave the real diary alone
    }
    std::env::var_os("LOCALAPPDATA").map(|p| std::path::PathBuf::from(p).join("Oxid").join("diary.txt"))
}

/// The newer part of a diary that grew past `cap` bytes: half of `cap`, from the start of a line.
fn newer(text: &str, cap: usize) -> &str {
    if text.len() <= cap {
        return text;
    }
    let mut from = text.len() - cap / 2;
    while !text.is_char_boundary(from) {
        from += 1;
    }
    text[from..].find('\n').map_or("", |i| &text[from + i + 1..])
}

/// A line of the diary: `2026-12-17 12:33:29.032  what`.
fn line(t: (u16, u16, u16, u16, u16, u16, u16), what: &str) -> String {
    let what: String = what.chars().map(|c| if c.is_control() { ' ' } else { c }).take(400).collect();
    format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}.{:03}  {what}\r\n", t.0, t.1, t.2, t.3, t.4, t.5, t.6)
}

/// A window in the diary's words.
fn told(class: &str, exe: &str, ours: bool, topmost: bool, quiet: bool, w: i32, h: i32) -> String {
    let exe = exe.rsplit(['\\', '/']).next().unwrap_or(exe);
    let whose = if ours { "the bar's own" } else if exe.is_empty() { "unknown program" } else { exe };
    format!("\"{class}\" of {whose}, {w}x{h}{}{}", if topmost { ", always on top" } else { "" }, if quiet { ", takes no focus" } else { "" })
}

/// Writes a line with the time now. Safe anywhere: it only appends to the file.
pub(crate) fn note(what: &str) {
    use std::io::Write;
    let Some(f) = file() else { return };
    let mut t: SYSTEMTIME = unsafe { zeroed() };
    unsafe { GetLocalTime(&mut t) };
    if let Ok(mut o) = std::fs::OpenOptions::new().create(true).append(true).open(f) {
        let _ = o.write_all(line((t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond, t.wMilliseconds), what).as_bytes());
    }
}

#[repr(C)]
struct Record {
    code: u32,
    flags: u32,
    next: *mut Record,
    address: *mut std::ffi::c_void,
}

#[repr(C)]
struct Pointers {
    record: *mut Record,
    context: *mut std::ffi::c_void,
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn SetUnhandledExceptionFilter(f: Option<unsafe extern "system" fn(*const Pointers) -> i32>) -> *mut std::ffi::c_void;
}

/// An exception nothing handled: its code and where, as a module and an offset into it. Windows then goes on as it
/// would have (0 = EXCEPTION_CONTINUE_SEARCH).
unsafe extern "system" fn fault(p: *const Pointers) -> i32 {
    use windows_sys::Win32::System::LibraryLoader::{GetModuleFileNameW, GetModuleHandleExW};
    if let Some(r) = p.as_ref().and_then(|p| p.record.as_ref()) {
        let at = r.address as usize;
        let mut m = null_mut();
        GetModuleHandleExW(0x4 | 0x2, at as *const u16, &mut m); // FROM_ADDRESS | UNCHANGED_REFCOUNT
        let mut name = [0u16; 260];
        let n = if m.is_null() { 0 } else { GetModuleFileNameW(m, name.as_mut_ptr(), 260) as usize };
        let name = String::from_utf16_lossy(&name[..n.min(260)]);
        let name = name.rsplit('\\').next().unwrap_or("").to_string();
        note(&format!("stopped by exception {:#010X} at {}+{:#X}", r.code, if name.is_empty() { "?" } else { &name }, at.wrapping_sub(m as usize)));
    }
    0
}

/// The bar starts: the diary is cut to size, the start is written down, and from here on what stops the bar is too.
pub(crate) fn install() {
    if let Some(f) = file() {
        if let Some(dir) = f.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(text) = std::fs::read_to_string(&f) {
            if text.len() > CAP {
                let _ = std::fs::write(&f, newer(&text, CAP));
            }
        }
    }
    note(&format!("the bar started (Oxid {})", option_env!("OXID_VERSION").unwrap_or("dev")));
    std::panic::set_hook(Box::new(|info| {
        let what = info.payload().downcast_ref::<&str>().map(|s| s.to_string()).or_else(|| info.payload().downcast_ref::<String>().cloned()).unwrap_or_default();
        let at = info.location().map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column())).unwrap_or_default();
        note(&format!("stopped by a panic in thread \"{}\": {what} at {at}", thread::current().name().unwrap_or("?")));
    }));
    unsafe { SetUnhandledExceptionFilter(Some(fault)) };
}

/// Watches what comes on screen (every program, the bar included). Called once, with the bar's other hooks.
pub(crate) unsafe fn watch() {
    for ev in [0x0003, 0x8002] {
        windows_sys::Win32::UI::Accessibility::SetWinEventHook(ev, ev, null_mut(), Some(seen), 0, 0, 0); // FOREGROUND, OBJECT_SHOW
    }
}

unsafe fn tell(w: HWND) -> String {
    let mut class = [0u16; 96];
    let n = GetClassNameW(w, class.as_mut_ptr(), 96).max(0) as usize;
    let mut pid = 0;
    GetWindowThreadProcessId(w, &mut pid);
    let ex = GetWindowLongPtrW(w, GWL_EXSTYLE) as u32;
    let mut r: RECT = zeroed();
    GetWindowRect(w, &mut r);
    let ours = pid == windows_sys::Win32::System::Threading::GetCurrentProcessId();
    told(&String::from_utf16_lossy(&class[..n]), &if ours { String::new() } else { exe_of(w) }, ours, ex & WS_EX_TOPMOST != 0, ex & WS_EX_NOACTIVATE != 0, r.right - r.left, r.bottom - r.top)
}

/// A full-screen app came to the front (`fs`) or left it: the diary says which, and is open while one is there.
pub(crate) unsafe fn fullscreen(fs: bool) {
    if fs {
        note(&format!("a full-screen app is in front: {}", tell(GetForegroundWindow())));
    } else {
        FS_END.set(now_ms());
        note(&format!("no full-screen app in front any more; in front now: {}", tell(GetForegroundWindow())));
    }
}

unsafe fn open() -> bool {
    FULLSCREEN.load(Relaxed) || (FS_END.get() != 0 && now_ms().saturating_sub(FS_END.get()) < AFTER_MS)
}

unsafe extern "system" fn seen(_: windows_sys::Win32::UI::Accessibility::HWINEVENTHOOK, ev: u32, w: HWND, id: i32, child: i32, _: u32, _: u32) {
    if id != 0 || child != 0 || w.is_null() || !open() {
        return;
    }
    if ev == 0x8002 && (GetAncestor(w, GA_ROOT) != w || IsWindowVisible(w) == 0) {
        return; // only whole windows that are on screen
    }
    note(&format!("{}: {}", if ev == 0x0003 { "came to the front" } else { "came on screen" }, tell(w)));
}

/// The screen's size changed (a game going into or out of exclusive full screen does that).
pub(crate) unsafe fn display() {
    note(&format!("the display changed: {}x{}", GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_has_the_time_and_stays_one_line() {
        assert_eq!(line((2026, 12, 17, 12, 33, 29, 32), "came on screen"), "2026-12-17 12:33:29.032  came on screen\r\n");
        assert_eq!(line((2026, 1, 2, 3, 4, 5, 6), "a\r\nb\tc"), "2026-01-02 03:04:05.006  a  b c\r\n", "what a panic says may span lines");
        assert!(line((2026, 1, 2, 3, 4, 5, 6), &"x".repeat(5000)).len() < 440, "and may be long");
    }

    #[test]
    fn a_long_diary_keeps_its_newer_half_from_a_whole_line() {
        let text: String = (0..100).map(|i| format!("line {i:02}\r\n")).collect(); // 9 bytes a line
        assert_eq!(newer(&text, 2000), text, "short enough: all of it");
        let kept = newer(&text, 180);
        assert!(kept.starts_with("line 9") && kept.ends_with("line 99\r\n"), "{kept}");
        assert!(kept.len() <= 90 && kept.len() > 72, "{}", kept.len());
        assert_eq!(newer("no line break in all of this text", 10), "");
        assert!(newer(&"é".repeat(100), 51).is_empty(), "not cut inside a letter");
    }

    /// Not a test of its own: `what_stops_the_bar_is_written_down` runs it in a process of its own, to stop there.
    #[test]
    #[ignore]
    fn stops_on_purpose() {
        let how = std::env::var("OXID_DIARY_STOP").unwrap_or_default();
        if how.is_empty() {
            return;
        }
        install();
        if how == "panic" {
            panic!("on purpose,\nin two lines");
        }
        unsafe {
            windows_sys::Win32::System::Diagnostics::Debug::SetErrorMode(0x8003); // no "stopped working" box
            std::ptr::read_volatile(std::hint::black_box(8usize) as *const u8);
        }
    }

    #[test]
    fn what_stops_the_bar_is_written_down() {
        for (how, want) in [("panic", "stopped by a panic in thread \"diary::tests::stops_on_purpose\": on purpose, in two lines at plugins\\topbar\\src\\diary.rs:"), ("fault", "stopped by exception 0xC0000005 at ")] {
            let dir = std::env::temp_dir().join(format!("oxid-diary-test-{}-{how}", std::process::id()));
            std::fs::create_dir_all(&dir).unwrap();
            let ended = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--ignored", "--exact", "diary::tests::stops_on_purpose", "--test-threads=1"])
                .env("OXID_DIARY_STOP", how)
                .env("LOCALAPPDATA", &dir)
                .output()
                .unwrap();
            assert!(!ended.status.success(), "{how}: it was to stop");
            let text = std::fs::read_to_string(dir.join("Oxid").join("diary.txt")).unwrap_or_default();
            let _ = std::fs::remove_dir_all(&dir);
            let lines: Vec<&str> = text.lines().collect();
            assert_eq!(lines.len(), 2, "{how}: {text}");
            assert!(lines[0].ends_with("  the bar started (Oxid dev)"), "{how}: {text}");
            assert!(lines[1].contains(want), "{how}: {text}");
        }
    }

    #[test]
    fn a_window_is_told_by_class_program_and_manner() {
        assert_eq!(told("UnityWndClass", r"C:\Games\Some Game\game.exe", false, false, false, 3840, 2400), "\"UnityWndClass\" of game.exe, 3840x2400");
        assert_eq!(told("oxid-notch", "", true, true, true, 300, 40), "\"oxid-notch\" of the bar's own, 300x40, always on top, takes no focus");
        assert_eq!(told("Ghost", "", false, true, false, 1, 1), "\"Ghost\" of unknown program, 1x1, always on top");
    }
}
