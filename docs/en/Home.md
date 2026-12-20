# Unlock DE documentation

Unlock DE is a Windows installer based on [VI-Larp-UED-VVC-Unlocker by Qu34tin](https://github.com/Qu34tin/VI-Larp-UED-VVC-Unlocker). It has a step-by-step wizard, one folder for all backups, and an optional watcher that patches the game again after an update.

[Русский](../ru/Home.md)

## Start here

1. Read [safety and provenance](Safety-and-Provenance.md).
2. Follow the [installation guide](Installation.md).
3. To undo the changes, use [recovery](Recovery.md).

## Reference

- [Content catalog: Ultimate, Vintage and The Album](Content-Catalog.md)
- [Watcher: patch again after a game update](Watcher.md)
- [Problems and solutions](Troubleshooting.md)
- [Building and checks](Development.md)

## Current state

Version `2.0.8-de.3`. The wizard has five steps: game folder, action, options, review and result. Controller support and the watcher are separate options, and both are off by default.

The release build has no warnings, and all 15 unit tests pass. All functions were tested by hand on Vodka. The other runners were not tested by hand.

Last published release: [v2.0.8-de.1](https://github.com/kentos-1/Unlock-DE/releases/tag/v2.0.8-de.1). The repository owner confirmed they have permission to distribute the source code and the embedded DLLs.
