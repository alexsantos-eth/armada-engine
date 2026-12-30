use macroquad::prelude::{FilterMode, Image, Rect, Texture2D};

/// The side of a page the kit's pictures are laid on, in pixels.
const PAGE: usize = 2048;
/// The room round a picture on its page: its own edge repeated, so a smooth read never meets a neighbour.
const MARGIN: usize = 2;
/// The largest side a picture may have to share a page; a larger one keeps a texture of its own.
const LARGEST: usize = 640;
/// Bytes a pixel takes.
const DEPTH: usize = 4;

/// A picture of the kit: the texture it is on and the pixels of it that are its own.
#[derive(Clone, Debug)]
pub(crate) struct Art {
    pub(crate) texture: Texture2D,
    pub(crate) area: Rect,
}

impl Art {
    /// The part `source` of the picture, given from its own corner, in pixels of the texture.
    pub(crate) fn part(&self, source: Rect) -> Rect {
        source.offset(self.area.point())
    }
}

/// Where a picture was laid: its page and its corner on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Spot {
    page: usize,
    x: usize,
    y: usize,
}

/// Lays pictures of `sizes` in rows on pages, tallest first; `None` for one too large to share.
fn lay(sizes: &[(usize, usize)]) -> Vec<Option<Spot>> {
    let mut order: Vec<usize> = (0..sizes.len()).collect();
    order.sort_by_key(|&at| std::cmp::Reverse(sizes[at].1));
    let mut spots = vec![None; sizes.len()];
    let (mut page, mut x, mut y, mut tall) = (0, 0, 0, 0);
    for at in order {
        let (wide, high) = sizes[at];
        if wide > LARGEST || high > LARGEST {
            continue;
        }
        let (wide, high) = (wide + 2 * MARGIN, high + 2 * MARGIN);
        if x + wide > PAGE {
            (x, y, tall) = (0, y + tall, 0);
        }
        if y + high > PAGE {
            (page, x, y, tall) = (page + 1, 0, 0, 0);
        }
        spots[at] = Some(Spot {
            page,
            x: x + MARGIN,
            y: y + MARGIN,
        });
        x += wide;
        tall = tall.max(high);
    }
    spots
}

/// Copies `picture` onto a page `PAGE` wide with its corner at `spot`, and its edge into the margin.
fn stamp(page: &mut [u8], picture: &Image, spot: Spot) {
    let (wide, high) = (picture.width(), picture.height());
    for down in 0..high + 2 * MARGIN {
        let from = down.saturating_sub(MARGIN).min(high - 1) * wide * DEPTH;
        let row = &picture.bytes[from..from + wide * DEPTH];
        let start = ((spot.y - MARGIN + down) * PAGE + spot.x) * DEPTH;
        page[start..start + row.len()].copy_from_slice(row);
        for step in 1..=MARGIN {
            let (left, right) = (start - step * DEPTH, start + row.len() + (step - 1) * DEPTH);
            page[left..left + DEPTH].copy_from_slice(&row[..DEPTH]);
            page[right..right + DEPTH].copy_from_slice(&row[row.len() - DEPTH..]);
        }
    }
}

/// The pages `pictures` are laid on, as tall as they are used, and the spot of each picture.
fn compose(pictures: &[Image]) -> (Vec<Image>, Vec<Option<Spot>>) {
    let sizes: Vec<_> = pictures.iter().map(|p| (p.width(), p.height())).collect();
    let spots = lay(&sizes);
    let laid = || spots.iter().zip(pictures);
    let count = spots.iter().flatten().map(|spot| spot.page + 1).max();
    let pages = (0..count.unwrap_or(0))
        .map(|page| {
            let on_page =
                || laid().filter_map(move |(s, p)| s.filter(|s| s.page == page).zip(Some(p)));
            let high = on_page().map(|(s, p)| s.y + p.height() + MARGIN).max();
            let high = high.unwrap_or(1);
            let mut bytes = vec![0; PAGE * high * DEPTH];
            for (spot, picture) in on_page() {
                stamp(&mut bytes, picture, spot);
            }
            Image {
                bytes,
                width: PAGE as u16,
                height: high as u16,
            }
        })
        .collect();
    (pages, spots)
}

/// Uploads `image` as a texture that is read smoothly.
fn upload(image: &Image) -> Texture2D {
    let texture = Texture2D::from_image(image);
    texture.set_filter(FilterMode::Linear);
    texture
}

/// Puts `pictures` on as few textures as they fit in, so drawing one after another is one draw call.
pub(super) fn gather(pictures: &[Image]) -> Vec<Art> {
    let (pages, spots) = compose(pictures);
    let pages: Vec<Texture2D> = pages.iter().map(upload).collect();
    let place = |(picture, spot): (&Image, Option<Spot>)| {
        let (texture, x, y) = match spot {
            Some(spot) => (pages[spot.page].clone(), spot.x, spot.y),
            None => (upload(picture), 0, 0),
        };
        let size = (picture.width() as f32, picture.height() as f32);
        Art {
            texture,
            area: Rect::new(x as f32, y as f32, size.0, size.1),
        }
    };
    pictures.iter().zip(spots).map(place).collect()
}

#[cfg(test)]
#[path = "sheet.test.rs"]
mod tests;
