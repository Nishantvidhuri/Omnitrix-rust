//! Big Chill's and Humungousaur's own animations, from the user's GIFs. Ice grows in from the rim, then Big Chill
//! comes up in the middle; Humungousaur grows out of the ring: one drawing, shown at any size.
//! The other aliens' drawings are kept here too (`Pic`), see echo.rs, jet.rs and storm.rs.
//! The pictures are two-coloured and packed very small (studio/ice.py); each is unpacked over the last one, in memory
//! the app has anyway (`Work`). The ring is alike in all four quarters, so only one is kept.
use crate::clips::{ALIEN_X, BRAINSTORM, CHROMASTONE, ECHO, GOOP, SPIDERMONKEY, ICE_BODY, ICE_LIGHT, ICE_RING, ICE_USE, JET, TITAN};
use crate::echo::splinter;
use crate::view::{self, SCREEN};
use cmf_wp2_ui::C;
use core::sync::atomic::{AtomicPtr, Ordering};

const N: usize = 233;
const W: usize = 112;
const H: usize = 246;
pub const INK: u16 = 0x2D09;
pub const STEP_MS: u32 = 100;
/// So many pictures does the GIF have.
const ALL: u32 = 30;
/// Big Chill comes up over these: how big he is, of 100, and how bright, of 32.
const RISE_FROM: u32 = 20;
const RISE: [(i32, u32); 7] = [(33, 4), (57, 10), (74, 15), (86, 22), (91, 26), (95, 30), (100, 32)];

/// Humungousaur's drawing, and where the screen's middle is in it.
const TW: usize = 288;
const TH: usize = 332;
const TX: i32 = 140;
const TY: i32 = 124;
/// He grows this long, a new size every `GROW_MS`.
const GROWN_MS: u32 = 2600;
const GROW_MS: u32 = 50;

/// A packed drawing: in the app, or in the watch's storage (extra.bin), where it starts and how long it is.
#[derive(Clone, Copy)]
pub enum Art {
    Here(&'static [u8]),
    Far(u32, u32),
}

impl Art {
    pub fn is_empty(&self) -> bool {
        matches!(self, Art::Here([]) | Art::Far(_, 0))
    }
}

/// So much of a stored one is read at a time.
const PIECE: usize = 1024;

/// The stored bytes at hand: one drawing is unpacked at a time.
#[cfg(not(test))]
fn piece() -> &'static mut [u8; PIECE] {
    static mut AT_HAND: [u8; PIECE] = [0; PIECE];
    unsafe { &mut *core::ptr::addr_of_mut!(AT_HAND) }
}

#[cfg(test)]
fn piece() -> &'static mut [u8; PIECE] {
    std::thread_local!(static MINE: *mut [u8; PIECE] = std::boxed::Box::leak(std::boxed::Box::new([0; PIECE])));
    MINE.with(|p| unsafe { &mut **p })
}

/// What is unpacked.
#[derive(Clone, Copy, PartialEq)]
pub enum Has {
    Nothing,
    Ice,
    Titan,
    Echo,
    Jet,
    Chroma,
    Brain,
    Star,
    Goop,
    Monkey,
    Drink,
    Pills,
    Icons,
    Boom,
}

const RING: usize = N * N / 8 + 1;
/// Room for the largest of them: the drawing.
const ROOM: usize = TW * TH / 8;
const _: () = assert!(crate::icons::WIDE * crate::icons::HIGH <= ROOM * 8);

pub struct Work {
    p: [u16; 4096],
    /// The ring and then Big Chill, or one of the others.
    bits: [u8; ROOM],
    has: Has,
    range: u32,
    code: u32,
    at: usize,
    /// So many of the ring's pictures are unpacked, and is Big Chill?
    done: usize,
    risen: bool,
    /// Which moment the strokes are of, how many there are, and from where to where each layer's go.
    key: u32,
    n: usize,
    layers: [(u16, u16); 3],
}

impl Work {
    #[cfg(test)]
    pub const fn new() -> Work {
        Work { p: [0; 4096], bits: [0; ROOM], has: Has::Nothing, range: 0, code: 0, at: 0, done: 0, risen: false, key: 0, n: 0, layers: [(0, 0); 3] }
    }

