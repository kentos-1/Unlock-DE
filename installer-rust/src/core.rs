//! Core file operations ported from InstallerCore.ps1 / BetaInstallerCore.ps1.
//!
//! The embedded payloads are the repository copies of the unlocker
//! `xinput1_4.dll` and the controller-beta proxy `xinput1_4.dll`.

use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};
use uuid::Uuid;

pub const EXPECTED_XINPUT_HASH: &str =
    "9DFEAE0B32A3E39377906707148235792CB167432911CAC60360B05D69533ECF";
pub const EXPECTED_PROXY_HASH: &str =
    "2F080DCC3B116133003AEBB59D2F94A6767907E85B5A4AC41F7AA6C45AA5023A";

pub const ORIGINAL_DLL: &[u8] = include_bytes!("../../xinput1_4.dll");
pub const PROXY_DLL: &[u8] = include_bytes!("../../proxy/xinput1_4.dll");

const COMPANION_NAME: &str = "unlocker_original.dll";
const SLOT_FILE_NAME: &str = "gimzzy_controller_slot.txt";
const DLL_NAME: &str = "xinput1_4.dll";
const SAVED_BIN_FILE: &str = "last_game_folder.txt";

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(digest.len() * 2);
    for byte in digest.iter() {
        out.push_str(&format!("{byte:02X}"));
    }
    out
}

fn file_sha256_hex(path: &Path) -> Result<String, String> {
    let bytes = fs::read(path).map_err(|e| format!("Cannot read {}: {e}", path.display()))?;
    Ok(sha256_hex(&bytes))
}

fn new_id() -> String {
    Uuid::new_v4().simple().to_string()
}

/// Executables that mark a supported game/install folder.
const GAME_EXE_MARKERS: &[&str] = &[
    "larp.exe",
    "larpcity.exe",
    "gimzzy.exe",
    "cnf.exe",
    "vodka.exe",
];
const MINIXS_EXE_MARKERS: &[&str] = &["MiniXS.exe", "MiniVI.exe"];

#[allow(dead_code)]
fn has_any_file(dir: &Path, names: &[&str]) -> bool {
    names.iter().any(|name| dir.join(name).is_file())
}

fn find_marker<'a>(dir: &Path, names: &[&'a str]) -> Option<&'a str> {
    names.iter().copied().find(|name| dir.join(name).is_file())
}

/// First `.exe` in a folder, if any. Fallback for builds whose executable is
/// not one of the known markers (e.g. a renamed LarpCity binary).
fn first_exe(dir: &Path) -> Option<PathBuf> {
    let entries = fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_file()
            && path
                .extension()
                .map(|e| e.eq_ignore_ascii_case("exe"))
                .unwrap_or(false)
        {
            return Some(path);
        }
    }
    None
}

/// The game executable inside an install folder, preferring known markers.
pub fn find_game_exe(bin: &Path) -> Option<PathBuf> {
    if let Some(name) = find_marker(bin, GAME_EXE_MARKERS) {
        return Some(bin.join(name));
    }
    if let Some(name) = find_marker(bin, MINIXS_EXE_MARKERS) {
        return Some(bin.join(name));
    }
    first_exe(bin)
}

/// File name of the game executable in an install folder, if one is present.
pub fn detected_exe_name(bin: &Path) -> Option<String> {
    find_game_exe(bin).and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
}

/// Validate a user-selected folder and return the install folder.
///
/// Accepted picks (case-insensitive), in priority order:
/// * a top folder whose `bin` subfolder contains a game executable
///   (`...\Larp` resolves to `...\Larp\bin`; Gimzzy-Larp, CNF Larp, LarpCity,
///   larp-amd, ...). Any `.exe` in `bin` counts, so renamed binaries work;
/// * a folder named `bin` containing a game executable;
/// * a `Gimzzy-Larp\bin` folder even before `larp.exe` is present (legacy);
/// * a folder containing a known game executable such as `MiniXS.exe` or
///   `MiniVI.exe` (loose layouts; the DLL belongs beside the executable).
pub fn get_game_bin(path: &Path) -> Result<PathBuf, String> {
    if !path.is_dir() {
        return Err("Choose an existing game folder.".to_string());
    }
    let full = std::path::absolute(path)
        .map_err(|e| format!("Cannot resolve folder {}: {e}", path.display()))?;

    let dir_name = full
        .file_name()
        .map(|n| n.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let parent_is_gimzzy = full
        .parent()
        .and_then(|p| p.file_name())
        .map(|n| n.to_string_lossy().eq_ignore_ascii_case("Gimzzy-Larp"))
        .unwrap_or(false);

    let has_marker_exe = |dir: &Path| {
        find_marker(dir, GAME_EXE_MARKERS).is_some()
            || find_marker(dir, MINIXS_EXE_MARKERS).is_some()
    };
    let has_game_exe = |dir: &Path| has_marker_exe(dir) || first_exe(dir).is_some();

    // Top-folder pick: "...\Larp" -> "...\Larp\bin".
    let bin_sub = full.join("bin");
    if bin_sub.is_dir() && has_game_exe(&bin_sub) {
        return Ok(bin_sub);
    }
    // Bin-folder pick: "...\Larp\bin".
    if dir_name == "bin" && has_game_exe(&full) {
        return Ok(full);
    }
    // Legacy: Gimzzy-Larp\bin before larp.exe is present.
    if dir_name == "bin" && parent_is_gimzzy {
        return Ok(full);
    }
    // Loose-executable layouts (MiniXS/MiniVI and other marker exes).
    if has_marker_exe(&full) {
        return Ok(full);
    }
    Err(
        "Select your game folder or its bin folder (the folder containing larp.exe), or the folder containing MiniXS.exe."
            .to_string(),
    )
}

/// Which game "runner" lives in a bin folder. The unlock DLL payload works
/// on the Gimzzy runner and its CNF forks (the same xinput surface). LarpCity
/// is an Xbox-emulator runner whose licensing lives in `larp.exe` itself;
/// there the DLL only provides the controller surface (via the proxy
/// forwarding to `unlocker_original.dll`) and the unlock is applied by
/// patching `larp.exe` directly. MiniXS/MiniVI is an xstore-runner whose
/// licensing lives in the executable itself; the unlock is applied by
/// patching `MiniXS.exe` / `MiniVI.exe`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RunnerKind {
    Gimzzy,
    LarpCity,
    Vodka,
    MiniXs,
    Unknown,
}

/// SHA-256 of known Gimzzy `larp.exe` builds.
const GIMZZY_EXE_HASHES: &[&str] = &[
    "F504E29C1908CF28B1495B0BB5BC071B02E81851592927A851A9BC174BE2CF35",
    "BFB65725E6D9DABD23823D4E81D6498323C5A98227FAEDBC4B05F1BD93132D64",
    // Gimzzy-Larp (UPDATED) build (21,451,776 bytes, Dec 2026)
    "0F73DE2FDE1E192316D83AE2CFADAFE957841A48D8D5537DD17424D26084A758",
];
/// SHA-256 of known LarpCity `larp.exe` builds (v1.3.0).
const LARPCITY_EXE_HASHES: &[&str] =
    &["486050EC3B81A4688138F298DB549116249FFE67E558EEB55B51638903C4115C"];
/// SHA-256 of known Vodka `vodka.exe` builds.
const VODKA_EXE_HASHES: &[&str] = &[
    // Vodka build (27,332,096 bytes, Dec 2026)
    "DE963401C671B865945313F6E2EC27B53EFCA6F6F5E51B63E091E5465159C471",
];

