//! Tests for where an explosion looks for what to break.

use super::*;

#[test]
fn it_looks_in_its_chunk_and_in_the_eight_around_it() {
    let centre = ChunkCoord { cx: -2, cy: 5 };
    let chunks: std::collections::HashSet<(i32, i32)> =
        around(centre).map(|one| (one.cx, one.cy)).collect();
    assert_eq!(chunks.len(), 9);
    assert!(chunks.contains(&(-2, 5)));
    assert!(chunks.contains(&(-3, 4)) && chunks.contains(&(-1, 6)));
}
