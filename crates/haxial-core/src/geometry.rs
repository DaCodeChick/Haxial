//! Geometry primitives shared by every painting path.
//!
//! Four coordinate spaces exist in the legacy renderer (see
//! `research/appearance-edit/19-s2-widget-geometry.md`):
//!
//! 1. **Serialized**: u16x4 per widget record (sign-extended into raw space).
//! 2. **Widget raw**: i32 unscaled coordinates as stored in widget records.
//! 3. **Widget scaled**: raw coordinates transformed by `scaleQuad`
//!    (numerator/denominator, truncating).
//! 4. **Screen/client**: widget-scaled coordinates plus a parent offset.
//!
//! All painting and clipping happens in *scaled* space; raw values are only
//! an intermediate. These types keep the spaces expressible without implicit
//! conversions: [`Quad`] (window/client outer), [`Rect`] (clipped region),
//! [`Insets`] (border/9-slice insets), [`ClipStack`] (nesting).
//!
//! Two distinct kinds of operation are kept apart deliberately:
//!
//! - **Representation conversions** between [`Rect`] and [`Quad`] go through
//!   [`TryFrom`] and *fail* when a component would
//!   overflow `i32`. They never wrap silently.
//! - **Coordinate-space transformations** ([`Rect::translate`],
//!   [`Rect::inflate`], [`Insets::scale`]) saturate, because they model
//!   hardware-space arithmetic where results are clamped, not reinterpreted.

use thiserror::Error;

/// Raised when a coordinate conversion or arithmetic step cannot preserve
/// `i32` components (e.g. a `Quad` whose width exceeds `i32::MAX`, or a
/// `Rect` whose `left..right` span overflows).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("coordinate overflow: {0}")]
pub struct CoordinateOverflow(&'static str);

/// Rectangle in inclusive-left / exclusive-right convention:
/// `width = right - left`. Painting a rect with `width <= 0` or
/// `height <= 0` draws nothing.
///
/// All arithmetic is saturating; coordinates never wrap around.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rect {
    /// Left edge, inclusive.
    pub left: i32,
    /// Top edge, inclusive.
    pub top: i32,
    /// Right edge, exclusive (span is `right - left`).
    pub right: i32,
    /// Bottom edge, exclusive (span is `bottom - top`).
    pub bottom: i32,
}

impl Rect {
    /// Raw constructor: does not sort or validate. A rect with
    /// non-positive span is representable; [`Self::is_empty`] flags it
    /// and [`Self::normalized`] can repair the coordinate order.
    pub const fn new(left: i32, top: i32, right: i32, bottom: i32) -> Self {
        Self {
            left,
            top,
            right,
            bottom,
        }
    }

    /// Build from left/top/width/height. Coordinates *saturate* at the
    /// `i32` bounds instead of wrapping (hardware-space semantics).
    pub const fn from_ltwh(left: i32, top: i32, width: i32, height: i32) -> Self {
        Self {
            left,
            top,
            right: left.saturating_add(width),
            bottom: top.saturating_add(height),
        }
    }

    /// The empty rect; drawing or clipping against it is a no-op.
    pub const EMPTY: Rect = Rect::new(0, 0, 0, 0);

    /// Span width, saturating (a rect spanning more than `i32::MAX` pixels
    /// reports `i32::MAX`; such rects only arise from corrupt input).
    #[inline]
    pub const fn width(self) -> i32 {
        self.right.saturating_sub(self.left)
    }

    /// Span height, saturating. See [`Rect::width`].
    #[inline]
    pub const fn height(self) -> i32 {
        self.bottom.saturating_sub(self.top)
    }

    /// `true` when either span is non-positive: degenerate/inverted
    /// rects are legal values but draw nothing.
    #[inline]
    pub const fn is_empty(self) -> bool {
        self.width() <= 0 || self.height() <= 0
    }

