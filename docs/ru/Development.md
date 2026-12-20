# Сборка и проверки

[English](../en/Development.md)

Эти инструкции относятся к дереву исходников установщика с папкой `installer-rust/`. Версия исходников: `2.0.8-de.3`.

## Инструменты

- Rust stable, цель `x86_64-pc-windows-msvc`;
- Visual Studio Build Tools 2022 с **Desktop development with C++**;
- Windows SDK.

Убедитесь, что установщики получены из официальных источников. Для сборки удобно использовать Developer PowerShell или x64 Native Tools Command Prompt.

```powershell
rustup show
cargo --version
rustc --version
```

## Проверки и сборка

Из корня исходников:

```powershell
cargo test --locked --manifest-path installer-rust/Cargo.toml
cargo build --locked --release --manifest-path installer-rust/Cargo.toml
```

Выходной файл:

```text
installer-rust/target/release/larp-unlocker-installer.exe
```

Установщик использует встроенные DLL из исходного дерева. Пересборка интерфейса не требует пересборки controller proxy.

## Сборка на macOS или Linux

Сборку можно проверить и без Windows, через mingw-w64:

```sh
rustup target add x86_64-pc-windows-gnu
cargo build --locked --release --target x86_64-pc-windows-gnu --manifest-path installer-rust/Cargo.toml
```

`build.rs` проверяет целевую ОС (`CARGO_CFG_TARGET_OS`), поэтому иконка и данные версии встраиваются и при такой сборке. Тесты для этой цели можно только скомпилировать (`cargo test --no-run`), запускать их нужно на Windows.

## Структура кода

| Файл | Назначение |
| --- | --- |
| `src/app.rs` | Мастер из пяти шагов (egui) |
| `src/core.rs` | Установка, обновление, восстановление, патчи EXE, папка `UnlockDE-backup` |
| `src/watcher.rs` | Watcher в трее: автозапуск, список папок, проверка каждые 30 секунд |
| `src/main.rs` | Точка входа и флаги командной строки |
| `src/diagnostic.rs` | `--check-controller` |

## Текущее состояние проверок

Для `2.0.8-de.3`:

- `cargo build --release` без предупреждений;
- 15 модульных тестов пройдены: установка, обновление, повторный патч после обновления игры, восстановление, перенос старых копий `*.backup-*`, чужие файлы контроллера, восстановление после обновления EXE игрой;
- все функции мастера и watcher вручную проверены на Vodka;
- остальные runner вручную не проверялись;
- тесты используют подготовленные временные данные и не подтверждают работу на реальных игровых версиях;
- автоматизированного UI-теста нет.

## Ручная проверка перед выпуском

- Открыть окно на стандартном и минимальном размерах.
- Убедиться, что путь подставляется только при включённом **Remember this game folder**.
- Проверить пять шагов, кнопки **Back** и **Start over**.
- Убедиться, что до шага проверки игровые файлы не меняются.
- Проверить установку, обновление со старой версии, включение и выключение контроллера, watcher и **Restore** в разрешённой тестовой среде.
- Проверить, что в игровой папке не остаются файлы `*.backup-*` и `*.tmp`.
- Проверить права на публикацию каждого распространяемого файла.

## Ошибка `link.exe not found`

Нужны MSVC Build Tools и Windows SDK, а не только VS Code. Откройте Developer PowerShell / Command Prompt после установки и повторите сборку.

## Перед публикацией

Не включайте `target/`, локальные логи, токены и игровые материалы. Для конкретного собранного EXE вычислите новый SHA-256:

```powershell
Get-FileHash installer-rust/target/release/larp-unlocker-installer.exe -Algorithm SHA256
```

Хеш старого upstream-релиза не подходит для изменённого EXE.
