//! A frame is a list of shapes. Only the tiles where the list differs from the last one are drawn again.
use cmf_wp2_ui::color::blend565;
use cmf_wp2_ui::geom::polar;
use cmf_wp2_ui::text::{big, big_width};
use cmf_wp2_ui::{C, ONE, SIZE, Surface};

pub const MAX: usize = 112;
const TILE: i32 = 16;
const TILES: usize = 30;
pub const PIXELS: usize = (SIZE * TILE) as usize;

#[derive(Clone, Copy, PartialEq)]
pub enum Shape {
    /// Keeps the shapes after it at their places in the list.
    None,
    Disc { x: i16, y: i16, r: i16, c: u16 },
    /// Part of a ring around the middle: `len` of 65536 clockwise of `from`.
    Arc { from: u16, len: i32, inner: i16, outer: i16, c: u16 },
    /// Centred on the middle.
    Text { y: i16, scale: u8, len: u8, s: [u8; 20], c: u16 },
}

#[derive(Clone, Copy)]
pub struct List {
    pub items: [Shape; MAX],
    pub n: usize,
}

impl List {
    pub const fn new() -> List {
        List { items: [Shape::None; MAX], n: 0 }
    }

    fn push(&mut self, s: Shape) {
        if self.n < MAX {
            self.items[self.n] = s;
            self.n += 1;
        }
    }

    pub fn none(&mut self) {
        self.push(Shape::None);
    }

    pub fn disc(&mut self, x: i32, y: i32, r: i32, c: u16) {
        self.push(Shape::Disc { x: x as i16, y: y as i16, r: r as i16, c });
    }

    /// A disc at distance `at` from the middle.
    pub fn dot(&mut self, a: u16, at: i32, r: i32, c: u16) {
        let (x, y) = polar(at, a);
        self.disc(x, y, r, c);
    }

    pub fn arc(&mut self, from: u16, len: i32, inner: i32, outer: i32, c: u16) {
        self.push(Shape::Arc { from, len, inner: inner as i16, outer: outer as i16, c });
    }

    pub fn ring(&mut self, inner: i32, outer: i32, c: u16) {
        self.arc(0, 65536, inner, outer, c);
    }

    pub fn text(&mut self, y: i32, scale: u8, parts: &[&str], c: u16) {
        let (mut s, mut len) = ([0; 20], 0);
        for b in parts.iter().flat_map(|p| p.bytes()).take(20) {
            s[len] = b;
            len += 1;
        }
        self.push(Shape::Text { y: y as i16, scale, len: len as u8, s, c });
    }
}

/// Left, top, right, bottom (outside).
type Area = (i32, i32, i32, i32);

fn area(s: &Shape) -> Area {
    match *s {
        Shape::None => (0, 0, 0, 0),
        Shape::Disc { x, y, r, .. } => {
            let (x, y, r) = (x as i32, y as i32, r as i32);
            (x - r, y - r, x + r + 1, y + r + 1)
        }
        Shape::Arc { from, len, inner, outer, .. } => {
            if len > 49152 {
                return (C - outer as i32, C - outer as i32, C + outer as i32 + 1, C + outer as i32 + 1);
            }
            let mut b = (SIZE, SIZE, 0, 0);
            for i in 0..=16 {
                for r in [inner, outer] {
                    let (x, y) = polar(r as i32, from.wrapping_add((len * i / 16) as u16));
                    b = (b.0.min(x - 5), b.1.min(y - 5), b.2.max(x + 6), b.3.max(y + 6));
                }
            }
            b
        }
        Shape::Text { y, scale, len, s, .. } => {
            let w = big_width(word(&s, len), scale as i32);
            (C - w / 2, y as i32, C - w / 2 + w, y as i32 + 8 * scale as i32)
        }
    }
}

fn word(s: &[u8; 20], len: u8) -> &str {
    core::str::from_utf8(&s[..len as usize]).unwrap_or("")
}

fn mark(dirty: &mut [u32; TILES], s: &Shape) {
    let a = area(s);
    let (x0, y0, x1, y1) = (a.0.max(0), a.1.max(0), a.2.min(SIZE), a.3.min(SIZE));
    if x0 >= x1 || y0 >= y1 {
        return;
    }
    for ty in y0 / TILE..=(y1 - 1) / TILE {
        for tx in x0 / TILE..=(x1 - 1) / TILE {
            if let Shape::Arc { inner, outer, .. } = *s {
                // the nearest and the farthest point of the tile
                let span = |t: i32| {
                    let (a, b) = (t * TILE - C, t * TILE + TILE - 1 - C);
                    (if a > 0 { a } else if b < 0 { -b } else { 0 }, a.abs().max(b.abs()))
                };
                let (x, y) = (span(tx), span(ty));
                let (inner, outer) = (inner as i32, outer as i32);
                if x.0 * x.0 + y.0 * y.0 > outer * outer || x.1 * x.1 + y.1 * y.1 < inner * inner {
                    continue;
                }
            }
            dirty[ty as usize] |= 1 << tx;
        }
    }
}

/// A piece of the screen being put together.
struct Window<'a> {
    a: Area,
    px: &'a mut [u16],
}

