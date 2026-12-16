use super::*;
use gpui::{bounds, point, px, size};

fn viewport() -> Bounds<Pixels> {
    bounds(point(px(0.0), px(100.0)), size(px(300.0), px(400.0)))
}

#[test]
fn the_middle_rests_and_the_edges_scroll() {
    let view = viewport();
    assert_eq!(delta(px(300.0), view, px(0.0), px(800.0)), None);
    assert_eq!(delta(px(100.0), view, px(-100.0), px(800.0)), Some(-16.0));
    assert_eq!(delta(px(500.0), view, px(-100.0), px(800.0)), Some(16.0));
    assert_eq!(delta(px(10.0), view, px(0.0), px(800.0)), None);
    assert_eq!(delta(px(500.0), view, px(-800.0), px(800.0)), None);
}

#[test]
fn a_scrolled_list_moves_the_row_under_the_pointer() {
    let view = viewport();
    assert_eq!(index(px(100.0), view, px(0.0), ROW, 10), 0);
    assert_eq!(index(px(355.0), view, px(0.0), ROW, 10), 3);
    assert_eq!(index(px(355.0), view, px(-64.0), ROW, 10), 4);
    assert_eq!(index(px(999.0), view, px(0.0), ROW, 2), 1);
}

#[gpui::test]
fn the_source_stays_dimmed_even_over_itself(_cx: &mut gpui::TestAppContext) {
    for target in ["first", "second"] {
        let drag = ShelfDrag::new("first", Some("first"), Some(target));
        let mut tile = drag.tile(div().id("tile"), theme::ZINC_300);
        let mut row = drag.row(div().id("row"), theme::ZINC_300);
        assert_eq!(tile.style().opacity, Some(0.4));
        assert_eq!(row.style().opacity, Some(0.4));
    }
}
