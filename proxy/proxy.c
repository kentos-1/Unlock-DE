#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <mmsystem.h>
#include <xinput.h>
#include <strsafe.h>
#include <stdlib.h>
#include <wchar.h>
#include "mapping.h"

#ifdef PROXY_TEST
UINT test_joyGetNumDevs(void);
MMRESULT test_joyGetDevCapsW(UINT_PTR, LPJOYCAPSW, UINT);
MMRESULT test_joyGetPosEx(UINT, LPJOYINFOEX);
#define joyGetNumDevs test_joyGetNumDevs
#define joyGetDevCapsW test_joyGetDevCapsW
#define joyGetPosEx test_joyGetPosEx
#endif

typedef DWORD (WINAPI *get_state_fn)(DWORD, XINPUT_STATE *);
typedef DWORD (WINAPI *get_capabilities_fn)(DWORD, DWORD, XINPUT_CAPABILITIES *);
typedef DWORD (WINAPI *set_state_fn)(DWORD, XINPUT_VIBRATION *);
typedef void (WINAPI *enable_fn)(BOOL);
typedef DWORD (WINAPI *get_battery_fn)(DWORD, BYTE, XINPUT_BATTERY_INFORMATION *);
typedef DWORD (WINAPI *get_keystroke_fn)(DWORD, DWORD, XINPUT_KEYSTROKE *);
typedef DWORD (WINAPI *get_audio_fn)(DWORD, LPWSTR, UINT *, LPWSTR, UINT *);
static INIT_ONCE original_once = INIT_ONCE_STATIC_INIT;
static get_state_fn original_get_state;
static get_capabilities_fn original_get_capabilities;
static set_state_fn original_set_state;
static SRWLOCK state_lock = SRWLOCK_INIT;
static XINPUT_GAMEPAD last_pad;
static DWORD packet;
static BOOL have_last_pad;
static INIT_ONCE config_once = INIT_ONCE_STATIC_INIT;
static BOOL configured_slot_available;
static DWORD configured_slot;
static INIT_ONCE system_once = INIT_ONCE_STATIC_INIT;
static get_state_fn system_get_state;
static get_capabilities_fn system_get_capabilities;
static set_state_fn system_set_state;
static enable_fn original_enable;
static get_battery_fn original_get_battery;
static get_keystroke_fn original_get_keystroke;
static get_audio_fn original_get_audio;
static enable_fn system_enable;
static get_battery_fn system_get_battery;
static get_keystroke_fn system_get_keystroke;
static get_audio_fn system_get_audio;

static BOOL CALLBACK load_config(PINIT_ONCE once, PVOID parameter, PVOID *context)
{
    WCHAR path[32768], *slash;
    HMODULE self;
    DWORD length, count;
    char text[4];
    HANDLE file;
    DWORD slot = 0;
    (void)once; (void)parameter; (void)context;
    if (!GetModuleHandleExW(GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS |
                           GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
                           (LPCWSTR)&load_config, &self)) return TRUE;
    length = GetModuleFileNameW(self, path, ARRAYSIZE(path));
    if (!length || length >= ARRAYSIZE(path)) return TRUE;
    slash = wcsrchr(path, L'\\');
    if (!slash) return TRUE;
    slash[1] = L'\0';
    if (FAILED(StringCchCatW(path, ARRAYSIZE(path), L"gimzzy_controller_slot.txt"))) return TRUE;
    file = CreateFileW(path, GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
                       NULL, OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL, NULL);
    if (file == INVALID_HANDLE_VALUE) return TRUE;
    if (!ReadFile(file, text, sizeof(text), &count, NULL)) count = 0;
    CloseHandle(file);
    if (count < 1 || count > 3) return TRUE;
    for (DWORD i = 0; i < count; ++i) {
        if (text[i] < '0' || text[i] > '9') return TRUE;
        slot = slot * 10 + (DWORD)(text[i] - '0');
    }
    if (slot > 255) return TRUE;
    configured_slot = slot;
    configured_slot_available = TRUE;
    return TRUE;
}

