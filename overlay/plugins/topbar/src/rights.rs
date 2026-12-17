//! The bar's rights. WinRust's logon task starts the bar with administrator rights, so that it can minimize, close
//! and click what runs as administrator. Whatever else starts it gives it normal rights: WinRust's shell bringing
//! back a bar that stopped, a double click on the program. Windows then refuses the bar every window of a program
//! that runs as administrator, and "show desktop" leaves that window standing. So a bar that finds itself started
//! with normal rights, where its task would give it more, lets the task start it instead.
use super::*;

/// How long a bar that gave way does not give way again: a task that cannot start the bar must not keep it away.
const AGAIN_S: u64 = 120;

/// What stands between `<tag>` and `</tag>` in `xml`.
fn between<'a>(xml: &'a str, tag: &str) -> Option<&'a str> {
    let from = xml.find(&format!("<{tag}>"))? + tag.len() + 2;
    Some(&xml[from..from + xml[from..].find(&format!("</{tag}>"))?])
}

/// Whether a task's description (`schtasks /Query /XML`) says it starts `exe` with the highest rights.
fn task_gives_rights(xml: &str, exe: &str) -> bool {
    let is = |tag: &str, want: &str| between(xml, tag).is_some_and(|v| v.trim().trim_matches('"').eq_ignore_ascii_case(want));
    is("RunLevel", "HighestAvailable") && is("Command", exe) && !xml.contains("<Enabled>false</Enabled>")
}

/// Whether a bar that starts gives way to its task: it has normal rights and could have more (`limited`: the
/// account is an administrator's, held back by Windows), the task is there for this very program, and the bar did
/// not give way a moment ago (`tried_s`: seconds since).
fn gives_way(elevated: bool, limited: bool, task: &str, exe: &str, tried_s: Option<u64>) -> bool {
    !elevated && limited && tried_s.is_none_or(|s| s >= AGAIN_S) && task_gives_rights(task, exe)
}

/// Whether this program's rights are an administrator's held back (TokenElevationTypeLimited).
unsafe fn limited() -> bool {
    use windows_sys::Win32::{Security::{GetTokenInformation, TOKEN_QUERY, TokenElevationType}, System::Threading::{GetCurrentProcess, OpenProcessToken}};
    let (mut t, mut kind, mut n) = (null_mut(), 0i32, 0u32);
    if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut t) == 0 {
        return false;
    }
    let ok = GetTokenInformation(t, TokenElevationType, &mut kind as *mut _ as _, 4, &mut n);
    CloseHandle(t);
    ok != 0 && kind == 3
}

fn schtasks() -> Command {
    let root = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
    let mut c = Command::new(PathBuf::from(root).join("System32").join("schtasks.exe"));
    c.creation_flags(NO_WINDOW);
    c
}

/// Called when the bar starts, holding `single` (the handle that keeps a second bar from starting). True: the task
/// starts the bar with administrator rights and this one ends, having let go of `single`.
pub(crate) unsafe fn hand_over(single: HANDLE) -> bool {
    let elevated = winrust_common::proc::elevated();
    diary::note(if elevated { "it has administrator rights" } else { "it has normal rights" });
    if elevated || !limited() {
        return false;
    }
    let mark = std::env::temp_dir().join("oxid-rights.txt");
    let tried = std::fs::metadata(&mark).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).map(|d| d.as_secs());
    let Ok(exe) = std::env::current_exe() else { return false };
    let task = schtasks().args(["/Query", "/TN", "topbar", "/XML"]).output().map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default();
    if !gives_way(elevated, true, &task, &exe.to_string_lossy(), tried) {
        return false;
    }
    let _ = std::fs::write(&mark, "");
    CloseHandle(single); // or the bar the task starts would find one running, and end
    if schtasks().args(["/Run", "/TN", "topbar"]).status().is_ok_and(|s| s.success()) {
        diary::note("its logon task starts it again, with administrator rights; this one ends");
        return true;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    const TASK: &str = "<?xml version=\"1.0\" encoding=\"UTF-16\"?>\r\n<Task version=\"1.2\">\r\n  <Principals>\r\n    <Principal id=\"Author\">\r\n      <LogonType>InteractiveToken</LogonType>\r\n      <RunLevel>HighestAvailable</RunLevel>\r\n    </Principal>\r\n  </Principals>\r\n  <Settings>\r\n    <Enabled>true</Enabled>\r\n  </Settings>\r\n  <Actions Context=\"Author\">\r\n    <Exec>\r\n      <Command>C:\\Program Files\\topbar\\topbar.exe</Command>\r\n    </Exec>\r\n  </Actions>\r\n</Task>";
    const EXE: &str = r"C:\Program Files\topbar\topbar.exe";

    #[test]
    fn the_task_is_read() {
        assert_eq!(between(TASK, "RunLevel"), Some("HighestAvailable"));
        assert_eq!(between(TASK, "Nothing"), None);
        assert_eq!(between("<a>no end", "a"), None);
        assert!(task_gives_rights(TASK, EXE));
        assert!(task_gives_rights(TASK, r"c:\program files\topbar\TOPBAR.EXE"), "Windows does not tell A from a in a path");
        assert!(task_gives_rights(&TASK.replace(EXE, &format!("\"{EXE}\"")), EXE), "a path in quotes");
        assert!(!task_gives_rights(TASK, r"D:\work\target\release\topbar.exe"), "a bar from elsewhere is not the task's");
        assert!(!task_gives_rights(&TASK.replace("HighestAvailable", "LeastPrivilege"), EXE));
        assert!(!task_gives_rights(&TASK.replace("<Enabled>true", "<Enabled>false"), EXE));
        assert!(!task_gives_rights("ERROR: The system cannot find the file specified.", EXE), "no task (WinRust set up without one)");
    }

    #[test]
    fn a_bar_with_normal_rights_gives_way_to_its_task_once() {
        assert!(gives_way(false, true, TASK, EXE, None));
        assert!(gives_way(false, true, TASK, EXE, Some(AGAIN_S)), "long ago");
        assert!(!gives_way(false, true, TASK, EXE, Some(5)), "it just did, and is here again: the task did not start it");
        assert!(!gives_way(true, true, TASK, EXE, None), "it has the rights");
        assert!(!gives_way(false, false, TASK, EXE, None), "the account has no more to give: the task would start the same");
        assert!(!gives_way(false, true, "", EXE, None));
    }
}
