# Safety and provenance

[Русский](../ru/Safety-and-Provenance.md)

## Project base

Unlock DE uses a locally reworked interface of the original project [Qu34tin/VI-Larp-UED-VVC-Unlocker](https://github.com/Qu34tin/VI-Larp-UED-VVC-Unlocker).

The source for this work came from a GitHub archive at a revision that starts with `972eba6`. Version `2.0.8-de.1` changed the look and the typography and made the wizard simpler. Version `2.0.8-de.3` added the five-step wizard, the `UnlockDE-backup` folder, optional controller support and the optional watcher.

The name Unlock DE does not mean it works with any product that has "Definitive Edition" in its name.

## What to know

- The installer can change files in the game folder you choose.
- The DLL is loaded into the game process.
- The EXE and the DLLs have no digital signature.
- The `UnlockDE-backup` folder does not replace your own copy of the whole folder.
- With the watcher on, the installer copies itself to `%LOCALAPPDATA%\UnlockDE`, adds a login entry in `HKCU\...\Run` and changes the game EXE by itself after a game update. See [watcher](Watcher.md).
- A successful build is not a security audit.
- Unit tests do not prove that a given game version works.

Do not use the project with content you do not have the rights to. Do not turn off system protection to install.

## Distribution rights

The upstream `LICENSE` file names the MIT License, but its **License scope** section limits it to these old files:

```text
Install Gimzzy Ultimate and Vintage.cmd
Installer.ps1
InstallerCore.ps1
tests/InstallerCore.Tests.ps1
```

The DLLs, the website, the documentation and the artwork are excluded by name, and the Rust source is not in the list. The `Cargo.toml` metadata alone does not settle this.

The repository owner confirmed they have permission to distribute the source code and the embedded DLLs before publishing `v2.0.8-de.1`. That permission is not published as a new general license. Ask the rights holders about the terms for using and distributing each component; you cannot declare the whole project MIT.

The repository keeps the original license text as `LICENSE-UPSTREAM`, the Rust source, the proxy source and the DLLs needed to build. The old upstream EXE, its website and the website artwork are not part of this publication.