pub fn classify_runner(bin: &Path) -> RunnerKind {
    let exe = find_game_exe(bin);
    if let Some(exe) = &exe {
        if let Ok(hash) = file_sha256_hex(exe) {
            if GIMZZY_EXE_HASHES.contains(&hash.as_str()) {
                return RunnerKind::Gimzzy;
            }
            if LARPCITY_EXE_HASHES.contains(&hash.as_str()) {
                return RunnerKind::LarpCity;
            }
            if VODKA_EXE_HASHES.contains(&hash.as_str()) {
                return RunnerKind::Vodka;
            }
        }
    }
    // MiniXS / MiniVI executables are identified by file name.
    if let Some(exe) = &exe {
        let name = exe
            .file_name()
            .map(|n| n.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        if name.ends_with("minixs.exe") || name.ends_with("minivi.exe") {
            return RunnerKind::MiniXs;
        }
        if name.ends_with("vodka.exe") {
            return RunnerKind::Vodka;
        }
    }
    // Corroborate via the package BUILD.txt beside bin (LarpCity ships one).
    // Only reached with an unrecognised exe, so a known Gimzzy hash above
    // always wins; this catches LarpCity builds whose exe hash changed.
    if let Some(parent) = bin.parent() {
        if let Ok(text) = fs::read_to_string(parent.join("BUILD.txt")) {
            if text.to_lowercase().contains("larpcity") {
                return RunnerKind::LarpCity;
            }
        }
        // Legacy Gimzzy detection: if the parent folder starts with "Gimzzy-Larp",
        // classify as Gimzzy even when the exe hash is not in the known list.
        if parent
            .file_name()
            .map(|n| {
                n.to_string_lossy()
                    .to_lowercase()
                    .starts_with("gimzzy-larp")
            })
            .unwrap_or(false)
        {
            return RunnerKind::Gimzzy;
        }
        // Vodka detection: folder named "vodka-win64" or similar.
        if parent
            .file_name()
            .map(|n| n.to_string_lossy().to_lowercase().starts_with("vodka"))
            .unwrap_or(false)
        {
            return RunnerKind::Vodka;
        }
    }
    RunnerKind::Unknown
}

/// Read the configured controller slot, if one is stored in the bin folder.
pub fn get_controller_slot(bin: &Path) -> Option<u32> {
    let bin_path = get_game_bin(bin).ok()?;
    let text = fs::read_to_string(bin_path.join(SLOT_FILE_NAME)).ok()?;
    if (1..=3).contains(&text.len()) && text.bytes().all(|b| b.is_ascii_digit()) {
        if let Ok(value) = text.parse::<u32>() {
            if value <= 255 {
                return Some(value);
            }
        }
    }
    None
}

fn assert_embedded(bytes: &[u8], expected: &str, description: &str) -> Result<(), String> {
    if sha256_hex(bytes) != expected {
        return Err(format!(
            "{description} does not match the beta package. No files were changed."
        ));
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Install, update and restore
// ---------------------------------------------------------------------------

/// Folder in the bin folder for every file the installer moves aside.
pub const BACKUP_DIR: &str = "UnlockDE-backup";
/// Files the game had before the install. `restore` puts them back.
const ORIGINALS_DIR: &str = "original";
/// `<name>.backup-<id>` files that versions before 2.0.8-de.3 left in the bin folder.
const LEGACY_DIR: &str = "legacy";
const MANIFEST_FILE: &str = "install.txt";
const TRASH_PREFIX: &str = "trash-";
pub const DEFAULT_CONTROLLER_SLOT: u32 = 0;
/// Executables the installer can patch, in the order `restore` checks them.
const PATCHABLE_EXES: &[&str] = &["larp.exe", "vodka.exe", "MiniXS.exe", "MiniVI.exe"];

pub fn backup_dir(bin: &Path) -> PathBuf {
    bin.join(BACKUP_DIR)
}

fn originals_dir(bin: &Path) -> PathBuf {
    backup_dir(bin).join(ORIGINALS_DIR)
}

fn is_own_dll(hash: &str) -> bool {
    hash == EXPECTED_XINPUT_HASH || hash == EXPECTED_PROXY_HASH
}

fn file_name_of(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// What `install` or `restore` did: one line per file.
pub struct Report {
    pub lines: Vec<String>,
    pub backup_dir: PathBuf,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum InstallState {
    NotInstalled,
    /// Installed by this installer version.
    Current,
    /// Installed by an earlier version.
    Older,
}

/// Options of the last install in a bin folder.
pub struct Manifest {
    pub version: String,
    pub controller: bool,
}

pub fn read_manifest(bin: &Path) -> Option<Manifest> {
    let text = fs::read_to_string(backup_dir(bin).join(MANIFEST_FILE)).ok()?;
    let mut version = None;
    let mut controller = false;
    for line in text.lines() {
        match line.split_once('=') {
            Some(("version", v)) => version = Some(v.trim().to_string()),
            Some(("controller", v)) => controller = v.trim() == "1",
            _ => {}
        }
    }
    Some(Manifest {
        version: version?,
        controller,
    })
}

fn write_manifest(bin: &Path, controller: bool) -> Result<(), String> {
    let path = backup_dir(bin).join(MANIFEST_FILE);
    let text = format!(
        "version={}\ncontroller={}\n",
        env!("CARGO_PKG_VERSION"),
        u8::from(controller)
    );
    fs::write(&path, text).map_err(|e| format!("Cannot write {}: {e}", path.display()))
}

pub fn install_state(bin: &Path) -> InstallState {
    let Ok(bin) = get_game_bin(bin) else {
        return InstallState::NotInstalled;
    };
    if let Some(manifest) = read_manifest(&bin) {
        return if manifest.version == env!("CARGO_PKG_VERSION") {
            InstallState::Current
        } else {
            InstallState::Older
        };
    }
    let dll_is_ours = file_sha256_hex(&bin.join(DLL_NAME)).is_ok_and(|h| is_own_dll(&h));
    if dll_is_ours || has_controller_files(&bin) || !legacy_backups(&bin).is_empty() {
        InstallState::Older
    } else {
        InstallState::NotInstalled
    }
}

/// True when the folder has files from the "Install + controller" setup.
pub fn has_controller_files(bin: &Path) -> bool {
    let Ok(bin_path) = get_game_bin(bin) else {
        return false;
    };
    bin_path.join(COMPANION_NAME).is_file()
        || bin_path.join(SLOT_FILE_NAME).is_file()
        || file_sha256_hex(&bin_path.join(DLL_NAME)).is_ok_and(|h| h == EXPECTED_PROXY_HASH)
}

/// The original file name of a legacy backup: `larp.exe.backup-<id>` -> `larp.exe`.
fn legacy_base_name(name: &str) -> Option<&str> {
    let (base, id) = name.rsplit_once(".backup-")?;
    (id.len() == 32 && id.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))).then_some(base)
}

/// Backups that older installer versions left in the bin folder.
pub fn legacy_backups(bin: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(bin) else {
        return Vec::new();
    };
    let mut out: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file() && legacy_base_name(&file_name_of(p)).is_some())
        .collect();
    out.sort();
    out
}

/// Move `file` into `dir`. A taken name gets an id suffix.
fn move_into(file: &Path, dir: &Path) -> Result<PathBuf, String> {
    fs::create_dir_all(dir).map_err(|e| format!("Cannot create {}: {e}", dir.display()))?;
    let name = file_name_of(file);
    let mut dest = dir.join(&name);
    if dest.exists() {
        dest = dir.join(format!("{name}.{}", new_id()));
    }
    fs::rename(file, &dest)
        .map_err(|e| format!("Cannot move {} to {}: {e}", file.display(), dest.display()))?;
    Ok(dest)
}

/// Remove a file that this installer wrote. It moves into the backup folder
/// first, so a DLL that the running game holds open still leaves the bin folder.
fn discard(bin: &Path, file: &Path) -> Result<(), String> {
    let dir = backup_dir(bin);
    fs::create_dir_all(&dir).map_err(|e| format!("Cannot create {}: {e}", dir.display()))?;
    let trash = dir.join(format!("{TRASH_PREFIX}{}-{}", new_id(), file_name_of(file)));
    fs::rename(file, &trash).map_err(|e| format!("Cannot remove {}: {e}", file.display()))?;
    let _ = fs::remove_file(&trash);
    Ok(())
}

/// Delete trash that a running game kept locked during an earlier run, and
/// staged files that an interrupted run left in the bin folder.
fn empty_trash(bin: &Path) {
    if let Ok(entries) = fs::read_dir(backup_dir(bin)) {
        for entry in entries.flatten() {
            if entry
                .file_name()
                .to_string_lossy()
                .starts_with(TRASH_PREFIX)
            {
                let _ = fs::remove_file(entry.path());
            }
        }
    }
    if let Ok(entries) = fs::read_dir(bin) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.ends_with(".tmp") && (name.contains(".install-") || name.contains(".prepatch-"))
            {
                let _ = fs::remove_file(entry.path());
            }
        }
    }
}

/// Write `bytes` to `target` through a staged file in the same folder.
/// An existing file moves into `aside`, or is discarded when `aside` is None.
fn write_file(
    bin: &Path,
    target: &Path,
    bytes: &[u8],
    aside: Option<&Path>,
) -> Result<Option<PathBuf>, String> {
    let staged =
        target.with_file_name(format!("{}.install-{}.tmp", file_name_of(target), new_id()));
    fs::write(&staged, bytes).map_err(|e| format!("Cannot write {}: {e}", staged.display()))?;
    let mut moved = None;
    if target.exists() {
        let result = match aside {
            Some(dir) => move_into(target, dir).map(Some),
            None => discard(bin, target).map(|()| None),
        };
        match result {
            Ok(m) => moved = m,
            Err(e) => {
                let _ = fs::remove_file(&staged);
                return Err(e);
            }
        }
    }
    if let Err(e) = fs::rename(&staged, target) {
        let _ = fs::remove_file(&staged);
        if let Some(m) = &moved {
            let _ = fs::rename(m, target);
        }
        return Err(format!("Cannot install {}: {e}", target.display()));
    }
    Ok(moved)
}

/// Put one bundled DLL in place. A file from the game moves to the originals.
fn put_dll(bin: &Path, name: &str, bytes: &[u8]) -> Result<String, String> {
    let target = bin.join(name);
    let new_hash = sha256_hex(bytes);
    let old_hash = if target.is_file() {
        Some(file_sha256_hex(&target)?)
    } else {
        None
    };
    Ok(match old_hash {
        Some(old) if old == new_hash => format!("{name}: already up to date (SHA-256 {new_hash})"),
        Some(old) if is_own_dll(&old) => {
            write_file(bin, &target, bytes, None)?;
            format!("{name}: replaced the previous installer file\n  SHA-256 {old} -> {new_hash}")
        }
        Some(old) => {
            let saved = write_file(bin, &target, bytes, Some(&originals_dir(bin)))?;
            let saved = saved.map(|p| p.display().to_string()).unwrap_or_default();
            format!("{name}: installed, the game's file was moved to {saved}\n  SHA-256 {old} -> {new_hash}")
        }
        None => {
            write_file(bin, &target, bytes, None)?;
            format!("{name}: installed (SHA-256 {new_hash})")
        }
    })
}

/// Remove the companion DLL and slot file of the controller setup. Only
/// files this installer wrote are removed (matching hash or slot format).
fn remove_controller_files(bin: &Path) -> Result<Vec<String>, String> {
    let mut lines = Vec::new();
    let companion = bin.join(COMPANION_NAME);
    if companion.is_file() {
        if file_sha256_hex(&companion)? == EXPECTED_XINPUT_HASH {
            discard(bin, &companion)?;
            lines.push(format!("{COMPANION_NAME}: removed"));
        } else {
            lines.push(format!(
                "{COMPANION_NAME}: kept, this installer did not write it"
            ));
        }
    }
    let slot = bin.join(SLOT_FILE_NAME);
    if slot.is_file() {
        if get_controller_slot(bin).is_some() {
            discard(bin, &slot)?;
            lines.push(format!("{SLOT_FILE_NAME}: removed"));
        } else {
            lines.push(format!(
                "{SLOT_FILE_NAME}: kept, this installer did not write it"
            ));
        }
    }
    Ok(lines)
}

/// Patch kind that fits an exe name, for backups whose runner is unknown.
fn kind_for_name(name: &str) -> Option<ExeKind> {
    let lower = name.to_lowercase();
    match lower.as_str() {
        "larp.exe" | "vodka.exe" => Some(ExeKind::Larp { force: true }),
        "minixs.exe" | "minivi.exe" => Some(ExeKind::MiniXs),
        _ => None,
    }
}