    /// Forgets what is there: the memory held something else.
    pub fn clear(&mut self) {
        (self.has, self.done, self.risen) = (Has::Nothing, 0, false);
    }

    fn begin(&mut self, data: Art) {
        self.p.fill(1024);
        self.key = 0; // the strokes were there
        (self.range, self.code, self.at) = (u32::MAX, 0, 0);
        for _ in 0..4 {
            self.code = self.code << 8 | self.next(data);
        }
    }

    fn next(&mut self, data: Art) -> u32 {
        let at = self.at;
        self.at += 1;
        match data {
            Art::Here(b) => b.get(at).copied().unwrap_or(0) as u32,
            Art::Far(from, len) if at < len as usize => {
                if at % PIECE == 0 {
                    let n = (len as usize - at).min(PIECE);
                    let got = crate::shapes::read(from + at as u32, &mut piece()[..n]);
                    piece()[got.min(n)..].fill(0);
                }
                piece()[at % PIECE] as u32
            }
            _ => 0,
        }
    }

    /// The next bit, as likely as it was before in the same surroundings `c`.
    #[inline(always)]
    fn bit(&mut self, data: Art, c: usize) -> bool {
        let part = (self.range >> 11) * self.p[c] as u32;
        let on = self.code >= part;
        if on {
            (self.code, self.range) = (self.code - part, self.range - part);
            self.p[c] -= self.p[c] >> 4;
        } else {
            self.range = part;
            self.p[c] += (2048 - self.p[c]) >> 4;
        }
        while self.range < 1 << 24 {
            self.range <<= 8;
            self.code = self.code << 8 | self.next(data);
        }
        on
    }

    /// Unpacks a drawing to `base`; `over`: its pixels are guessed from the one that was there.
    fn unpack(&mut self, data: Art, base: usize, over: bool, w: usize, h: usize) {
        // the last two rows, one bit a pixel, with room at both ends
        let (mut one, mut two) = ([0u8; TW + 4], [0u8; TW + 4]);
        for y in 0..h {
            let mut row = [0u8; TW + 4];
            let mut left = 0usize;
            for x in 0..w {
                let i = y * w + x;
                let (byte, bit) = (base + i / 8, 1u8 << (i % 8));
                let old = over && self.bits[byte] & bit != 0;
                let k = |r: &[u8; TW + 4], at: usize| r[at] as usize;
                // the row above from -2 to 2, the one before from -1 to 1
                let near = (left & 1) << 10 | (left & 2) << 8 | (left & 4) << 6
                    | k(&one, x) << 7 | k(&one, x + 1) << 6 | k(&one, x + 2) << 5 | k(&one, x + 3) << 4 | k(&one, x + 4) << 3
                    | k(&two, x + 1) << 2 | k(&two, x + 2) << 1 | k(&two, x + 3);
                let on = self.bit(data, near << 1 | old as usize);
                left = left << 1 | on as usize;
                row[x + 2] = on as u8;
                let to = &mut self.bits[byte];
                *to = if on { *to | bit } else { *to & !bit };
            }
            (two, one) = (one, row);
        }
    }

    /// Unpacks up to picture `t` of the GIF.
    fn show(&mut self, t: u32) {
        let want = ICE_USE.iter().filter(|&&u| u as u32 <= t).count();
        if self.has != Has::Ice || want < self.done || want > 0 && self.done == 0 {
            self.clear();
            self.has = Has::Ice;
            self.bits.fill(0);
            self.begin(ICE_RING);
        }
        while self.done < want {
            self.unpack(ICE_RING, 0, true, N, N);
            self.done += 1;
        }
        if t >= RISE_FROM && !self.risen {
            self.risen = true;
            self.begin(ICE_BODY);
            self.unpack(ICE_BODY, RING, false, W, H);
        }
    }

