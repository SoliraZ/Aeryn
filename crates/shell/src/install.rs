//! Everything written outside the data folder: starting with Windows, the installed copy, and
//! the connection to Claude Code. All of it belongs to the current user and can be undone.
use crate::win::{call, Call};
use smooth_core::i18n::{pair, tr};
use smooth_core::store::write_atomic;
use smooth_core::APP;
use smooth_platform::{apps, taskbar, util};
use std::io::{Read, Write};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;
use windows::core::{Error, HSTRING};
use windows::Win32::Foundation::E_FAIL;
use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
use windows::Win32::System::Registry::HKEY_CURRENT_USER;
use windows::Win32::System::Threading::{CREATE_BREAKAWAY_FROM_JOB, CREATE_NEW_PROCESS_GROUP, CREATE_NO_WINDOW, DETACHED_PROCESS};
use windows::Win32::UI::WindowsAndMessaging::*;

type Done = windows::core::Result<()>;

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
/// Task Manager's switch for it.
const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
const REMOVE: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Ailune";
const EXE: &str = "ailune.exe";

fn exe() -> PathBuf {
    found(std::env::current_exe().unwrap_or_default(), std::process::id())
}
/// Where the program is that was started from there. Somebody may have moved or renamed it since. An update does so too, but
/// puts the new one in its place.
fn found(start: PathBuf, pid: u32) -> PathBuf {
    if start.is_file() {
        return start;
    }
    util::process_path(pid).map_or(start, PathBuf::from)
}
fn wrong(m: impl std::fmt::Display) -> Error {
    Error::new(E_FAIL, m.to_string())
}

/// Whether what stands there still starts something.
fn starts(entry: &str) -> bool {
    let there = |p: &str| Path::new(p).is_file();
    there(&smooth_core::removal::split(entry, there).0)
}
pub fn autostart() -> bool {
    let off = util::reg_bytes(HKEY_CURRENT_USER, APPROVED, APP).is_some_and(|b| b.first().is_some_and(|b| b & 1 != 0));
    !off && util::reg_text(HKEY_CURRENT_USER, RUN, APP).is_some_and(|e| starts(&e))
}
/// The copy that was to start with Windows is gone or lies elsewhere now: then it is this one. Another copy that is
/// still there was chosen, and stays.
pub fn mend_autostart() {
    if util::reg_text(HKEY_CURRENT_USER, RUN, APP).is_some_and(|e| !starts(&e)) {
        let _ = util::reg_set_text(HKEY_CURRENT_USER, RUN, APP, &format!("\"{}\"", exe().display()));
    }
}
pub fn set_autostart(on: bool) -> Done {
    util::reg_delete(HKEY_CURRENT_USER, APPROVED, APP);
    if on {
        util::reg_set_text(HKEY_CURRENT_USER, RUN, APP, &format!("\"{}\"", exe().display()))
    } else {
        util::reg_delete(HKEY_CURRENT_USER, RUN, APP);
        Ok(())
    }
}

fn folder(var: &str, rest: &str) -> PathBuf {
    PathBuf::from(std::env::var_os(var).unwrap_or_default()).join(rest)
}
fn home() -> PathBuf {
    folder("LOCALAPPDATA", r"Programs\Ailune")
}
fn shortcut() -> PathBuf {
    folder("APPDATA", r"Microsoft\Windows\Start Menu\Programs\Ailune.lnk")
}

