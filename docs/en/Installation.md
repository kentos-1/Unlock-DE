# Installation and interface

[Русский](../ru/Installation.md)

## Before you start

- Close the game.
- Make your own backup copy of the game folder.
- Make sure your account can write to the folder.
- Use only a build from a source you trust.

Do not turn off your antivirus or add the folder to its exclusions to install.

## Step 1. Game folder

The installer does not search for the folder. If **Remember this game folder** was on at the last install, it opens with that folder.

Click **Browse...** and choose the game folder or its `bin` folder:

| Runner | Look for |
| --- | --- |
| Gimzzy / CNF / larp-amd / LarpCity | `larp.exe`, often in `bin` |
| Vodka | `vodka.exe` |
| MiniXS / MiniVI | `MiniXS.exe` or `MiniVI.exe` |

Below the path you see the detected EXE, the runner and the install state:

| State | Meaning |
| --- | --- |
| Not installed yet | This unlocker is not installed in the folder |
| Installed by this version | Installed by the current version |
| Installed by this version, but game files changed | A game or launcher update replaced a file. Choose **Update** |
| Installed by an older version | Files of an older version are present. **Update** moves them and replaces the old patches |
| Installed, but this game build is not supported | This version cannot patch the game build |

Click **Continue**.

## Step 2. Action

- **Install** (or **Update** when an install is present): install the unlocker, and patch the game EXE if the runner needs it.
- **Restore the original game files**: put back the game's own files. Available only when the folder has an install. See [recovery](Recovery.md).

## Step 3. Options

Only **Install** and **Update** have this step.

| Option | What it does |
| --- | --- |
| **Controller support for non-Xbox controllers** | Installs the controller proxy as `xinput1_4.dll`, the unlocker as `unlocker_original.dll` and the slot file `gimzzy_controller_slot.txt` (joystick `0`). When you turn it off, **Update** removes these files |
| **Watcher** | Patches again after a game or launcher update. See [watcher](Watcher.md) |
| **Remember this game folder** | Saves the path in `%APPDATA%\UnlockDE\last_game_folder.txt` |

For an update, the options start as they were at the last install.

## Step 4. Review

The installer lists every change. No game file changes before this step. Close the game and click **Install**, **Update** or **Restore**.

## Step 5. Result

Each changed file is listed with what happened and its SHA-256 before and after. **Open backup folder** opens `UnlockDE-backup`.

If the installer shows an error, do not assume the install worked: keep the message and see [problems and solutions](Troubleshooting.md).

## After installing

Start the game the way you usually do. The installer is not a game launcher and does not download game files.

To change the options, run the installer again and choose **Update**.