    /// Row `y` of picture `t`.
    pub fn row(&mut self, line: &mut [u16], y: i32, t: u32) {
        self.show(t);
        line.fill(0);
        if self.done == 0 || !(0..SCREEN).contains(&y) {
            return;
        }
        let ink = view::mix(0, INK, ICE_LIGHT[self.done - 1] as u32);
        let up = y.min(SCREEN - 1 - y) as usize * N;
        let last = SCREEN as usize - 1;
        for x in 0..N {
            let i = up + x;
            if self.bits[i / 8] >> (i % 8) & 1 != 0 {
                (line[x], line[last - x]) = (ink, ink);
            }
        }
        if t < RISE_FROM {
            return;
        }
        let (size, light) = RISE[((t - RISE_FROM) as usize).min(RISE.len() - 1)];
        let (w, h) = (W as i32 * size / 100, H as i32 * size / 100);
        let r = y - (C - h / 2);
        if (0..h).contains(&r) {
            let (from, ink) = ((r * H as i32 / h) as usize * W, view::mix(0, INK, light));
            for x in 0..w {
                let i = from + (x * W as i32 / w) as usize;
                if self.bits[RING + i / 8] >> (i % 8) & 1 != 0 {
                    line[(C - w / 2 + x) as usize] = ink;
                }
            }
        }
    }

    /// Has a drawing ready, `w` wide and `h` high.
    fn draw(&mut self, has: Has, data: Art, w: usize, h: usize) {
        if self.has != has {
            self.clear();
            self.begin(data);
            self.unpack(data, 0, false, w, h);
            self.has = has;
        }
    }

    /// One stroke of the layer that is being made, as `splinter` takes it; `at` STAR: a star at `a`, `wide` big.
    pub fn stroke(&mut self, a: (i32, i32), b: (i32, i32), wide: i32, at: i32, ink: u16) {
        if let Some(to) = self.p.get_mut(self.n * STROKE..(self.n + 1) * STROKE) {
            let all = [a.1.min(b.1) - wide, a.1.max(b.1) + wide, a.0, a.1, b.0, b.1, wide, at, ink as i32];
            to.iter_mut().zip(all).for_each(|(p, v)| *p = v as u16);
            self.n += 1;
        }
    }

    /// Draws row `y` of layer `n`.
    fn strokes(&self, line: &mut [u16], y: i32, n: usize) {
        let (from, to) = self.layers[n];
        for s in self.p[from as usize * STROKE..to as usize * STROKE].chunks_exact(STROKE) {
            let v = |i: usize| s[i] as i16 as i32;
            if y < v(0) || y > v(1) {
                continue;
            }
            if v(7) == STAR {
                let (size, dy) = (v(6), (y - v(3)).abs());
                if dy < size {
                    let wide = (size - dy) * (size - dy) / (size + 5 * dy);
                    let (from, to) = ((v(2) - wide).max(0), (v(2) + wide + 1).min(SCREEN));
                    if from < to {
                        line[from as usize..to as usize].fill(s[8]);
                    }
                }
            } else {
                splinter(line, y, (v(2), v(3)), (v(4), v(5)), v(6), v(7), s[8]);
            }
        }
    }

    /// Row `y` of Humungousaur, `t` steps into growing.
    pub fn titan_row(&mut self, line: &mut [u16], y: i32, t: u32) {
        self.draw(Has::Titan, TITAN, TW, TH);
        line.fill(0);
        let (size, down) = grown(t);
        let ink = view::mix(0, INK, (10 + t * 22 / (GROWN_MS / GROW_MS)).min(32));
        self.figure(line, y - C - down, C, SCREEN, 160 * 256 / size, (TW as i32, TH as i32, TX, TY), ink);
        rim(line, y);
    }