/// Move old `<name>.backup-<id>` files into the backup folder. The newest
/// backup that holds the game's own file becomes the saved original.
fn migrate_legacy(bin: &Path) -> Result<Option<String>, String> {
    let mut files = legacy_backups(bin);
    if files.is_empty() {
        return Ok(None);
    }
    files.sort_by_key(|p| std::cmp::Reverse(fs::metadata(p).and_then(|m| m.modified()).ok()));
    let originals = originals_dir(bin);
    let mut kept = 0;
    for file in &files {
        let name = file_name_of(file);
        let base = legacy_base_name(&name).unwrap_or(&name).to_string();
        let saved = originals.join(&base);
        let is_original = !saved.exists()
            && if base == DLL_NAME {
                file_sha256_hex(file).is_ok_and(|h| !is_own_dll(&h))
            } else {
                kind_for_name(&base)
                    .is_some_and(|kind| fs::read(file).is_ok_and(|b| exe_is_pristine(kind, &b)))
            };
        if is_original {
            fs::create_dir_all(&originals)
                .map_err(|e| format!("Cannot create {}: {e}", originals.display()))?;
            fs::rename(file, &saved).map_err(|e| format!("Cannot move {}: {e}", file.display()))?;
            kept += 1;
        } else {
            move_into(file, &backup_dir(bin).join(LEGACY_DIR))?;
        }
    }
    Ok(Some(format!(
        "Moved {} old backup files from the game folder into {BACKUP_DIR} ({kept} kept as originals)",
        files.len()
    )))
}

/// Patch the game exe when this runner needs it.
fn patch_game_exe(bin: &Path) -> Option<String> {
    let (exe, kind) = exe_patch_kind(bin)?;
    let name = file_name_of(&exe);
    Some(match patch_exe_file(bin, &exe, kind) {
        Ok(r) if r.already_patched => {
            format!("{name}: already patched (SHA-256 {})", r.sha256_after)
        }
        Ok(r) => format!(
            "{name}: patched{}\n  SHA-256 {} -> {}",
            r.backup
                .map(|p| format!(", the unpatched exe was saved to {}", p.display()))
                .unwrap_or_default(),
            r.sha256_before,
            r.sha256_after
        ),
        // The Gimzzy runner is unlocked by the DLL alone.
        Err(_) if classify_runner(bin) == RunnerKind::Gimzzy => return None,
        Err(e) => format!("{name}: not patched. {e}"),
    })
}

/// Install or update the unlocker in a bin folder.
pub fn install(bin: &Path, controller: bool) -> Result<Report, String> {
    let bin = get_game_bin(bin)?;
    assert_embedded(ORIGINAL_DLL, EXPECTED_XINPUT_HASH, "The bundled unlocker")?;
    assert_embedded(
        PROXY_DLL,
        EXPECTED_PROXY_HASH,
        "The bundled controller proxy",
    )?;
    let dir = backup_dir(&bin);
    fs::create_dir_all(&dir).map_err(|e| format!("Cannot create {}: {e}", dir.display()))?;
    empty_trash(&bin);
    let mut lines = Vec::new();
    lines.extend(migrate_legacy(&bin)?);
    if controller {
        // The proxy forwards to the companion, so the companion goes first.
        lines.push(put_dll(&bin, COMPANION_NAME, ORIGINAL_DLL)?);
        if get_controller_slot(&bin).is_none() {
            let slot = bin.join(SLOT_FILE_NAME);
            let aside = slot.is_file().then(|| originals_dir(&bin));
            let value = DEFAULT_CONTROLLER_SLOT.to_string();
            write_file(&bin, &slot, value.as_bytes(), aside.as_deref())?;
            lines.push(format!("{SLOT_FILE_NAME}: set to joystick {value}"));
        }
        lines.push(put_dll(&bin, DLL_NAME, PROXY_DLL)?);
    } else {
        lines.push(put_dll(&bin, DLL_NAME, ORIGINAL_DLL)?);
        lines.extend(remove_controller_files(&bin)?);
    }
    lines.extend(patch_game_exe(&bin));
    write_manifest(&bin, controller)?;
    Ok(Report {
        lines,
        backup_dir: dir,
    })
}

/// True when the install recorded in this folder is no longer complete,
/// for example after a game or launcher update replaced a file.
pub fn needs_repair(bin: &Path) -> bool {
    let Ok(bin) = get_game_bin(bin) else {
        return false;
    };
    let Some(manifest) = read_manifest(&bin) else {
        return false;
    };
    let has = |name: &str, hash: &str| file_sha256_hex(&bin.join(name)).is_ok_and(|h| h == hash);
    let dll = if manifest.controller {
        EXPECTED_PROXY_HASH
    } else {
        EXPECTED_XINPUT_HASH
    };
    if !has(DLL_NAME, dll) || (manifest.controller && !has(COMPANION_NAME, EXPECTED_XINPUT_HASH)) {
        return true;
    }
    exe_patch_kind(&bin).is_some_and(|(exe, kind)| {
        fs::read(&exe).is_ok_and(|b| matches!(patched_exe_bytes(kind, &b), Ok(Some(_))))
    })
}

/// Why the game exe cannot be patched, when it needs a patch and this
/// version does not support its build. None when it is patched or needs none.
pub fn exe_patch_error(bin: &Path) -> Option<String> {
    let bin = get_game_bin(bin).ok()?;
    let (exe, kind) = exe_patch_kind(&bin)?;
    if classify_runner(&bin) == RunnerKind::Gimzzy {
        return None;
    }
    let bytes = fs::read(&exe).ok()?;
    patched_exe_bytes(kind, &bytes)
        .err()
        .map(|e| format!("{}: {e}", file_name_of(&exe)))
}

/// Undo the install: put back the saved originals and remove the installer's files.
pub fn restore(bin: &Path) -> Result<Report, String> {
    let bin = get_game_bin(bin)?;
    let dir = backup_dir(&bin);
    let originals = originals_dir(&bin);
    // Without the manifest a running watcher no longer repairs this folder.
    let _ = fs::remove_file(dir.join(MANIFEST_FILE));
    empty_trash(&bin);
    let mut lines = Vec::new();
    lines.extend(migrate_legacy(&bin)?);
    for name in PATCHABLE_EXES {
        match restore_exe_original(&bin, name).map_err(|e| format!("{name}: {e}"))? {
            ExeRestore::NoOriginal => {}
            ExeRestore::Restored(r) => {
                lines.push(format!("{name}: original put back (SHA-256 {})", r.sha256_after))
            }
            ExeRestore::Stale => lines.push(format!(
                "{name}: kept, the game updated it after the install. The older saved original moved to {BACKUP_DIR}\\{LEGACY_DIR}"
            )),
        }
    }
    if let Some((exe, kind)) = exe_patch_kind(&bin) {
        if fs::read(&exe).is_ok_and(|b| matches!(patched_exe_bytes(kind, &b), Ok(None))) {
            lines.push(format!(
                "{}: still patched, {BACKUP_DIR} has no saved original",
                file_name_of(&exe)
            ));
        }
    }
    let dll = bin.join(DLL_NAME);
    if file_sha256_hex(&dll).is_ok_and(|h| is_own_dll(&h)) {
        discard(&bin, &dll)?;
        lines.push(format!("{DLL_NAME}: removed"));
    }
    lines.extend(remove_controller_files(&bin)?);
    // Put back every other saved original whose place is now free.
    if let Ok(entries) = fs::read_dir(&originals) {
        for entry in entries.flatten() {
            let target = bin.join(entry.file_name());
            if !target.exists() {
                fs::rename(entry.path(), &target)
                    .map_err(|e| format!("Cannot put back {}: {e}", target.display()))?;
                lines.push(format!(
                    "{}: the game's original file put back",
                    file_name_of(&target)
                ));
            }
        }
    }
    let _ = fs::remove_dir(&originals);
    let _ = fs::remove_dir(&dir);
    if lines.is_empty() {
        lines.push("Nothing to restore: no files from this installer were found.".to_string());
    }
    Ok(Report {
        lines,
        backup_dir: dir,
    })
}

/// Per-user settings folder: %APPDATA%\UnlockDE
pub fn app_dir() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|dir| PathBuf::from(dir).join("UnlockDE"))
}

fn saved_bin_file() -> Option<PathBuf> {
    app_dir().map(|dir| dir.join(SAVED_BIN_FILE))
}

/// Remember `bin` for the next start. Failure only means it is not remembered.
pub fn save_game_bin(bin: &Path) {
    if let Some(file) = saved_bin_file() {
        let _ = save_game_bin_at(&file, bin);
    }
}

/// Forget the remembered game folder.
pub fn forget_game_bin() {
    if let Some(file) = saved_bin_file() {
        let _ = fs::remove_file(file);
    }
}

/// The remembered game folder, if it still holds a supported game.
pub fn load_saved_game_bin() -> Option<PathBuf> {
    load_game_bin_at(&saved_bin_file()?)
}

fn save_game_bin_at(file: &Path, bin: &Path) -> Result<(), String> {
    let text = bin
        .to_str()
        .ok_or("The folder path is not valid Unicode.")?;
    if let Some(dir) = file.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("Cannot create {}: {e}", dir.display()))?;
    }
    fs::write(file, text).map_err(|e| format!("Cannot write {}: {e}", file.display()))
}

fn load_game_bin_at(file: &Path) -> Option<PathBuf> {
    let text = fs::read_to_string(file).ok()?;
    get_game_bin(Path::new(text.trim())).ok()
}

// ---------------------------------------------------------------------------
// LarpCity larp.exe license patch
// ---------------------------------------------------------------------------

/// File name of the LarpCity emulator executable patched below.
const LARP_EXE_NAME: &str = "larp.exe";