    /// Sort coordinates so `left <= right`, `top <= bottom`. Mirrors the
    /// legacy `sort4` used when u16x4 records have bits 15 set (negative
    /// widths/heights in serialized space).
    pub fn normalized(self) -> Rect {
        Rect::new(
            self.left.min(self.right),
            self.top.min(self.bottom),
            self.left.max(self.right),
            self.top.max(self.bottom),
        )
    }

    /// Translate in saturated hardware space (no wraparound).
    #[inline]
    pub const fn translate(self, dx: i32, dy: i32) -> Rect {
        Rect::new(
            self.left.saturating_add(dx),
            self.top.saturating_add(dy),
            self.right.saturating_add(dx),
            self.bottom.saturating_add(dy),
        )
    }

    /// Grow outward by `n` on every side (negative `n` shrinks), saturating.
    #[inline]
    pub const fn inflate(self, n: i32) -> Rect {
        Rect::new(
            self.left.saturating_sub(n),
            self.top.saturating_sub(n),
            self.right.saturating_add(n),
            self.bottom.saturating_add(n),
        )
    }

    /// Shrink by `n` on every side. `deflate(i32::MIN)` is defined (it
    /// saturates to full expansion, mirroring `inflate(i32::MAX)`), so no
    /// input can panic through negation overflow.
    #[inline]
    pub const fn deflate(self, n: i32) -> Rect {
        match n.checked_neg() {
            Some(n) => self.inflate(n),
            None => self.inflate(i32::MAX),
        }
    }

    /// Intersection; `None` when the intersection is empty (skip-draw case).
    /// Order-independent (symmetric).
    pub fn intersection(self, other: Rect) -> Option<Rect> {
        let r = Rect::new(
            self.left.max(other.left),
            self.top.max(other.top),
            self.right.min(other.right),
            self.bottom.min(other.bottom),
        );
        if r.is_empty() { None } else { Some(r) }
    }

    /// Half-open containment (`left <= x < right`, `top <= y < bottom`).
    #[inline]
    pub const fn contains(self, x: i32, y: i32) -> bool {
        x >= self.left && x < self.right && y >= self.top && y < self.bottom
    }
}

/// Convert a `Quad` (origin + size) to a `Rect` (corner coordinates).
/// Fails when `x + width` or `y + height` would overflow `i32` — the
/// size is *not* silently truncated or wrapped.
impl TryFrom<Quad> for Rect {
    type Error = CoordinateOverflow;

    fn try_from(q: Quad) -> Result<Self, Self::Error> {
        let right =
            q.x.checked_add(q.width)
                .ok_or(CoordinateOverflow("Quad.x + width"))?;
        let bottom =
            q.y.checked_add(q.height)
                .ok_or(CoordinateOverflow("Quad.y + height"))?;
        Ok(Rect::new(q.x, q.y, right, bottom))
    }
}

/// Convert a `Rect` back to a `Quad`. Fails when a span exceeds
/// `i32::MAX` (only reachable from corrupt/extreme coordinates).
impl TryFrom<Rect> for Quad {
    type Error = CoordinateOverflow;

    fn try_from(r: Rect) -> Result<Self, Self::Error> {
        let width = r
            .right
            .checked_sub(r.left)
            .ok_or(CoordinateOverflow("Rect width"))?;
        let height = r
            .bottom
            .checked_sub(r.top)
            .ok_or(CoordinateOverflow("Rect height"))?;
        Ok(Quad::new(r.left, r.top, width, height))
    }
}

/// Unsigned size as used by bitmap/size records; empty when either part is
/// zero.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Size {
    /// Width in pixels (`0` is representable and means empty).
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
}

impl Size {
    /// Raw constructor (no validation).
    pub const fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }
    /// `true` when either dimension is zero.
    #[inline]
    pub const fn is_empty(self) -> bool {
        self.width == 0 || self.height == 0
    }
}

