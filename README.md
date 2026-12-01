# Game Config Editor for Calagopus

Calagopus Panel 1.2.2 extension, package `ily.gfs.configeditor`, version `1.0.0`.

Inspired by the game definition, file selection, and visual/raw editing workflow of Saga Game Config Editor. This is a native Rust/Axum and React/Mantine implementation; the original Blueprint/PHP extension is not included.

## Install

Install `ily_gfs_configeditor.c7s.zip` using Calagopus's native **Add extension** action or `panel-rs extensions add /absolute/path/ily_gfs_configeditor.c7s.zip`, then apply/rebuild extensions as required by the panel. Test on a nonproduction panel before deployment. This source tree is not itself an installable archive; run `scripts/package.ps1` to regenerate it.

The installation migration creates two plugin-owned tables and inserts Minecraft, ARK, Rust, and FiveM definitions once. Later extension updates do not reseed or overwrite administrator changes. Deleting a definition does not delete server files. Removing the extension with migration removal drops its definitions.

## Use

- Admin: open the extension configuration card to manage games and config files. File paths are relative to the server root.
- Server: open **Game Config**. The extension checks which defined files exist, selects the game with the most matching files, and lists those files. Files are never created by this editor.
- Visual mode safely edits simple `properties`, `env`, `ini`, `cfg`, `conf`, and `config` assignments while retaining other lines, comments, and line endings. Canonically formatted JSON can also use visual mode. Other files use the raw editor.
- Click **Save** explicitly. If the file changed after loading, reload it before saving. Reading requires `files.read` and `files.read-content`; writing also requires `files.create`. Admin changes require `extensions.manage`.

The editor reads UTF-8 text files up to 1 MiB or the panel's smaller file manager limit. Symbolic links, ignored paths, absolute paths, and `..` paths are rejected. Keep a backup of important game configuration before editing.