impl Surface for Window<'_> {
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u16) {
        let a = self.a;
        let (x0, x1) = (x.max(a.0), (x + w).min(a.2));
        for y in y.max(a.1)..(y + h).min(a.3) {
            if x0 < x1 {
                let row = (y - a.1) * (a.2 - a.0) - a.0;
                self.px[(row + x0) as usize..(row + x1) as usize].fill(c);
            }
        }
    }

    fn text(&mut self, _: i32, _: i32, _: &str, _: u16) {}
}

fn paint(w: &mut Window, s: &Shape) {
    let (a, b) = (w.a, area(s));
    let (x0, y0, x1, y1) = (a.0.max(b.0), a.1.max(b.1), a.2.min(b.2), a.3.min(b.3));
    if x0 >= x1 || y0 >= y1 {
        return;
    }
    let wide = a.2 - a.0;
    match *s {
        Shape::None => {}
        Shape::Text { y, scale, len, s, c } => big(w, b.0, y as i32, word(&s, len), scale as i32, c),
        Shape::Disc { x, y, r, c } => {
            let (cx, cy, r) = (x as i32, y as i32, r as i32);
            for y in y0..y1 {
                for x in x0..x1 {
                    let d = (x - cx) * (x - cx) + (y - cy) * (y - cy);
                    let p = &mut w.px[((y - a.1) * wide + x - a.0) as usize];
                    if d < (r - 1) * (r - 1) {
                        *p = c;
                    } else if d <= r * r {
                        *p = blend565(*p, c, ONE / 2);
                    }
                }
            }
        }
        Shape::Arc { from, len, inner, outer, c } => {
            let (inner, outer) = (inner as i32 * inner as i32, outer as i32 * outer as i32);
            for y in y0..y1 {
                for x in x0..x1 {
                    let (dx, dy) = (x - C, y - C);
                    let d = dx * dx + dy * dy;
                    if d >= inner && d <= outer && (len >= 65536 || (angle(dx, dy).wrapping_sub(from) as i32) < len) {
                        w.px[((y - a.1) * wide + x - a.0) as usize] = c;
                    }
                }
            }
        }
    }
}

/// Hands out the changed pieces of the screen. Without an `old` list that is everything.
pub fn update(old: Option<&List>, new: &List, px: &mut [u16], mut out: impl FnMut(&[u16], i32, i32, i32, i32)) {
    let mut dirty = [0u32; TILES];
    match old {
        None => dirty = [(1 << TILES) - 1; TILES],
        Some(old) => {
            for i in 0..old.n.max(new.n) {
                let at = |l: &List| if i < l.n { l.items[i] } else { Shape::None };
                let (a, b) = (at(old), at(new));
                if a != b {
                    mark(&mut dirty, &a);
                    mark(&mut dirty, &b);
                }
            }
        }
    }
    for (ty, &row) in dirty.iter().enumerate() {
        let (y0, y1) = (ty as i32 * TILE, (ty as i32 * TILE + TILE).min(SIZE));
        let mut tx = 0;
        while tx < TILES as i32 {
            if row >> tx & 1 == 0 {
                tx += 1;
                continue;
            }
            let from = tx;
            while tx < TILES as i32 && row >> tx & 1 != 0 {
                tx += 1;
            }
            let (x0, x1) = (from * TILE, (tx * TILE).min(SIZE));
            let high = (px.len() as i32 / (x1 - x0)).min(TILE); // a smaller buffer takes more turns
            let mut y = y0;
            while y < y1 {
                let a = (x0, y, x1, (y + high).min(y1));
                let n = ((x1 - x0) * (a.3 - y)) as usize;
                px[..n].fill(0);
                let mut w = Window { a, px: &mut px[..n] };
                for s in &new.items[..new.n] {
                    paint(&mut w, s);
                }
                out(&px[..n], x0, y, x1 - x0, a.3 - y);
                y = a.3;
            }
        }
    }
}

/// The angle of (x, y), to about a quarter of a degree.
pub fn angle(x: i32, y: i32) -> u16 {
    let (ax, ay) = (x.abs(), y.abs());
    let (lo, hi) = if ax >= ay { (ay, ax) } else { (ax, ay) };
    if hi == 0 {
        return 0;
    }
    let t = lo * 1024 / hi;
    let a = 8 * t + ((t * (1024 - t)) >> 10) * 2847 / 1024;
    let a = if ax >= ay { a } else { 16384 - a };
    (match (x >= 0, y >= 0) {
        (true, true) => a,
        (false, true) => 32768 - a,
        (false, false) => 32768 + a,
        (true, false) => 65536 - a,
    }) as u16
}

/// How far `a` lies clockwise of `b`.
pub fn apart(a: u16, b: u16) -> i32 {
    a.wrapping_sub(b) as i16 as i32
}

/// A number as text.
pub struct Num([u8; 10], usize);

impl Num {
    pub fn of(mut n: u32) -> Num {
        let mut t = Num([b'0'; 10], 10);
        loop {
            t.1 -= 1;
            t.0[t.1] = b'0' + (n % 10) as u8;
            n /= 10;
            if n == 0 {
                return t;
            }
        }
    }

    pub fn str(&self) -> &str {
        core::str::from_utf8(&self.0[self.1..]).unwrap_or("")
    }
}