static BOOL CALLBACK load_original(PINIT_ONCE once, PVOID parameter, PVOID *context)
{
    WCHAR path[32768];
    HMODULE self, original;
    DWORD length;
    WCHAR *slash;
    (void)once; (void)parameter; (void)context;
    if (!GetModuleHandleExW(GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS |
                           GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
                           (LPCWSTR)&load_original, &self)) return TRUE;
    length = GetModuleFileNameW(self, path, ARRAYSIZE(path));
    if (!length || length >= ARRAYSIZE(path)) return TRUE;
    slash = wcsrchr(path, L'\\');
    if (!slash) return TRUE;
    slash[1] = L'\0';
    if (FAILED(StringCchCatW(path, ARRAYSIZE(path), L"unlocker_original.dll"))) return TRUE;
    original = LoadLibraryExW(path, NULL, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32);
    if (!original) return TRUE;
    original_get_state = (get_state_fn)GetProcAddress(original, "XInputGetState");
    original_get_capabilities = (get_capabilities_fn)GetProcAddress(original, "XInputGetCapabilities");
    original_set_state = (set_state_fn)GetProcAddress(original, "XInputSetState");
    original_enable = (enable_fn)GetProcAddress(original, "XInputEnable");
    original_get_battery = (get_battery_fn)GetProcAddress(original, "XInputGetBatteryInformation");
    original_get_keystroke = (get_keystroke_fn)GetProcAddress(original, "XInputGetKeystroke");
    original_get_audio = (get_audio_fn)GetProcAddress(original, "XInputGetAudioDeviceIds");
    return TRUE;
}

static BOOL CALLBACK load_system(PINIT_ONCE once, PVOID parameter, PVOID *context)
{
    WCHAR path[32768];
    HMODULE system;
    DWORD length;
    (void)once; (void)parameter; (void)context;
    length = GetSystemDirectoryW(path, ARRAYSIZE(path));
    if (!length || length >= ARRAYSIZE(path)) return TRUE;
    if (FAILED(StringCchCatW(path, ARRAYSIZE(path), L"\\xinput1_4.dll"))) return TRUE;
    system = LoadLibraryExW(path, NULL, LOAD_LIBRARY_SEARCH_SYSTEM32);
    if (!system) return TRUE;
    system_get_state = (get_state_fn)GetProcAddress(system, "XInputGetState");
    system_get_capabilities = (get_capabilities_fn)GetProcAddress(system, "XInputGetCapabilities");
    system_set_state = (set_state_fn)GetProcAddress(system, "XInputSetState");
    system_enable = (enable_fn)GetProcAddress(system, "XInputEnable");
    system_get_battery = (get_battery_fn)GetProcAddress(system, "XInputGetBatteryInformation");
    system_get_keystroke = (get_keystroke_fn)GetProcAddress(system, "XInputGetKeystroke");
    system_get_audio = (get_audio_fn)GetProcAddress(system, "XInputGetAudioDeviceIds");
    return TRUE;
}

static BOOL read_fallback(XINPUT_GAMEPAD *pad, JOYCAPSW *capabilities)
{
    WCHAR text[16], *end;
    DWORD len = GetEnvironmentVariableW(L"GIMZZY_XINPUT_WINMM_SLOT", text, ARRAYSIZE(text));
    unsigned long index;
    JOYCAPSW caps;
    JOYINFOEX joy;
    if (len) {
        if (len >= ARRAYSIZE(text)) return FALSE;
        for (DWORD i = 0; i < len; ++i)
            if (text[i] < L'0' || text[i] > L'9') return FALSE;
        index = wcstoul(text, &end, 10);
        if (*end) return FALSE;
    }
    else {
        InitOnceExecuteOnce(&config_once, load_config, NULL, NULL);
        if (!configured_slot_available) return FALSE;
        index = configured_slot;
    }
    if (index >= joyGetNumDevs()) return FALSE;
    memset(&caps, 0, sizeof(caps));
    memset(&joy, 0, sizeof(joy));
    joy.dwSize = sizeof(joy);
    joy.dwFlags = JOY_RETURNALL;
    if (joyGetDevCapsW((UINT_PTR)index, &caps, sizeof(caps)) != JOYERR_NOERROR ||
        joyGetPosEx((UINT)index, &joy) != JOYERR_NOERROR ||
        caps.wNumAxes < 2 || caps.wNumButtons < 4) return FALSE;
    map_joystick(&caps, &joy, pad);
    if (capabilities) *capabilities = caps;
    return TRUE;
}

