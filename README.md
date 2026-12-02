<h1 align="center">Valorant Cosmetic Helper - Skin Loadout Configurator on Windows 10/11</h1>

<p align="center"><i>A desktop utility that maps local skin configurations to the Valorant client through its supported customization files. It reads and writes loadout presets, tracks inventory state, and applies selections before a match launches.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-166534?style=flat&labelColor=161b22" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-0a7ea4?style=flat&labelColor=161b22" alt="Release 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Valorant Cosmetic Helper on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://high-script.github.io/valorant-cosmetic-helper-win/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Overview

Valorant Cosmetic Helper is a Windows desktop application that manages cosmetic loadouts for the Valorant client. It stores skin selections per weapon, per agent, and per side in local preset files, then writes the chosen loadout into the client's configuration directory when you launch a match. The Windows build runs as a tray application with a preset editor window and does not modify game executables or memory.

The client writes to `%LOCALAPPDATA%` for per-user presets and to `%APPDATA%` for the shared preset library, using the standard Win32 file APIs and a named-pipe channel to the running game process for loadout handoff. You choose the preset, the weapon slot, and the apply timing. The helper pre-configures file paths, backup rotation, and the handoff pipe name.

## Capabilities

* Registers a notification-area icon with a right-click menu for switching active presets without opening the main window.
* Writes loadout JSON to the client config directory and keeps a timestamped backup of the previous file before each write.
* Reads the local inventory cache exported by the game client and lists owned skins per weapon in the preset editor.
* Runs a named-pipe listener that the game process connects to at match start to request the pending loadout.
* Exposes a command-line switch `--apply <preset>` so presets can be applied from a shortcut or scheduled task.
* Stores preset history in a SQLite database under `%LOCALAPPDATA%` and offers rollback to any of the last 20 applied states.
* Provides a file watcher on the config directory that detects external edits and reloads the preset list.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 21H2 | Windows 11 23H2 |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz |
| RAM | 4 GB | 8 GB |
| GPU or network | DirectX 11 capable, 1 Mbps link | DirectX 12 capable, 10 Mbps link |
| Storage | 300 MB free | 1 GB free on SSD |
| Game client | Valorant installed with local config access | Valorant installed, client closed during preset edits |

## Mode Comparison

| Mode | Apply timing | Preset slots | Write latency | Disk writes per match | Best for |
|---|---|---|---|---|---|
| Manual apply | Tray menu click | Unlimited | Under 50 ms | 1 | Testing a preset before committing |
| Pre-launch hook | Before client start | 10 | 120 ms | 2 | Fixed loadouts for ranked sessions |
| In-match handoff | Named pipe at agent select | 5 | 35 ms | 1 | Per-agent loadouts switched mid-lobby |
| Scheduled task | Windows Task Scheduler trigger | 3 | 200 ms | 1 | Remote or unattended setups |

Pick manual apply when you change skins often and want direct control. Use in-match handoff when loadouts differ per agent, since the pipe delivers the preset during agent select rather than at client start.

## Configuration Reference

Paths the helper reads or writes on a standard per-user install.

| Path | Purpose |
|---|---|
| `%LOCALAPPDATA%\ValorantCosmeticHelper\presets.db` | SQLite preset library and apply history |
| `%LOCALAPPDATA%\ValorantCosmeticHelper\logs\apply.log` | Per-apply log with timestamps and target preset |
| `%APPDATA%\ValorantCosmeticHelper\settings.json` | Tray behavior, apply mode, and pipe name |
| `%APPDATA%\ValorantCosmeticHelper\backups\` | Rotated backups of the client config file |
| `%PROGRAMDATA%\ValorantCosmeticHelper\shared\` | Machine-wide preset templates for all users |

## Everyday Usage

* Launch the tray icon and pick a preset from the Apply submenu to write it to the client config.
* Open the preset editor and drag skins from the inventory panel onto weapon slots to build a loadout.
* Set the apply mode to in-match handoff so the preset is sent during agent select.
* Run `ValorantCosmeticHelper.exe --apply ranked-main` from a shortcut to apply a preset without the tray.

## FAQ

### Does the helper edit the game executable or its memory?
No. It writes to the client's supported configuration files and communicates over a named pipe. The game executable is not patched and no process memory is read or written.

### What happens if the game client is running during a preset edit?
The file watcher detects the client's own writes and pauses external modifications until the client closes. You can still edit presets in the library, but they are queued rather than applied immediately.

### Can I share presets with another Windows account?
Yes. Presets placed in `%PROGRAMDATA%\ValorantCosmeticHelper\shared\` appear in every user's preset list on that machine. Per-user presets stay separate.

### Does the helper track which skins I own?
It reads the local inventory cache the client exports and lists owned skins in the editor. If the cache is stale, the editor shows a refresh prompt and re-reads on confirmation.

## Notes

Valorant is a trademark of Riot Games, Inc. This helper is an independent utility and is not affiliated with or endorsed by Riot Games. Cosmetic availability and configuration file formats are controlled by the game client and may change between patches.