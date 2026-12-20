# Восстановление

[English](../en/Recovery.md)

Закройте игру, запустите установщик и выберите ту же папку. На шаге действия выберите **Restore the original game files**, проверьте список и нажмите **Restore**.

## Что делает Restore

1. Возвращает исходный EXE игры из `UnlockDE-backup\original`. Если игра обновила EXE после установки, новый EXE остаётся на месте, а старая сохранённая копия переходит в `legacy`. Так Restore не откатывает игру на старую версию.
2. Удаляет `xinput1_4.dll`, `unlocker_original.dll` и `gimzzy_controller_slot.txt`, если их записал установщик. Это проверяется по SHA-256 и по формату файла слота. Чужие файлы остаются.
3. Возвращает остальные исходные файлы игры, например её собственный `xinput1_4.dll`, если он был.
4. Выключает watcher для этой папки.
5. Удаляет папку `UnlockDE-backup`, если она пуста.

## Где лежат копии

```text
<bin>\UnlockDE-backup\
  original\     исходные файлы игры, их возвращает Restore
  legacy\       файлы *.backup-* от версий до 2.0.8-de.3
  install.txt   версия установщика и выбранные параметры
```

Старые версии клали копии рядом с игровыми файлами: `xinput1_4.dll.backup-<id>`, `larp.exe.backup-<id>`, `MiniXS.exe.backup-<id>` и так далее. **Update** и **Restore** переносят их в `UnlockDE-backup`. Самая новая копия с нетронутым файлом игры становится исходным файлом в `original\`, остальные копии попадают в `legacy\`.

Не удаляйте `UnlockDE-backup`, пока установка нужна. Не подставляйте DLL из случайных источников.

## Командная строка

```powershell
.\larp-unlocker-installer.exe --restore-larp-backup <папка игры или bin>
.\larp-unlocker-installer.exe --restore-minixs-backup <папка игры или bin>
```

Первая команда возвращает `larp.exe` или `vodka.exe`, вторая `MiniXS.exe` или `MiniVI.exe`. Обе берут файл из `UnlockDE-backup\original`. DLL они не трогают.

## Особые случаи

- Если сохранённого исходного EXE нет, Restore сообщает, что EXE остаётся пропатченным (`still patched`). Используйте свою копию папки или проверку файлов в лаунчере игры.
- `UnlockDE-backup` не заменяет независимую копию всей папки.