DWORD WINAPI ProxyGetState(DWORD index, XINPUT_STATE *state)
{
    DWORD result;
    XINPUT_GAMEPAD pad;
    if (!state) return ERROR_BAD_ARGUMENTS;
    InitOnceExecuteOnce(&original_once, load_original, NULL, NULL);
    InitOnceExecuteOnce(&system_once, load_system, NULL, NULL);
    if (original_get_state) {
        result = original_get_state(index, state);
        if (index != 0) return result;
        if (result == ERROR_SUCCESS) {
            AcquireSRWLockExclusive(&state_lock);
            have_last_pad = FALSE;
            ReleaseSRWLockExclusive(&state_lock);
            return ERROR_SUCCESS;
        }
        /* The companion unlocker reported no device on slot 0. Fall back to the
           system XInput DLL so real controllers (Xbox, DualSense) still work. */
        if (system_get_state) {
            result = system_get_state(0, state);
            if (result == ERROR_SUCCESS) {
                AcquireSRWLockExclusive(&state_lock);
                have_last_pad = FALSE;
                ReleaseSRWLockExclusive(&state_lock);
                return ERROR_SUCCESS;
            }
        }
    } else if (system_get_state && index == 0) {
        result = system_get_state(0, state);
        if (result == ERROR_SUCCESS) {
            AcquireSRWLockExclusive(&state_lock);
            have_last_pad = FALSE;
            ReleaseSRWLockExclusive(&state_lock);
            return ERROR_SUCCESS;
        }
    }
    if (index != 0) return ERROR_DEVICE_NOT_CONNECTED;
    if (!read_fallback(&pad, NULL)) {
        AcquireSRWLockExclusive(&state_lock);
        have_last_pad = FALSE;
        ReleaseSRWLockExclusive(&state_lock);
        return ERROR_DEVICE_NOT_CONNECTED;
    }
    AcquireSRWLockExclusive(&state_lock);
    if (!have_last_pad || memcmp(&pad, &last_pad, sizeof(pad)) != 0) {
        last_pad = pad;
        ++packet;
        have_last_pad = TRUE;
    }
    state->dwPacketNumber = packet;
    state->Gamepad = pad;
    ReleaseSRWLockExclusive(&state_lock);
    return ERROR_SUCCESS;
}

DWORD WINAPI ProxySetState(DWORD index, XINPUT_VIBRATION *vibration)
{
    if (!vibration) return ERROR_BAD_ARGUMENTS;
    InitOnceExecuteOnce(&original_once, load_original, NULL, NULL);
    InitOnceExecuteOnce(&system_once, load_system, NULL, NULL);
    if (original_set_state) return original_set_state(index, vibration);
    if (system_set_state && index == 0) return system_set_state(0, vibration);
    return ERROR_DEVICE_NOT_CONNECTED;
}

