use super::{PADDING, REACH, cell_for, gutter_for};
use crate::shared::ui::views::components::grid;
use crate::shared::ui::views::design::theme;

/// Three cards and their gaps, the shelf's padding, the scrollbar's lane and
/// the frame's border have to fit the column the page gives the shelf, or the
/// last card runs under the scrollbar.
#[test]
fn three_cards_fit_inside_the_shelf() {
    for width in [390.0, 672.0, 1200.0] {
        let cell = cell_for(width);
        let narrow = width < 768.0;
        let gap = grid::gap_for(width);
        let border = if narrow { 0.0 } else { 2.0 };
        let column = width.min(theme::CONTENT_WIDTH);
        let used = cell * 3.0 + gap * 2.0 + PADDING * 2.0 - REACH + gutter_for(width) + border;
        assert!(
            used <= column + 0.001,
            "the shelf overflows its column at {width}: {used} > {column}"
        );
        assert!(
            used + 3.0 > column,
            "the cells must use the column at {width}: {used} of {column}"
        );
    }
}
