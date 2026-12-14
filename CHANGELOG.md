# Changelog

All notable changes to **NodeCode** are documented in this file.

## [Unreleased] — Roadmap to v1.0.0

### v0.2.0 — Selection & Clipboard
- [X] Mouse drag & `Shift + Arrow` text selection in GPU editor
- [X] System clipboard integration (`Ctrl+C`, `Ctrl+X`, `Ctrl+V`, `Ctrl+A`) via SDL3

### v0.3.0 — Undo/Redo & In-File Search
- [X] Expose `nc_undo` and `nc_redo` in C ABI (`Ctrl+Z` / `Ctrl+Y`)
- [X] In-file search bar (`Ctrl+F`) with live match highlighting & `Enter` jump

### v0.4.0 — Workspace File Operations
- [X] Create new file (`Ctrl+N`) and new folder from the Project sidebar
- [X] Rename and delete files directly inside the GPU desktop workspace

### v0.5.0 — Native Git Awareness
- [X] Display current Git branch in the bottom status bar
- [X] Show `M` (modified) and `U` (untracked) badges in the Project file tree

### v1.0.0 — Complete Minimalist IDE Release
- [X] Interactive bottom terminal drawer (`Ctrl+\``) alongside `F5` code runner
- [-] Clean `README.md` and `install.sh` for single-command Linux installation
- [X] Full audit keeping every source file under 400 lines

---


## - 2026-12-14
### Added

• Interactive bottom Terminal Drawer (Term button / Ctrl+\``) with stateful cd` and command history
• Unified monochrome Zed Slate Gray theme across Desktop, TUI, and CLI
• Right-click context menus in Project Explorer (New File, New Folder, Rename, Delete) and Editor (Cut, Copy, Paste, Select All)
• Native Git branch indicator (git: main) and M / U / A file badges in the Project sidebar

## - 2026-12-14
### Added
- Optional right-hand **Code Minimap** (`Map` button / `Ctrl+M`) with syntax-colored line bars
- Smooth click-and-drag minimap scrubbing with 280 Hz exponential viewport interpolation
- Zed-style collapsible Project Explorer (`v` / `>`), breadcrumb path bar, and `Ctrl+P` Quick-Open file palette

## - 2026-12-14
### Added
- C ABI bridge (`crates/nodecode-core/src/ffi.rs` + `include/nodecode.h`)
- Native C++20 desktop application powered by **SDL3 + OpenGL 3.3 Core + FreeType**
- Shared `~/.local/share/nodecode/stats/events.log` telemetry across CLI, TUI, and GPU Desktop

## - 2026-12-14
### Added
- Clickable `[ + NEW ]` file creation modal and `[ FIND ]` incremental search in `nodecode-tui`

## - 2026-12-14
### Added
- Multi-step Undo/Redo (`Ctrl+Z` / `Ctrl+Y`), smart auto-indent, and bracket auto-closing in `TextBuffer`

## - 2026-12-14
### Added
- Full mouse UI click/scroll support and clickable top bar controls in `nodecode-tui`

## - 2026-12-14
### Added
- Full-screen square Period Stats Dashboard (`24h`, `7d`, `30d`, `All Time`) with 7-day activity bar chart

## - 2026-12-14
### Added
- Workspace file tree scanner (`tree.rs`) and multi-language `F5` code runner (`runner.rs`)

## - 2026-12-14
### Added
- First working release: `nodecode-cli` stats/code viewer, custom incremental syntax lexer, and square TUI editor