    /// Row `dy` from the middle of the drawing of this size, whose middle is `mx`, `my` and stands at `cx`; no farther
    /// than `half` from there. `step`: 256ths of its pixels for one of the screen's.
    fn figure(&self, line: &mut [u16], dy: i32, cx: i32, half: i32, step: i32, (w, h, mx, my): (i32, i32, i32, i32), ink: u16) {
        let fy = dy * step + my * 256;
        let from = (cx - half).max(cx - mx * 256 / step - 1).clamp(0, SCREEN);
        let to = (cx + half).min(cx + (w - mx) * 256 / step + 1).clamp(0, SCREEN);
        if from >= to || !(-256..h * 256).contains(&fy) {
            return;
        }
        let mut fx = (from - cx) * step + mx * 256;
        let k = ((step + 255) >> 8).max(2);
        let around = (1u32 << k) - 1;
        let bytes = (w / 8) as usize;
        // eight of the drawing's columns at a time, and those after them: where any of the rows here is drawn, and where all are
        let (mut base, mut any, mut all) = (i32::MIN, 0u32, 0u32);
        let mut near = [0u32; 12];
        let mut rows: [&[u8]; 12] = [&[]; 12];
        for (r, row) in (fy >> 8..(fy >> 8) + k).zip(&mut rows) {
            if (0..h).contains(&r) {
                *row = &self.bits[r as usize * bytes..][..bytes];
            }
        }
        let v = (fy >> 5 & 7) as u32;
        let (mut x, to) = (from as usize, to as usize);
        while x < to {
            let at = fx >> 8;
            if at & !7 != base {
                // the next eight need only one more byte of each row
                let new = if at & !7 == base.wrapping_add(8) { 2 } else { 0 };
                base = at & !7;
                (any, all) = (0, u32::MAX);
                for (row, near) in rows.iter().zip(&mut near).take(k as usize) {
                    for b in new..3 {
                        *near = *near >> 8 | (row.get(((base >> 3) + b) as usize).copied().unwrap_or(0) as u32) << 16;
                    }
                    any |= *near;
                    all &= *near;
                }
                // mostly nothing or everything: then all eight at once
                let whole = (1u32 << (7 + k)) - 1;
                let same = any & whole == 0;
                if same || all & whole == whole {
                    let n = (((base + 8) * 256 - fx + step - 1) / step) as usize;
                    let end = (x + n).min(to);
                    if !same {
                        line[x..end].fill(ink);
                    }
                    (x, fx) = (end, fx + n as i32 * step);
                    continue;
                }
            }
            let (some, full) = (any >> (at - base) & around, all >> (at - base) & around);
            if full == around {
                line[x] = ink;
            } else if some != 0 {
                // how much of the screen's pixel the drawing covers, of 32: smooth edges at every size
                let by = (at - base) as u32;
                let part = if step > 256 {
                    let n: u32 = near[..k as usize].iter().map(|n| (n >> by & around).count_ones()).sum();
                    (n * 56 / (k * k) as u32).min(32)
                } else {
                    let u = (fx >> 5 & 7) as u32;
                    let two = |n: u32| (n >> by & 1) * (8 - u) + (n >> by >> 1 & 1) * u;
                    ((two(near[0]) * (8 - v) + two(near[1]) * v).max(12) - 12).min(32)
                };
                match part {
                    0 => {}
                    32.. => line[x] = ink,
                    u => line[x] = view::mix(line[x], ink, u),
                }
            }
            fx += step;
            x += 1;
        }
    }
}

pub const RIM: u16 = 0x1B46;

/// Cuts the row off at the double ring at the edge, and draws that.
pub fn rim(line: &mut [u16], y: i32) {
    crate::storm::cut(line, y, 203);
    for (r, thick) in [(233, 6), (215, 12)] {
        crate::echo::ring(line, y, (C, C), r, thick, RIM);
    }
}

use crate::{med_art, water_art as art};

/// A drawing: its bytes, width and height, the point in it that is given when it is drawn, and its size of 256.
pub struct Pic {
    has: Has,
    data: Art,
    w: i32,
    h: i32,
    mx: i32,
    my: i32,
    pub size: i32,
}
pub static ECHO_PIC: Pic = Pic { has: Has::Echo, data: ECHO, w: 144, h: 220, mx: 72, my: 110, size: 256 };
pub static JETRAY: Pic = Pic { has: Has::Jet, data: JET, w: 240, h: 157, mx: 111, my: 77, size: 324 };
pub static CHROMA: Pic = Pic { has: Has::Chroma, data: CHROMASTONE, w: 272, h: 268, mx: 135, my: 138, size: 335 };
pub static BRAIN: Pic = Pic { has: Has::Brain, data: BRAINSTORM, w: 288, h: 223, mx: 145, my: 86, size: 338 };

pub static SLIME: Pic = Pic { has: Has::Goop, data: GOOP, w: 288, h: 288, mx: 144, my: 144, size: 351 };
pub static MONKEY: Pic = Pic { has: Has::Monkey, data: SPIDERMONKEY, w: 288, h: 293, mx: 144, my: 145, size: 285 };
pub static DRINK: Pic = Pic { has: Has::Drink, data: crate::clips::DRINK_ART, w: art::W, h: art::H, mx: art::W / 2, my: art::H / 2, size: 256 };
pub static PILLS: Pic = Pic { has: Has::Pills, data: crate::clips::PILLS_ART, w: med_art::W, h: med_art::H, mx: med_art::W / 2, my: med_art::H / 2, size: 256 };
/// Alien X: his whole shape, and beside it in the same drawing what is inside his outline.
pub static STARMAN: [Pic; 2] = [
    Pic { has: Has::Star, data: ALIEN_X, w: 280, h: 283, mx: 70, my: 139, size: 334 },
    Pic { has: Has::Star, data: ALIEN_X, w: 280, h: 283, mx: 210, my: 139, size: 334 },
];

