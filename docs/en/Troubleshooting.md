# Problems and solutions

[Русский](../ru/Troubleshooting.md)

## Where are the controller settings

Controller support is an option at the **Options** step. There is no slot choice: the installer uses slot `0`.

## The controller does not work

Check that Windows detects the device. The diagnostic is available only from a terminal:

```powershell
.\larp-unlocker-installer.exe --check-controller 15
```

It shows data from Windows XInput and the legacy joystick API. It does not guarantee that the device works in the game.

If you need another index, close the game and write a number from `0` to `255`, with no other text, in `gimzzy_controller_slot.txt` in the game folder. **Update** keeps a valid value.

## Wrong folder

Choose the folder with the matching EXE, or the parent folder that contains `bin`. A path on screen is not enough: check the detected build and the installer's messages.

## Access error or file in use

Close the game: a running game holds its EXE, and the installer cannot replace it (message `close the game first`). Make sure you can write to the folder. Do not run the installer as administrator by reflex: first find out which file is blocked and why.

## SmartScreen or antivirus warning

The binaries are not signed. That explains a warning, but it does not prove they are safe. Check the source, the hash and your right to use them. Do not turn off your protection to continue. The watcher with its login entry is more likely to trigger a warning, see [watcher](Watcher.md).

## The unlock is gone after a game update

A game or launcher update can replace the EXE or the DLL. Run the installer and choose **Update**, or turn on the [watcher](Watcher.md).

If the installer or the watcher says the build is not supported (`not supported`), this version cannot patch that build. Do not force changes to an unknown EXE as a normal fix.

## The watcher is paused

The launcher probably checks its files and undoes the patch. Choose **Re-patch now** in the tray menu. If the pause comes back, turn off the watcher and choose **Update** by hand after updates.

## Reporting a problem

Include your Windows version, the runner family, the exact error text and the steps to reproduce it. Remove personal data from paths and screenshots first. Do not attach game EXEs, DLLs or other protected material.