/// (unpatched, patched) byte patterns for LarpCity v1.3.0 `larp.exe`.
///
/// The emulator's store layer hands out license results whose validity is a
/// pointer to one of two static license objects: the valid one, and the
/// invalid one ("store call: offline" — the emulator is offline, so no
/// product is ever in its local catalog). `is_license_valid` accepts only
/// the valid object. Each pair below retargets one `lea` that loads the
/// invalid object so it loads the valid one instead; the last pair replaces
/// `is_license_valid` with an unconditional `mov al, 1; ret`. Every pattern
/// must occur exactly once in the target binary.
const LARP_PATCH_SITES: &[(&[u8], &[u8])] = &[
    // license_for_package: undecided license tag -> valid tag.
    (
        &[0x48, 0x8D, 0x3D, 0xD1, 0xEE, 0x79, 0x00],
        &[0x48, 0x8D, 0x3D, 0x69, 0xEC, 0x79, 0x00],
    ),
    // license_for_package: missing package id -> valid tag.
    (
        &[0x48, 0x8D, 0x3D, 0xBD, 0xEE, 0x79, 0x00],
        &[0x48, 0x8D, 0x3D, 0x55, 0xEC, 0x79, 0x00],
    ),
    // license_for_package: package id mismatch -> valid tag.
    (
        &[0x48, 0x8D, 0x3D, 0xB4, 0xEE, 0x79, 0x00],
        &[0x48, 0x8D, 0x3D, 0x4C, 0xEC, 0x79, 0x00],
    ),
    // license_for_durables: shared completion tail -> valid tag.
    (
        &[0x48, 0x8D, 0x0D, 0xA1, 0xEB, 0x79, 0x00],
        &[0x48, 0x8D, 0x0D, 0x39, 0xE9, 0x79, 0x00],
    ),
    // is_license_valid: always return true.
    (
        &[
            0x48, 0x8D, 0x05, 0xA2, 0xF4, 0x79, 0x00, 0x48, 0x39, 0xC2, 0x0F, 0x94, 0xC0, 0xC3,
        ],
        &[
            0xB0, 0x01, 0xC3, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90,
        ],
    ),
];

// ---------------------------------------------------------------------------
// MiniXS / MiniVI exe license patch
// ---------------------------------------------------------------------------
/// (unpatched, patched) byte patterns for MiniXS/MiniVI v2.2.1
/// executables. The license object scheme is unchanged, but the compiler
/// merged the three license_for_package branches into one `cmovne` selection,
/// so this build has two sites instead of four. Each pair must occur exactly
/// once in the target binary.
const MINIXS_PATCH_SITES_V221: &[(&[u8], &[u8])] = &[
    // xstore: license_for_package offline tag -> valid tag.
    (
        &[0x48, 0x8D, 0x15, 0x57, 0xD7, 0xFB, 0x00],
        &[0x48, 0x8D, 0x15, 0xDA, 0xD4, 0xFB, 0x00],
    ),
    // xstore: license_for_durables completion tail -> valid tag.
    (
        &[0x48, 0x8D, 0x0D, 0x42, 0xB1, 0xFB, 0x00],
        &[0x48, 0x8D, 0x0D, 0xC5, 0xAE, 0xFB, 0x00],
    ),
];

/// (unpatched, patched) byte patterns for MiniXS/MiniVI v2.1.2
/// executables. The xstore layer hands out license results whose validity
/// is a pointer to one of two static license objects: the valid one and the
/// invalid one ("store call: offline"). `is_license_valid` accepts only the
/// valid object. Each pair below retargets one `lea` that loads the invalid
/// object so it loads the valid one instead; every pattern must occur exactly
/// once in the target binary.
const MINIXS_PATCH_SITES_V212: &[(&[u8], &[u8])] = &[
    // xstore: undecided license tag -> valid tag.
    (
        &[0x48, 0x8D, 0x3D, 0x69, 0xAE, 0xEB, 0x00],
        &[0x48, 0x8D, 0x3D, 0xFE, 0xAB, 0xEB, 0x00],
    ),
    // xstore: missing package id -> valid tag.
    (
        &[0x48, 0x8D, 0x3D, 0x55, 0xAE, 0xEB, 0x00],
        &[0x48, 0x8D, 0x3D, 0xEA, 0xAB, 0xEB, 0x00],
    ),
    // xstore: package id mismatch -> valid tag.
    (
        &[0x48, 0x8D, 0x3D, 0x4C, 0xAE, 0xEB, 0x00],
        &[0x48, 0x8D, 0x3D, 0xE1, 0xAB, 0xEB, 0x00],
    ),
    // xstore: durables completion tail -> valid tag.
    (
        &[0x48, 0x8D, 0x0D, 0x39, 0xAB, 0xEB, 0x00],
        &[0x48, 0x8D, 0x0D, 0xCE, 0xA8, 0xEB, 0x00],
    ),
];

/// Same layout for MiniXS/MiniVI v2.1.1 executables.
const MINIXS_PATCH_SITES_V211: &[(&[u8], &[u8])] = &[
    // xstore: undecided license tag -> valid tag.
    (
        &[0x48, 0x8D, 0x3D, 0xB1, 0xC8, 0xF0, 0x00],
        &[0x48, 0x8D, 0x3D, 0x46, 0xC6, 0xF0, 0x00],
    ),
    // xstore: missing package id -> valid tag.
    (
        &[0x48, 0x8D, 0x3D, 0x9D, 0xC8, 0xF0, 0x00],
        &[0x48, 0x8D, 0x3D, 0x32, 0xC6, 0xF0, 0x00],
    ),
    // xstore: package id mismatch -> valid tag.
    (
        &[0x48, 0x8D, 0x3D, 0x94, 0xC8, 0xF0, 0x00],
        &[0x48, 0x8D, 0x3D, 0x29, 0xC6, 0xF0, 0x00],
    ),
    // xstore: durables completion tail -> valid tag.
    (
        &[0x48, 0x8D, 0x0D, 0x81, 0xC5, 0xF0, 0x00],
        &[0x48, 0x8D, 0x0D, 0x16, 0xC3, 0xF0, 0x00],
    ),
];

/// Supported MiniXS/MiniVI builds, newest first. Each entry is a complete set
/// of patch sites for one build; the set whose patterns all match the target
/// binary is used.
const MINIXS_PATCH_SETS: &[&[(&[u8], &[u8])]] = &[
    MINIXS_PATCH_SITES_V221,
    MINIXS_PATCH_SITES_V212,
    MINIXS_PATCH_SITES_V211,
];

/// Patch state of a bin folder's `larp.exe`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LarpExeState {
    /// No `larp.exe` in the bin folder.
    NoExe,
    /// A supported, unpatched LarpCity `larp.exe`.
    Unpatched,
    /// A supported LarpCity `larp.exe` with all patches applied.
    Patched,
    /// Anything else (foreign, partly patched, unreadable).
    Other,
}

/// Patch state of a bin folder's `MiniXS.exe` / `MiniVI.exe`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MiniXsExeState {
    /// No `MiniXS.exe` / `MiniVI.exe` in the bin folder.
    NoExe,
    /// A supported, unpatched MiniXS/MiniVI executable.
    Unpatched,
    /// A supported MiniXS/MiniVI executable with all patches applied.
    Patched,
    /// Anything else (foreign, partly patched, unreadable).
    Other,
}

#[derive(Debug)]
pub enum LarpPatchError {
    NoExe,
    MissingSite(usize),
    AmbiguousSite(usize),
    MixedState,
    NoBackup,
    Message(String),
}

impl std::fmt::Display for LarpPatchError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LarpPatchError::NoExe => write!(
                f,
                "No larp.exe was found in the selected bin folder. No files were changed."
            ),
            LarpPatchError::MissingSite(i) => write!(
                f,
                "larp.exe does not match the supported LarpCity build (patch site {} not found). No files were changed.",
                i + 1
            ),
            LarpPatchError::AmbiguousSite(i) => write!(
                f,
                "larp.exe is not in a recognised state (patch site {} is ambiguous). No files were changed.",
                i + 1
            ),
            LarpPatchError::MixedState => write!(
                f,
                "larp.exe is only partly patched. Restore the original larp.exe from a backup, then patch again. No files were changed."
            ),
            LarpPatchError::NoBackup => write!(
                f,
                "No original exe was saved by this installer in the selected bin folder. No files were changed."
            ),
            LarpPatchError::Message(m) => write!(f, "{m}"),
        }
    }
}

impl std::error::Error for LarpPatchError {}

/// Outcome of patching or restoring `larp.exe`.
pub struct LarpPatchReport {
    pub exe: PathBuf,
    /// Backup created by this operation, if any.
    pub backup: Option<PathBuf>,
    /// True when the exe was already patched (nothing written).
    pub already_patched: bool,
    pub sha256_before: String,
    pub sha256_after: String,
}

fn find_pattern_offsets(haystack: &[u8], needle: &[u8]) -> Vec<usize> {
    if needle.is_empty() || needle.len() > haystack.len() {
        return Vec::new();
    }
    haystack
        .windows(needle.len())
        .enumerate()
        .filter_map(|(i, w)| (w == needle).then_some(i))
        .collect()
}

enum SiteState {
    Original(usize),
    Patched,
    Skipped,
}

/// Classify each patch site in `bytes`; the first unrecognised site errors.
fn classify_sites(bytes: &[u8]) -> Result<Vec<SiteState>, LarpPatchError> {
    let mut states = Vec::with_capacity(LARP_PATCH_SITES.len());
    for (i, (orig, patched)) in LARP_PATCH_SITES.iter().enumerate() {
        let orig_hits = find_pattern_offsets(bytes, orig);
        let patched_hits = find_pattern_offsets(bytes, patched);
        match (orig_hits.len(), patched_hits.len()) {
            (1, 0) => states.push(SiteState::Original(orig_hits[0])),
            (0, 1) => states.push(SiteState::Patched),
            (0, 0) => return Err(LarpPatchError::MissingSite(i)),
            _ => return Err(LarpPatchError::AmbiguousSite(i)),
        }
    }
    Ok(states)
}

/// Find the `is_license_valid` function pattern
/// (`lea rax,[rip+disp32]; cmp rdx,rax; sete al; ret`).
/// Returns the file offset of the `lea rax,[rip+disp]` instruction if found.
fn find_is_license_valid(bytes: &[u8]) -> Option<usize> {
    for (i, w) in bytes.windows(14).enumerate() {
        // 48 8D 05 XX XX XX XX 48 39 C2 0F 94 C0 C3
        if w[0] == 0x48
            && w[1] == 0x8D
            && w[2] == 0x05
            && w[7] == 0x48
            && w[8] == 0x39
            && w[9] == 0xC2
            && w[10] == 0x0F
            && w[11] == 0x94
            && w[12] == 0xC0
            && w[13] == 0xC3
        {
            return Some(i);
        }
    }
    None
}

/// Find an already-applied `is_license_valid` override
/// (`B0 01 C3` + NOP padding). Returns the file offset of the
/// `mov al,1; ret` sequence if found.
fn find_is_license_valid_override(bytes: &[u8]) -> Option<usize> {
    for (i, w) in bytes.windows(8).enumerate() {
        if w[0] == 0xB0
            && w[1] == 0x01
            && w[2] == 0xC3
            && w[3] == 0x90
            && w[4] == 0x90
            && w[5] == 0x90
            && w[6] == 0x90
            && w[7] == 0x90
        {
            return Some(i);
        }
    }
    None
}

