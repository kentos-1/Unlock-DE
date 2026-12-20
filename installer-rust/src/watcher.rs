//! Tray watcher: installs again after a game or launcher update.
//!
//! Runs as `UnlockDE-watcher-<version>.exe --watch` from %LOCALAPPDATA%\UnlockDE,
//! started at login through the HKCU Run key. Every 30 seconds it looks at
//! the watched bin folders (%APPDATA%\UnlockDE\watch.txt). When a game file
//! changed and the install is no longer complete, it runs the install again
//! with the options of the last install.

use crate::core;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

pub const WATCH_FLAG: &str = "--watch";
const WATCH_FILE: &str = "watch.txt";
const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const RUN_VALUE: &str = "UnlockDE watcher";
const CHECK_EVERY: Duration = Duration::from_secs(30);
/// This many repairs within `PAUSE_WINDOW` means a launcher undoes the patch.
const MAX_REPAIRS: usize = 3;
const PAUSE_WINDOW: Duration = Duration::from_secs(15 * 60);

fn watch_file() -> Option<PathBuf> {
    core::app_dir().map(|dir| dir.join(WATCH_FILE))
}

fn same_path(a: &Path, b: &Path) -> bool {
    a.to_string_lossy()
        .eq_ignore_ascii_case(&b.to_string_lossy())
}

/// The bin folders the watcher looks after.
pub fn watched() -> Vec<PathBuf> {
    let Some(file) = watch_file() else {
        return Vec::new();
    };
    fs::read_to_string(file)
        .unwrap_or_default()
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(PathBuf::from)
        .collect()
}

pub fn is_watched(bin: &Path) -> bool {
    watched().iter().any(|p| same_path(p, bin))
}

fn write_watched(list: &[PathBuf]) -> Result<(), String> {
    let file = watch_file().ok_or("APPDATA is not set.")?;
    if let Some(dir) = file.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("Cannot create {}: {e}", dir.display()))?;
    }
    let text: String = list.iter().map(|p| format!("{}\n", p.display())).collect();
    fs::write(&file, text).map_err(|e| format!("Cannot write {}: {e}", file.display()))
}

/// Watch `bin`, register the watcher at login and start it.
pub fn enable(bin: &Path) -> Result<String, String> {
    let mut list = watched();
    if !list.iter().any(|p| same_path(p, bin)) {
        list.push(bin.to_path_buf());
        write_watched(&list)?;
    }
    let exe = install_watcher_exe()?;
    set_run_value(&format!("\"{}\" {WATCH_FLAG}", exe.display()))?;
    // A watcher of the same version that already runs makes this one exit.
    std::process::Command::new(&exe)
        .arg(WATCH_FLAG)
        .spawn()
        .map_err(|e| format!("Cannot start {}: {e}", exe.display()))?;
    Ok(format!(
        "Watcher: on. It runs in the tray and starts at login from\n  {}",
        exe.display()
    ))
}

/// Stop watching `bin`. With no folder left, the watcher is removed from
/// login and the running watcher exits at its next check.
pub fn disable(bin: &Path) -> Result<Option<String>, String> {
    let mut list = watched();
    let before = list.len();
    list.retain(|p| !same_path(p, bin));
    if list.len() == before {
        return Ok(None);
    }
    write_watched(&list)?;
    if list.is_empty() {
        delete_run_value()?;
    }
    Ok(Some("Watcher: off for this folder.".to_string()))
}

