//! The strip does not leave the screen empty when there are enough columns to fill it.
//!
//! The viewport is 1200 wide and a column is 600, so two columns fill it.

mod common;

use common::*;

fn right_edge_of_last(space: &komorebi_scrolling::ScrollingSpace<u32>, last: u32) -> i32 {
    let rect = rect(space, last);
    rect.x + rect.width
}

#[test]
fn closing_the_last_column_scrolls_back_instead_of_leaving_the_right_empty() {
    let mut space = strip(options(0.5), 4);

    space.remove_column(&3);

    assert_eq!(right_edge_of_last(&space, 2), 1200);
    assert_eq!(x_of(&space, 1), 0);
}

#[test]
fn a_strip_that_is_shorter_than_the_screen_starts_at_the_left_edge() {
    let mut space = strip(options(0.5), 3);

    space.remove_column(&2);
    space.remove_column(&1);

    assert_eq!(x_of(&space, 0), 0);
}