/// Lenient classify for forced patching: missing/ambiguous sites are skipped.
fn classify_sites_force(bytes: &[u8]) -> Vec<SiteState> {
    let mut states = Vec::with_capacity(LARP_PATCH_SITES.len());
    for (orig, patched) in LARP_PATCH_SITES.iter() {
        let orig_hits = find_pattern_offsets(bytes, orig);
        let patched_hits = find_pattern_offsets(bytes, patched);
        match (orig_hits.len(), patched_hits.len()) {
            (1, 0) => states.push(SiteState::Original(orig_hits[0])),
            (0, 1) => states.push(SiteState::Patched),
            _ => states.push(SiteState::Skipped),
        }
    }
    states
}

/// Resolve a user folder to its bin folder, falling back to the folder
/// itself when validation fails (e.g. the exe was already deleted, but a
/// backup still needs restoring). Callers then report the specific
/// `larp.exe`/backup problem instead of a generic folder error.
pub fn resolve_bin(bin: &Path) -> PathBuf {
    get_game_bin(bin).unwrap_or_else(|_| bin.to_path_buf())
}

fn larp_exe_path(bin_path: &Path) -> Result<PathBuf, LarpPatchError> {
    let exe = bin_path.join(LARP_EXE_NAME);
    if exe.is_file() {
        return Ok(exe);
    }
    let vodka = bin_path.join("vodka.exe");
    if vodka.is_file() {
        return Ok(vodka);
    }
    Err(LarpPatchError::NoExe)
}

fn minixs_exe_path(bin: &Path) -> Option<PathBuf> {
    ["MiniXS.exe", "MiniVI.exe"]
        .iter()
        .map(|n| bin.join(n))
        .find(|p| p.is_file())
}

/// Replace the exe contents with `new_bytes` (whose SHA-256 must be `expected_hash`).
fn swap_exe_bytes(exe: &Path, new_bytes: &[u8], expected_hash: &str) -> Result<(), LarpPatchError> {
    let id = new_id();
    let dir = exe.parent().unwrap_or_else(|| Path::new("."));
    let exe_name = exe
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(LARP_EXE_NAME);
    let staged = dir.join(format!("{exe_name}.install-{id}.tmp"));
    // The old exe leaves through the backup folder, so a locked leftover
    // never stays in the bin folder.
    let trash = backup_dir(dir).join(format!("{TRASH_PREFIX}{id}-{exe_name}"));
    let ctx = |what: &str, e: std::io::Error| {
        LarpPatchError::Message(format!("Cannot {what} {}: {e}", exe.display()))
    };
    let result = (|| -> Result<(), LarpPatchError> {
        fs::create_dir_all(backup_dir(dir)).map_err(|e| ctx("prepare the backup folder for", e))?;
        fs::write(&staged, new_bytes).map_err(|e| ctx("write the updated exe", e))?;
        let staged_hash =
            sha256_hex(&fs::read(&staged).map_err(|e| ctx("verify the updated exe", e))?);
        if staged_hash != expected_hash {
            return Err(LarpPatchError::Message(format!(
                "The updated {} did not verify. The original was kept.",
                exe.display()
            )));
        }
        fs::rename(exe, &trash).map_err(|e| ctx("replace (close the game first)", e))?;
        if let Err(e) = fs::rename(&staged, exe) {
            let _ = fs::rename(&trash, exe);
            return Err(ctx("replace", e));
        }
        let _ = fs::remove_file(&trash);
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&staged);
    }
    result
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum ExeKind {
    /// larp.exe or vodka.exe. `force` skips sites that are not found.
    Larp {
        force: bool,
    },
    MiniXs,
}

/// The game exe that gets a license patch, and how to patch it.
fn exe_patch_kind(bin: &Path) -> Option<(PathBuf, ExeKind)> {
    let runner = classify_runner(bin);
    let larp_state = larp_exe_state(bin);
    if matches!(
        runner,
        RunnerKind::LarpCity | RunnerKind::Gimzzy | RunnerKind::Vodka
    ) || matches!(larp_state, LarpExeState::Unpatched | LarpExeState::Other)
    {
        let exe = larp_exe_path(bin).ok()?;
        let force = matches!(runner, RunnerKind::Gimzzy | RunnerKind::Vodka)
            || larp_state == LarpExeState::Other;
        return Some((exe, ExeKind::Larp { force }));
    }
    if runner == RunnerKind::MiniXs || minixs_exe_state(bin) == MiniXsExeState::Unpatched {
        return minixs_exe_path(bin).map(|exe| (exe, ExeKind::MiniXs));
    }
    None
}

/// Patched bytes of `bytes`, or None when the exe is already patched.
fn larp_patched_bytes(bytes: &[u8], force: bool) -> Result<Option<Vec<u8>>, LarpPatchError> {
    let states = if force {
        classify_sites_force(bytes)
    } else {
        classify_sites(bytes)?
    };
    if states.iter().all(|s| matches!(s, SiteState::Patched)) {
        return Ok(None);
    }
    if !force && !states.iter().all(|s| matches!(s, SiteState::Original(_))) {
        return Err(LarpPatchError::MixedState);
    }
    let mut patched = bytes.to_vec();
    let mut patched_count = 0usize;
    for (state, (_, repl)) in states.iter().zip(LARP_PATCH_SITES.iter()) {
        if let SiteState::Original(offset) = state {
            patched[*offset..*offset + repl.len()].copy_from_slice(repl);
            patched_count += 1;
        }
    }
    if patched_count == 0 && force {
        // Fallback: an `is_license_valid`-style function
        // (`lea rax,[rip+disp]; cmp rdx,rax; sete al; ret`) becomes
        // `mov al,1; ret`, so every license is accepted.
        if let Some(off) = find_is_license_valid(&patched) {
            const OVERRIDE: &[u8] = &[0xB0, 0x01, 0xC3, 0x90, 0x90, 0x90, 0x90, 0x90];
            patched[off..off + OVERRIDE.len()].copy_from_slice(OVERRIDE);
            patched_count = 1;
        } else if find_is_license_valid_override(bytes).is_some() {
            return Ok(None);
        }
    }
    if patched_count == 0 {
        return Err(LarpPatchError::Message(
            "No patchable sites found. The binary may not be compatible with this patcher."
                .to_string(),
        ));
    }
    Ok(Some(patched))
}

/// Patched bytes of a MiniXS/MiniVI exe, or None when it is already patched.
fn minixs_patched_bytes(bytes: &[u8]) -> Result<Option<Vec<u8>>, LarpPatchError> {
    let (set_index, states) = classify_minxs_sites(bytes)?;
    if states.iter().all(|s| matches!(s, SiteState::Patched)) {
        return Ok(None);
    }
    if !states.iter().all(|s| matches!(s, SiteState::Original(_))) {
        return Err(LarpPatchError::MixedState);
    }
    let mut patched = bytes.to_vec();
    for (state, (_, repl)) in states.iter().zip(MINIXS_PATCH_SETS[set_index].iter()) {
        if let SiteState::Original(offset) = state {
            patched[*offset..*offset + repl.len()].copy_from_slice(repl);
        }
    }
    Ok(Some(patched))
}

fn patched_exe_bytes(kind: ExeKind, bytes: &[u8]) -> Result<Option<Vec<u8>>, LarpPatchError> {
    match kind {
        ExeKind::Larp { force } => larp_patched_bytes(bytes, force),
        ExeKind::MiniXs => minixs_patched_bytes(bytes),
    }
}

/// True for an exe with none of this installer's patches.
fn exe_is_pristine(kind: ExeKind, bytes: &[u8]) -> bool {
    let all_original =
        |states: &[SiteState]| states.iter().all(|s| matches!(s, SiteState::Original(_)));
    match kind {
        ExeKind::Larp { force: false } => classify_sites(bytes).is_ok_and(|s| all_original(&s)),
        ExeKind::Larp { force: true } => {
            find_is_license_valid(bytes).is_some()
                && !classify_sites_force(bytes)
                    .iter()
                    .any(|s| matches!(s, SiteState::Patched))
        }
        ExeKind::MiniXs => classify_minxs_sites(bytes).is_ok_and(|(_, s)| all_original(&s)),
    }
}

/// Patch an exe file. A pristine exe is saved as the original first. Any
/// other state is kept as a plain backup when no original is saved yet.
fn patch_exe_file(
    bin: &Path,
    exe: &Path,
    kind: ExeKind,
) -> Result<LarpPatchReport, LarpPatchError> {
    let message = |what: &str, path: &Path, e: std::io::Error| {
        LarpPatchError::Message(format!("Cannot {what} {}: {e}", path.display()))
    };
    let bytes = fs::read(exe).map_err(|e| message("read", exe, e))?;
    let sha256_before = sha256_hex(&bytes);
    let Some(patched) = patched_exe_bytes(kind, &bytes)? else {
        return Ok(LarpPatchReport {
            exe: exe.to_path_buf(),
            backup: None,
            already_patched: true,
            sha256_after: sha256_before.clone(),
            sha256_before,
        });
    };
    let name = file_name_of(exe);
    let saved = originals_dir(bin).join(&name);
    let backup = if exe_is_pristine(kind, &bytes) {
        Some(saved)
    } else if !saved.exists() {
        Some(backup_dir(bin).join(format!("{name}.{}", new_id())))
    } else {
        None
    };
    if let Some(path) = &backup {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir).map_err(|e| message("create", dir, e))?;
        }
        fs::write(path, &bytes).map_err(|e| message("save", path, e))?;
    }
    let sha256_after = sha256_hex(&patched);
    swap_exe_bytes(exe, &patched, &sha256_after)?;
    Ok(LarpPatchReport {
        exe: exe.to_path_buf(),
        backup,
        already_patched: false,
        sha256_before,
        sha256_after,
    })
}

/// Patch `larp.exe` (or `vodka.exe`) so the runner reports every package and
/// durable as owned. The unpatched exe is saved in the backup folder first.
/// When `force` is true, missing or ambiguous patch sites are skipped
/// instead of failing (for custom/unsupported builds).
pub fn patch_larpcity_exe(bin: &Path, force: bool) -> Result<LarpPatchReport, LarpPatchError> {
    let bin_path = resolve_bin(bin);
    let exe = larp_exe_path(&bin_path)?;
    patch_exe_file(&bin_path, &exe, ExeKind::Larp { force })
}

