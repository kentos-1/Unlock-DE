# Unlock DE v2.0.8-de.3

Not released yet. / Пока не выпущена.

## Changes

- Five-step wizard: game folder, action, options, review, result. No auto-detect; the folder can be saved in `%APPDATA%\UnlockDE`.
- **Update** for an existing install: moves old `*.backup-*` files and replaces old patches.
- All backups in `UnlockDE-backup\` (`original\`, `legacy\`, `install.txt`).
- Controller support is an option, off by default. Update removes the controller files when it is off.
- Optional tray watcher: patches the game again after a launcher update. Pauses after 3 repairs in 15 minutes.
- **Restore** replaces the Recovery buttons and never puts back an EXE older than the game's current one.

## Изменения

- Мастер из пяти шагов: папка игры, действие, параметры, проверка, результат. Без автоматического поиска; папку можно сохранить в `%APPDATA%\UnlockDE`.
- **Update** для существующей установки: переносит старые файлы `*.backup-*` и заменяет старые патчи.
- Все копии в `UnlockDE-backup\` (`original\`, `legacy\`, `install.txt`).
- Поддержка контроллера включается отдельно и по умолчанию выключена. Если она выключена, Update удаляет файлы контроллера.
- Необязательный watcher в трее: повторяет патч после обновления лаунчера. Пауза после 3 повторов за 15 минут.
- **Restore** заменяет кнопки Recovery и не возвращает EXE старше текущего EXE игры.

## Checks / Проверки

Release build without warnings, 15 unit tests pass. All functions tested by hand on Vodka; other runners not tested by hand.

Release-сборка без предупреждений, 15 модульных тестов проходят. Все функции вручную проверены на Vodka; остальные runner вручную не проверялись.

# Unlock DE v2.0.8-de.1

Первая публикация Unlock DE на базе VI-Larp-UED-VVC-Unlocker от Qu34tin.

## Изменения

- Неоновое оформление в эстетике Vice City: закатный баннер, розовые и бирюзовые акценты.
- Увеличенные шрифты и размер окна.
- Прокрутка основной области.
- Два шага установки: выбор папки и подтверждение.
- Убраны вкладка настройки контроллера и кнопка диагностики.
- Поддержка контроллера сохранена со слотом `0` по умолчанию.
- Новые README и Wiki на русском.

## Файлы

- `UnlockDE.exe`: Windows x64, самостоятельный установщик со встроенными DLL.
- `Unlock-DE-v2.0.8-de.1-source.zip`: исходники и компоненты, необходимые для сборки.
- `SHA256SUMS.txt`: SHA-256 EXE и архива.

## Проверки и ограничения

Сборка Release и 16 существующих модульных тестов прошли. Реальные игровые сборки отдельно не тестировались. Внутреннее имя окна: Ultimate + Vintage Unlocker.

Бинарные файлы не подписаны. Перед установкой закройте игру и сохраните независимую резервную копию. DLL выполняется внутри процесса игры; используйте только при доверии к источнику и наличии необходимых прав на контент.

Исходный проект: https://github.com/Qu34tin/VI-Larp-UED-VVC-Unlocker .
Исходная лицензия сохранена в `LICENSE-UPSTREAM`. Владелец репозитория подтвердил наличие разрешения на публикацию исходников и встроенных DLL; это не является новой общей лицензией для всех компонентов.