DWORD WINAPI ProxyGetCapabilities(DWORD index, DWORD flags, XINPUT_CAPABILITIES *caps)
{
    DWORD result;
    XINPUT_GAMEPAD pad;
    JOYCAPSW joystick_caps;
    if (!caps) return ERROR_BAD_ARGUMENTS;
    InitOnceExecuteOnce(&original_once, load_original, NULL, NULL);
    InitOnceExecuteOnce(&system_once, load_system, NULL, NULL);
    if (original_get_capabilities) {
        result = original_get_capabilities(index, flags, caps);
        if (result == ERROR_SUCCESS) return ERROR_SUCCESS;
        if (index != 0) return result;
        if (system_get_capabilities) {
            result = system_get_capabilities(0, flags, caps);
            if (result == ERROR_SUCCESS) return ERROR_SUCCESS;
        }
    } else if (system_get_capabilities && index == 0) {
        result = system_get_capabilities(0, flags, caps);
        if (result == ERROR_SUCCESS) return ERROR_SUCCESS;
    }
    if (index != 0) return ERROR_DEVICE_NOT_CONNECTED;
    if ((flags != 0 && flags != XINPUT_FLAG_GAMEPAD) || !read_fallback(&pad, &joystick_caps)) return ERROR_DEVICE_NOT_CONNECTED;
    memset(caps, 0, sizeof(*caps));
    caps->Type = XINPUT_DEVTYPE_GAMEPAD;
    caps->SubType = XINPUT_DEVSUBTYPE_GAMEPAD;
    caps->Gamepad.wButtons = supported_buttons(&joystick_caps);
    if (joystick_caps.wXmax > joystick_caps.wXmin) caps->Gamepad.sThumbLX = 32767;
    if (joystick_caps.wYmax > joystick_caps.wYmin) caps->Gamepad.sThumbLY = 32767;
    if ((joystick_caps.wCaps & JOYCAPS_HASR) && joystick_caps.wRmax > joystick_caps.wRmin)
        caps->Gamepad.sThumbRX = 32767;
    if ((joystick_caps.wCaps & JOYCAPS_HASU) && joystick_caps.wUmax > joystick_caps.wUmin)
        caps->Gamepad.sThumbRY = 32767;
    return ERROR_SUCCESS;
}

/* SDL3 (Vodka) and the LarpCity runner load the full XInput surface by
 * name; when XInputEnable/XInputGetBatteryInformation/XInputGetKeystroke/
 * XInputGetAudioDeviceIds are missing the gamepad subsystem never
 * initializes and the controller is not recognized. Forward these to the
 * companion unlocker first, then the system XInput DLL, so every standard
 * XInput export exists in this proxy. */
void WINAPI ProxyEnable(BOOL enable)
{
    InitOnceExecuteOnce(&original_once, load_original, NULL, NULL);
    InitOnceExecuteOnce(&system_once, load_system, NULL, NULL);
    if (original_enable) {
        original_enable(enable);
        return;
    }
    if (system_enable) system_enable(enable);
}

DWORD WINAPI ProxyGetBatteryInformation(DWORD index, BYTE dev_type, XINPUT_BATTERY_INFORMATION *battery)
{
    XINPUT_GAMEPAD pad;
    if (!battery) return ERROR_BAD_ARGUMENTS;
    InitOnceExecuteOnce(&original_once, load_original, NULL, NULL);
    InitOnceExecuteOnce(&system_once, load_system, NULL, NULL);
    if (original_get_battery) {
        DWORD result = original_get_battery(index, dev_type, battery);
        if (result == ERROR_SUCCESS || index != 0) return result;
    }
    if (system_get_battery && index == 0) {
        DWORD result = system_get_battery(0, dev_type, battery);
        if (result == ERROR_SUCCESS) return ERROR_SUCCESS;
    }
    if (index != 0) return ERROR_DEVICE_NOT_CONNECTED;
    if (!read_fallback(&pad, NULL)) return ERROR_DEVICE_NOT_CONNECTED;
    battery->BatteryType = BATTERY_TYPE_WIRED;
    battery->BatteryLevel = BATTERY_LEVEL_FULL;
    return ERROR_SUCCESS;
}

