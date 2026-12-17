#pragma once
#include <windows.h>
#include <mmsystem.h>
#include <xinput.h>
#include <stdint.h>
#include <string.h>

static const WORD joystick_buttons[] = {
    XINPUT_GAMEPAD_A, XINPUT_GAMEPAD_B, XINPUT_GAMEPAD_X, XINPUT_GAMEPAD_Y,
    XINPUT_GAMEPAD_LEFT_SHOULDER, XINPUT_GAMEPAD_RIGHT_SHOULDER,
    XINPUT_GAMEPAD_BACK, XINPUT_GAMEPAD_START,
    XINPUT_GAMEPAD_LEFT_THUMB, XINPUT_GAMEPAD_RIGHT_THUMB
};

static WORD supported_buttons(const JOYCAPSW *caps)
{
    WORD buttons = 0;
    for (unsigned i = 0; i < sizeof(joystick_buttons) / sizeof(joystick_buttons[0]) &&
                         i < caps->wNumButtons; ++i)
        buttons |= joystick_buttons[i];
    if (caps->wCaps & JOYCAPS_HASPOV)
        buttons |= XINPUT_GAMEPAD_DPAD_UP | XINPUT_GAMEPAD_DPAD_RIGHT |
                   XINPUT_GAMEPAD_DPAD_DOWN | XINPUT_GAMEPAD_DPAD_LEFT;
    return buttons;
}

static SHORT map_axis(DWORD value, UINT minimum, UINT maximum, BOOL invert)
{
    if (maximum <= minimum) return 0;
    if (value < minimum) value = minimum;
    if (value > maximum) value = maximum;
    int64_t scaled = ((int64_t)(value - minimum) * 65535) / (maximum - minimum) - 32768;
    return (SHORT)(invert ? -1 - scaled : scaled);
}

static void map_joystick(const JOYCAPSW *caps, const JOYINFOEX *joy, XINPUT_GAMEPAD *pad)
{
    memset(pad, 0, sizeof(*pad));
    for (unsigned i = 0; i < sizeof(joystick_buttons) / sizeof(joystick_buttons[0]) &&
                         i < caps->wNumButtons; ++i)
        if (joy->dwButtons & (1u << i)) pad->wButtons |= joystick_buttons[i];

    if ((caps->wCaps & JOYCAPS_HASPOV) && joy->dwPOV != JOY_POVCENTERED && joy->dwPOV < 36000) {
        unsigned direction = ((joy->dwPOV + 2250) / 4500) % 8;
        if (direction == 7 || direction <= 1) pad->wButtons |= XINPUT_GAMEPAD_DPAD_UP;
        if (direction >= 1 && direction <= 3) pad->wButtons |= XINPUT_GAMEPAD_DPAD_RIGHT;
        if (direction >= 3 && direction <= 5) pad->wButtons |= XINPUT_GAMEPAD_DPAD_DOWN;
        if (direction >= 5 && direction <= 7) pad->wButtons |= XINPUT_GAMEPAD_DPAD_LEFT;
    }

    pad->sThumbLX = map_axis(joy->dwXpos, caps->wXmin, caps->wXmax, FALSE);
    pad->sThumbLY = map_axis(joy->dwYpos, caps->wYmin, caps->wYmax, TRUE);
    if (caps->wCaps & JOYCAPS_HASR)
        pad->sThumbRX = map_axis(joy->dwRpos, caps->wRmin, caps->wRmax, FALSE);
    if (caps->wCaps & JOYCAPS_HASU)
        pad->sThumbRY = map_axis(joy->dwUpos, caps->wUmin, caps->wUmax, TRUE);
}