/// Window/client outer quad (x, y, w, h), the form `scaleQuad` operates on
/// for window frames and VWIN client quads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Quad {
    /// Origin x (widget-scaled space for window frames; see module
    /// docs on the four coordinate spaces).
    pub x: i32,
    /// Origin y.
    pub y: i32,
    /// Horizontal span; may be ≤ 0 for degenerate windows (see
    /// [`Self::is_empty`]).
    pub width: i32,
    /// Vertical span.
    pub height: i32,
}

impl Quad {
    /// Raw constructor: keeps signed spans verbatim (negative widths
    /// are meaningful raw data in the legacy scaling path, not errors).
    pub const fn new(x: i32, y: i32, width: i32, height: i32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    /// `true` when either span is zero or negative (nothing to draw).
    #[inline]
    pub const fn is_empty(self) -> bool {
        self.width <= 0 || self.height <= 0
    }
}

/// Per-side border/inset quadruple (9-slice margins and content insets use
/// this shape on disk as four packed bytes or one packed BE u32).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Insets {
    /// Left inset/margin.
    pub left: i32,
    /// Top inset/margin.
    pub top: i32,
    /// Right inset/margin.
    pub right: i32,
    /// Bottom inset/margin.
    pub bottom: i32,
}

impl Insets {
    /// Raw constructor (insets may legitimately be negative; e.g. the
    /// sign-extended raw 9-slice caps before clamping).
    pub const fn new(left: i32, top: i32, right: i32, bottom: i32) -> Self {
        Self {
            left,
            top,
            right,
            bottom,
        }
    }

    /// From the on-disk packed order used by C-blob margins (`{L,T,R,B}`).
    pub const fn from_ltrb_quad(q: [u8; 4]) -> Self {
        Self::new(q[0] as i32, q[1] as i32, q[2] as i32, q[3] as i32)
    }

    /// Scale each side by `num/den`, truncating toward zero. `den == 0`
    /// is treated as identity (defensive; the engine never emits it).
    pub fn scale(self, num: i32, den: i32) -> Insets {
        Insets::new(
            scale_i32(self.left, num, den),
            scale_i32(self.top, num, den),
            scale_i32(self.right, num, den),
            scale_i32(self.bottom, num, den),
        )
    }
}

/// Integer scaling with truncation toward zero, computed in i64 and
/// saturated back to i32.
///
/// `scale_i32(v, num, den) = trunc(v * num / den)`.
///
/// Note: this matches the plain `dst = src * num / den` reading of
/// `scaleQuad` (0x429C70). Whether the legacy routine adds a rounding term
/// before dividing is **unconfirmed** (research open item); exactness against
/// disassembly is an S3.3 widget-verification task. Truncation toward zero on
/// negatives is tested here so any later change is a visible decision.
pub fn scale_i32(v: i32, num: i32, den: i32) -> i32 {
    if den == 0 || num == den {
        return v;
    }
    let prod = (v as i64) * (num as i64);
    // Truncating division toward zero, like C.
    let q = prod / (den as i64);
    q.clamp(i32::MIN as i64, i32::MAX as i64) as i32
}

/// Nesting clip region stack, backed by a private stack of effective
/// clips. `current()` is `None` only when the stack is **empty** (no clip
/// at all); a fully-clipped stack returns `Some(Rect::EMPTY)`. Renderers
/// must skip draws on `Some(EMPTY)` and draw unclipped on `None` —
/// conflating them would either blank normal windows or paint outside
/// clipped regions.
///
/// Storage is private so the depth/intersection invariant cannot be
/// corrupted from outside: pushes always intersect with the current clip,
/// and a disjoint push marks the stack fully-clipped while keeping the
/// push/pop depth balanced.
#[derive(Debug, Clone, Default)]
pub struct ClipStack(Vec<Rect>);

impl ClipStack {
    /// An empty stack (clips nothing — [`Self::current`] is `None`).
    pub fn new() -> Self {
        Self::default()
    }

    /// The effective clip rect: `None` = empty stack (clips nothing);
    /// `Some(EMPTY)` = fully clipped (draws must skip).
    pub fn current(&self) -> Option<Rect> {
        self.0.last().copied()
    }