/// Ask the running copy to leave, and wait until its file is free.
fn stop(file: &Path) -> Done {
    call(Call::Quit);
    for _ in 0..60 {
        if !file.exists() || std::fs::OpenOptions::new().write(true).open(file).is_ok() {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    Err(wrong(tr("Smooth is still running")))
}

/// Whether this is the installed copy, and not one that runs from where it was downloaded to.
pub fn installed() -> bool {
    exe() == home().join(EXE)
}
/// Install from inside the running program. A second process does it, as this one has to leave for the installed copy.
pub fn begin() -> Done {
    Command::new(exe()).arg("--install").spawn().map(drop).map_err(wrong)
}
/// Copy this program to the user's programs, with a shortcut and an entry in Installed apps.
pub fn install() -> Done {
    // Shortcuts are written by a COM object.
    unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()? };
    let (from, to) = (exe(), home().join(EXE));
    if from != to {
        stop(&to)?;
        std::fs::create_dir_all(home()).map_err(wrong)?;
        std::fs::copy(&from, &to).map_err(wrong)?;
    }
    let path = to.to_string_lossy();
    apps::write_link(&shortcut(), &path, "", tr("A shell for Windows 11"))?;
    let size = to.metadata().map(|m| m.len() / 1024).unwrap_or(0) as u32;
    for (k, v) in [
        ("DisplayName", APP),
        ("DisplayVersion", env!("CARGO_PKG_VERSION")),
        ("Publisher", "Ailune contributors"),
        ("DisplayIcon", &path),
        ("InstallLocation", &home().to_string_lossy()),
        ("UninstallString", &format!("\"{path}\" --uninstall")),
    ] {
        util::reg_set_text(HKEY_CURRENT_USER, REMOVE, k, v)?;
    }
    for (k, v) in [("EstimatedSize", size), ("NoModify", 1), ("NoRepair", 1)] {
        util::reg_set_u32(HKEY_CURRENT_USER, REMOVE, k, v)?;
    }
    if from != to {
        // From now on Windows starts the installed copy, not the downloaded one.
        if util::reg_text(HKEY_CURRENT_USER, RUN, APP).is_some() {
            util::reg_set_text(HKEY_CURRENT_USER, RUN, APP, &format!("\"{path}\""))?;
        }
        let spawn = |flags: u32| Command::new(&to).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).creation_flags(flags).spawn();
        let base = CREATE_NEW_PROCESS_GROUP.0 | DETACHED_PROCESS.0;
        spawn(base | CREATE_BREAKAWAY_FROM_JOB.0).or_else(|_| spawn(base)).map_err(wrong)?;
    }
    Ok(())
}

/// After an update: *Installed apps* in Windows should show the version that is there now.
pub fn refresh() {
    let to = home().join(EXE);
    if exe() != to || util::reg_text(HKEY_CURRENT_USER, REMOVE, "DisplayVersion").is_none() {
        return;
    }
    let size = to.metadata().map(|m| m.len() / 1024).unwrap_or(0) as u32;
    let _ = util::reg_set_text(HKEY_CURRENT_USER, REMOVE, "DisplayVersion", env!("CARGO_PKG_VERSION"));
    let _ = util::reg_set_u32(HKEY_CURRENT_USER, REMOVE, "EstimatedSize", size);
}

/// Undo all of it. Settings and lists are deleted only when the user says so.
pub fn uninstall() -> Done {
    let ask = |text: &str, kind| unsafe { MessageBoxW(None, &HSTRING::from(text), &HSTRING::from(APP), kind | MB_SETFOREGROUND) };
    if ask(tr("Remove Smooth from this computer?"), MB_YESNO | MB_ICONQUESTION) != IDYES {
        return Ok(());
    }
    let to = home().join(EXE);
    call(Call::Quit);
    std::thread::sleep(Duration::from_millis(1500));
    taskbar::restore();
    let undone = claude_undo().is_ok();
    // While Smooth still runs us as the line it found, the user's own is not given back: keep what remembers it.
    let released = release_smooth(&smooth_line(), &earlier_line());
    if undone && released {
        // Both were only there to give the status line back.
        for f in [earlier_line(), before_us(&claude_settings())] {
            let _ = std::fs::remove_file(f);
        }
    }
    set_autostart(false)?;
    let _ = std::fs::remove_file(shortcut());
    crate::update::clean_beside(&to);
    util::reg_delete_tree(HKEY_CURRENT_USER, REMOVE);
    // A folder chosen by a variable may hold more than our files.
    let ours = std::env::var_os("AILUNE_HOME").is_none() && util::data_dir().exists();
    if ours && ask(tr("Delete your settings, notes and lists too?"), MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2) == IDYES {
        let _ = std::fs::remove_dir_all(util::data_dir());
    } else if ours {
        smooth_core::store::forget(&util::data_dir());
    }
    ask(tr("Smooth has been removed."), MB_OK | MB_ICONINFORMATION);
    if exe() == to {
        // A running program cannot delete itself, so a command does it a moment later:
        // this one file, and its folder if nothing else is in it.
        let line = format!("/C ping -n 4 127.0.0.1 >nul & del /q \"{}\" & rmdir \"{}\"", to.display(), home().display());
        Command::new(util::system("cmd.exe")).raw_arg(line).current_dir(std::env::temp_dir()).creation_flags(CREATE_NO_WINDOW.0).spawn().map_err(wrong)?;
    } else {
        let _ = std::fs::remove_file(&to);
        let _ = std::fs::remove_dir(home());
    }
    Ok(())
}

