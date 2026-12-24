use crate::app::TileHit;

fn overlap(a0: f32, a1: f32, b0: f32, b1: f32) -> f32 {
    (a1.min(b1) - a0.max(b0)).max(0.0)
}

pub fn pick_tile(tiles: &[TileHit], current: usize, dx: i32, dy: i32) -> Option<usize> {
    let cur = tiles
        .iter()
        .find(|t| t.node_idx == current)
        .or_else(|| tiles.first())?;
    let cx = cur.rect.x as f32 + cur.rect.width as f32 * 0.5;
    let cy = cur.rect.y as f32 + cur.rect.height as f32 * 0.5;
    let cx0 = cur.rect.x as f32;
    let cx1 = cur.rect.right() as f32;
    let cy0 = cur.rect.y as f32;
    let cy1 = cur.rect.bottom() as f32;
    let mut best: Option<(f32, usize)> = None;
    for tile in tiles {
        if tile.node_idx == cur.node_idx {
            continue;
        }
        let tx = tile.rect.x as f32 + tile.rect.width as f32 * 0.5;
        let ty = tile.rect.y as f32 + tile.rect.height as f32 * 0.5;
        let ddx = tx - cx;
        let ddy = ty - cy;
        let along = ddx * dx as f32 + ddy * dy as f32;
        if along <= 0.01 {
            continue;
        }
        let (perp, overlap_len) = if dx != 0 {
            (
                ddy.abs(),
                overlap(cy0, cy1, tile.rect.y as f32, tile.rect.bottom() as f32),
            )
        } else {
            (
                ddx.abs(),
                overlap(cx0, cx1, tile.rect.x as f32, tile.rect.right() as f32),
            )
        };
        let penalty = if overlap_len > 0.5 {
            perp * 0.35
        } else {
            perp * 2.2 + 2.0
        };
        let score = along + penalty;
        if best.map_or(true, |(best_score, _)| score < best_score) {
            best = Some((score, tile.node_idx));
        }
    }
    best.map(|(_, idx)| idx)
}
