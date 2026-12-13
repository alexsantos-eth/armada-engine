use crate::economy::MerchantKind;

/// A merchant's building on the minimap, as columns from the map's centre.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MapMark {
    pub dx: i32,
    pub dy: i32,
    pub kind: MerchantKind,
}

/// The merchants (their column and kind) that lie within `radius` columns of `centre`.
pub fn marks_around(
    centre: (i32, i32),
    radius: i32,
    merchants: impl IntoIterator<Item = ((i32, i32), MerchantKind)>,
) -> Vec<MapMark> {
    merchants
        .into_iter()
        .map(|((x, y), kind)| MapMark {
            dx: x - centre.0,
            dy: y - centre.1,
            kind,
        })
        .filter(|mark| mark.dx * mark.dx + mark.dy * mark.dy <= radius * radius)
        .collect()
}

#[cfg(test)]
#[path = "marks.test.rs"]
mod tests;
