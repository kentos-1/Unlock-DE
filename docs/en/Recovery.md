# Recovery

[Русский](../ru/Recovery.md)

Close the game, run the installer and choose the same folder. At the action step, choose **Restore the original game files**, check the list and click **Restore**.

## What Restore does

1. Puts back the original game EXE from `UnlockDE-backup\original`. If the game updated the EXE after the install, the new EXE stays and the older saved copy moves to `legacy`. So Restore never takes the game back to an older version.
2. Removes `xinput1_4.dll`, `unlocker_original.dll` and `gimzzy_controller_slot.txt` if the installer wrote them. It checks the SHA-256 and the slot file format. Files from other tools stay.
3. Puts back the other original game files, for example the game's own `xinput1_4.dll` if it had one.
4. Turns off the watcher for this folder.
5. Removes the `UnlockDE-backup` folder if it is empty.

## Where the backups are

```text
<bin>\UnlockDE-backup\
  original\     the game's own files, put back by Restore
  legacy\       *.backup-* files from versions before 2.0.8-de.3
  install.txt   installer version and the chosen options
```

Older versions put backups next to the game files: `xinput1_4.dll.backup-<id>`, `larp.exe.backup-<id>`, `MiniXS.exe.backup-<id>` and so on. **Update** and **Restore** move them into `UnlockDE-backup`. The newest backup that holds an untouched game file becomes the original in `original\`. The other backups go to `legacy\`.

Do not delete `UnlockDE-backup` while you need the install. Do not use DLLs from random sources.

## Command line

```powershell
.\larp-unlocker-installer.exe --restore-larp-backup <game or bin folder>
.\larp-unlocker-installer.exe --restore-minixs-backup <game or bin folder>
```

The first command puts back `larp.exe` or `vodka.exe`, the second `MiniXS.exe` or `MiniVI.exe`. Both take the file from `UnlockDE-backup\original`. They do not touch the DLLs.

## Special cases

- If no original EXE was saved, Restore says the EXE is still patched (`still patched`). Use your own copy of the folder, or the file check in the game's launcher.
- `UnlockDE-backup` does not replace your own copy of the whole folder.
