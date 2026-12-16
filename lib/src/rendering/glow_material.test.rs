use super::*;
use iso::projection::{GridPoint, ProjectionConfig};

fn stamp_of(focus: crate::assets::sprites::Focus) -> DepthStamp {
    let projection = ProjectionConfig {
        tile_width: 64.0,
        tile_height: 32.0,
        elevation_step: Some(16.0),
        origin_x: 0.0,
        origin_y: 200.0,
    };
    let frame = DepthFrame::new(projection, 0.0, 400.0, GridPoint { x: 0.5, y: 0.5 });
    frame.stamp(
        iso::scene_order::DrawKey {
            depth: 40.0,
            layer: 0,
        },
        focus,
    )
}

#[test]
fn light_on_a_wall_keeps_the_depth_of_its_draw() {
    let stamp = stamp_of(crate::assets::sprites::Focus::Standing);
    let span = span_of(stamp, false);
    assert_eq!(span.x, stamp.least);
    assert_eq!(span.y, stamp.most);
}

#[test]
fn light_on_the_ground_reads_the_depth_of_each_pixel() {
    let stamp = stamp_of(crate::assets::sprites::Focus::Surface { top: 0.0 });
    let span = span_of(stamp, true);
    assert_eq!((span.x, span.y), (OPEN_LEAST, OPEN_MOST));
    assert_eq!(span.z, stamp.lift);
}