impl Pic {
    pub fn sides(&self) -> (i32, i32) {
        (self.w, self.h)
    }

    /// Its middle, width, height and the row below it, for the eyes.
    pub fn place(&self, (cx, cy): (i32, i32), size: i32) -> (i32, i32, i32, i32) {
        let px = |v: i32| v * size / 256;
        (cx + px(self.w / 2 - self.mx), px(self.w), px(self.h), cy + px(self.h - self.my))
    }
}

/// Row `y` of a drawing at (`cx`, `cy`), no farther than `half` from there, over what is there.
pub fn picture(line: &mut [u16], y: i32, p: &Pic, (cx, cy): (i32, i32), size: i32, half: i32, ink: u16) {
    if let Some(w) = work() {
        w.draw(p.has, p.data, p.w as usize, p.h as usize);
        w.figure(line, y - cy, cx, half, 65536 / size, (p.w, p.h, p.mx, p.my), ink);
    }
}

const STROKE: usize = 9;
pub const STAR: i32 = 9;

/// Before the rows of moment `t` of the alien whose drawing is `p`: unpacks it, and forgets the strokes of another moment.
/// They are kept where the unpacking needed room.
pub fn moment(p: &Pic, t: u32) {
    if let Some(w) = work() {
        w.draw(p.has, p.data, p.w as usize, p.h as usize);
        let key = (p.has as u32 + 1) << 16 | t;
        if w.key != key {
            (w.key, w.n, w.layers) = (key, 0, [(u16::MAX, 0); 3]);
        }
    }
}

/// Row `y` of layer `n` of this moment. Its strokes are worked out by `make` once, not for every row.
pub fn layer(line: &mut [u16], y: i32, n: usize, make: impl FnOnce(&mut Work)) {
    if let Some(w) = work() {
        if w.layers[n].0 == u16::MAX {
            let from = w.n as u16;
            make(w);
            w.layers[n] = (from, w.n as u16);
        }
        w.strokes(line, y, n);
    }
}

/// How big he is `t` steps into growing, of 256, and how far below the middle; as in the GIF.
fn grown(t: u32) -> (i32, i32) {
    let size = 42 + 214 * t.min(GROWN_MS / GROW_MS) as i32 / (GROWN_MS / GROW_MS) as i32;
    let less = 256 - size;
    (size, less * less * 19 / 65536)
}

/// His middle, width, height and the row below his feet, for the eyes.
pub fn titan_box(t: u32) -> (i32, i32, i32, i32) {
    let (size, down) = grown(t);
    let px = |v: i32| v * size / 160;
    (C + px(TW as i32 / 2 - TX), px(TW as i32), px(TH as i32), C + down + px(TH as i32 - TY))
}

pub fn titan_at(ms: u32) -> u32 {
    ms.min(GROWN_MS) / GROW_MS
}

pub fn titan_row(line: &mut [u16], y: i32, t: u32) {
    match work() {
        Some(w) => w.titan_row(line, y, t),
        None => line.fill(0),
    }
}

/// The settings' icons, one bit a pixel.
pub fn icons() -> Option<&'static [u8]> {
    work().map(|w| {
        w.draw(Has::Icons, crate::clips::ICONS_ART, crate::icons::WIDE, crate::icons::HIGH);
        &w.bits[..]
    })
}

/// A part, from one byte to another, of the self-destruct's drawings, which are read as they are.
pub fn boom((from, to): (usize, usize)) -> &'static [u8] {
    let Some(w) = work() else { return &[] };
    if w.has != Has::Boom {
        w.clear();
        if let Art::Far(at, len) = crate::clips::BOOM_BITS {
            let n = (len as usize).min(ROOM);
            let got = crate::shapes::read(at, &mut w.bits[..n]);
            w.bits[got.min(n)..n].fill(0);
        }
        w.has = Has::Boom;
    }
    w.bits.get(from..to).unwrap_or(&[])
}

