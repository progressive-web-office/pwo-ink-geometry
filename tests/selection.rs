// SPDX-FileCopyrightText: 2026 Progressive Web Office contributors
// SPDX-License-Identifier: AGPL-3.0-or-later
use pwo_ink_geometry::segment_distance;

#[test]
fn draw_014_017_018_distance_used_to_select_a_stroke_or_place_a_bend() {
    let a = [0.0, 0.0];
    let b = [6.0, 8.0];
    for (p, expected) in [
        ([3.0, 4.0], 0.0),
        ([-1.0, 7.0], 5.0),
        ([-3.0, -4.0], 5.0),
        ([9.0, 12.0], 5.0),
    ] {
        assert_eq!(segment_distance(p, a, b), expected);
        assert_eq!(segment_distance(p, b, a), expected);
    }
    assert_eq!(segment_distance(b, a, a), 10.0);
}
