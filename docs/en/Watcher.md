# Watcher

[Русский](../ru/Watcher.md)

A game or launcher update (for example Vodka) replaces the patched EXE, and the unlock is gone. The watcher applies the patch again.

## Turn it on

At the **Options** step, turn on **Watcher: patch again after a Vodka or other launcher update** and click **Install** or **Update**. The watcher is off by default.

## How it works

- The installer copies itself to `%LOCALAPPDATA%\UnlockDE\UnlockDE-watcher-<version>.exe` and starts that copy with `--watch`. You can delete the downloaded installer afterwards.
- It starts when you sign in to Windows: the value `UnlockDE watcher` in `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`.
- The list of folders is in `%APPDATA%\UnlockDE\watch.txt`.
- Every 30 seconds the watcher checks the size and change time of `xinput1_4.dll`, `unlocker_original.dll` and the game EXE. If a file changed and the install is no longer complete, it runs the install again with the options from `UnlockDE-backup\install.txt`.
- While the game runs, its EXE cannot be replaced. The watcher tries again at the next check.

## Tray menu

| Item | Action |
| --- | --- |
| Status line | The last event |
| **Re-patch now** | Check now and end a pause |
| **Quit until next login** | Stop the watcher until you next sign in to Windows |

## Pause

After 3 repairs in 15 minutes the watcher pauses. The launcher probably checks its files and downloads them again. The watcher then does not try again until you choose **Re-patch now**.

## Unsupported build

If the new game build cannot be patched, the watcher shows `new game build not supported` and does not try again until the files change again. That build needs a new installer version.

## Turn it off

Turn off **Watcher** and choose **Update**, or run **Restore**. The folder leaves the list. When the list is empty, the installer removes the login entry, and the watcher exits at its next check.

## Risk

An unsigned program that adds itself to the login items, copies itself to `%LOCALAPPDATA%` and changes another EXE looks like what antivirus software searches for. Antivirus software may block it. Do not turn off your protection for the watcher.