pub fn failed(e: &Error) {
    if std::env::var_os("AILUNE_TEST").is_some() {
        return eprintln!("{e}");
    }
    unsafe {
        MessageBoxW(None, &HSTRING::from(e.message()), &HSTRING::from(APP), MB_OK | MB_ICONERROR);
    }
}

// Claude Code tells its status line command how much of the limits is used. Being that command
// is the documented way to know, and needs no access to the user's account.

/// Not the flag of Smooth: its status line is then one the user had before, which keeps working and comes back.
const FLAG: &str = "--ailune-statusline";
/// Set while the earlier line runs. Smooth and Ailune may each keep the other one as that line, and would then call
/// each other without end.
const RUNNING: &str = "AILUNE_STATUSLINE";
const SMOOTH_FLAG: &str = "--claude-statusline";

/// Smooth keeps the line it found. Is that one of ours, so that it goes on running us?
fn calls_us(kept_by_smooth: Option<&str>) -> bool {
    kept_by_smooth.is_some_and(|l| l.contains(FLAG))
}
/// Whether the line found now is the one to keep as the user's own. Not ours, and not Smooth's while it only leads
/// back to us: the user's line is then the one we already keep.
fn worth_keeping(found: &str, kept_by_smooth: Option<&str>) -> bool {
    !found.contains(FLAG) && !(found.contains(SMOOTH_FLAG) && calls_us(kept_by_smooth))
}
/// Where Smooth keeps the line it found.
fn smooth_line() -> PathBuf {
    util::smooth_dir().join("claude-line.txt")
}
fn line_kept_by_smooth() -> Option<String> {
    std::fs::read_to_string(smooth_line()).ok()
}

