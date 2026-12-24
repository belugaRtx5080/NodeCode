# NodeCode Engineering & Agent Specification

## 1. Absolute Prohibitions
- **No Comments**: Never write comments (`//` or `/* */`) in any source file (C or Rust). The sole exception is `// TODO: <concise task>`.
- **No Emojis or Decorative Symbols**: Strictly forbid emojis, Unicode icons, box-drawing characters, or decorative glyphs in source code, UI labels, buttons, tooltips, and console output. Use plain ASCII text only (e.g., `[ 2D ]`, `[ 3D ]`, `[ SCAN ]`, `[ PROFILER ]`).
- **Strict English Only**: All code, identifiers, file names, UI text, commit messages, and internal agent chain-of-thought/reasoning must be written exclusively in English. Keep reasoning concise and technical.
- **No Rounded UI ("Pillow" Design)**: Maximum allowed border radius is `1px` to `2px` (`0px` preferred). Never create pill-shaped buttons, rounded cards, or soft drop shadows.

## 2. Visual & Industrial UI System
- **Color Palette**: Strictly monochrome grayscale, off-white, and muted steel slate-indigo accents. No rainbow colors, no saturated syntax highlights, no neon gradients.
  - Background Canvas: `#131428`
  - Panels / Sidebars / Directory Headers: `#1C1D34` with `1px solid #282A46` borders
  - Primary Accent / Active State: `#3B4268`
  - Primary Text: `#E6E8F0`
  - Secondary / Muted Text: `#8A8FA8`
  - Visualization Blocks & Hatching: Slate/grayscale steps (`#191B30` to `#34395C`) with diagonal shader/vector hatching for code density and directory regions.
- **Space-Separated Number Formatting**: Every integer, float, byte size, line count, element count, and millisecond metric in the UI and CLI must format thousands with a single space (`1 250 000`, `48 920`, `142.85 ms`, `54.82 MB`). Never use commas or unformatted long numbers.

## 3. Core Functional Requirements (Desktop Priority)
- **Startup & Live Indexing Telemetry**:
  - Display real-time atomic counters during directory scanning (`Files`, `Lines`, `Elapsed ms`).
  - Display an Obsidian-style breakdown of startup phases in milliseconds (`Window/GPU`, `FS Walk`, `Line Parse`, `Layout`, `Total`).
- **Project & File Mini-Manager (Left Panel)**:
  - Allow switching between project directories and browsing folder hierarchies with exact folder sizes (`MB`/`KB`) and click-to-focus camera navigation.
- **2D / 3D Code Space Visualizer (Center Viewport)**:
  - Seamless toggle between `[ 2D ]` orthographic plan and `[ 3D ]` extruded elevation view.
  - 100% space-filling layout with visible directory headers, folder weights, diagonal hatching patterns, and LOD text rendering upon zoom.
- **Code Metrics & Profiler Inspector (Right Panel)**:
  - Exact breakdown of `Code`, `Comments`, and `Blank` lines with percentages and total code weight in `MB`.
  - Per-language breakdown table with monochrome steel progress bars.
  - Toggleable real-time **Profiler** module showing: visible on-screen elements (draw instances), process RAM usage (`RSS MB`), CPU frame time (`ms`), and GPU frame time (`ms`).

## 4. Hybrid Architecture (C Core + Rust UI/CLI)
- **Core Engine (`core/`)**: Pure C17 compiled into static library `build/libnodecode.a` via `clang -std=c17 -O3 -march=native -flto`. Handles `mmap` scanning, line parsing, and layout math.
- **Desktop UI (`crates/nodecode-desktop/`)**: Rust (`eframe` + `egui` / `wgpu`) linking directly to `libnodecode.a` via zero-copy FFI.
- **Terminal CLI (`crates/nodecode-cli/`)**: Rust (`ratatui` + `crossterm`) linking to `libnodecode.a`.
- **Modularity**: Keep each `.c` and `.rs` file focused on a single responsibility and under 300 lines. Always verify clean compilation with zero warnings.

## 5. Git Workflow & Release Versioning
- **Commit Discipline**: After completing any feature, fix, or refactor that compiles cleanly with zero warnings, create a Git commit on branch `main` with a concise English summary of what was added or changed.
- **Version Bumping**: Increment the project version in `Cargo.toml` and application header (`v0.1.0` -> `v0.1.1` for fixes, `v0.2.0` for features, `v1.0.0` for major milestones) whenever preparing a release milestone.
- **Remote Repository**: Target GitHub repository is `https://github.com/belugaRtx5080/NodeCode` (branch `main`). Always keep `LICENSE` intact and push verified commits with `git push origin main`.

## 8. Strict Glyph-Only Code Rendering (No Fake White Bars)
- **Zero Fake White Line Strips**: NEVER draw synthetic white horizontal bars (`line_segment` strips) or white rectangles as fake code placeholders.
- **True Glyph Rendering at All Distances**: File tiles must render actual source code characters using a pre-baked monospace font glyph atlas on the GPU (`wgpu` instanced glyph quad pipeline). At overview zoom, tiny 1-2px glyph quads naturally form authentic code texture; at close zoom, the exact same glyphs are readable text without mode switching.
- **Subtle Background Hatching Only**: Diagonal hatching (`1px` subtle dark lines, `alpha 18`) belongs ONLY on the empty viewport background and empty directory padding, NEVER over the top of source code text.
- **WGSL Keywords**: Never name WGSL shader struct fields `meta` (reserved keyword); use `tile_meta` instead.
