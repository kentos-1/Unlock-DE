# Building and checks

[Русский](../ru/Development.md)

These steps are for the installer source tree with the `installer-rust/` folder. Source version: `2.0.8-de.3`.

## Tools

- Rust stable, target `x86_64-pc-windows-msvc`;
- Visual Studio Build Tools 2022 with **Desktop development with C++**;
- Windows SDK.

Get the installers from official sources. Developer PowerShell or the x64 Native Tools Command Prompt is the easiest place to build.

```powershell
rustup show
cargo --version
rustc --version
```

## Tests and build

From the root of the source tree:

```powershell
cargo test --locked --manifest-path installer-rust/Cargo.toml
cargo build --locked --release --manifest-path installer-rust/Cargo.toml
```

Output file:

```text
installer-rust/target/release/larp-unlocker-installer.exe
```

The installer embeds the DLLs from the source tree. Rebuilding the interface does not need a rebuild of the controller proxy.

## Building on macOS or Linux

You can also check the build without Windows, with mingw-w64:

```sh
rustup target add x86_64-pc-windows-gnu
cargo build --locked --release --target x86_64-pc-windows-gnu --manifest-path installer-rust/Cargo.toml
```

`build.rs` checks the target OS (`CARGO_CFG_TARGET_OS`), so the icon and version data are embedded in this build too. For this target the tests can only be compiled (`cargo test --no-run`); run them on Windows.

## Code layout

| File | Purpose |
| --- | --- |
| `src/app.rs` | The five-step wizard (egui) |
| `src/core.rs` | Install, update, restore, EXE patches, the `UnlockDE-backup` folder |
| `src/watcher.rs` | Tray watcher: login entry, folder list, check every 30 seconds |
| `src/main.rs` | Entry point and command-line flags |
| `src/diagnostic.rs` | `--check-controller` |

## Current test state

For `2.0.8-de.3`:

- `cargo build --release` has no warnings;
- 15 unit tests pass: install, update, patching again after a game update, restore, moving old `*.backup-*` files, controller files from other tools, restore after the game updated its EXE;
- all wizard and watcher functions were tested by hand on Vodka;
- the other runners were not tested by hand;
- the tests use prepared temporary data and do not prove that real game versions work;
- there is no automated UI test.

## Manual check before a release

- Open the window at the default and the minimum size.
- Check that a path is filled in only when **Remember this game folder** was on.
- Check the five steps and the **Back** and **Start over** buttons.
- Check that no game file changes before the review step.
- In a test setup you are allowed to use, check install, update from an older version, controller support on and off, the watcher and **Restore**.
- Check that no `*.backup-*` or `*.tmp` files stay in the game folder.
- Check that you may publish every file you distribute.

## Error `link.exe not found`

You need the MSVC Build Tools and the Windows SDK, not only VS Code. After installing them, open Developer PowerShell / Command Prompt and build again.

## Before publishing

Do not include `target/`, local logs, tokens or game material. Compute a new SHA-256 for the EXE you built:

```powershell
Get-FileHash installer-rust/target/release/larp-unlocker-installer.exe -Algorithm SHA256
```

The hash of the old upstream release does not apply to a changed EXE.