/// Whether a line is the one we write and nothing more. A command of the user's own around it is theirs to change.
fn just_us(line: &str) -> bool {
    let line = line.trim();
    // A path with spaces is quoted by us: without quotes, what has spaces is more than a path.
    let plain = |path: &str| path.starts_with('"') || !path.contains(' ');
    copy(line).is_some() && line.strip_suffix(FLAG).is_some_and(|path| plain(path.trim()))
}
/// This program is about to go: where Smooth would go on running it, Smooth gets the line we kept, or none. The only
/// time Ailune writes in the folder of Smooth. Says whether our note of the user's line can be forgotten.
fn release_smooth(theirs: &Path, ours: &Path) -> bool {
    let kept = match std::fs::read_to_string(theirs) {
        Ok(line) => Some(line),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        // It may well be running us: keep what remembers the user's line.
        Err(_) => return false,
    };
    if !kept.as_deref().is_some_and(just_us) {
        return !calls_us(kept.as_deref());
    }
    let earlier = match std::fs::read_to_string(ours) {
        Ok(line) => Some(line).filter(|l| !l.trim().is_empty()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        // There is a line, but not one we can hand over: better to leave both as they are.
        Err(_) => return false,
    };
    match earlier {
        Some(line) if !line.contains(FLAG) && !line.contains(SMOOTH_FLAG) => write_atomic(theirs, line.as_bytes()).is_ok(),
        // Smooth must not run itself. What we kept stays with us, as it may hold something of the user's.
        Some(_) => {
            let _ = std::fs::remove_file(theirs);
            false
        }
        None => std::fs::remove_file(theirs).is_ok(),
    }
}

fn claude_settings() -> PathBuf {
    std::env::var_os("CLAUDE_CONFIG_DIR").map(PathBuf::from).unwrap_or_else(|| folder("USERPROFILE", ".claude")).join("settings.json")
}
/// Whose limits a status line tells. Who has several accounts gives each a folder of its own; the usual one is where every program is sent.
fn claude_account() -> String {
    let usual = util::reg_text(HKEY_CURRENT_USER, "Environment", "CLAUDE_CONFIG_DIR").map_or_else(|| folder("USERPROFILE", ".claude"), PathBuf::from);
    let dir = std::env::var_os("CLAUDE_CONFIG_DIR").map(PathBuf::from).filter(|d| *d != usual);
    dir.map_or(String::new(), |d| smooth_core::usage::claude_account(&d.to_string_lossy()))
}
/// How the settings of Claude Code were before Ailune first changed them.
fn before_us(settings: &Path) -> PathBuf {
    settings.with_extension("json.before-ailune")
}
/// The status line the user had before, which keeps working.
fn earlier_line() -> PathBuf {
    util::data_dir().join("claude-line.txt")
}
fn read_settings() -> Result<serde_json::Map<String, serde_json::Value>, String> {
    let p = claude_settings();
    match std::fs::read_to_string(&p) {
        Ok(t) if t.trim().is_empty() => Ok(Default::default()),
        Ok(t) => match serde_json::from_str(t.trim_start_matches('\u{feff}')) {
            Ok(serde_json::Value::Object(m)) => Ok(m),
            // Better not to touch a file we do not understand.
            _ => Err(pair(tr("This file cannot be read"), p.display())),
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Default::default()),
        Err(e) => Err(e.to_string()),
    }
}
fn write_settings(m: serde_json::Map<String, serde_json::Value>) -> Result<(), String> {
    let text = serde_json::to_string_pretty(&serde_json::Value::Object(m)).map_err(|e| e.to_string())?;
    write_atomic(&claude_settings(), (text + "\n").as_bytes()).map_err(|e| e.to_string())
}
fn line_of(m: &serde_json::Map<String, serde_json::Value>) -> Option<&str> {
    m.get("statusLine")?.get("command")?.as_str()
}
/// Connected, and to a copy of Ailune that is still there: whoever moves or deletes it can connect again.
pub fn claude_ready() -> bool {
    read_settings().is_ok_and(|m| line_of(&m).is_some_and(|l| l.contains(FLAG) && copy(l).is_none_or(|p| p.is_file())))
}
/// Which copy of Ailune a status line runs. `None` if that is not plain to see: whoever has put a command of their own around it knows better.
fn copy(line: &str) -> Option<&Path> {
    let before = line.split_once(FLAG)?.0.trim();
    let p = before.strip_prefix('"').and_then(|p| p.strip_suffix('"')).unwrap_or(before);
    (Path::new(p).is_absolute() && !p.contains('"') && p.matches(':').count() == 1).then_some(Path::new(p))
}
/// Called only when the user asks for it.
pub fn claude_setup() -> Result<(), String> {
    let mut m = read_settings()?;
    let p = claude_settings();
    if !p.parent().is_some_and(|d| d.is_dir()) {
        return Err(tr("Claude Code was not found on this computer").into());
    }
    match line_of(&m) {
        Some(c) if !worth_keeping(c, line_kept_by_smooth().as_deref()) => {}
        Some(c) => write_atomic(&earlier_line(), c.as_bytes()).map_err(|e| e.to_string())?,
        None => {
            let _ = std::fs::remove_file(earlier_line());
        }
    }
    let copy = before_us(&p);
    if p.exists() && !copy.exists() {
        std::fs::copy(&p, &copy).map_err(|e| e.to_string())?;
    }
    // Runs in whatever shell Claude Code uses: forward slashes work in all of them.
    let path = util::short_path(&exe()).replace('\\', "/");
    let path = if path.contains(' ') { format!("\"{path}\"") } else { path };
    let mut line = m.get("statusLine").and_then(|l| l.as_object()).cloned().unwrap_or_default();
    line.insert("type".into(), "command".into());
    line.insert("command".into(), format!("{path} {FLAG}").into());
    m.insert("statusLine".into(), line.into());
    write_settings(m)
}
/// Give the user their own status line back, and forget what Claude Code told.
pub fn claude_undo() -> Result<(), String> {
    for (_, f) in smooth_core::store::claude_files(&util::data_dir()) {
        let _ = std::fs::remove_file(f);
    }
    let mut m = read_settings()?;
    if !line_of(&m).is_some_and(|c| c.contains(FLAG)) {
        return Ok(());
    }
    match std::fs::read_to_string(earlier_line()) {
        Ok(c) => m["statusLine"]["command"] = c.into(),
        Err(_) => {
            m.shift_remove("statusLine");
        }
    }
    write_settings(m)
}

/// Windows would look in its own folder first and find the `bash` of its Linux subsystem there.
fn git_bash() -> Option<PathBuf> {
    let windows = std::env::var("SystemRoot").unwrap_or("C:\\Windows".into()).to_lowercase();
    let path = std::env::var_os("PATH")?;
    let told = std::env::var_os("CLAUDE_CODE_GIT_BASH_PATH").map(PathBuf::from);
    let found = std::env::split_paths(&path).filter(|d| {
        let d = d.to_string_lossy().to_lowercase();
        !d.starts_with(&windows) && !d.contains("windowsapps")
    });
    told.into_iter().chain(found.map(|d| d.join("bash.exe"))).find(|p| p.is_file())
}

/// The status line itself: remember the limits, then print what the user's own line prints.
pub fn claude_line() {
    let mut json = String::new();
    let _ = std::io::stdin().read_to_string(&mut json);
    let plan = smooth_core::usage::claude(&json, util::now());
    let file = crate::jobs::claude_file(&claude_account());
    if let Some(note) = smooth_core::usage::claude_note(&std::fs::read_to_string(&file).unwrap_or_default(), &json) {
        let _ = write_atomic(&file, note.as_bytes());
    }
    let earlier = std::env::var_os(RUNNING).is_none().then(|| std::fs::read_to_string(earlier_line()).ok()).flatten();
    if let Some(line) = earlier {
        let bash = (std::env::var_os("MSYSTEM").is_some() || std::env::var_os("SHELL").is_some()).then(git_bash).flatten();
        let args = if bash.is_some() { &["-c"][..] } else { &["-NoProfile", "-Command"][..] };
        let mut c = Command::new(bash.unwrap_or_else(|| util::system(r"WindowsPowerShell\v1.0\powershell.exe").into()));
        c.args(args).arg(line).env(RUNNING, "1").stdin(Stdio::piped()).creation_flags(CREATE_NO_WINDOW.0);
        if let Ok(mut p) = c.spawn() {
            if let Some(mut i) = p.stdin.take() {
                let _ = i.write_all(json.as_bytes());
            }
            let _ = p.wait();
            return;
        }
    }
    let v: serde_json::Value = serde_json::from_str(&json).unwrap_or_default();
    let ai = smooth_core::config::Config::load(&crate::app::file("config.toml")).ai;
    let what = if ai.count == smooth_core::config::Count::Left { "left" } else { "used" };
    let mut out = v.pointer("/model/display_name").and_then(|m| m.as_str()).unwrap_or("Claude").to_string();
    for w in plan.iter().flat_map(|p| &p.windows) {
        out += &format!(" · {} {:.0}% {what}", if w.length < 86400 { "5h" } else { "7d" }, ai.shown(w.used / 100.0) * 100.0);
    }
    println!("{out}");
}

#[cfg(test)]
mod tests {
    use super::*;

    const OURS: &str = "C:/Apps/ailune.exe --ailune-statusline";

    /// What Smooth keeps and what we keep, in a folder of the test's own: never the real ones.
    fn kept(test: &str, theirs: Option<&str>, ours: Option<&str>) -> (PathBuf, PathBuf) {
        let dir = std::env::temp_dir().join(format!("ailune-release-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let files = (dir.join("smooth.txt"), dir.join("ailune.txt"));
        for (file, line) in [(&files.0, theirs), (&files.1, ours)] {
            if let Some(line) = line {
                std::fs::write(file, line).unwrap();
            }
        }
        files
    }
    /// What Smooth keeps afterwards, and whether our note may go.
    fn released(test: &str, theirs: Option<&str>, ours: Option<&str>) -> (Option<String>, bool) {
        let (smooth, ailune) = kept(test, theirs, ours);
        let free = release_smooth(&smooth, &ailune);
        let left = std::fs::read_to_string(&smooth).ok();
        assert_eq!(std::fs::read_to_string(&ailune).ok().as_deref(), ours, "ours is only read");
        std::fs::remove_dir_all(smooth.parent().unwrap()).unwrap();
        (left, free)
    }

    #[test]
    fn gives_smooth_the_users_line_in_place_of_ours() {
        for (n, theirs) in [OURS, "\"C:/My Apps/ailune.exe\" --ailune-statusline\n"].into_iter().enumerate() {
            assert_eq!(released(&format!("give{n}"), Some(theirs), Some("ccusage statusline")), (Some("ccusage statusline".into()), true));
        }
    }
    #[test]
    fn leaves_smooth_without_a_line_when_there_was_none() {
        assert_eq!(released("none", Some(OURS), None), (None, true));
        assert_eq!(released("blank", Some(OURS), Some("")), (None, true));
    }
    #[test]
    fn never_makes_smooth_run_itself_or_us() {
        for (n, ours) in ["C:/Apps/smooth.exe --claude-statusline", "bash -c 'C:/Apps/smooth.exe --claude-statusline | head -1'", OURS].into_iter().enumerate() {
            // Our note stays: it may hold something of the user's.
            assert_eq!(released(&format!("loop{n}"), Some(OURS), Some(ours)), (None, false), "{ours}");
        }
    }
    #[test]
    fn leaves_alone_what_is_not_exactly_our_line() {
        for (n, theirs) in ["bash -c 'C:/Apps/ailune.exe --ailune-statusline | head -1'", "C:/Apps/ailune.exe --ailune-statusline | head -1", "C:/wrap.exe --then ailune.exe --ailune-statusline"]
            .into_iter()
            .enumerate()
        {
            assert_eq!(released(&format!("wrap{n}"), Some(theirs), Some("ccusage statusline")), (Some(theirs.into()), false), "{theirs}");
        }
        assert_eq!(released("other", Some("ccusage statusline"), Some("mine")), (Some("ccusage statusline".into()), true));
        assert_eq!(released("absent", None, Some("mine")), (None, true));
    }
    #[test]
    fn keeps_both_when_our_note_cannot_be_read() {
        let (smooth, ailune) = kept("unread", Some(OURS), None);
        std::fs::create_dir(&ailune).unwrap();
        assert!(!release_smooth(&smooth, &ailune));
        assert_eq!(std::fs::read_to_string(&smooth).unwrap(), OURS);
        std::fs::remove_dir_all(smooth.parent().unwrap()).unwrap();
    }

    #[test]
    fn keeps_our_note_when_the_one_of_smooth_cannot_be_read() {
        let (smooth, ailune) = kept("locked", None, Some("ccusage statusline"));
        std::fs::create_dir(&smooth).unwrap();
        assert!(!release_smooth(&smooth, &ailune));
        std::fs::remove_dir_all(smooth.parent().unwrap()).unwrap();
    }

    #[test]
    fn finds_a_program_that_was_moved_while_it_runs() {
        let dir = std::env::temp_dir().join(format!("smooth-moved-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("Programs")).unwrap();
        let (start, moved) = (dir.join("a.exe"), dir.join("Programs").join("b (1).exe"));
        std::fs::copy(util::system("ping.exe"), &start).unwrap();
        let mut running = Command::new(&start).args(["-n", "60", "127.0.0.1"]).stdout(Stdio::null()).creation_flags(CREATE_NO_WINDOW.0).spawn().unwrap();
        let at_first = found(start.clone(), running.id());
        std::fs::rename(&start, &moved).unwrap();
        let later = found(start.clone(), running.id());
        // An update puts another file there.
        std::fs::write(&start, "new").unwrap();
        let updated = found(start.clone(), running.id());
        let _ = running.kill();
        let _ = running.wait();
        let same = later.canonicalize().ok() == moved.canonicalize().ok();
        let _ = std::fs::remove_dir_all(dir);
        assert_eq!((at_first, updated), (start.clone(), start));
        assert!(same, "{later:?}");
    }
    #[test]
    fn notices_that_the_copy_to_start_is_gone() {
        let here = std::env::current_exe().unwrap().display().to_string();
        assert!(starts(&format!("\"{here}\"")) && starts(&here) && starts(&format!("\"{here}\" --later")));
        for gone in [format!("\"{here}.gone.exe\""), String::new(), r#""C:\Nowhere\ailune.exe"#.into()] {
            assert!(!starts(&gone), "{gone}");
        }
    }
    #[test]
    fn keeps_the_users_line_when_smooth_was_connected_after() {
        let (ours, smooths) = ("C:/Apps/ailune.exe --ailune-statusline", "C:/Apps/smooth.exe --claude-statusline");
        // Connecting again must not replace the user's line by the one of Smooth, which leads back here.
        assert!(!worth_keeping(smooths, Some(ours)));
        // And removing us must not forget it.
        assert!(calls_us(Some(ours)));
    }
    #[test]
    fn keeps_the_line_it_finds_otherwise() {
        let smooths = "C:/Apps/smooth.exe --claude-statusline";
        assert!(worth_keeping("ccusage statusline", None));
        // Smooth was there first: its line is the one to go on running.
        assert!(worth_keeping(smooths, Some("ccusage statusline")) && worth_keeping(smooths, None));
        assert!(!worth_keeping("C:/Apps/ailune.exe --ailune-statusline", None));
        assert!(!calls_us(Some("ccusage statusline")) && !calls_us(None));
    }
    #[test]
    fn knows_which_copy_a_status_line_runs() {
        assert_eq!(copy("C:/Apps/ailune.exe --ailune-statusline"), Some(Path::new("C:/Apps/ailune.exe")));
        assert_eq!(copy("\"C:/My Apps/ailune.exe\" --ailune-statusline"), Some(Path::new("C:/My Apps/ailune.exe")));
        for own in [
            "bash -c 'C:/Apps/ailune.exe --ailune-statusline | head -1'",
            "& \"C:/Apps/ailune.exe\" --ailune-statusline",
            "C:/wrap.exe C:/Apps/ailune.exe --ailune-statusline",
            "~/ailune.exe --ailune-statusline",
            "ccusage statusline",
            // That one belongs to Smooth.
            "C:/Apps/smooth.exe --claude-statusline",
        ] {
            assert_eq!(copy(own), None, "{own}");
        }
    }
}
