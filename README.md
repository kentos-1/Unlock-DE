![Unlock DE project banner](assets/unlock-de-banner.png)

# Unlock DE

[English](#english) | [Русский](#русский)

<a id="english"></a>

## English

**A native Windows installer with a neon Vice City look.**

Unlock DE is based on [VI-Larp-UED-VVC-Unlocker by Qu34tin](https://github.com/Qu34tin/VI-Larp-UED-VVC-Unlocker). It has a five-step wizard, keeps all backups in one folder, and can patch the game again after an update.

> Independent project. Not affiliated with Rockstar Games or Take-Two. Use it only with content you have the rights to use.

### What is new in 2.0.8-de.3

- A five-step wizard: game folder, action, options, review, result.
- No auto-detect. With **Remember this game folder** on, the path is saved in `%APPDATA%\UnlockDE`.
- **Install** becomes **Update** when an install is present. Update moves old backups and replaces old patches.
- All backups go to `UnlockDE-backup\` in the game folder. The game folder has no more `*.backup-*` files.
- Controller support is an option, off by default. Update removes the controller files when you turn it off.
- Optional watcher in the tray: it patches the game again after a Vodka or other launcher update.
- **Restore** puts back the original game files and replaces the old Recovery buttons.
- The result screen lists each changed file with its SHA-256.

### Download

The last published release is [v2.0.8-de.1](https://github.com/kentos-1/Unlock-DE/releases/tag/v2.0.8-de.1). Version 2.0.8-de.3 is not released yet: build it from source (see [building](docs/en/Development.md)).

```powershell
Get-FileHash .\UnlockDE.exe -Algorithm SHA256
```

Compare the result with `SHA256SUMS.txt` of the release. A match shows the file is intact. It does not prove the file is safe.

### Quick start

1. Close the game and make your own copy of its folder.
2. Run `UnlockDE.exe` or a `larp-unlocker-installer.exe` you built yourself.
3. Click **Browse...**, choose the game folder or its `bin` folder, and click **Continue**.
4. Choose **Install** (or **Update**).
5. Choose the options: controller support, watcher, remember the folder.
6. Check the list of changes and click **Install**.
7. Start the game the way you usually do.

Details: [installation](docs/en/Installation.md), [watcher](docs/en/Watcher.md), [recovery](docs/en/Recovery.md).

### Supported runners

| Runner family | Folder to choose |
| --- | --- |
| Gimzzy-Larp / CNF Larp / larp-amd | Game folder or `bin` with `larp.exe` |
| LarpCity | Game folder or `bin` with `larp.exe` |
| Vodka | Folder with `vodka.exe` |
| MiniXS / MiniVI | Folder with `MiniXS.exe` or `MiniVI.exe` |

Support for these runners comes from the original project. Version 2.0.8-de.3 was tested by hand on Vodka only.

### Building

You need Windows, Rust stable for `x86_64-pc-windows-msvc`, Visual Studio Build Tools with **Desktop development with C++**, and the Windows SDK.

```powershell
cargo test --locked --manifest-path installer-rust/Cargo.toml
cargo build --locked --release --manifest-path installer-rust/Cargo.toml
```

Output: `installer-rust/target/release/larp-unlocker-installer.exe`. The release build has no warnings and all 15 unit tests pass. More: [building and checks](docs/en/Development.md).

### Documentation

- [Home](docs/en/Home.md)
- [Content catalog](docs/en/Content-Catalog.md)
- [Installation and interface](docs/en/Installation.md)
- [Watcher](docs/en/Watcher.md)
- [Recovery](docs/en/Recovery.md)
- [Problems and solutions](docs/en/Troubleshooting.md)
- [Building and checks](docs/en/Development.md)
- [Safety and provenance](docs/en/Safety-and-Provenance.md)

### Limits

- The EXE and the DLLs are not signed, so SmartScreen can show a warning.
- The DLL runs inside the game process. Do not install it if you do not trust where it came from.
- The installer changes EXE and DLL files. `UnlockDE-backup` does not replace your own copy of the folder.
- The watcher adds a login entry and changes the game EXE by itself. Antivirus software may block it.
- `--check-controller` is on the command line only.

### Authorship and licensing

Original project: **Qu34tin**, [VI-Larp-UED-VVC-Unlocker](https://github.com/Qu34tin/VI-Larp-UED-VVC-Unlocker).

The original `LICENSE` covers only the old `.cmd`/PowerShell files and excludes the DLLs, the website, the documentation and the artwork. The Rust files are not in that list, so you cannot assume the whole project is MIT. The repository owner confirmed they have permission to distribute the source and the embedded DLLs. That does not give every recipient extra rights. The original text is in [LICENSE-UPSTREAM](LICENSE-UPSTREAM).

<a id="русский"></a>

## Русский

**Нативный Windows-установщик в эстетике неонового Vice City.**

Unlock DE основан на [VI-Larp-UED-VVC-Unlocker от Qu34tin](https://github.com/Qu34tin/VI-Larp-UED-VVC-Unlocker). В нём мастер из пяти шагов, все резервные копии в одной папке и повторный патч после обновления игры.

> Независимый проект. Не связан с Rockstar Games или Take-Two. Используйте только с контентом, на использование которого у вас есть необходимые права.

### Что нового в 2.0.8-de.3

- Мастер из пяти шагов: папка игры, действие, параметры, проверка, результат.
- Папка не ищется автоматически. При включённом **Remember this game folder** путь сохраняется в `%APPDATA%\UnlockDE`.
- Если установка уже есть, **Install** становится **Update**. Update переносит старые копии и заменяет старые патчи.
- Все копии лежат в `UnlockDE-backup\` в игровой папке. Файлов `*.backup-*` в игровой папке больше нет.
- Поддержка контроллера включается отдельно и по умолчанию выключена. Если её выключить, Update удаляет файлы контроллера.
- Необязательный watcher в трее: повторяет патч после обновления Vodka или другого лаунчера.
- **Restore** возвращает исходные файлы игры и заменяет старые кнопки Recovery.
- Экран результата показывает каждый изменённый файл и его SHA-256.

### Скачать

Последний опубликованный релиз: [v2.0.8-de.1](https://github.com/kentos-1/Unlock-DE/releases/tag/v2.0.8-de.1). Версия 2.0.8-de.3 пока не выпущена: соберите её из исходников (см. [сборку](docs/ru/Development.md)).

```powershell
Get-FileHash .\UnlockDE.exe -Algorithm SHA256
```

Сравните значение с `SHA256SUMS.txt` релиза. Совпадение подтверждает целостность файла, но не является гарантией безопасности.

### Быстрый старт

1. Закройте игру и сохраните свою копию её папки.
2. Запустите `UnlockDE.exe` или самостоятельно собранный `larp-unlocker-installer.exe`.
3. Нажмите **Browse...**, выберите папку игры или её `bin` и нажмите **Continue**.
4. Выберите **Install** (или **Update**).
5. Выберите параметры: контроллер, watcher, запомнить папку.
6. Проверьте список изменений и нажмите **Install**.
7. Запускайте игру привычным способом.

Подробнее: [установка](docs/ru/Installation.md), [watcher](docs/ru/Watcher.md), [восстановление](docs/ru/Recovery.md).

### Поддерживаемые runner

| Семейство runner | Папка для выбора |
| --- | --- |
| Gimzzy-Larp / CNF Larp / larp-amd | Папка игры или `bin` с `larp.exe` |
| LarpCity | Папка игры или `bin` с `larp.exe` |
| Vodka | Папка с `vodka.exe` |
| MiniXS / MiniVI | Папка с `MiniXS.exe` или `MiniVI.exe` |

Поддержка этих runner унаследована от исходного проекта. Версия 2.0.8-de.3 вручную проверена только на Vodka.

### Сборка

Нужны Windows, Rust stable для `x86_64-pc-windows-msvc`, Visual Studio Build Tools с **Desktop development with C++** и Windows SDK.

```powershell
cargo test --locked --manifest-path installer-rust/Cargo.toml
cargo build --locked --release --manifest-path installer-rust/Cargo.toml
```

Результат: `installer-rust/target/release/larp-unlocker-installer.exe`. Release-сборка проходит без предупреждений, все 15 модульных тестов проходят. Подробнее: [сборка и проверки](docs/ru/Development.md).

### Документация

- [Главная](docs/ru/Home.md)
- [Каталог контента](docs/ru/Content-Catalog.md)
- [Установка и интерфейс](docs/ru/Installation.md)
- [Watcher](docs/ru/Watcher.md)
- [Восстановление](docs/ru/Recovery.md)
- [Проблемы и решения](docs/ru/Troubleshooting.md)
- [Сборка и проверки](docs/ru/Development.md)
- [Безопасность и происхождение](docs/ru/Safety-and-Provenance.md)

### Ограничения

- EXE и DLL не подписаны: SmartScreen может показать предупреждение.
- DLL выполняется внутри процесса игры. Не устанавливайте её, если не доверяете происхождению.
- Установщик меняет EXE и DLL. `UnlockDE-backup` не заменяет вашу копию папки.
- Watcher добавляет автозапуск и сам меняет EXE игры. Антивирус может его заблокировать.
- `--check-controller` доступна только в командной строке.

### Авторство и лицензирование

Исходный проект: **Qu34tin**, [VI-Larp-UED-VVC-Unlocker](https://github.com/Qu34tin/VI-Larp-UED-VVC-Unlocker).

Исходный `LICENSE` распространяется только на старые `.cmd`/PowerShell-файлы, а DLL, сайт, документация и иллюстрации исключены. Rust-файлов в перечне нет, поэтому нельзя считать весь проект лицензированным по MIT. Владелец репозитория подтвердил наличие разрешения на распространение исходников и встроенных DLL. Это не даёт всем получателям дополнительных прав. Исходный текст: [LICENSE-UPSTREAM](LICENSE-UPSTREAM).