    /// Push a new clip = intersection with the current clip. A rect that
    /// fails to intersect marks the stack fully-clipped (draws skip) while
    /// keeping the push/pop depth balanced.
    pub fn push(&mut self, clip: Rect) {
        let effective = match self.current() {
            None => clip,
            Some(cur) => cur.intersection(clip).unwrap_or(Rect::EMPTY),
        };
        // Invariant: EMPTY is the internal "fully clipped" marker.
        self.0.push(effective);
    }

    /// Remove the innermost clip (no-op on an empty stack). The stack
    /// never errors: unmatched pops are tolerated, mirroring the
    /// balanced push/pop discipline of the legacy clip chain.
    pub fn pop(&mut self) {
        self.0.pop();
    }

    /// Current nesting depth (number of pushed clips).
    pub fn depth(&self) -> usize {
        self.0.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn intersection_is_symmetric() {
        let cases = [
            (Rect::new(0, 0, 10, 10), Rect::new(5, 5, 15, 15)),
            (Rect::new(-20, -30, -5, -10), Rect::new(-12, -40, 3, -25)),
            (Rect::new(0, 0, 4, 4), Rect::new(4, 0, 8, 4)), // edge-touch: empty
            (Rect::new(-5, -5, 5, 5), Rect::new(1, 1, 2, 2)),
            (Rect::EMPTY, Rect::new(-1, -1, 1, 1)),
        ];
        for (a, b) in cases {
            assert_eq!(a.intersection(b), b.intersection(a), "{a:?} vs {b:?}");
            if a.is_empty() || b.is_empty() {
                assert!(a.intersection(b).is_none());
            }
        }
        assert_eq!(
            Rect::new(0, 0, 10, 10).intersection(Rect::new(5, 5, 15, 15)),
            Some(Rect::new(5, 5, 10, 10))
        );
    }

    #[test]
    fn clip_and_translate_commute() {
        // clip-then-translate == translate-then-clip-with-shifted-clip
        let t = (-37, 91);
        for rect in [
            Rect::new(0, 0, 100, 40),
            Rect::new(-60, -60, -20, -8),
            Rect::new(10, 10, 20, 30),
        ] {
            for clip in [Rect::new(-50, 0, 50, 25), Rect::new(12, 12, 13, 13)] {
                let left = rect.intersection(clip).map(|r| r.translate(t.0, t.1));
                let right = rect
                    .translate(t.0, t.1)
                    .intersection(clip.translate(t.0, t.1));
                assert_eq!(left, right);
            }
        }
    }

    #[test]
    fn inflate_deflate_are_inverse() {
        for rect in [
            Rect::new(0, 0, 10, 10),
            Rect::new(-100, 40, -3, 77),
            Rect::new(i32::MIN / 2, 0, i32::MAX / 2, 5),
        ] {
            for n in [1i32, 7, 200, 65535] {
                assert_eq!(
                    rect.inflate(n).deflate(n),
                    rect,
                    "inverse failed for {rect:?} n={n}"
                );
            }
        }
    }

    #[test]
    fn extreme_arithmetic_saturates_without_panic_or_wrap() {
        // The old `deflate(-n)` panicked on i32::MIN in debug builds.
        let r = Rect::new(0, 0, 10, 10);
        let _ = r.deflate(i32::MIN); // must not panic
        assert_eq!(r.deflate(i32::MIN), r.inflate(i32::MAX));
        // No silent wraparound: translated corner must stay clamped.
        let t = r.translate(i32::MAX, i32::MAX);
        assert_eq!(t.right, i32::MAX);
        // from_ltwh saturates instead of wrapping negative.
        let f = Rect::from_ltwh(i32::MAX - 5, 0, 100, 1);
        assert_eq!(f.right, i32::MAX);
        assert!(f.width() > 0);
        // Saturating width of a full-range-span rect (corrupt-input shape).
        let span = Rect::new(i32::MIN, 0, i32::MAX, 1);
        assert_eq!(span.width(), i32::MAX); // saturates, never wraps to negative
    }

    #[test]
    fn quad_rect_try_conversions_reject_overflow() {
        // Normal roundtrip.
        let q = Quad::new(-8, 3, 64, 40);
        let r = Rect::try_from(q).unwrap();
        assert_eq!(r, Rect::new(-8, 3, 56, 43));
        assert_eq!(Quad::try_from(r).unwrap(), q);
        // Overflowing quad -> error, not a wrapped rect.
        let bad = Quad::new(i32::MAX, 0, 10, 1);
        assert!(Rect::try_from(bad).is_err());
        // Rect whose span exceeds i32 -> Quad conversion errors out.
        let span = Rect::new(i32::MIN, 0, i32::MAX, 1);
        assert!(Quad::try_from(span).is_err());
        // Negative spans are representable (empty), not errors.
        let neg = Quad::new(10, 10, -5, -5);
        let rn = Rect::try_from(neg).unwrap();
        assert!(rn.is_empty());
        assert!(Quad::try_from(rn).is_err() || Quad::try_from(rn) == Ok(neg));
    }

    #[test]
    fn negative_coordinate_clipping() {
        // Painting in negative coordinates must clip correctly, not wrap.
        let clip = Rect::new(-10, -10, 0, 0);
        assert_eq!(
            clip.intersection(Rect::new(-5, -5, 5, 5)),
            Some(Rect::new(-5, -5, 0, 0))
        );
        assert_eq!(clip.intersection(Rect::new(1, 1, 4, 4)), None);
        assert!(Rect::from_ltwh(-4, -4, 8, 8).contains(-1, -1));
        assert!(!Rect::from_ltwh(-4, -4, 8, 8).contains(4, 4)); // half-open
    }

    #[test]
    fn clip_stack_nesting_and_fully_clipped() {
        let mut s = ClipStack::new();
        assert_eq!(s.current(), None); // empty stack clips nothing
        s.push(Rect::new(0, 0, 100, 100));
        s.push(Rect::new(10, 10, 50, 50));
        assert_eq!(s.current(), Some(Rect::new(10, 10, 50, 50)));
        s.push(Rect::new(60, 60, 70, 70)); // disjoint -> fully clipped
        // Some(EMPTY) = "clip to nothing", distinct from None = "no clip".
        assert_eq!(s.current(), Some(Rect::EMPTY));
        s.pop();
        assert_eq!(s.current(), Some(Rect::new(10, 10, 50, 50)));
        s.pop();
        s.pop();
        assert_eq!(s.current(), None);
        assert_eq!(s.depth(), 0);
    }

    #[test]
    fn clip_stack_push_intersects_with_current() {
        // Pushing a bigger rect must not widen the clip (invariant guarded
        // by the private storage).
        let mut s = ClipStack::new();
        s.push(Rect::new(0, 0, 20, 20));
        s.push(Rect::new(-50, -50, 50, 50));
        assert_eq!(s.current(), Some(Rect::new(0, 0, 20, 20)));
        assert_eq!(s.depth(), 2);
    }

    #[test]
    fn scaling_truncates_toward_zero_in_both_signs() {
        assert_eq!(scale_i32(10, 3, 2), 15);
        assert_eq!(scale_i32(11, 3, 2), 16); // 16.5 -> 16
        assert_eq!(scale_i32(-11, 3, 2), -16); // trunc, not floor
        assert_eq!(scale_i32(-10, 3, 2), -15);
        assert_eq!(scale_i32(i32::MAX, 2, 1), i32::MAX); // saturating
        assert_eq!(scale_i32(7, 1, 0), 7); // degenerate den -> identity
        assert_eq!(scale_i32(7, 3, 3), 7);
        // Determinism across the whole coordinate range is exercised by
        // property-style sweep below.
        for v in [-200000i32, -3, -2, -1, 0, 1, 2, 3, 199999] {
            for (n, d) in [(3, 2), (2, 3), (4, 3), (32767, 16384)] {
                let a = scale_i32(v, n, d);
                let b = scale_i32(v, n, d);
                assert_eq!(a, b);
                // Truncation property: matches i64 truncating division.
                let prod = (v as i64) * (n as i64);
                let expect = (prod / (d as i64)).clamp(i32::MIN as i64, i32::MAX as i64) as i32;
                assert_eq!(a, expect);
                assert!(a.signum() == 0 || a.signum() == v.signum());
            }
        }
    }

    #[test]
    fn quad_rect_conversions_roundtrip() {
        let q = Quad::new(-8, 3, 64, 40);
        assert!(!Rect::try_from(q).unwrap().is_empty());
        // Negative serialized widths normalize instead of wrapping (sort4).
        let r = Rect::new(10, 10, 6, 2).normalized();
        assert_eq!(r, Rect::new(6, 2, 10, 10));
    }

    #[test]
    fn insets_scale_truncates() {
        let i = Insets::from_ltrb_quad([3, 5, 7, 11]);
        assert_eq!(i.scale(1, 2), Insets::new(1, 2, 3, 5));
        assert_eq!(i.scale(2, 1), Insets::new(6, 10, 14, 22));
    }

    /// Deterministic PRNG (xorshift64*) — no external property-test dep.
    fn next_u64(s: &mut u64) -> u64 {
        *s ^= *s >> 12;
        *s ^= *s << 25;
        *s ^= *s >> 27;
        s.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Differential property test: `Rect::intersection` must equal the
    /// pointwise intersection of half-open point sets, for random operand
    /// pairs including inverted and degenerate rects. The oracle collects
    /// the actual common points by scanning the operand bounding box —
    /// independent of the min/max implementation under test — and checks
    /// that the returned rect's point set is exactly that set.
    #[test]
    fn intersection_matches_pointwise_oracle() {
        let mut seed = 0x9E37_79B9_7F4A_7C15u64;
        for _ in 0..500 {
            let mk = |s: &mut u64| {
                let l = (next_u64(s) % 81) as i32 - 40;
                let t = (next_u64(s) % 81) as i32 - 40;
                let w = (next_u64(s) % 41) as i32 - 10;
                let h = (next_u64(s) % 41) as i32 - 10;
                Rect::from_ltwh(l, t, w, h)
            };
            let a = mk(&mut seed);
            let b = mk(&mut seed);
            seed = seed.wrapping_add(1);
            let got = a.intersection(b);
            let (minx, maxx) = (
                a.left.min(b.left).min(a.right).min(b.right),
                a.left.max(b.left).max(a.right).max(b.right),
            );
            let (miny, maxy) = (
                a.top.min(b.top).min(a.bottom).min(b.bottom),
                a.top.max(b.top).max(a.bottom).max(b.bottom),
            );
            let common: std::collections::HashSet<(i32, i32)> = (miny..maxy)
                .flat_map(|y| (minx..maxx).map(move |x| (x, y)))
                .filter(|(x, y)| a.contains(*x, *y) && b.contains(*x, *y))
                .collect();
            match got {
                None => assert!(
                    common.is_empty(),
                    "None but {0} common point(s): a={a:?} b={b:?}",
                    common.len()
                ),
                Some(g) => {
                    assert!(!common.is_empty(), "Some({g:?}) but no common point");
                    // Point sets must agree exactly — over the whole bbox,
                    // so overspill *and* undershoot are both caught.
                    for y in miny..maxy {
                        for x in minx..maxx {
                            let want = common.contains(&(x, y));
                            assert_eq!(
                                g.contains(x, y),
                                want,
                                "point ({x},{y}): a={a:?} b={b:?} g={g:?}"
                            );
                        }
                    }
                    // Commutativity and idempotence.
                    assert_eq!(got, b.intersection(a), "asymmetry a={a:?} b={b:?}");
                    assert_eq!(a.intersection(a), if a.is_empty() { None } else { Some(a) });
                }
            }
        }
    }
}
