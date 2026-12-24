use super::*;

#[test]
fn the_strip_has_room_for_a_handful_of_shadows() {
    const { assert!(FIRE_SLOT_COUNT >= 8) };
    // A stamp of the biggest entity still fits its slot: ten tiles at the stamp's resolution.
    const { assert!(10 * FIRE_STAMP_PIXELS_PER_TILE <= FIRE_SLOT_TEXELS) };
}

fn stamp_with_ink(columns: i32, rows: i32, at: (u32, u32)) -> Rc<ShadowStamp> {
    use iso::lighting::MapArea;
    let per = FIRE_STAMP_PIXELS_PER_TILE;
    let (width, height) = (columns as u32 * per, rows as u32 * per);
    let mut alpha = vec![0u8; (width * height) as usize];
    alpha[(at.1 * width + at.0) as usize] = 255;
    Rc::new(ShadowStamp {
        area: MapArea {
            min_x: -1,
            min_y: 0,
            max_x: columns - 2,
            max_y: rows - 1,
        },
        pixels_per_tile: per,
        width,
        height,
        alpha,
    })
}

#[test]
fn a_patch_lists_only_the_cells_with_shadow_in_them() {
    let per = FIRE_STAMP_PIXELS_PER_TILE;
    let patch = FirePatch {
        volume: 0,
        slot: 0,
        stamp: stamp_with_ink(3, 2, (per + 3, 2)),
        cell: (10, 20),
        opacity: 0.5,
    };
    // Tile column 1, row 0 of the stamp, whose tiles start one column west of the caster's.
    assert_eq!(patch.cells(), vec![((10, 20), per, 0)]);
}

#[test]
fn an_empty_stamp_covers_nothing() {
    let patch = FirePatch {
        volume: 0,
        slot: 0,
        stamp: stamp_with_ink(2, 2, (0, 0)),
        cell: (0, 0),
        opacity: 1.0,
    };
    let mut quiet = patch;
    let mut blank = (*quiet.stamp).clone();
    blank.alpha.fill(0);
    quiet.stamp = Rc::new(blank);
    assert!(quiet.cells().is_empty());
}

#[test]
fn nothing_is_planned_without_fires_or_casters() {
    let mut shadows = FireShadows::default();
    let volumes = ShadowVolumes::default();
    let metrics = BoxMetrics {
        tile_width: 320.0,
        box_height: 110.0,
    };
    let caster = FireCaster {
        volume: 0,
        cell: (3, 3),
    };
    let fire = FireSource {
        x: 3.5,
        y: 3.5,
        intensity: 1.0,
    };
    assert!(
        shadows
            .plan(&[caster], &[], &volumes, metrics, 0.016)
            .0
            .is_empty()
    );
    assert!(
        shadows
            .plan(&[], &[fire], &volumes, metrics, 0.016)
            .0
            .is_empty()
    );
    // A volume the scene does not have leaves the caster without a shadow, not a crash.
    let (patches, writes) = shadows.plan(&[caster], &[fire], &volumes, metrics, 0.016);
    assert!(patches.is_empty() && writes.is_empty());
}

#[test]
fn a_dim_fire_casts_no_shadow() {
    let mut shadows = FireShadows::default();
    let volumes = ShadowVolumes::default();
    let metrics = BoxMetrics {
        tile_width: 320.0,
        box_height: 110.0,
    };
    let caster = FireCaster {
        volume: 0,
        cell: (5, 3),
    };
    let fire = FireSource {
        x: 3.5,
        y: 3.5,
        intensity: 0.0,
    };
    assert!(
        shadows
            .plan(&[caster], &[fire], &volumes, metrics, 0.016)
            .0
            .is_empty()
    );
}

fn real_volumes() -> ShadowVolumes {
    ShadowVolumes::read(include_bytes!("../../content/volumes/shadow-volumes.bin"))
}

fn metrics() -> BoxMetrics {
    BoxMetrics {
        tile_width: 320.0,
        box_height: 110.0,
    }
}

fn bonfire() -> FireSource {
    FireSource {
        x: 3.5,
        y: 3.5,
        intensity: 1.0,
    }
}

#[test]
fn a_caster_near_a_fire_gets_a_stamp_written_once_and_then_reused() {
    let volumes = real_volumes();
    assert!(volumes.get(0).is_some());
    let mut shadows = FireShadows::default();
    let caster = FireCaster {
        volume: 0,
        cell: (5, 3),
    };
    let (patches, writes) = shadows.plan(&[caster], &[bonfire()], &volumes, metrics(), 0.1);
    assert_eq!(patches.len(), 1);
    assert_eq!(writes.len(), 1);
    assert_eq!(patches[0].slot, writes[0].slot);
    assert_eq!(patches[0].cell, (5, 3));
    let (again, rewrites) = shadows.plan(&[caster], &[bonfire()], &volumes, metrics(), 0.1);
    assert_eq!(again.len(), 1);
    assert!(rewrites.is_empty());
    assert_eq!(again[0].slot, patches[0].slot);
}

#[test]
fn a_shadow_eases_in_while_its_caster_stays_in_reach() {
    let volumes = real_volumes();
    let mut shadows = FireShadows::default();
    let caster = FireCaster {
        volume: 0,
        cell: (5, 3),
    };
    let first = shadows
        .plan(&[caster], &[bonfire()], &volumes, metrics(), 0.0)
        .0;
    assert_eq!(first[0].opacity, 0.0);
    let mut last = 0.0;
    for _ in 0..4 {
        let patches = shadows
            .plan(
                &[caster],
                &[bonfire()],
                &volumes,
                metrics(),
                FIRE_SHADOW_FADE_SECONDS / 2.0,
            )
            .0;
        assert!(patches[0].opacity >= last);
        last = patches[0].opacity;
    }
    assert!(last > 0.0 && last <= FIRE_SHADOW_OPACITY);
}

#[test]
fn a_caster_out_of_the_fires_reach_casts_nothing() {
    let volumes = real_volumes();
    let mut shadows = FireShadows::default();
    let far = FireCaster {
        volume: 0,
        cell: (400, 400),
    };
    let (patches, writes) = shadows.plan(&[far], &[bonfire()], &volumes, metrics(), 0.1);
    assert!(patches.is_empty() && writes.is_empty());
}

#[test]
fn only_the_nearest_casters_fill_the_strip() {
    let volumes = real_volumes();
    let mut shadows = FireShadows::default();
    let casters: Vec<FireCaster> = (0..FIRE_SLOT_COUNT as i32 + 4)
        .map(|n| FireCaster {
            volume: 0,
            cell: (4 + n % 3, 3 + n / 3),
        })
        .collect();
    let (patches, _) = shadows.plan(&casters, &[bonfire()], &volumes, metrics(), 0.1);
    assert!(patches.len() <= FIRE_SLOT_COUNT);
    let slots: std::collections::HashSet<usize> = patches.iter().map(|p| p.slot).collect();
    assert_eq!(slots.len(), patches.len());
}
