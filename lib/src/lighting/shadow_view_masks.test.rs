use super::*;
use iso::assets::{AssetKind, SpriteAnchor};

/// An image with one opaque square in the middle of a transparent field, four mask texels
/// across, so a mask texel is one block of the source.
fn chequered() -> Image {
    let (width, height) = (8u16, 8u16);
    let mut bytes = vec![0u8; usize::from(width) * usize::from(height) * 4];
    for y in 0..u32::from(height) {
        for x in 0..u32::from(width) {
            let alpha = if x < 4 { 255 } else { 0 };
            bytes[((y * u32::from(width) + x) * 4 + 3) as usize] = alpha;
        }
    }
    Image {
        bytes,
        width,
        height,
    }
}

fn manifest(frames: &[(&str, SpriteFrame)]) -> AssetManifest {
    AssetManifest {
        schema_version: 2,
        atlas: "content/images/atlas.png".into(),
        atlas_size: SpriteFrame {
            x: 0,
            y: 0,
            width: 8,
            height: 8,
        },
        entries: frames
            .iter()
            .map(|(source, frame)| AssetEntryBuilder::entity(source, *frame))
            .collect(),
    }
}

struct AssetEntryBuilder;

impl AssetEntryBuilder {
    fn entity(source: &str, frame: SpriteFrame) -> iso::assets::AssetEntry {
        iso::assets::AssetEntry {
            id: source.to_owned(),
            kind: AssetKind::Entity,
            source: source.to_owned(),
            data_tiles: None,
            frame: Some(frame),
            frames: None,
            texture: None,
            texture_size: None,
            sheet: None,
            anchor: SpriteAnchor { x: 0.5, y: 1.0 },
            ink: Some(InkBox {
                x: -0.1,
                y: -0.2,
                width: 0.2,
                height: 0.3,
            }),
            color_variants: 0,
            sway: None,
        }
    }
}

#[test]
fn the_mask_is_the_atlas_reduced_and_keeps_solid_areas_solid() {
    let masks = SilhouetteMasks::from_image(
        &chequered(),
        &manifest(&[(
            "/assets/tree/block.svg",
            SpriteFrame {
                x: 0,
                y: 0,
                width: 8,
                height: 8,
            },
        )]),
    );
    let index = masks
        .index_of("/assets/tree/block.svg")
        .expect("the atlas holds it");

    assert!(
        (masks
            .silhouette_of(index)
            .map_or(0.0, |mask| mask.at(0.1, 0.5))
            - 1.0)
            .abs()
            < 1e-9
    );
    assert_eq!(
        masks
            .silhouette_of(index)
            .map_or(0.0, |mask| mask.at(0.9, 0.5)),
        0.0
    );
}

#[test]
fn sampling_outside_the_artwork_reads_nothing() {
    let masks = SilhouetteMasks::from_image(
        &chequered(),
        &manifest(&[(
            "/assets/tree/block.svg",
            SpriteFrame {
                x: 0,
                y: 0,
                width: 8,
                height: 8,
            },
        )]),
    );
    let index = masks.index_of("/assets/tree/block.svg").unwrap();

    assert_eq!(
        masks
            .silhouette_of(index)
            .map_or(0.0, |mask| mask.at(-0.1, 0.5)),
        0.0
    );
    assert_eq!(
        masks
            .silhouette_of(index)
            .map_or(0.0, |mask| mask.at(0.5, 1.4)),
        0.0
    );
}

#[test]
fn an_unknown_silhouette_reads_nothing_instead_of_panicking() {
    let masks = SilhouetteMasks::from_image(&chequered(), &manifest(&[]));

    assert_eq!(masks.index_of("/assets/tree/block.svg"), None);
    assert_eq!(
        masks.silhouette_of(7).map_or(0.0, |mask| mask.at(0.5, 0.5)),
        0.0
    );
}

#[test]
fn a_sprite_sheet_is_not_a_silhouette() {
    let mut manifest = manifest(&[(
        "/assets/player-16/walk.png",
        SpriteFrame {
            x: 0,
            y: 0,
            width: 8,
            height: 8,
        },
    )]);
    manifest.entries[0].texture = Some("content/images/player-16_walk.png".into());
    let masks = SilhouetteMasks::from_image(&chequered(), &manifest);

    assert_eq!(masks.index_of("/assets/player-16/walk.png"), None);
}

#[test]
fn the_ink_of_a_silhouette_comes_straight_from_the_manifest() {
    let masks = SilhouetteMasks::from_image(
        &chequered(),
        &manifest(&[(
            "/assets/rock/block.svg",
            SpriteFrame {
                x: 0,
                y: 0,
                width: 8,
                height: 8,
            },
        )]),
    );

    assert_eq!(
        masks.ink_of("/assets/rock/block.svg"),
        Some(InkBox {
            x: -0.1,
            y: -0.2,
            width: 0.2,
            height: 0.3
        })
    );
    assert_eq!(masks.ink_of("/assets/nothing.svg"), None);
}

#[test]
fn a_repainted_asset_keeps_the_silhouette_of_the_drawing_it_overrides() {
    // The shadows find a caster by the name `entities.json` gives it, which is the drawing.
    // Once an asset is repainted the atlas holds the PNG instead, and if the bank were keyed
    // by the file the entity would simply stop casting a shadow, with nothing to show for it.
    let frame = SpriteFrame {
        x: 0,
        y: 0,
        width: 4,
        height: 8,
    };
    let masks = SilhouetteMasks::from_image(
        &chequered(),
        &manifest(&[("/assets/tree/block.png", frame)]),
    );

    assert!(masks.index_of("/assets/tree/block.png").is_some());
    assert_eq!(
        masks.index_of("/assets/tree/block.svg"),
        masks.index_of("/assets/tree/block.png"),
        "the drawing and its repaint are the same caster"
    );
    assert_eq!(
        masks.ink_of("/assets/tree/block.svg"),
        masks.ink_of("/assets/tree/block.png")
    );
    assert_eq!(masks.index_of("/assets/rock/block.svg"), None);
}
