//! Controller diagnostic, ported from Controller Diagnostic/CheckController.ps1.
//!
//! Reads Windows XInput (`xinput1_4.dll`, dynamically loaded) and the legacy
//! joystick API (`winmm.dll`) and prints live readings to the console.

use std::collections::HashSet;
use std::ffi::c_void;

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct XInputGamepad {
    buttons: u16,
    left_trigger: u8,
    right_trigger: u8,
    left_x: i16,
    left_y: i16,
    right_x: i16,
    right_y: i16,
}

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct XInputState {
    packet: u32,
    gamepad: XInputGamepad,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct JoyCaps {
    #[allow(dead_code)]
    mid: u32,
    #[allow(dead_code)]
    pid: u32,
    name: [u16; 32],
    #[allow(dead_code)]
    x_min: u32,
    #[allow(dead_code)]
    x_max: u32,
    #[allow(dead_code)]
    y_min: u32,
    #[allow(dead_code)]
    y_max: u32,
    #[allow(dead_code)]
    z_min: u32,
    #[allow(dead_code)]
    z_max: u32,
    buttons: u32, // cButtons
    #[allow(dead_code)]
    period_min: u32,
    #[allow(dead_code)]
    period_max: u32,
    #[allow(dead_code)]
    r_min: u32,
    #[allow(dead_code)]
    r_max: u32,
    #[allow(dead_code)]
    u_min: u32,
    #[allow(dead_code)]
    u_max: u32,
    #[allow(dead_code)]
    v_min: u32,
    #[allow(dead_code)]
    v_max: u32,
    #[allow(dead_code)]
    caps: u32,
    #[allow(dead_code)]
    max_axes: u32,
    num_axes: u32, // wNumAxes
    #[allow(dead_code)]
    max_buttons: u32,
    #[allow(dead_code)]
    reg_key: [u16; 260],
    #[allow(dead_code)]
    oem_vxd: [u16; 260],
}

impl Default for JoyCaps {
    fn default() -> Self {
        Self {
            mid: 0,
            pid: 0,
            name: [0; 32],
            x_min: 0,
            x_max: 0,
            y_min: 0,
            y_max: 0,
            z_min: 0,
            z_max: 0,
            buttons: 0,
            period_min: 0,
            period_max: 0,
            r_min: 0,
            r_max: 0,
            u_min: 0,
            u_max: 0,
            v_min: 0,
            v_max: 0,
            caps: 0,
            max_axes: 0,
            num_axes: 0,
            max_buttons: 0,
            reg_key: [0; 260],
            oem_vxd: [0; 260],
        }
    }
}

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct JoyInfoEx {
    size: u32,
    flags: u32,
    x: u32,
    y: u32,
    z: u32,
    r: u32,
    u: u32,
    v: u32,
    buttons: u32,
    #[allow(dead_code)]
    button_number: u32,
    pov: u32,
    #[allow(dead_code)]
    reserved1: u32,
    #[allow(dead_code)]
    reserved2: u32,
}

type XInputGetStateFn = unsafe extern "system" fn(u32, *mut XInputState) -> u32;

#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryW(name: *const u16) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const std::ffi::c_char) -> *mut c_void;
    fn AttachConsole(process_id: u32) -> i32;
    fn AllocConsole() -> i32;
}

#[link(name = "winmm")]
extern "system" {
    fn joyGetNumDevs() -> u32;
    fn joyGetDevCapsW(device_id: usize, caps: *mut JoyCaps, size: u32) -> u32;
    fn joyGetPosEx(device_id: u32, info: *mut JoyInfoEx) -> u32;
}

/// The release binary is a GUI-subsystem app, so attach to (or create) a
/// console before printing anything. Returns true when a console was
/// already attached (the caller then owns no pause at exit).
pub(crate) fn ensure_console() -> bool {
    unsafe {
        const ATTACH_PARENT_PROCESS: u32 = u32::MAX;
        if AttachConsole(ATTACH_PARENT_PROCESS) != 0 {
            true
        } else {
            let _ = AllocConsole();
            false
        }
    }
}

fn load_xinput_get_state() -> Option<XInputGetStateFn> {
    unsafe {
        let name: Vec<u16> = "xinput1_4.dll\0".encode_utf16().collect();
        let module = LoadLibraryW(name.as_ptr());
        if module.is_null() {
            return None;
        }
        let proc = GetProcAddress(module, b"XInputGetState\0".as_ptr() as *const std::ffi::c_char);
        if proc.is_null() {
            None
        } else {
            Some(std::mem::transmute::<*mut c_void, XInputGetStateFn>(proc))
        }
    }
}