static WORK: AtomicPtr<Work> = AtomicPtr::new(core::ptr::null_mut());

/// The same memory holds what is unpacked, or the picker's shapes.
pub union Shared {
    work: core::mem::ManuallyDrop<Work>,
    shapes: core::mem::ManuallyDrop<crate::shapes::Kept>,
}

const _: () = assert!(size_of::<Shared>() <= size_of::<Work>() + 8);
#[cfg(not(test))]
static SHAPES: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);

/// Where to unpack.
pub fn lend(s: &'static mut Shared) {
    let w = (s as *mut Shared).cast::<Work>();
    unsafe { (*w).clear() };
    WORK.store(w, Ordering::Relaxed);
}

/// One app thread, and nothing keeps it.
#[cfg(not(test))]
fn work() -> Option<&'static mut Work> {
    let w = unsafe { WORK.load(Ordering::Relaxed).as_mut() }?;
    if SHAPES.swap(false, Ordering::Relaxed) {
        w.clear();
    }
    Some(w)
}

/// The memory as the picker's.
#[cfg(not(test))]
pub fn shapes() -> Option<&'static mut crate::shapes::Kept> {
    let k = unsafe { WORK.load(Ordering::Relaxed).cast::<crate::shapes::Kept>().as_mut() }?;
    if !SHAPES.swap(true, Ordering::Relaxed) {
        k.clear();
    }
    Some(k)
}

/// The tests run side by side: each thread has its own.
#[cfg(test)]
fn work() -> Option<&'static mut Work> {
    std::thread_local!(static MINE: *mut Work = std::boxed::Box::leak(std::boxed::Box::new(Work::new())));
    MINE.with(|w| unsafe { w.as_mut() })
}

/// Row `y` of picture `t`, unpacked where `lend` said, inside the ring like all the others.
pub fn row(line: &mut [u16], y: i32, t: u32) {
    match work() {
        Some(w) => w.row(line, y, t),
        None => line.fill(0),
    }
    if (0..SCREEN).contains(&y) {
        rim(line, y);
    }
}

/// Which picture stands `ms` after he was selected. The last ones only differ in dust.
pub fn at(ms: u32) -> u32 {
    (ms / STEP_MS).min(ALL - 1).min(RISE_FROM + RISE.len() as u32 - 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lit(w: &mut Work, t: u32) -> usize {
        let mut line = [0u16; SCREEN as usize];
        (0..SCREEN).map(|y| { w.row(&mut line, y, t); line.iter().filter(|p| **p != 0).count() }).sum()
    }

    #[test]
    fn humungousaur_grows_and_shares_the_room() {
        if TITAN.is_empty() || ICE_RING.is_empty() {
            return;
        }
        let mut w = std::boxed::Box::new(Work::new());
        let mut line = [0u16; SCREEN as usize];
        let mut n = |w: &mut Work, t| -> usize { (0..SCREEN).map(|y| { w.titan_row(&mut line, y, t); line.iter().filter(|p| **p != 0).count() }).sum() };
        let sizes: std::vec::Vec<usize> = [0, 10, 25, 40].iter().map(|&t| n(&mut w, t)).collect();
        assert!(sizes.windows(2).all(|p| p[0] < p[1]), "{sizes:?}");
        let ice = lit(&mut w, 26);
        assert_eq!((n(&mut w, 25), lit(&mut w, 26)), (sizes[2], ice));
    }

    #[test]
    fn the_ice_grows_and_he_comes_up() {
        if ICE_RING.is_empty() {
            return;
        }
        let mut w = std::boxed::Box::new(Work::new());
        let n: std::vec::Vec<usize> = [0, 5, 8, 12, 19, 23, 26].iter().map(|&t| lit(&mut w, t)).collect();
        assert!(n[1..].windows(2).all(|p| p[0] < p[1]), "{n:?}");
        assert!((60_000..110_000).contains(&n[6]), "{n:?}");
        // from the start again, and at once to the end
        assert_eq!(lit(&mut w, 5), n[1]);
        let mut late = std::boxed::Box::new(Work::new());
        assert_eq!(lit(&mut late, 26), n[6]);
        assert_eq!(at(60_000), 26);
    }
}
