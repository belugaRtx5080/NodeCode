# NodeCode Performance & Scale Roadmap (v2.5.0 -> v2.7.0)

Follow `AGENTS.md` strictly at all times: keep the project name **NodeCode**, English only (code, UI, reasoning, commits), zero comments (except `// TODO:`), zero emojis or decorative Unicode symbols, sharp `0-1px` corners, matte dark charcoal UI, and space-separated numbers (`124 568 973`). Work sequentially through all phases without stopping or spawning subagents, compiling cleanly with zero warnings, bumping versions, committing on `main`, and pushing to `origin main`.

## Phase 1: Bounded LRU Source Cache & Virtualized Tree UI (v2.5.0)
- **Fix 18 GB RAM Bloat (`crates/nodecode-desktop/src/canvas.rs`)**:
  - Replace the unbounded `file_cache` `HashMap` with a strict **bounded LRU cache** capped at **64 files** (`<= 16 MB` total memory), evicting least-recently-used files immediately.
  - Only load file contents from disk when a file tile is BOTH inside the viewport frustum AND zoomed in enough to render readable text (`screen_w >= 90.0 && screen_h >= 24.0 && font_size >= 6.0`). Never load file contents at overview zoom.
- **Virtualize Left Directory Tree (`crates/nodecode-desktop/src/panels.rs`)**:
  - Replace full-tree iteration inside `ScrollArea` with `ScrollArea::show_rows(...)` virtualized row rendering over a pre-filtered flat index list of visible directories/files so rendering a 780,000-node tree costs `< 0.1 ms` per frame.
- Compile via `make desktop` (zero warnings), bump version to `2.5.0` in `crates/nodecode-desktop/Cargo.toml` and `main.rs`, commit on `main`, and push to `origin main`.

## Phase 2: Quadtree Spatial Indexing & 12,000-Primitive Frame Budget (v2.6.0)
- **Eliminate 18 Million CPU Line Segments (`core/src/treemap.c`, `crates/nodecode-desktop/src/canvas.rs`)**:
  - Build a flat **Spatial Quadtree** (or area-sorted bounding-volume hierarchy) over `ProjectIndex` immediately after layout computation so frustum queries only visit nodes intersecting the camera viewport and skip sub-pixel branches (`screen_w < 2.0 || screen_h < 2.0`) in `O(log N)` time without iterating all 787,354 nodes.
  - Enforce a strict **per-frame primitive budget (`MAX_FRAME_PRIMITIVES = 12_000`)** and **LOD strip cap**:
    - For overview tiles (`font_size < 6.0`), render a single filled tile rect + `1px` border + at most **3 to 6 batched horizontal code-density strips** (never 18 million individual line segments on CPU), preserving the dense silicon-die visual look at **280 FPS** even on 124M+ lines of code.
    - For zoomed-in tiles (`font_size >= 6.0`), render full readable monospace source lines from the 64-file LRU cache, clipped strictly to the visible viewport slice of the file.
- Compile via `make desktop` (zero warnings), bump version to `2.6.0`, commit on `main`, and push to `origin main`.

## Phase 3: GPU Instanced `wgpu` Renderer & CLI Scale Parity (v2.7.0)
- **Hardware-Accelerated GPU Tile Batching (`crates/nodecode-desktop/src/gpu_canvas.rs`, `canvas.rs`)**:
  - Add an optional/automatic **custom `wgpu` paint callback** (`egui_wgpu::Callback`) that uploads visible tile instances (`pos`, `size`, `color`, `density_seed`, `selected`) into a GPU vertex/instance buffer and draws silicon-die micro-line patterns procedurally in the fragment shader in **1 draw call** at 280 FPS.
- **Scale Parity in `nodecode-cli` (`crates/nodecode-cli/src/treemap_tui.rs`)**:
  - Apply the same viewport frustum culling and sub-cell pruning to the terminal 2D visualizer so opening a 124M-line directory in `nodecode-cli` stays instant (`< 16 ms` per frame).
- Compile all targets cleanly via `make all` (`./nodecode` and `./nodecode-cli`) with zero warnings, bump version to `2.7.0` across workspace, commit on `main`, and push to `origin main`.