/// Patch `MiniXS.exe` / `MiniVI.exe` so the xstore layer hands out valid
/// license objects. Refuses anything that is not a supported build or state.
pub fn patch_minixs_exe(bin: &Path) -> Result<LarpPatchReport, LarpPatchError> {
    let Ok(bin_path) = get_game_bin(bin) else {
        return Err(LarpPatchError::NoExe);
    };
    let exe = minixs_exe_path(&bin_path).ok_or(LarpPatchError::NoExe)?;
    patch_exe_file(&bin_path, &exe, ExeKind::MiniXs)
}

enum ExeRestore {
    NoOriginal,
    Restored(LarpPatchReport),
    /// The current exe is not the one the installer made from the saved
    /// original: the game was updated after the install. It is kept.
    Stale,
}

/// Put back the saved original of one exe, but only over the exe that the
/// installer made from it. That never downgrades an updated game.
fn restore_exe_original(bin: &Path, name: &str) -> Result<ExeRestore, LarpPatchError> {
    let saved = originals_dir(bin).join(name);
    if !saved.is_file() {
        return Ok(ExeRestore::NoOriginal);
    }
    let read = |path: &Path| {
        fs::read(path)
            .map_err(|e| LarpPatchError::Message(format!("Cannot read {}: {e}", path.display())))
    };
    let pristine = read(&saved)?;
    let sha256_after = sha256_hex(&pristine);
    let exe = bin.join(name);
    let sha256_before = if exe.is_file() {
        let current = read(&exe)?;
        let made_from_saved = current == pristine
            || kind_for_name(name).is_some_and(
                |kind| matches!(patched_exe_bytes(kind, &pristine), Ok(Some(p)) if p == current),
            );
        if !made_from_saved {
            move_into(&saved, &backup_dir(bin).join(LEGACY_DIR))
                .map_err(LarpPatchError::Message)?;
            return Ok(ExeRestore::Stale);
        }
        if current != pristine {
            swap_exe_bytes(&exe, &pristine, &sha256_after)?;
        }
        sha256_hex(&current)
    } else {
        fs::write(&exe, &pristine)
            .map_err(|e| LarpPatchError::Message(format!("Cannot write {}: {e}", exe.display())))?;
        String::new()
    };
    let _ = fs::remove_file(&saved);
    Ok(ExeRestore::Restored(LarpPatchReport {
        exe,
        backup: None,
        already_patched: false,
        sha256_before,
        sha256_after,
    }))
}

fn restore_first_exe(bin: &Path, names: &[&str]) -> Result<LarpPatchReport, LarpPatchError> {
    let bin_path = resolve_bin(bin);
    migrate_legacy(&bin_path).map_err(LarpPatchError::Message)?;
    for name in names {
        match restore_exe_original(&bin_path, name)? {
            ExeRestore::NoOriginal => {}
            ExeRestore::Restored(report) => return Ok(report),
            ExeRestore::Stale => {
                return Err(LarpPatchError::Message(format!(
                    "{name} was updated after the install, so the saved original is older. The current {name} was kept."
                )))
            }
        }
    }
    Err(LarpPatchError::NoBackup)
}

/// Restore the saved original `larp.exe` (or `vodka.exe`).
pub fn restore_larp_exe_backup(bin: &Path) -> Result<LarpPatchReport, LarpPatchError> {
    restore_first_exe(bin, &["larp.exe", "vodka.exe"])
}

/// Restore the saved original `MiniXS.exe` / `MiniVI.exe`.
pub fn restore_minixs_backup(bin: &Path) -> Result<LarpPatchReport, LarpPatchError> {
    restore_first_exe(bin, &["MiniXS.exe", "MiniVI.exe"])
}

/// Patch state of a bin folder's `larp.exe` (no writes).
pub fn larp_exe_state(bin: &Path) -> LarpExeState {
    let Ok(bin_path) = get_game_bin(bin) else {
        return LarpExeState::NoExe;
    };
    let exe = bin_path.join(LARP_EXE_NAME);
    if !exe.is_file() {
        return LarpExeState::NoExe;
    }
    let Ok(bytes) = fs::read(&exe) else {
        return LarpExeState::Other;
    };
    match classify_sites(&bytes) {
        Ok(states) if states.iter().all(|s| matches!(s, SiteState::Patched)) => {
            LarpExeState::Patched
        }
        Ok(states) if states.iter().all(|s| matches!(s, SiteState::Original(_))) => {
            LarpExeState::Unpatched
        }
        _ => LarpExeState::Other,
    }
}

/// Patch state of a bin folder's `MiniXS.exe` / `MiniVI.exe` (no writes).
pub fn minixs_exe_state(bin: &Path) -> MiniXsExeState {
    let Ok(bin_path) = get_game_bin(bin) else {
        return MiniXsExeState::NoExe;
    };
    let Some(exe) = minixs_exe_path(&bin_path) else {
        return MiniXsExeState::NoExe;
    };
    let Ok(bytes) = fs::read(&exe) else {
        return MiniXsExeState::Other;
    };
    match classify_minxs_sites(&bytes) {
        Ok((_, states)) if states.iter().all(|s| matches!(s, SiteState::Patched)) => {
            MiniXsExeState::Patched
        }
        Ok((_, states)) if states.iter().all(|s| matches!(s, SiteState::Original(_))) => {
            MiniXsExeState::Unpatched
        }
        _ => MiniXsExeState::Other,
    }
}