/// Copy this exe to %LOCALAPPDATA%\UnlockDE, so the watcher keeps working
/// after the downloaded installer is moved or deleted.
fn install_watcher_exe() -> Result<PathBuf, String> {
    let dir = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .ok_or("LOCALAPPDATA is not set.")?
        .join("UnlockDE");
    fs::create_dir_all(&dir).map_err(|e| format!("Cannot create {}: {e}", dir.display()))?;
    let name = format!("UnlockDE-watcher-{}.exe", env!("CARGO_PKG_VERSION"));
    let target = dir.join(&name);
    let me = std::env::current_exe().map_err(|e| format!("Cannot find this exe: {e}"))?;
    // Copy when the file differs, so a rebuilt exe of the same version also replaces it.
    if !same_path(&me, &target) && fs::read(&me).ok() != fs::read(&target).ok() {
        fs::copy(&me, &target).map_err(|e| {
            format!(
                "Cannot copy the watcher to {}: {e}\nAn older watcher may still run: choose Quit until next login in its tray menu, then run Update again.",
                target.display()
            )
        })?;
    }
    // Remove older watcher versions. A running one stays until it exits.
    if let Ok(entries) = fs::read_dir(&dir) {
        for entry in entries.flatten() {
            let file = entry.file_name().to_string_lossy().into_owned();
            if file.starts_with("UnlockDE-watcher-") && file.ends_with(".exe") && file != name {
                let _ = fs::remove_file(entry.path());
            }
        }
    }
    Ok(target)
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

#[cfg(windows)]
fn set_run_value(command: &str) -> Result<(), String> {
    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::System::Registry::{RegSetKeyValueW, HKEY_CURRENT_USER, REG_SZ};
    let (key, value, data) = (wide(RUN_KEY), wide(RUN_VALUE), wide(command));
    let size = u32::try_from(data.len() * 2).map_err(|_| "The watcher path is too long.")?;
    let rc = unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            value.as_ptr(),
            REG_SZ,
            data.as_ptr().cast(),
            size,
        )
    };
    if rc == ERROR_SUCCESS {
        Ok(())
    } else {
        Err(format!(
            "Cannot register the watcher at login (error {rc})."
        ))
    }
}

#[cfg(windows)]
fn delete_run_value() -> Result<(), String> {
    use windows_sys::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
    use windows_sys::Win32::System::Registry::{RegDeleteKeyValueW, HKEY_CURRENT_USER};
    let (key, value) = (wide(RUN_KEY), wide(RUN_VALUE));
    let rc = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), value.as_ptr()) };
    if rc == ERROR_SUCCESS || rc == ERROR_FILE_NOT_FOUND {
        Ok(())
    } else {
        Err(format!(
            "Cannot remove the watcher from login (error {rc})."
        ))
    }
}

#[cfg(windows)]
fn run_value() -> Option<String> {
    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_SZ};
    let (key, value) = (wide(RUN_KEY), wide(RUN_VALUE));
    let mut buf = vec![0u16; 2048];
    let mut size = (buf.len() * 2) as u32;
    let rc = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_SZ,
            std::ptr::null_mut(),
            buf.as_mut_ptr().cast(),
            &mut size,
        )
    };
    if rc != ERROR_SUCCESS {
        return None;
    }
    // `size` counts bytes and includes the closing null.
    let len = (size as usize / 2).saturating_sub(1);
    Some(String::from_utf16_lossy(&buf[..len]))
}

#[cfg(not(windows))]
fn set_run_value(_command: &str) -> Result<(), String> {
    Err("The watcher runs on Windows only.".to_string())
}

#[cfg(not(windows))]
fn delete_run_value() -> Result<(), String> {
    Ok(())
}

#[cfg(not(windows))]
fn run_value() -> Option<String> {
    None
}

/// Size and change time of the files that a game update can replace.
fn stamp(bin: &Path) -> Vec<Option<(u64, SystemTime)>> {
    let mut files = vec![bin.join("xinput1_4.dll"), bin.join("unlocker_original.dll")];
    files.extend(core::find_game_exe(bin));
    files
        .iter()
        .map(|f| {
            fs::metadata(f)
                .ok()
                .and_then(|m| Some((m.len(), m.modified().ok()?)))
        })
        .collect()
}

