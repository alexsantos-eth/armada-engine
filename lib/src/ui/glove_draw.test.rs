use super::*;

#[test]
fn the_finger_goes_down_through_every_cell() {
    let cell = |press| {
        SHEET.cell(&Hand {
            at: (0.0, 0.0),
            press,
            left: false,
            above: false,
        })
    };
    assert_eq!([cell(0.0), cell(0.43), cell(1.0)], [(0, 0), (3, 0), (3, 1)]);
}
