// SPDX-FileCopyrightText: 2026 Progressive Web Office contributors
// SPDX-License-Identifier: AGPL-3.0-or-later
//! Geometry shared by the drawing and vector painting editors.

/// Euclidean distance to a closed line segment, in the coordinates of the caller.
/// A zero-length segment is a single point.
#[inline]
pub fn segment_distance(point: [f64; 2], start: [f64; 2], end: [f64; 2]) -> f64 {
    let [dx, dy] = [end[0] - start[0], end[1] - start[1]];
    let length_squared = dx * dx + dy * dy;
    let offset = if length_squared > 0.0 {
        let dot = (point[0] - start[0]) * dx + (point[1] - start[1]) * dy;
        (dot / length_squared).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let x = point[0] - (start[0] + offset * dx);
    let y = point[1] - (start[1] + offset * dy);
    norm(x, y)
}

#[cfg(not(all(target_arch = "wasm32", feature = "web-abi")))]
fn norm(x: f64, y: f64) -> f64 {
    x.hypot(y)
}

#[cfg(all(target_arch = "wasm32", feature = "web-abi"))]
fn norm(x: f64, y: f64) -> f64 {
    #[link(wasm_import_module = "Math")]
    extern "C" {
        fn hypot(x: f64, y: f64) -> f64;
    }
    // SAFETY: the web adapter supplies Math.hypot with this scalar signature.
    unsafe { hypot(x, y) }
}

#[cfg(all(target_arch = "wasm32", feature = "web-abi"))]
#[no_mangle]
pub extern "C" fn distance(px: f64, py: f64, x1: f64, y1: f64, x2: f64, y2: f64) -> f64 {
    segment_distance([px, py], [x1, y1], [x2, y2])
}

#[cfg(test)]
mod tests {
    use super::segment_distance;

    #[test]
    fn draw_014_degenerate_stroke_with_fractional_coordinates() {
        let start = [2.5, -1.5];
        assert_eq!(segment_distance(start, start, start), 0.0);
        assert_eq!(segment_distance([3.25, -0.5], start, start), 1.25);
    }
}