/// Classify each MiniXS patch site in `bytes`, returning the supported build
/// set that matched and the state of every site in it. Sets are tried in
/// order; a set only applies when all of its sites are recognised.
fn classify_minxs_sites(bytes: &[u8]) -> Result<(usize, Vec<SiteState>), LarpPatchError> {
    let mut first_ambiguous = None;
    for (set_index, sites) in MINIXS_PATCH_SETS.iter().enumerate() {
        let mut states = Vec::with_capacity(sites.len());
        let mut applies = true;
        for (i, (orig, patched)) in sites.iter().enumerate() {
            let orig_hits = find_pattern_offsets(bytes, orig);
            let patched_hits = find_pattern_offsets(bytes, patched);
            match (orig_hits.len(), patched_hits.len()) {
                (1, 0) => states.push(SiteState::Original(orig_hits[0])),
                (0, 1) => states.push(SiteState::Patched),
                (0, 0) => {
                    applies = false;
                    break;
                }
                _ => {
                    first_ambiguous = Some(i);
                    applies = false;
                    break;
                }
            }
        }
        if applies {
            return Ok((set_index, states));
        }
    }
    if let Some(i) = first_ambiguous {
        return Err(LarpPatchError::AmbiguousSite(i));
    }
    // No supported build matched: report the first site as missing so the UI
    // keeps showing the usual "unsupported build" message.
    Err(LarpPatchError::MissingSite(0))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_root(tag: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!(
            "larp-installer-test-{tag}-{}",
            Uuid::new_v4().simple()
        ));
        fs::create_dir_all(&root).unwrap();
        root
    }

    fn layout(root: &Path, parent: &str, bin: &str, markers: &[&str]) -> PathBuf {
        let dir = root.join(parent).join(bin);
        fs::create_dir_all(&dir).unwrap();
        for marker in markers {
            fs::write(dir.join(marker), b"test marker").unwrap();
        }
        dir
    }

    /// Fake supported `larp.exe`: CC filler with every unpatched pattern.
    fn fake_larp_exe() -> (Vec<u8>, Vec<usize>) {
        let mut bytes = vec![0xCCu8; 8192];
        let mut offsets = Vec::new();
        for (i, (orig, _)) in LARP_PATCH_SITES.iter().enumerate() {
            let off = 512 + i * 256;
            bytes[off..off + orig.len()].copy_from_slice(orig);
            offsets.push(off);
        }
        (bytes, offsets)
    }

    /// Fake supported `MiniXS.exe`: CC filler with every unpatched pattern
    /// for one supported build.
    fn fake_minixs_exe(set_index: usize) -> (Vec<u8>, Vec<usize>) {
        let mut bytes = vec![0xCCu8; 8192];
        let mut offsets = Vec::new();
        for (i, (orig, _)) in MINIXS_PATCH_SETS[set_index].iter().enumerate() {
            let off = 512 + i * 256;
            bytes[off..off + orig.len()].copy_from_slice(orig);
            offsets.push(off);
        }
        (bytes, offsets)
    }

    fn exe_backups(bin: &Path) -> Vec<PathBuf> {
        let mut out = Vec::new();
        for entry in fs::read_dir(bin).unwrap().flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with("larp.exe.backup-")
                || name.starts_with("MiniXS.exe.backup-")
                || name.starts_with("MiniVI.exe.backup-")
            {
                out.push(entry.path());
            }
        }
        out.sort();
        out
    }

    fn names_in(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(dir)
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn install_update_repair_restore_cycle() {
        let root = temp_root("cycle");
        let bin = layout(&root, "Larp", "bin", &[]);
        let (fake, _) = fake_larp_exe();
        fs::write(bin.join("larp.exe"), &fake).unwrap();
        fs::write(bin.join(DLL_NAME), b"game xinput").unwrap();
        assert_eq!(install_state(&bin), InstallState::NotInstalled);
        // Leftovers of an older installer version.
        let old_id = "0123456789abcdef0123456789abcdef";
        fs::write(bin.join(format!("{DLL_NAME}.backup-{old_id}")), PROXY_DLL).unwrap();
        fs::write(bin.join(format!("{SLOT_FILE_NAME}.backup-{old_id}")), b"1").unwrap();
        assert_eq!(install_state(&bin), InstallState::Older);

        // Install with controller support.
        let report = install(&bin, true).unwrap();
        assert!(
            report.lines[0].starts_with("Moved 2 old backup files"),
            "{:?}",
            report.lines
        );
        assert!(legacy_backups(&bin).is_empty());
        assert_eq!(fs::read(bin.join(DLL_NAME)).unwrap(), PROXY_DLL);
        assert_eq!(fs::read(bin.join(COMPANION_NAME)).unwrap(), ORIGINAL_DLL);
        assert_eq!(get_controller_slot(&bin), Some(DEFAULT_CONTROLLER_SLOT));
        assert_eq!(
            fs::read(originals_dir(&bin).join(DLL_NAME)).unwrap(),
            b"game xinput"
        );
        assert_eq!(
            fs::read(originals_dir(&bin).join("larp.exe")).unwrap(),
            fake
        );
        assert_eq!(larp_exe_state(&bin), LarpExeState::Patched);
        assert_eq!(install_state(&bin), InstallState::Current);
        assert!(read_manifest(&bin).unwrap().controller);
        assert!(!needs_repair(&bin));
        assert_eq!(
            names_in(&bin),
            [
                "UnlockDE-backup",
                "gimzzy_controller_slot.txt",
                "larp.exe",
                "unlocker_original.dll",
                "xinput1_4.dll"
            ]
        );

        // Update without controller support: the controller files go.
        install(&bin, false).unwrap();
        assert_eq!(fs::read(bin.join(DLL_NAME)).unwrap(), ORIGINAL_DLL);
        assert_eq!(
            names_in(&bin),
            ["UnlockDE-backup", "larp.exe", "xinput1_4.dll"]
        );
        assert!(!read_manifest(&bin).unwrap().controller);
        assert!(!needs_repair(&bin));

        // A game update puts back an unpatched exe: repair patches it again.
        fs::write(bin.join("larp.exe"), &fake).unwrap();
        assert!(needs_repair(&bin));
        install(&bin, false).unwrap();
        assert!(!needs_repair(&bin));
        assert_eq!(larp_exe_state(&bin), LarpExeState::Patched);
        // A deleted DLL also needs a repair.
        fs::remove_file(bin.join(DLL_NAME)).unwrap();
        assert!(needs_repair(&bin));
        install(&bin, false).unwrap();

        let report = restore(&bin).unwrap();
        assert_eq!(
            fs::read(bin.join(DLL_NAME)).unwrap(),
            b"game xinput",
            "{:?}",
            report.lines
        );
        assert_eq!(fs::read(bin.join("larp.exe")).unwrap(), fake);
        assert_eq!(install_state(&bin), InstallState::NotInstalled);
        assert_eq!(
            names_in(&bin),
            ["UnlockDE-backup", "larp.exe", "xinput1_4.dll"]
        );
        // Only the old backups stay, in the legacy folder.
        assert_eq!(names_in(&backup_dir(&bin)), ["legacy"]);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn restore_keeps_an_exe_that_the_game_updated() {
        let root = temp_root("stale");
        let bin = layout(&root, "Larp", "bin", &[]);
        let (fake, _) = fake_larp_exe();
        fs::write(bin.join("larp.exe"), &fake).unwrap();
        install(&bin, false).unwrap();
        assert_eq!(exe_patch_error(&bin), None);
        // A game update brings a build that this version cannot patch.
        fs::write(bin.join("larp.exe"), b"new game build").unwrap();
        assert!(exe_patch_error(&bin).is_some());
        let report = restore(&bin).unwrap();
        assert_eq!(
            fs::read(bin.join("larp.exe")).unwrap(),
            b"new game build",
            "{:?}",
            report.lines
        );
        assert!(
            report.lines.iter().any(|l| l.starts_with("larp.exe: kept")),
            "{:?}",
            report.lines
        );
        assert_eq!(
            fs::read(backup_dir(&bin).join(LEGACY_DIR).join("larp.exe")).unwrap(),
            fake
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn legacy_backup_of_game_file_becomes_the_original() {
        let root = temp_root("legacy");
        let bin = layout(&root, "Larp", "bin", &[]);
        let (fake, _) = fake_larp_exe();
        let old_id = "0123456789abcdef0123456789abcdef";
        // Old version: game exe patched, its original and the game DLL beside it.
        fs::write(bin.join(format!("larp.exe.backup-{old_id}")), &fake).unwrap();
        fs::write(
            bin.join(format!("{DLL_NAME}.backup-{old_id}")),
            b"game xinput",
        )
        .unwrap();
        let mut patched = fake.clone();
        for (i, (_, repl)) in LARP_PATCH_SITES.iter().enumerate() {
            let off = 512 + i * 256;
            patched[off..off + repl.len()].copy_from_slice(repl);
        }
        fs::write(bin.join("larp.exe"), &patched).unwrap();
        fs::write(bin.join(DLL_NAME), ORIGINAL_DLL).unwrap();

        install(&bin, false).unwrap();
        assert_eq!(
            fs::read(originals_dir(&bin).join("larp.exe")).unwrap(),
            fake
        );
        assert_eq!(
            fs::read(originals_dir(&bin).join(DLL_NAME)).unwrap(),
            b"game xinput"
        );
        restore(&bin).unwrap();
        assert_eq!(fs::read(bin.join("larp.exe")).unwrap(), fake);
        assert_eq!(fs::read(bin.join(DLL_NAME)).unwrap(), b"game xinput");
        assert!(
            !backup_dir(&bin).exists(),
            "an empty backup folder is removed"
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn controller_files_from_others_are_kept() {
        let root = temp_root("keep");
        let bin = layout(&root, "Larp", "bin", &["larp.exe"]);
        fs::write(bin.join(COMPANION_NAME), b"other").unwrap();
        fs::write(bin.join(SLOT_FILE_NAME), b"abc").unwrap();
        assert_eq!(get_controller_slot(&bin), None);
        let report = install(&bin, false).unwrap();
        assert!(
            report.lines.iter().filter(|l| l.contains("kept")).count() == 2,
            "{:?}",
            report.lines
        );
        assert!(bin.join(COMPANION_NAME).is_file());
        assert!(bin.join(SLOT_FILE_NAME).is_file());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn gimzzy_variant_top_folders_accepted() {
        let root = temp_root("gimzzy-var");
        for parent in ["d", "GimzzyLarpV4", "Gimzzy-Larp1"] {
            let bin = layout(&root, parent, "bin", &["larp.exe"]);
            let found = get_game_bin(&bin).unwrap();
            assert!(found.ends_with("bin"), "{parent}");
        }
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn minixs_loose_exe_folders_accepted() {
        let root = temp_root("minixs");
        let dir = root.join("MiniXS");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("MiniXS.exe"), b"fake exe").unwrap();
        assert!(get_game_bin(&dir).is_ok());

        let legacy = root.join("MiniVI");
        fs::create_dir_all(&legacy).unwrap();
        fs::write(legacy.join("MiniVI.exe"), b"fake exe").unwrap();
        assert!(get_game_bin(&legacy).is_ok());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn folder_picks_accepted_and_rejected() {
        let root = temp_root("picks");
        // Top-folder pick resolves to its bin folder.
        let cnf_bin = layout(&root, "CNF Larp", "bin", &["larp.exe"]);
        assert_eq!(get_game_bin(cnf_bin.parent().unwrap()).unwrap(), cnf_bin);
        // Loose marker-exe folder (no bin layout) is accepted as-is.
        let loose = layout(&root, "Whatever", "not-bin", &["larp.exe"]);
        assert_eq!(get_game_bin(&loose).unwrap(), loose);
        // Bin with an unrecognised exe name is accepted (renamed binaries).
        let odd_bin = layout(&root, "Odd", "bin", &["LarpCity64.exe"]);
        assert_eq!(get_game_bin(&odd_bin).unwrap(), odd_bin);
        assert_eq!(get_game_bin(odd_bin.parent().unwrap()).unwrap(), odd_bin);

        // Rejections: empty bin, empty plain folder, missing path.
        let bad_bin = layout(&root, "Other", "bin", &[]);
        assert!(get_game_bin(&bad_bin).is_err());
        let empty = root.join("Empty");
        fs::create_dir_all(&empty).unwrap();
        assert!(get_game_bin(&empty).is_err());
        assert!(get_game_bin(&root.join("missing").join("bin")).is_err());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn runner_classification() {
        let root = temp_root("runner");
        // LarpCity is identified via the BUILD.txt beside bin.
        let lc_bin = layout(&root, "Larp", "bin", &["larp.exe"]);
        fs::write(
            lc_bin.parent().unwrap().join("BUILD.txt"),
            b"LarpCity v1.3.0 - Windows",
        )
        .unwrap();
        assert_eq!(classify_runner(&lc_bin), RunnerKind::LarpCity);
        // Unknown build: no BUILD.txt, unrecognised exe hash. A folder named
        // "Gimzzy-Larp" is still classified as Gimzzy (legacy fallback).
        let gz_bin = layout(&root, "Gimzzy-Larp", "bin", &["larp.exe"]);
        assert_eq!(classify_runner(&gz_bin), RunnerKind::Gimzzy);
        // A non-Gimzzy folder without markers stays Unknown.
        let unk_bin = layout(&root, "Other", "bin", &["larp.exe"]);
        assert_eq!(classify_runner(&unk_bin), RunnerKind::Unknown);
        // The known Gimzzy digests (incl. the current "UPDATED" build) are
        // in the classify list; classify_runner's hash path uses them.
        assert!(GIMZZY_EXE_HASHES
            .contains(&"F504E29C1908CF28B1495B0BB5BC071B02E81851592927A851A9BC174BE2CF35"));
        assert!(GIMZZY_EXE_HASHES
            .contains(&"BFB65725E6D9DABD23823D4E81D6498323C5A98227FAEDBC4B05F1BD93132D64"));
        // Vodka is identified via its known exe hash (vodka.exe SHA-256).
        assert!(VODKA_EXE_HASHES
            .contains(&"DE963401C671B865945313F6E2EC27B53EFCA6F6F5E51B63E091E5465159C471"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn vodka_variant_top_folders_accepted() {
        let root = temp_root("vodka-var");
        for parent in ["vodka-win64", "vodka"] {
            let bin = layout(&root, parent, "bin", &["vodka.exe"]);
            let found = classify_runner(&bin);
            assert_eq!(found, RunnerKind::Vodka, "parent={parent}");
        }
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn saved_game_folder_roundtrip() {
        let root = temp_root("saved");
        let bin = layout(&root, "LarpCity", "bin", &["larp.exe"]);
        let file = root.join("settings").join(SAVED_BIN_FILE);
        assert_eq!(load_game_bin_at(&file), None);
        save_game_bin_at(&file, &bin).unwrap();
        assert_eq!(load_game_bin_at(&file), get_game_bin(&bin).ok());
        // A folder that no longer holds a game is not loaded.
        fs::remove_dir_all(root.join("LarpCity")).unwrap();
        assert_eq!(load_game_bin_at(&file), None);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn larp_patch_cycle() {
        let root = temp_root("larppatch");
        let bin = layout(&root, "Larp", "bin", &["larp.exe"]);
        let (fake, offsets) = fake_larp_exe();
        let exe = bin.join("larp.exe");
        fs::write(&exe, &fake).unwrap();
        assert_eq!(larp_exe_state(&bin), LarpExeState::Unpatched);

        let report = patch_larpcity_exe(&bin, false).unwrap();
        assert!(!report.already_patched);
        let backup = report.backup.clone().expect("patch saves the original");
        assert_eq!(backup, originals_dir(&bin).join("larp.exe"));
        assert_eq!(fs::read(&backup).unwrap(), fake);
        let patched = fs::read(&exe).unwrap();
        assert_eq!(patched.len(), fake.len());
        for (i, (orig, repl)) in LARP_PATCH_SITES.iter().enumerate() {
            let off = offsets[i];
            assert_eq!(&patched[off..off + repl.len()], *repl, "site {i} patched");
            assert_ne!(&patched[off..off + orig.len()], *orig, "site {i} unpatched");
        }
        assert_eq!(larp_exe_state(&bin), LarpExeState::Patched);

        // Re-patching is a no-op success and creates no second backup.
        let again = patch_larpcity_exe(&bin, false).unwrap();
        assert!(again.already_patched);
        assert!(again.backup.is_none());
        assert_eq!(exe_backups(&bin).len(), 0, "no backups beside the exe");

        // Restore brings the pristine bytes back and uses up the saved original.
        restore_larp_exe_backup(&bin).unwrap();
        assert_eq!(fs::read(&exe).unwrap(), fake);
        assert_eq!(larp_exe_state(&bin), LarpExeState::Unpatched);
        assert!(!originals_dir(&bin).join("larp.exe").exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn larp_patch_rejects_foreign_and_mixed() {
        let root = temp_root("larpreject");
        let bin = layout(&root, "Larp", "bin", &["larp.exe"]);
        let exe = bin.join("larp.exe");

        // Foreign binary: no patterns. Refused, untouched, no backup.
        fs::write(&exe, b"not a supported larp.exe").unwrap();
        assert!(matches!(
            patch_larpcity_exe(&bin, false),
            Err(LarpPatchError::MissingSite(0))
        ));
        assert_eq!(fs::read(&exe).unwrap(), b"not a supported larp.exe");
        assert_eq!(exe_backups(&bin).len(), 0);
        assert_eq!(larp_exe_state(&bin), LarpExeState::Other);

        // Mixed state: first site patched by hand.
        let (mut fake, offsets) = fake_larp_exe();
        fake[offsets[0]..offsets[0] + LARP_PATCH_SITES[0].1.len()]
            .copy_from_slice(LARP_PATCH_SITES[0].1);
        fs::write(&exe, &fake).unwrap();
        assert!(matches!(
            patch_larpcity_exe(&bin, false),
            Err(LarpPatchError::MixedState)
        ));
        assert_eq!(fs::read(&exe).unwrap(), fake);
        assert_eq!(exe_backups(&bin).len(), 0);
        assert_eq!(larp_exe_state(&bin), LarpExeState::Other);

        // Restore with no backup present.
        assert!(matches!(
            restore_larp_exe_backup(&bin),
            Err(LarpPatchError::NoBackup)
        ));

        // Missing exe entirely.
        fs::remove_file(&exe).unwrap();
        assert!(matches!(
            patch_larpcity_exe(&bin, false),
            Err(LarpPatchError::NoExe)
        ));
        assert_eq!(larp_exe_state(&bin), LarpExeState::NoExe);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn larp_patch_force() {
        let root = temp_root("larpforce");
        let bin = layout(&root, "Larp", "bin", &["larp.exe"]);
        let exe = bin.join("larp.exe");

        // Binary with only site 0 pattern, all other sites untouched.
        let (mut fake, offsets) = fake_larp_exe();
        // Site 0 is already original by construction of fake_larp_exe; keep it.
        // Sites 1-4 are also original by construction. We'll verify force patches site 0
        // while leaving other sites untouched.

        // Without force: should fail (mixed state because site 0 is Original but 1-4
        // are also Original - wait, actually all Original passes through to patch).
        // Let me just test: with force on a binary that has site 0 Original and 1-4 Original,
        // force should patch site 0 and succeed (since all are Original it passes the all-Original check).
        // Actually the simpler test: use a binary where some sites are Patched (by hand) and some Original,
        // then force should patch the Original ones.

        // Build: fake_larp_exe has all Original. Let's manually patch site 0 only.
        fake[offsets[0]..offsets[0] + LARP_PATCH_SITES[0].1.len()]
            .copy_from_slice(LARP_PATCH_SITES[0].1);
        fs::write(&exe, &fake).unwrap();

        // Without force: site 0 is Patched, sites 1-4 are Original → MixedState
        assert!(matches!(
            patch_larpcity_exe(&bin, false),
            Err(LarpPatchError::MixedState)
        ));
        assert_eq!(fs::read(&exe).unwrap(), fake);

        // With force: should patch remaining Original sites (1-4) and succeed
        let report = patch_larpcity_exe(&bin, true).unwrap();
        assert!(!report.already_patched);
        // A partly patched exe is not an original: it is kept as a plain backup.
        let backup = report.backup.clone().expect("force patch creates a backup");
        assert_eq!(backup.parent(), Some(backup_dir(&bin).as_path()));
        assert_eq!(fs::read(&backup).unwrap(), fake);
        let patched = fs::read(&exe).unwrap();
        // Site 0 should already be patched from hand
        // Sites 1-4 should now be patched by force
        for (i, (orig, repl)) in LARP_PATCH_SITES.iter().enumerate() {
            let off = offsets[i];
            if i == 0 {
                // Already patched by hand, should stay patched
                assert_eq!(
                    &patched[off..off + repl.len()],
                    *repl,
                    "site {i} stays patched"
                );
            } else {
                // Should now be patched by force
                assert_eq!(
                    &patched[off..off + repl.len()],
                    *repl,
                    "site {i} patched with force"
                );
                assert_ne!(
                    &patched[off..off + orig.len()],
                    *orig,
                    "site {i} unpatched with force"
                );
            }
        }

        // Re-patching with force is a no-op
        let again = patch_larpcity_exe(&bin, true).unwrap();
        assert!(again.already_patched);
        assert!(again.backup.is_none());

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn minixs_patch_cycle() {
        for (set_index, sites) in MINIXS_PATCH_SETS.iter().enumerate() {
            let root = temp_root("minixspatch");
            let bin = layout(&root, "MiniXS", "bin", &["MiniXS.exe"]);
            let (fake, offsets) = fake_minixs_exe(set_index);
            let exe = bin.join("MiniXS.exe");
            fs::write(&exe, &fake).unwrap();
            assert_eq!(minixs_exe_state(&bin), MiniXsExeState::Unpatched);

            let report = patch_minixs_exe(&bin).unwrap();
            assert!(!report.already_patched);
            let backup = report.backup.clone().expect("patch saves the original");
            assert_eq!(backup, originals_dir(&bin).join("MiniXS.exe"));
            assert_eq!(fs::read(&backup).unwrap(), fake);
            let patched = fs::read(&exe).unwrap();
            assert_eq!(patched.len(), fake.len());
            for (i, (orig, repl)) in sites.iter().enumerate() {
                let off = offsets[i];
                assert_eq!(&patched[off..off + repl.len()], *repl, "site {i} patched");
                assert_ne!(&patched[off..off + orig.len()], *orig, "site {i} unpatched");
            }
            assert_eq!(minixs_exe_state(&bin), MiniXsExeState::Patched);

            // Re-patching is a no-op success and creates no second backup.
            let again = patch_minixs_exe(&bin).unwrap();
            assert!(again.already_patched);
            assert!(again.backup.is_none());
            assert_eq!(exe_backups(&bin).len(), 0, "no backups beside the exe");

            restore_minixs_backup(&bin).unwrap();
            assert_eq!(fs::read(&exe).unwrap(), fake);
            assert_eq!(minixs_exe_state(&bin), MiniXsExeState::Unpatched);
            let _ = fs::remove_dir_all(&root);
        }
    }

    #[test]
    fn minixs_patch_rejects_foreign_and_mixed() {
        let root = temp_root("minixsreject");
        let bin = layout(&root, "MiniXS", "bin", &["MiniXS.exe"]);
        let exe = bin.join("MiniXS.exe");

        // Foreign binary: no patterns. Refused, untouched, no backup.
        fs::write(&exe, b"not a supported MiniXS.exe").unwrap();
        assert!(matches!(
            patch_minixs_exe(&bin),
            Err(LarpPatchError::MissingSite(0))
        ));
        assert_eq!(fs::read(&exe).unwrap(), b"not a supported MiniXS.exe");
        assert_eq!(exe_backups(&bin).len(), 0);
        assert_eq!(minixs_exe_state(&bin), MiniXsExeState::Other);

        // Mixed state: first site patched by hand.
        let (mut fake, offsets) = fake_minixs_exe(0);
        let (_, repl) = MINIXS_PATCH_SETS[0][0];
        fake[offsets[0]..offsets[0] + repl.len()].copy_from_slice(repl);
        fs::write(&exe, &fake).unwrap();
        assert!(matches!(
            patch_minixs_exe(&bin),
            Err(LarpPatchError::MixedState)
        ));
        assert_eq!(fs::read(&exe).unwrap(), fake);
        assert_eq!(exe_backups(&bin).len(), 0);
        assert_eq!(minixs_exe_state(&bin), MiniXsExeState::Other);

        // Restore with no backup present.
        assert!(matches!(
            restore_minixs_backup(&bin),
            Err(LarpPatchError::NoBackup)
        ));

        // Missing exe entirely.
        fs::remove_file(&exe).unwrap();
        assert!(matches!(patch_minixs_exe(&bin), Err(LarpPatchError::NoExe)));
        assert_eq!(minixs_exe_state(&bin), MiniXsExeState::NoExe);
        let _ = fs::remove_dir_all(&root);
    }
}