fn short_name(bin: &Path) -> String {
    let folder = if bin
        .file_name()
        .is_some_and(|n| n.eq_ignore_ascii_case("bin"))
    {
        bin.parent().unwrap_or(bin)
    } else {
        bin
    };
    folder
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

#[derive(Default)]
struct Watch {
    /// Files as last seen in a complete install.
    seen: HashMap<PathBuf, Vec<Option<(u64, SystemTime)>>>,
    repairs: HashMap<PathBuf, Vec<Instant>>,
    status: String,
}

impl Watch {
    /// One pass over the watched folders. False when the watcher must exit.
    fn check(&mut self, force: bool) -> bool {
        // Exit when Restore, an untick or a newer version replaced this registration.
        let me = std::env::current_exe().map(|p| p.display().to_string().to_lowercase());
        let registered = run_value().map(|v| v.to_lowercase());
        if !matches!((&me, &registered), (Ok(me), Some(v)) if v.contains(me.as_str())) {
            return false;
        }
        let bins = watched();
        if bins.is_empty() {
            return false;
        }
        let mut notes = Vec::new();
        for bin in &bins {
            if !force && self.seen.get(bin) == Some(&stamp(bin)) {
                continue;
            }
            let recent = self.repairs.entry(bin.clone()).or_default();
            if force {
                recent.clear();
            }
            recent.retain(|t| t.elapsed() < PAUSE_WINDOW);
            if core::needs_repair(bin) {
                if recent.len() >= MAX_REPAIRS {
                    notes.push(format!(
                        "{}: paused, the launcher keeps replacing the files. Use Re-patch now.",
                        short_name(bin)
                    ));
                    self.seen.insert(bin.clone(), stamp(bin));
                    continue;
                }
                let controller = core::read_manifest(bin).is_some_and(|m| m.controller);
                if let Err(e) = core::install(bin, controller) {
                    notes.push(format!("{}: {e}", short_name(bin)));
                    continue;
                }
                recent.push(Instant::now());
                if core::needs_repair(bin) {
                    // Most often the game is running and holds the exe. Try again later.
                    notes.push(format!(
                        "{}: not complete yet, trying again",
                        short_name(bin)
                    ));
                    continue;
                }
                notes.push(format!(
                    "{}: patched again after an update",
                    short_name(bin)
                ));
            }
            if let Some(e) = core::exe_patch_error(bin) {
                // Marked as seen below, so an unsupported build is not retried every 30 seconds.
                notes.push(format!(
                    "{}: new game build not supported, not patched. {e}",
                    short_name(bin)
                ));
            }
            self.seen.insert(bin.clone(), stamp(bin));
        }
        if !notes.is_empty() {
            self.status = notes.join("\n");
        } else if self.status.is_empty() {
            self.status = format!("Watching {} game folder(s)", bins.len());
        }
        true
    }
}

/// Tray loop of `--watch`. Returns the process exit code.
#[cfg(windows)]
pub fn run() -> i32 {
    use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
    use tray_icon::{Icon, TrayIconBuilder};
    use windows_sys::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
    use windows_sys::Win32::System::Threading::CreateMutexW;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        DispatchMessageW, GetMessageW, SetTimer, TranslateMessage, MSG, WM_TIMER,
    };

    // One watcher per version. The mutex lives until the process exits.
    let mutex_name = wide(&format!(
        "Local\\UnlockDE-watcher-{}",
        env!("CARGO_PKG_VERSION")
    ));
    let mutex = unsafe { CreateMutexW(std::ptr::null(), 0, mutex_name.as_ptr()) };
    if mutex.is_null() || unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        return 0;
    }

    let status = MenuItem::new("Starting", false, None);
    let repatch = MenuItem::new("Re-patch now", true, None);
    let quit = MenuItem::new("Quit until next login", true, None);
    let menu = Menu::new();
    if menu
        .append_items(&[&status, &PredefinedMenuItem::separator(), &repatch, &quit])
        .is_err()
    {
        return 1;
    }
    let Ok(png) = eframe::icon_data::from_png_bytes(include_bytes!("../assets/app-icon.png"))
    else {
        return 1;
    };
    let Ok(icon) = Icon::from_rgba(png.rgba, png.width, png.height) else {
        return 1;
    };
    let Ok(tray) = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip("Unlock DE watcher")
        .with_icon(icon)
        .build()
    else {
        return 1;
    };

    let mut watch = Watch::default();
    let mut next_check = Instant::now();
    // A thread timer wakes the message loop once a second.
    unsafe { SetTimer(std::ptr::null_mut(), 0, 1000, None) };
    let mut msg: MSG = unsafe { std::mem::zeroed() };
    loop {
        if unsafe { GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) } <= 0 {
            return 0;
        }
        unsafe {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        let mut force = false;
        while let Ok(event) = MenuEvent::receiver().try_recv() {
            if event.id() == quit.id() {
                return 0;
            }
            force |= event.id() == repatch.id();
        }
        if force || (msg.message == WM_TIMER && Instant::now() >= next_check) {
            next_check = Instant::now() + CHECK_EVERY;
            if !watch.check(force) {
                return 0;
            }
            // The first line fits the menu; Windows cuts tooltips at 127 characters.
            status.set_text(watch.status.lines().next().unwrap_or_default());
            let tip: String = format!("Unlock DE watcher\n{}", watch.status)
                .chars()
                .take(127)
                .collect();
            let _ = tray.set_tooltip(Some(tip));
        }
    }
}

#[cfg(not(windows))]
pub fn run() -> i32 {
    eprintln!("The watcher runs on Windows only.");
    1
}