fn wide_to_string(slice: &[u16]) -> String {
    let end = slice.iter().position(|&c| c == 0).unwrap_or(slice.len());
    String::from_utf16_lossy(&slice[..end])
}

fn parse_duration(args: &[String]) -> u32 {
    if let Some(pos) = args.iter().position(|a| a == "--check-controller") {
        if let Some(value) = args.get(pos + 1) {
            if let Ok(n) = value.parse::<u32>() {
                return n.clamp(1, 120);
            }
        }
    }
    15
}

fn maybe_pause() {
    if std::env::var("LARP_NO_PAUSE").as_deref() == Ok("1") {
        return;
    }
    println!("\nPress Enter to close this window.");
    let mut line = String::new();
    let _ = std::io::stdin().read_line(&mut line);
}

/// Run the diagnostic (CLI process) and return the process exit code.
pub fn run(args: &[String]) -> i32 {
    ensure_console();
    run_inner(args)
}

fn run_inner(args: &[String]) -> i32 {
    let duration = parse_duration(args);

    println!("Controller diagnostic: move the sticks and hold buttons and triggers for two seconds each.");
    println!("This reads Windows XInput and legacy joystick APIs, not the game or SDL.");
    println!("Device names are shown. Review output before sharing; nothing is saved or sent.");
    println!();

    let xinput_get_state = load_xinput_get_state();
    if xinput_get_state.is_none() {
        println!("XInput API is not available (xinput1_4.dll not found). Continuing with the legacy joystick API only.");
    }

    let slot_count = unsafe { joyGetNumDevs() };
    let mut xinput_seen = false;
    let mut joystick_seen = false;
    let mut reported_names: HashSet<u32> = HashSet::new();

    for second in 0..duration {
        println!("--- Sample {}/{} ---", second + 1, duration);
        let mut sample_connected = false;

        for index in 0..4u32 {
            if let Some(get_state) = xinput_get_state {
                let mut state = XInputState::default();
                let result = unsafe { get_state(index, &mut state) };
                if result == 0 {
                    xinput_seen = true;
                    sample_connected = true;
                    let pad = state.gamepad;
                    println!(
                        "XInput {index}: buttons=0x{:04X} LT={} RT={} left=({},{}) right=({},{}) packet={}",
                        pad.buttons,
                        pad.left_trigger,
                        pad.right_trigger,
                        pad.left_x,
                        pad.left_y,
                        pad.right_x,
                        pad.right_y,
                        state.packet
                    );
                } else if result != 1167 {
                    // 1167 = ERROR_DEVICE_NOT_CONNECTED: just an empty slot.
                    println!("XInput {index}: Windows error {result}");
                }
            }
        }

        for index in 0..slot_count {
            let mut info = JoyInfoEx {
                size: std::mem::size_of::<JoyInfoEx>() as u32,
                flags: 0xFF, // JOY_RETURNALL
                ..Default::default()
            };
            let result = unsafe { joyGetPosEx(index, &mut info) };
            if result == 0 {
                joystick_seen = true;
                sample_connected = true;
                if !reported_names.contains(&index) {
                    let mut caps = JoyCaps::default();
                    let caps_result = unsafe {
                        joyGetDevCapsW(
                            index as usize,
                            &mut caps,
                            std::mem::size_of::<JoyCaps>() as u32,
                        )
                    };
                    if caps_result == 0 {
                        println!(
                            "Joystick {index}: {} ({} axes, {} buttons)",
                            wide_to_string(&caps.name),
                            caps.num_axes,
                            caps.buttons
                        );
                        reported_names.insert(index);
                    } else {
                        println!(
                            "Joystick {index}: cannot read device information (Windows error {caps_result})"
                        );
                    }
                }
                println!(
                    "Joystick {index}: buttons=0x{:08X} axes=({},{},{},{},{},{}) POV={}",
                    info.buttons, info.x, info.y, info.z, info.r, info.u, info.v, info.pov
                );
            } else if result != 167 && result != 165 {
                // 167 = JOYERR_UNPLUGGED, 165 = JOYERR_PARMS: no device here.
                println!("Joystick {index}: Windows error {result}");
            }
        }

        if !sample_connected {
            println!("No controller readings in this sample.");
        }
        if second + 1 < duration {
            std::thread::sleep(std::time::Duration::from_secs(1));
        }
    }

    println!();
    println!("Seen during check: XInput={xinput_seen}; legacy joystick={joystick_seen}.");
    println!("Compare readings while moving controls. This does not test the game, SDL, or the unlocker DLL.");
    println!("A detected device is not proof it will work in the game.");

    maybe_pause();
    0
}
