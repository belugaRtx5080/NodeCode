# NodeCode v3.0.0 — True GPU Font-Glyph Atlas & Clean Silicon Layout

Follow `AGENTS.md` strictly at all times: keep the project name **NodeCode**, English only (code, UI, reasoning, commits), zero comments (except `// TODO:`), zero emojis or decorative Unicode symbols, sharp `0-1px` corners, matte dark charcoal UI (`#111215` / `#16181D`), and space-separated numbers. Compile cleanly via `make desktop` with zero warnings, bump version to `3.0.0`, commit on `main`, and push to `origin main`.

## Phase 1: Remove Fake White Strips & Dirty Overlays (`crates/nodecode-desktop/src/canvas.rs`, `gpu_canvas.rs`)
- Completely delete all synthetic white horizontal code-strip drawing code (`line_segment` white bars) and delete the diagonal hatch overlay drawn on top of file tiles.
- Move subtle `1px` diagonal hatching (`#171920`) exclusively to the empty canvas background and non-code directory margins.
- Fix overlapping directory labels: only render a directory's header label if it has no child directories covering its top edge AND its screen width is `>= 80px` and screen height is `>= 22px`.

## Phase 2: GPU Instanced Monospace Glyph Atlas (`crates/nodecode-desktop/src/glyph_atlas.rs`, `gpu_canvas.rs`)
- Build a compact `512x512` R8 monochrome **Monospace Font Glyph Atlas** texture at startup containing printable ASCII characters (`32..126`) rasterized cleanly at `12px` cell size.
- In `gpu_canvas.rs`, add a dedicated `wgpu` **Instanced Glyph Pipeline** alongside the `wgpu` Tile/Border Pipeline:
  - Each glyph instance stores `world_pos: vec2<f32>`, `world_size: vec2<f32>`, `uv_min: vec2<f32>`, `uv_max: vec2<f32>`, and `color: vec4<f32>` (muted syntax tint: `#8A94A6` identifiers, `#6E88A8` keywords, `#586070` comments, `#7C8E82` strings).
  - For visible file tiles inside the camera frustum (prioritized by largest screen area, up to `120 000` glyph quads per frame at 280 FPS on RTX 5080), emit actual character glyph instances positioned cleanly in multi-column layout inside each file tile.
  - Because every character is a real GPU-instanced textured quad in world space, zooming out shrinks the actual source code smoothly down to crisp 1-2px micro-text texture, and zooming in reveals crystal-clear readable source code with zero drift, zero white bars, and zero CPU bottleneck.

## Phase 3: Clean Layout Proportions & Release `v3.0.0`
- Ensure the silicon treemap fills `96%` of the central viewport with balanced `12px` margins and `1px` crisp borders (`#262A34`).
- Compile via `make desktop` (zero warnings), bump version to `3.0.0` in `crates/nodecode-desktop/Cargo.toml` and `main.rs`, commit on `main`, and push to `origin main`.