DWORD WINAPI ProxyGetKeystroke(DWORD index, DWORD reserved, XINPUT_KEYSTROKE *keystroke)
{
    if (!keystroke) return ERROR_BAD_ARGUMENTS;
    InitOnceExecuteOnce(&original_once, load_original, NULL, NULL);
    InitOnceExecuteOnce(&system_once, load_system, NULL, NULL);
    if (original_get_keystroke) {
        DWORD result = original_get_keystroke(index, reserved, keystroke);
        if (result == ERROR_SUCCESS || index != 0) return result;
    }
    if (system_get_keystroke && index == 0) return system_get_keystroke(0, reserved, keystroke);
    return ERROR_DEVICE_NOT_CONNECTED;
}

DWORD WINAPI ProxyGetAudioDeviceIds(DWORD index, LPWSTR render_device_id, UINT *render_count,
                                    LPWSTR capture_device_id, UINT *capture_count)
{
    InitOnceExecuteOnce(&original_once, load_original, NULL, NULL);
    InitOnceExecuteOnce(&system_once, load_system, NULL, NULL);
    if (original_get_audio) {
        DWORD result = original_get_audio(index, render_device_id, render_count,
                                          capture_device_id, capture_count);
        if (result == ERROR_SUCCESS || index != 0) return result;
    }
    if (system_get_audio && index == 0)
        return system_get_audio(0, render_device_id, render_count, capture_device_id, capture_count);
    if (render_count) *render_count = 0;
    if (capture_count) *capture_count = 0;
    return ERROR_DEVICE_NOT_CONNECTED;
}

/* --- is_license_valid runtime override for larp.exe / vodka.exe ---
 * Runs on DLL load (via DllMain worker thread): scans the host exe's
 * loaded image for the `lea rax,[rip+disp]; cmp rdx,rax; sete al; ret`
 * license-check sequence and replaces its head with `mov al,1; ret`
 * (patched in memory). Because this runs every time the game starts,
 * an exe update can no longer strip the unlock.
 */

static const BYTE kIsoNeedle[] = {
    0x48, 0x8D, 0x05, 0xFF, 0xFF, 0xFF, 0xFF,
    0x48, 0x39, 0xC2, 0x0F, 0x94, 0xC0, 0xC3
};
static const BYTE kIsoOverride[] = {
    0xB0, 0x01, 0xC3, 0x90, 0x90, 0x90, 0x90
};

static BOOL mem_match(const BYTE *mem, const BYTE *needle, SIZE_T len) {
    SIZE_T i;
    for (i = 0; i < len; ++i)
        if (mem[i] != needle[i] && needle[i] != 0xFF)
            return FALSE;
    return TRUE;
}

static DWORD WINAPI patch_exe_thread(LPVOID ctx) {
    (void)ctx;
    HMODULE hExe = GetModuleHandleW(NULL);
    if (!hExe) return 1;
    PIMAGE_DOS_HEADER dos = (PIMAGE_DOS_HEADER)hExe;
    if (dos->e_magic != 0x5A4D) return 1;
    PIMAGE_NT_HEADERS nt = (PIMAGE_NT_HEADERS)((BYTE*)hExe + dos->e_lfanew);
    if (nt->Signature != 0x00004550) return 1;
    SIZE_T img = nt->OptionalHeader.SizeOfImage;
    SIZE_T needle_len = sizeof(kIsoNeedle);
    SIZE_T i;
    for (i = 0; i + needle_len <= img; ++i) {
        BYTE *p = (BYTE*)hExe + i;
        if (mem_match(p, kIsoNeedle, needle_len)) {
            DWORD old;
            if (VirtualProtect(p, sizeof(kIsoOverride), PAGE_EXECUTE_READWRITE, &old)) {
                memcpy(p, kIsoOverride, sizeof(kIsoOverride));
                VirtualProtect(p, sizeof(kIsoOverride), old, &old);
            }
            break;
        }
    }
    return 0;
}

BOOL WINAPI DllMain(HINSTANCE hinstDLL, DWORD fdwReason, LPVOID lpvReserved) {
    if (fdwReason == DLL_PROCESS_ATTACH) {
        DisableThreadLibraryCalls(hinstDLL);
        CreateThread(NULL, 0, patch_exe_thread, NULL, 0, NULL);
    }
    return TRUE;
}
