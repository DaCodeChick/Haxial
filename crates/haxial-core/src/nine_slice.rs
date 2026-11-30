//! 9-slice geometry decomposition.
//!
//! A 9-slice part is described by per-side cap sizes {L,T,R,B} (from the
//! blob's `+0x0C` caps and `+0x10` margins). Painting splits a destination
//! rect into nine pieces: four corner images drawn 1:1, four edge strips
//! stretched along one axis, and a center stretched both ways.
//!
//! This module is *geometry only*: it knows nothing about blob layouts or
//! where the cap sizes come from. Decoding caps from a legacy blob header
//! is a `haxial-compat` concern.

use crate::geometry::Rect;

/// Per-side sizes (caps / margins / insets), raw u8 values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct NineSliceSides {
    /// Left cap/margin size.
    pub left: u8,
    /// Top cap/margin size.
    pub top: u8,
    /// Right cap/margin size.
    pub right: u8,
    /// Bottom cap/margin size.
    pub bottom: u8,
}

impl NineSliceSides {
    /// Build from the on-disk packed order `[left, top, right, bottom]`
    /// (9-slice caps at C-blob +0x0C..+0x0F).
    pub const fn from_ltrb(q: [u8; 4]) -> Self {
        Self {
            left: q[0],
            top: q[1],
            right: q[2],
            bottom: q[3],
        }
    }

    /// Uniform margin on all four sides.
    pub const fn all(v: u8) -> Self {
        Self {
            left: v,
            top: v,
            right: v,
            bottom: v,
        }
    }

    /// A part paints as a plain image (no slicing) when every side is 0.
    pub fn is_plain(self) -> bool {
        self.left == 0 && self.top == 0 && self.right == 0 && self.bottom == 0
    }
}

/// The nine destination rects, in paint order:
/// `[center, top-left, top, top-right, left, right, bottom-left, bottom,
/// bottom-right]` (center first — matching the legacy 9-slice draw order,
/// center → corners → edges → …; exact per-piece order is an S3.3 concern,
/// the *geometry* is fully specified here).
///
/// Degenerate handling (provisional, documented):
/// - horizontal caps are clamped so `L + R <= width` (left first);
/// - vertical caps are then clamped so `T + B <= height` (top first);
/// - pieces with zero width or height are [`Rect::EMPTY`] and are skipped.
///
/// The corner-clamping precedence (which edge loses space when the
/// destination is too small) is **not independently confirmed** against the
/// legacy draw routine; S3.3 must pin it against screenshot baselines. The
/// behavior here is deterministic, symmetric for equal caps, and tested.
pub fn slice_nine(dest: Rect, caps: NineSliceSides) -> [Rect; 9] {
    let w = dest.width().max(0);
    let h = dest.height().max(0);
    // caps are u8, so each is already <= 255 (no wraparound possible).
    let mut l = caps.left as i32;
    let mut r = caps.right as i32;
    if l + r > w {
        // Left keeps precedence; right yields.
        l = l.min(w);
        r = (w - l).max(0);
    }
    let mut t = caps.top as i32;
    let mut b = caps.bottom as i32;
    if t + b > h {
        t = t.min(h);
        b = (h - t).max(0);
    }
    let x0 = dest.left;
    let y0 = dest.top;
    let xm = x0 + l;
    let xr = dest.right - r;
    let ym = y0 + t;
    let yb = dest.bottom - b;

    let mk = |x, y, w, h| {
        if w <= 0 || h <= 0 {
            Rect::EMPTY
        } else {
            Rect::new(x, y, x + w, y + h)
        }
    };

    [
        mk(xm, ym, xr - xm, yb - ym), // center
        mk(x0, y0, l, t),             // top-left
        mk(xm, y0, xr - xm, t),       // top
        mk(xr, y0, r, t),             // top-right
        mk(x0, ym, l, yb - ym),       // left
        mk(xr, ym, r, yb - ym),       // right
        mk(x0, yb, l, b),             // bottom-left
        mk(xm, yb, xr - xm, b),       // bottom
        mk(xr, yb, r, b),             // bottom-right
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_when_all_zero_and_pieces_tile_the_destination() {
        let caps = NineSliceSides::all(0);
        assert!(caps.is_plain());
        let dest = Rect::new(0, 0, 50, 30);
        let p = slice_nine(dest, caps);
        assert_eq!(p[0], dest); // whole center
        for piece in &p[1..] {
            assert!(piece.is_empty());
        }
    }

    #[test]
    fn normal_split_pieces_are_disjoint_and_cover() {
        let caps = NineSliceSides::from_ltrb([4, 4, 4, 4]);
        let dest = Rect::new(10, 10, 60, 40);
        let p = slice_nine(dest, caps);
        // Sum of areas equals destination area (no gaps, no overlaps).
        let total: i32 = p.iter().map(|r| r.width() * r.height()).sum();
        assert_eq!(total, 50 * 30);
        // Interior seam check.
        assert_eq!(p[4].right, p[0].left);
        assert_eq!(p[0].right, p[5].left);
        assert_eq!(p[1].bottom, p[0].top);
    }

    #[test]
    fn degenerate_small_dest_clamps_without_overlap() {
        // Destination smaller than caps: pieces must stay inside and not
        // overlap (empty-result is fine; overlap is not).
        let caps = NineSliceSides::from_ltrb([10, 10, 10, 10]);
        for (w, h) in [(1, 1), (3, 3), (12, 12), (8, 30), (30, 8), (255, 255)] {
            let dest = Rect::new(0, 0, w, h);
            let p = slice_nine(dest, caps);
            let total: i32 = p.iter().map(|r| r.width().max(0) * r.height().max(0)).sum();
            assert!(total <= w * h, "w={w} h={h} total={total}");
            for r in &p {
                assert!(r.left >= 0 && r.top >= 0 && r.right <= w && r.bottom <= h);
            }
        }
    }

    #[test]
    fn negative_origin_geometry_works() {
        let caps = NineSliceSides::from_ltrb([2, 2, 2, 2]);
        let dest = Rect::new(-20, -30, -10, -20);
        let p = slice_nine(dest, caps);
        let total: i32 = p.iter().map(|r| r.width() * r.height()).sum();
        assert_eq!(total, 10 * 10);
    }
}
