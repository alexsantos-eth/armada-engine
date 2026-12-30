use super::*;

fn picture(wide: u16, high: u16, tone: u8) -> Image {
    let bytes = (0..usize::from(wide) * usize::from(high))
        .flat_map(|at| {
            [
                tone,
                (at % usize::from(wide)) as u8,
                (at / usize::from(wide)) as u8,
                255,
            ]
        })
        .collect();
    Image {
        bytes,
        width: wide,
        height: high,
    }
}

fn pixel(page: &Image, x: usize, y: usize) -> &[u8] {
    let at = (y * page.width() + x) * DEPTH;
    &page.bytes[at..at + DEPTH]
}

#[test]
fn pictures_never_overlap_and_stay_on_their_page() {
    let sizes: Vec<(usize, usize)> = (0..120)
        .map(|n| (40 + n * 4, 30 + (n * 37) % 300))
        .collect();
    let spots: Vec<Spot> = lay(&sizes).into_iter().flatten().collect();
    assert_eq!(spots.len(), sizes.len());
    assert!(spots.iter().any(|spot| spot.page > 0));
    for (at, (a, &(aw, ah))) in spots.iter().zip(&sizes).enumerate() {
        assert!(a.x + aw + MARGIN <= PAGE && a.y + ah + MARGIN <= PAGE);
        for (b, &(bw, bh)) in spots.iter().zip(&sizes).skip(at + 1) {
            let apart = a.page != b.page
                || a.x + aw + 2 * MARGIN <= b.x
                || b.x + bw + 2 * MARGIN <= a.x
                || a.y + ah + 2 * MARGIN <= b.y
                || b.y + bh + 2 * MARGIN <= a.y;
            assert!(apart, "{a:?} and {b:?} overlap");
        }
    }
}

#[test]
fn a_picture_too_large_to_share_keeps_its_own_texture() {
    assert_eq!(lay(&[(1024, 512), (10, 10)])[0], None);
    assert!(lay(&[(1024, 512), (10, 10)])[1].is_some());
}

#[test]
fn a_page_holds_every_picture_whole_with_its_edge_repeated() {
    let pictures = [picture(5, 4, 1), picture(3, 7, 2)];
    let (pages, spots) = compose(&pictures);
    assert_eq!(pages.len(), 1);
    for (source, spot) in pictures.iter().zip(spots) {
        let spot = spot.unwrap();
        for y in 0..source.height() {
            for x in 0..source.width() {
                assert_eq!(
                    pixel(&pages[0], spot.x + x, spot.y + y),
                    pixel(source, x, y)
                );
            }
        }
        assert_eq!(
            pixel(&pages[0], spot.x - 2, spot.y - 2),
            pixel(source, 0, 0)
        );
        let (last_x, last_y) = (source.width() - 1, source.height() - 1);
        assert_eq!(
            pixel(&pages[0], spot.x + last_x + 2, spot.y + last_y + 2),
            pixel(source, last_x, last_y)
        );
    }
}

#[test]
fn no_pictures_need_no_page() {
    let (pages, spots) = compose(&[]);
    assert!(pages.is_empty() && spots.is_empty());
}
