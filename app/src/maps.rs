//! The drive that the Vela app on the phone navigates: its messages (`n1`, the protocol of Vela Nav, see NOTICE.md) and the map. All of
//! it lives in memory the watch lends while the maps are open, which comes zeroed.
use crate::clips::FLASH;
use crate::dial::{DARK, disc, icon};
use crate::disk::{Core, blocks};
use crate::letters::{BIG, SMALL};
use crate::logic::Text;
use crate::phone::Line;
use crate::tools;
use crate::view::{RED, SCREEN, STRIP, cover, mix, stamp, wide_of, word};
use cmf_wp2_ui::C;
use cmf_wp2_ui::motion::{cos, isqrt, sin};
use core::cell::Cell;

pub const ASK: &[u8] = b"n1Q";
const ROUTE: usize = 512;
const POINTS: usize = 1200;
const STREETS: usize = 240;
const SEGS: usize = 2000;
/// Where the car is on the screen, and the place looked at.
const CAR: (i32, i32) = (C, 278);
/// Metres a pixel.
const ZOOMS: [i32; 8] = [1, 2, 3, 5, 8, 13, 21, 34];
const LOOK: [(i32, i32); 3] = [(138, 392), (C, 416), (328, 392)];
const PLACES: [(&str, i32); 2] = [("HOME", 220), ("WORK", 306)];
const WHITE: u16 = 0xFFFF;
const PALE: u16 = 0x8D72;

const ACTIVE: u8 = 1;
const ARRIVED: u8 = 2;
const IMPERIAL: u8 = 8;
const DAY24: u8 = 32;
const SNAPSHOT: u8 = 64;
const ARRIVE: u8 = 13;
const OFF_ROUTE: u8 = 12;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cue {
    None,
    Soon,
    Now,
    Lost,
    Arrived,
}

/// Streets: points from `origin`, and where each line ends among them (the top bit: a major one).
#[repr(C)]
struct Set {
    origin: [i32; 2],
    pts: [[i16; 2]; POINTS],
    ends: [u16; STREETS],
    n: usize,
    lines: usize,
}

/// A line on the screen, in sixteenths of a pixel: from where, which way (Q14), how long, its rows and its look.
#[repr(C)]
#[derive(Clone, Copy)]
struct Seg {
    a: [i16; 2],
    u: [i16; 2],
    len: i16,
    rows: [i16; 2],
    kind: u16,
}

/// Half as wide, in sixteenths, and the colour of each kind.
static KINDS: [(i32, u16); 7] = [(24, 0x1265), (40, 0x23E7), (80, 0x12C4), (128, FLASH), (104, 0), (64, WHITE), (72, FLASH)];
const PASSED: u16 = 2;
const AHEAD: u16 = 3;
const RIM: u16 = 4;
const CHEVRON: u16 = 5;
const SIGN: u16 = 6;

/// A place in sixteenths of a metre, and a heading.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Pose {
    x: i32,
    y: i32,
    course: i32,
}

#[repr(C)]
pub struct Map {
    /// What the last state said, and whether there was one.
    flags: u8,
    turn: u8,
    limit: u8,
    places: u8,
    start: u8,
    pub heard: bool,
    /// Everything is here since the last gap.
    pub synced: bool,
    counts: bool,
    seq: u8,
    id: u8,
    set_id: u8,
    live: u8,
    told: u8, // of the next turn: 1 soon, 2 now
    dist: i32,
    left: i32, // metres
    time: i32, // seconds
    next: usize,
    car: Pose,
    from: Pose,
    since: u32,
    text: [u8; 100],
    text_len: usize,
    len: usize,
    /// The route's metres.
    whole: i32,
    frame: i32,
    new_frame: i32,
    count: usize,
    got: usize,
    scale: i32,
    seen: usize,
    route: [[i32; 2]; ROUTE],
    coming: [[i32; 2]; ROUTE],
    sets: [Set; 2],
    segs: [Seg; SEGS],
    n_segs: usize,
    /// These lie over the map's shade.
    over: usize,
    /// The ones that touch this strip of rows.
    here: [Cell<u16>; SEGS],
    n_here: Cell<usize>,
}

#[inline(never)]
fn word_at(b: &[u8], i: usize) -> i32 {
    b.get(i..).and_then(|b| b.first_chunk()).map_or(0, |b| u16::from_le_bytes(*b) as i32)
}
fn short(b: &[u8], i: usize) -> i32 {
    word_at(b, i) as i16 as i32
}
fn long(b: &[u8], i: usize) -> i32 {
    word_at(b, i) | word_at(b, i + 2) << 16
}

impl Map {
    pub fn active(&self) -> bool {
        self.heard && self.flags & ACTIVE != 0
    }

    /// Is there a map to look around?
    pub fn drives(&self) -> bool {
        self.active() && self.flags & ARRIVED == 0
    }

    /// Whatever number the next message has, it is the right one.
    pub fn anew(&mut self) {
        (self.synced, self.counts) = (false, false);
    }

    /// Takes in a message; `None`: it is none of Vela's.
    #[inline(never)]
    pub fn take(&mut self, m: &[u8], now: u32) -> Option<Cue> {
        let [b'n', b'1', kind, seq, b @ ..] = m else { return None };
        if self.counts && *seq != self.seq.wrapping_add(1) {
            self.synced = false;
        }
        (self.seq, self.counts) = (*seq, true);
        let id = b.first().map_or(0, |&i| i);
        match kind {
            b'S' if b.len() >= 24 => return Some(self.state(b, now)),
            b'T' => {
                self.text_len = b.len().min(100);
                self.text[..self.text_len].copy_from_slice(&b[..self.text_len]);
            }
            b'P' if b.len() >= 2 => (self.places, self.start) = (b[0], b[1]),
            b'B' if b.len() >= 4 => {
                (self.id, self.count, self.got, self.scale) = (id, word_at(b, 1) as usize, 0, b[3] as i32);
                self.new_frame = if b.len() >= 6 { word_at(b, 4) } else { -1 };
            }
            b'R' if b.len() >= 4 => {
                let (from, n) = (word_at(b, 1) as usize, b[3] as usize);
                if id != self.id || from != self.got || from + n > ROUTE || b.len() < 4 + 4 * n {
                    self.synced = false; // a piece is missing
                } else {
                    for (to, p) in self.coming[from..].iter_mut().zip(b[4..].chunks_exact(4)).take(n) {
                        *to = [short(p, 0) * self.scale, short(p, 2) * self.scale];
                    }
                    self.got += n;
                }
            }
            b'E' => {
                if id != self.id || self.got != self.count {
                    self.synced = false;
                } else {
                    self.route = self.coming;
                    self.len = self.got;
                    self.whole = self.route[..self.len].windows(2).map(|w| {
                        let d = |i: usize| (w[1][i] - w[0][i]).abs().min(32000);
                        isqrt(d(0) * d(0) + d(1) * d(1))
                    }).sum();
                    if self.new_frame < 0 || self.new_frame != self.frame {
                        self.sets[self.live as usize & 1].lines = 0;
                    }
                    self.frame = self.new_frame;
                }
            }
            b'G' if b.len() >= 9 => {
                let s = &mut self.sets[1 - self.live as usize & 1];
                (s.origin, s.n, s.lines) = ([long(b, 1), long(b, 5)], 0, 0);
                (self.set_id, self.seen) = (id, 0);
            }
            b'H' if id == self.set_id => {
                let s = &mut self.sets[1 - self.live as usize & 1];
                let mut b = &b[1..];
                while let [n, major, rest @ ..] = b {
                    let n = *n as usize;
                    let Some((pts, rest)) = rest.split_at_checked(4 * n) else { break };
                    self.seen += 1;
                    // the nearest come first; what does not fit is left out
                    if let (Some(to), Some(end)) = (s.pts.get_mut(s.n..s.n + n), s.ends.get_mut(s.lines)) {
                        for (to, p) in to.iter_mut().zip(pts.chunks_exact(4)) {
                            *to = [short(p, 0) as i16, short(p, 2) as i16];
                        }
                        s.n += n;
                        *end = s.n as u16 | ((*major == 1) as u16) << 15;
                        s.lines += 1;
                    }
                    b = rest;
                }
            }
            b'J' if id == self.set_id && word_at(b, 1) as usize == self.seen => self.live = 1 - self.live & 1,
            _ => {}
        }
        Some(Cue::None)
    }

    #[inline(never)]
    fn state(&mut self, b: &[u8], now: u32) -> Cue {
        let (turn, dist) = (b[1], word_at(b, 2));
        if turn != self.turn || dist > self.dist + 60 {
            self.told = 0;
        }
        let was = (self.flags, self.turn);
        (self.flags, self.turn, self.dist, self.limit) = (b[0], turn, dist, b[11]);
        (self.left, self.time, self.next) = (word_at(b, 7) * 10, word_at(b, 9), word_at(b, 22) as usize);
        let to = Pose { x: long(b, 12) * 16, y: long(b, 16) * 16, course: word_at(b, 20) };
        // it glides there until the next one; a new route's place it takes at once
        let far = (to.x - self.car.x).abs().max((to.y - self.car.y).abs()) > 300 * 16;
        self.from = if far || !self.heard { to } else { self.at(now) };
        (self.car, self.since) = (to, now);
        self.heard = true;
        self.synced |= b[0] & SNAPSHOT != 0;
        if !self.active() {
            (self.len, self.told) = (0, 0);
            return Cue::None;
        }
        self.start = 0;
        if self.flags & ARRIVED != 0 {
            return if was.0 & ARRIVED == 0 { Cue::Arrived } else { Cue::None };
        }
        if turn == OFF_ROUTE {
            return if was.1 != turn { Cue::Lost } else { Cue::None };
        }
        let tell = if turn < 2 || dist > 250 { 0 } else if dist > 40 { 1 } else { 2 };
        if tell <= self.told {
            return Cue::None;
        }
        self.told = tell;
        if tell == 1 { Cue::Soon } else { Cue::Now }
    }

    /// Where the car is drawn.
    pub fn at(&self, now: u32) -> Pose {
        let k = now.wrapping_sub(self.since).min(1000) as i32;
        let go = |a: i32, b: i32| a + (b - a) * k / 1000;
        let (a, b) = (self.from, self.car);
        Pose { x: go(a.x, b.x), y: go(a.y, b.y), course: go(a.course, a.course + (b.course - a.course) as i16 as i32) }
    }

    pub fn glides(&self, now: u32) -> bool {
        now.wrapping_sub(self.since) < 1050 && self.from != self.car
    }

    /// The place that a tap on the screen without a drive starts one to, as Vela counts them.
    pub fn place(&self, y: i32) -> Option<u8> {
        let i = PLACES.iter().position(|p| (y - p.1).abs() < 42)?;
        (self.places >> i & 1 != 0).then_some(1 + i as u8)
    }

    fn add(&mut self, a: [i32; 2], b: [i32; 2], kind: u16) {
        const LOW: i32 = -20 * 16;
        const HIGH: i32 = (SCREEN + 20) * 16;
        let mut p = [a, b];
        for i in 0..4 {
            let (axis, out) = (i & 1, |v: i32| if i < 2 { v < LOW } else { v > HIGH });
            let ends = [out(p[0][axis]), out(p[1][axis])];
            if ends[0] && ends[1] {
                return;
            }
            if ends[0] || ends[1] {
                // halved until it is at the edge: a division would need 64 bits
                let (far, mut near) = (ends[1] as usize, p[ends[0] as usize]);
                for _ in 0..28 {
                    let mid = [0, 1].map(|k| (p[far][k] + near[k]) >> 1);
                    if out(mid[axis]) { p[far] = mid } else { near = mid }
                }
                p[far] = near;
            }
        }
        let [a, b] = p;
        let d = [b[0] - a[0], b[1] - a[1]];
        let len = isqrt(d[0] * d[0] + d[1] * d[1]);
        let wide = KINDS[kind as usize].0 + 8;
        if let Some(to) = self.segs.get_mut(self.n_segs) {
            let u = d.map(|d| (d * 16384 / len.max(1)) as i16);
            *to = Seg { a: a.map(|v| v as i16), u, len: len as i16, rows: [((a[1].min(b[1]) - wide) >> 4) as i16, ((a[1].max(b[1]) + wide) >> 4) as i16], kind };
            self.n_segs += 1;
        }
    }

    /// A stroke of a sign, in pixels.
    fn stroke(&mut self, a: (i32, i32), b: (i32, i32), kind: u16) {
        self.add([a.0 * 16, a.1 * 16], [b.0 * 16, b.1 * 16], kind);
    }

    fn chevron(&mut self, (x, y): (i32, i32), course: i32) {
        let (s, c) = (sin(course as u16), cos(course as u16));
        for kind in [RIM, CHEVRON] {
            let p = |a: i32, b: i32| (x + ((a * c - b * s) >> 14), y + ((a * s + b * c) >> 14));
            self.stroke(p(0, -9), p(-10, 13), kind);
            self.stroke(p(0, -9), p(10, 13), kind);
        }
    }

    #[inline(never)]
    fn arrow(&mut self, x: i32, y: i32) {
        type Path = &'static [(i8, i8)];
        // to the right; the left ones are their mirror
        static PATHS: [Path; 7] = [
            &[(0, 32), (0, -28)],
            &[(-8, 32), (-8, 4), (16, -22)],
            &[(-16, 32), (-16, -8), (26, -8)],
            &[(-16, 32), (-16, -26), (18, 12)],
            &[(-4, 32), (-4, 8), (8, -26)],
            &[(-16, 32), (-16, -20), (16, -20), (16, 26)],
            &[(0, 34), (0, 16), (-14, 2), (0, -12), (14, 2), (0, 16), (-14, 2), (0, -12), (0, -32)],
        ];
        let (i, m) = match self.turn {
            t @ 2..=4 => (t - 1, -1),
            t @ 5..=7 => (t - 4, 1),
            8 => (4, -1),
            9 => (4, 1),
            10 => (5, -1),
            11 => (6, 1),
            _ => (0, 1),
        };
        let to = |p: &(i8, i8)| (x + p.0 as i32 * m, y + p.1 as i32);
        let path = PATHS[i as usize];
        for w in path.windows(2) {
            self.stroke(to(&w[0]), to(&w[1]), SIGN);
        }
        let u = self.segs[self.n_segs - 1].u.map(|v| v as i32);
        let tip = path.last().map_or((x, y), to);
        for s in [-1, 1] {
            self.stroke(tip, (tip.0 - ((u[0] + s * u[1]) * 14 >> 14), tip.1 - ((u[1] - s * u[0]) * 14 >> 14)), SIGN);
        }
    }

    /// Gets a picture ready: everything that is a line. `look`: the place looked at instead of the car.
    #[inline(never)]
    pub fn frame(&mut self, now: u32, zoom: usize, look: Option<Pose>) -> Look {
        let car = self.at(now);
        let eye = look.unwrap_or(car);
        let k = |v: i32| (v << 14) / ZOOMS[zoom];
        let (s, c) = (k(sin(eye.course as u16)) as i64, k(cos(eye.course as u16)) as i64);
        let turned = |x: i32, y: i32| {
            let (dx, dy) = ((x - eye.x) as i64, (y - eye.y) as i64);
            [CAR.0 * 16 + ((dx * c - dy * s) >> 28) as i32, CAR.1 * 16 - ((dx * s + dy * c) >> 28) as i32]
        };
        let to = |p: [i32; 2]| turned(p[0] * 16, p[1] * 16);
        self.n_segs = 0;
        let live = self.live as usize & 1;
        for major in 0..2 {
            let mut from = 0;
            for l in 0..self.sets[live].lines {
                let s = &self.sets[live];
                let (end, o) = (s.ends[l], s.origin);
                let mut old = None;
                for i in from..(end & 0x7FFF) as usize {
                    if end >> 15 == major {
                        let p = self.sets[live].pts[i];
                        let p = to([o[0] + p[0] as i32, o[1] + p[1] as i32]);
                        if let Some(old) = old.replace(p) {
                            self.add(old, p, major);
                        }
                    }
                }
                from = (end & 0x7FFF) as usize;
            }
        }
        let at = turned(car.x, car.y);
        let mut end = [0; 2];
        if self.len >= 2 {
            // the car stands on the line, or between two of its places
            let (next, here) = (self.next.clamp(1, self.len - 1), at);
            for pass in [PASSED, AHEAD] {
                for i in 1..self.len {
                    let (a, b) = (to(self.route[i - 1]), to(self.route[i]));
                    if pass == PASSED && i <= next {
                        self.add(a, if i == next { here } else { b }, pass);
                    } else if pass == AHEAD && i >= next {
                        self.add(if i == next { here } else { a }, b, pass);
                    }
                }
            }
            end = to(self.route[self.len - 1]);
        }
        let px = |p: [i32; 2]| Some((p[0] >> 4, p[1] >> 4)).filter(|p| [p.0, p.1].iter().all(|v| (20..SCREEN - 20).contains(v)));
        if let Some(p) = px(at) {
            self.chevron(p, car.course - eye.course);
        }
        self.over = self.n_segs;
        let mut show = Look { looks: look.is_some(), end: px(end), number: Text::default(), unit: "", left: Text::default(), far: (Text::default(), ""), x: C };
        if show.looks {
            let (minus, plus) = (LOOK[0], LOOK[2]);
            for (a, b) in [((minus.0 - 11, minus.1), (minus.0 + 11, minus.1)), ((plus.0 - 11, plus.1), (plus.0 + 11, plus.1)), ((plus.0, plus.1 - 11), (plus.0, plus.1 + 11))] {
                self.stroke(a, b, SIGN);
            }
            self.chevron(LOOK[1], 0);
            return show;
        }
        (show.number, show.unit) = self.far(self.dist);
        show.far = self.far(self.left);
        let min = (self.time as u32 + 30) / 60;
        show.left = Text::number(if min < 60 { min } else { min / 60 });
        show.left.put(if min < 60 { b" MIN" } else { b" H " });
        if min >= 60 {
            show.left.put(Text::number(min % 60).str().as_bytes());
        }
        // the sign and the number stand in the middle together
        let wide = 72 + 16 + wide_of(show.number.str(), &BIG) + wide_of(show.unit, &SMALL);
        show.x = C - wide / 2;
        if self.turn != OFF_ROUTE && self.turn != ARRIVE {
            self.arrow(show.x + 36, 366);
        }
        show
    }

    /// A distance and its unit.
    fn far(&self, m: i32) -> (Text, &'static str) {
        let m = m as u32;
        let (tenths, small, units) = if self.flags & IMPERIAL != 0 { (m * 10 / 1609, m * 82 / 25 / 50 * 50, ["FT", "MI"]) } else { (m / 100, m / 10 * 10, ["M", "KM"]) };
        if tenths < if units[0] == "FT" { 2 } else { 10 } {
            return (Text::number(small), units[0]);
        }
        let mut t = Text::number(tenths / 10);
        if tenths < 100 {
            t.put(b".");
            t.put(&[b'0' + (tenths % 10) as u8]);
        }
        (t, units[1])
    }

    /// Row `y` of the lines from `from` to `to` among those that touch this strip.
    fn lines(&self, line: &mut [u16], y: i32, over: bool) {
        for i in self.here[..self.n_here.get()].iter() {
            let i = i.get() as usize;
            let g = &self.segs[i];
            if (i >= self.over) != over || y < g.rows[0] as i32 || y > g.rows[1] as i32 {
                continue;
            }
            let (half, ink) = KINDS[g.kind as usize];
            let ([ax, ay], [ux, uy], len) = (g.a.map(|v| v as i32), g.u.map(|v| v as i32), g.len as i32);
            let bx = ax + (ux * len >> 14);
            let (mut lo, mut hi) = (ax.min(bx) - half - 8, ax.max(bx) + half + 8);
            let py = y * 16 + 8 - ay;
            if uy.abs() > 512 {
                let (mid, wide) = (ax + py * ux / uy, (half + 9) * 16384 / uy.abs());
                (lo, hi) = (lo.max(mid - wide), hi.min(mid + wide));
            }
            let (lo, hi) = ((lo >> 4).max(0), ((hi >> 4) + 1).min(SCREEN));
            // from dot to dot both only grow by a fixed step
            let px = lo * 16 + 8 - ax;
            let (mut side14, mut along14) = (px * uy - py * ux, px * ux + py * uy);
            for x in lo..hi {
                let (side, along) = (side14 >> 14, along14 >> 14);
                (side14, along14) = (side14 + uy * 16, along14 + ux * 16);
                let past = if along < 0 { along } else if along > len { along - len } else { 0 };
                let d = if past == 0 { side.abs() } else { isqrt(side * side + past * past) };
                let u = half + 8 - d;
                if u > 0 {
                    let p = &mut line[x as usize];
                    *p = if u >= 16 { ink } else { mix(*p, ink, u as u32 * 2) };
                }
            }
        }
    }

    /// Row `y` of the map; the rows come in order.
    #[inline(never)]
    pub fn row(&self, line: &mut [u16], y: i32, l: &Look, arrival: &str) {
        if y % STRIP as i32 == 0 {
            let mut n = 0;
            for (i, g) in self.segs[..self.n_segs].iter().enumerate() {
                if g.rows[0] as i32 <= y + STRIP as i32 && g.rows[1] as i32 >= y {
                    self.here[n].set(i as u16);
                    n += 1;
                }
            }
            self.n_here.set(n);
        }
        line.fill(0);
        self.lines(line, y, false);
        if let Some((x, end)) = l.end {
            icon(line, y, (x, end - 13), tools::MAPS, WHITE);
        }
        if l.looks {
            for (x, at) in LOOK {
                disc(line, y, (x, at, 35), FLASH);
                disc(line, y, (x, at, 32), DARK);
            }
            return self.lines(line, y, true);
        }
        // the map goes dark behind the words
        let shade = (132 - y).max(y - 310).clamp(0, 13) as u32 * 2;
        if shade > 0 {
            cover(line, 0, shade);
        }
        self.lines(line, y, true);
        let done = if self.whole > 0 { 60 - (self.left * 60 / self.whole).min(60) } else { 0 };
        blocks(line, y, (221, 230), done, FLASH, DARK);
        if y < 132 {
            word(line, y, C, 22, arrival, PALE);
            word(line, y, C - 62, 56, l.left.str(), WHITE);
            word(line, y, C + 50, 56, l.far.0.str(), WHITE);
            word(line, y, C + 92, 56, l.far.1, PALE);
            return self.road(line, y, 92, 330, FLASH);
        }
        if self.limit > 0 {
            disc(line, y, (398, 262, 28), RED);
            disc(line, y, (398, 262, 23), 0);
            word(line, y, 398, 251, Text::number(self.limit as u32).str(), WHITE);
        }
        if y < 320 {
            return;
        }
        if self.turn == OFF_ROUTE {
            word(line, y, C, 340, "OFF ROUTE", RED);
            return word(line, y, C, 374, "REROUTING", WHITE);
        }
        if self.turn == ARRIVE {
            icon(line, y, (l.x + 40, 366), tools::MAPS, FLASH);
        }
        let (n, x) = (l.number.str(), l.x + 88);
        let wide = wide_of(n, &BIG);
        stamp(line, y, x + wide / 2, 340, n, &BIG, WHITE);
        if let Some((whole, _)) = n.split_once('.') {
            disc(line, y, (x + wide_of(whole, &BIG) + 5, 389, 5), WHITE);
        }
        word(line, y, x + wide + wide_of(l.unit, &SMALL) / 2, 371, l.unit, PALE);
    }

    /// The road's or the destination's name, as much of it as fits.
    fn road(&self, line: &mut [u16], y: i32, top: i32, wide: i32, ink: u16) {
        if !(top..top + 23).contains(&y) {
            return;
        }
        let name = Line::of(&self.text[..self.text_len]);
        let mut name = name.str();
        while wide_of(name, &SMALL) > wide {
            name = name.get(..name.len() - 1).unwrap_or("");
        }
        word(line, y, C, top, name, ink);
    }

    /// Row `y` when there is no drive to show, `ms` after the maps were opened. `starts`: the place just tapped.
    #[inline(never)]
    pub fn still(&self, line: &mut [u16], y: i32, ms: u32, live: bool, starts: Option<u8>) {
        if self.heard && live && !self.active() {
            line.fill(0);
            blocks(line, y, (221, 230), 60, FLASH, DARK);
            icon(line, y, (C, 70), tools::MAPS, FLASH);
            word(line, y, C, 112, "WHERE TO?", WHITE);
            for (i, (name, cy)) in PLACES.into_iter().enumerate() {
                let point = 37 - (y - cy).abs();
                if point >= 0 {
                    let (set, on) = (self.places >> i & 1 != 0, starts == Some(1 + i as u8));
                    line[(C - 126 - point) as usize..(C + 126 + point) as usize].fill(if on { WHITE } else if set { FLASH } else { DARK });
                    word(line, y, C, cy - 11, if on { "STARTING" } else { name }, if set { 0 } else { PALE });
                }
            }
            let note = match self.start {
                2 => "NO WAY FOUND",
                3 => "TAP THE ALERT",
                _ => "OR START IT",
            };
            word(line, y, C, 356, note, PALE);
            return word(line, y, C, 386, "ON YOUR PHONE", PALE);
        }
        let core = Core { open: ms, lit: 60, ..Core::new(tools::MAPS, if self.heard && !live { RED } else { FLASH }) };
        if !core.row(line, y) {
            return;
        }
        let (one, two) = if live { ("ARRIVED", "") } else if self.heard { ("PHONE OUT", "OF REACH") } else { ("WAITING FOR", "YOUR PHONE") };
        word(line, y, C, 206, one, 0);
        word(line, y, C, 238, two, 0);
        if live {
            self.road(line, y, 238, 340, 0);
        }
    }
}

/// What a picture of the map needs besides the lines.
pub struct Look {
    looks: bool,
    end: Option<(i32, i32)>,
    number: Text,
    unit: &'static str,
    left: Text,
    far: (Text, &'static str),
    x: i32,
}

impl Pose {
    /// The finger drags the map by so many pixels.
    pub fn pan(&mut self, dx: i32, dy: i32, zoom: usize) {
        let (s, c) = (sin(self.course as u16) >> 2, cos(self.course as u16) >> 2);
        let (right, ahead) = (-dx * ZOOMS[zoom], dy * ZOOMS[zoom]);
        self.x += (right * c + ahead * s) >> 8;
        self.y += (ahead * c - right * s) >> 8;
    }
}

/// One step out or in; what is in the middle of the screen stays there.
pub fn zoom(z: &mut usize, by: i32, look: Option<&mut Pose>) {
    let new = (*z as i32 + by).clamp(0, ZOOMS.len() as i32 - 1) as usize;
    if let Some(p) = look {
        p.pan(0, (CAR.1 - C) * (ZOOMS[*z] - ZOOMS[new]), 0);
    }
    *z = new;
}

/// Zoom out, back to the car, zoom in.
pub fn button(x: i32, y: i32) -> Option<usize> {
    LOOK.iter().position(|b| (x - b.0) * (x - b.0) + (y - b.1) * (y - b.1) < 42 * 42)
}

/// When it gets there, in minutes of the day.
impl Map {
    pub fn arrives(&self, hour: u8, minute: u8) -> (u8, u8, bool) {
        let t = (hour as i32 * 60 + minute as i32 + (self.time + 30) / 60) % 1440;
        ((t / 60) as u8, (t % 60) as u8, self.flags & DAY24 == 0)
    }

    pub fn failed(&self) -> bool {
        self.start >= 2
    }
}

pub fn on_close(x: i32, y: i32) -> bool {
    (x - C).abs() < 40 && (y - 384).abs() < 40
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map() -> Box<Map> {
        // as the watch lends it
        unsafe { Box::<Map>::new_zeroed().assume_init() }
    }

    fn msg(kind: u8, seq: u8, body: &[u8]) -> Vec<u8> {
        [&[b'n', b'1', kind, seq], body].concat()
    }

    fn state(seq: u8, flags: u8, turn: u8, dist: u16, left: u16, at: [i32; 2], next: u16) -> Vec<u8> {
        let mut b = vec![flags, turn];
        b.extend(dist.to_le_bytes());
        b.extend([0, 0, 0]);
        b.extend(left.to_le_bytes());
        b.extend(600u16.to_le_bytes());
        b.push(50);
        b.extend(at[0].to_le_bytes());
        b.extend(at[1].to_le_bytes());
        b.extend(0u16.to_le_bytes());
        b.extend(next.to_le_bytes());
        msg(b'S', seq, &b)
    }

    fn points(p: &[[i16; 2]]) -> Vec<u8> {
        p.iter().flatten().flat_map(|v| v.to_le_bytes()).collect()
    }

    fn driving() -> Box<Map> {
        let mut m = map();
        for part in [
            msg(b'T', 9, b"Main Road"),
            msg(b'B', 10, &[1, 3, 0, 2]),
            msg(b'R', 11, &[&[1, 0, 0, 3][..], &points(&[[0, 0], [0, 200], [300, 200]])].concat()),
            msg(b'E', 12, &[1, 3, 0]),
            msg(b'G', 13, &[4, 10, 0, 0, 0, 0, 0, 0, 0]),
            msg(b'H', 14, &[&[4, 2, 1][..], &points(&[[-50, 60], [50, 60]]), &[3, 0], &points(&[[0, 0], [0, 9], [9, 9]])].concat()),
            msg(b'J', 15, &[4, 2, 0, 5, 0]),
            state(16, ACTIVE | SNAPSHOT, 6, 400, 100, [0, 0], 1),
        ] {
            assert!(m.take(&part, 0).is_some());
        }
        m
    }

    #[test]
    fn it_takes_in_a_drive() {
        let m = driving();
        assert!(m.synced && m.drives() && m.heard);
        assert_eq!((m.len, m.route[2], m.whole), (3, [600, 400], 1000));
        let s = &m.sets[m.live as usize];
        assert_eq!((s.lines, s.n, s.origin, s.ends[0], s.ends[1]), (2, 5, [10, 0], 0x8002, 5));
        assert_eq!(map().take(b"xx", 0), None);
    }

    #[test]
    fn a_lost_message_asks_for_everything() {
        let mut m = driving();
        m.take(&msg(b'T', 17, b"A"), 0);
        assert!(m.synced);
        m.take(&msg(b'T', 19, b"B"), 0);
        assert!(!m.synced);
        m.anew();
        m.take(&state(77, ACTIVE | SNAPSHOT, 6, 400, 100, [0, 0], 1), 0);
        assert!(m.synced);
        // pieces that do not belong, and nonsense, break nothing
        for kind in 0..=255 {
            for n in 0..124 {
                m.take(&msg(kind, 1, &vec![255; n]), 0);
                m.take(&msg(kind, 2, &vec![4; n]), 0);
            }
        }
        m.frame(0, 0, None);
    }

    #[test]
    fn each_turn_is_told_twice() {
        let mut m = driving();
        let mut tell = |turn, dist| m.take(&state(1, ACTIVE, turn, dist, 90, [0, 0], 1), 0).unwrap();
        assert_eq!([tell(6, 300), tell(6, 240), tell(6, 100), tell(6, 30), tell(6, 10)], [Cue::None, Cue::Soon, Cue::None, Cue::Now, Cue::None]);
        assert_eq!([tell(6, 200), tell(12, 200), tell(12, 200), tell(1, 20)], [Cue::Soon, Cue::Lost, Cue::None, Cue::None]);
        let mut end = |f| m.take(&state(1, f, 13, 0, 0, [0, 0], 1), 0).unwrap();
        assert_eq!([end(ACTIVE | ARRIVED), end(ACTIVE | ARRIVED), end(0)], [Cue::Arrived, Cue::None, Cue::None]);
        assert!(!m.active() && m.len == 0);
    }

    #[test]
    fn distances() {
        let mut m = driving();
        let far = |m: &Map, d| { let (t, u) = m.far(d); format!("{} {u}", t.str()) };
        assert_eq!([far(&m, 347), far(&m, 999), far(&m, 1000), far(&m, 1290), far(&m, 14_500), far(&m, 655_350)], ["340 M", "990 M", "1.0 KM", "1.2 KM", "14 KM", "655 KM"]);
        m.flags |= IMPERIAL;
        assert_eq!([far(&m, 100), far(&m, 800), far(&m, 20_000)], ["300 FT", "0.4 MI", "12 MI"]);
    }

    #[test]
    fn far_lines_are_cut_at_the_edge() {
        let mut m = map();
        m.add([-90_000_000, 3728], [90_000_000, 3728], 0);
        m.add([-90_000_000, -90_000_000], [90_000_000, 90_000_000], 0);
        m.add([-90_000, -900], [90_000, -900], 0); // above
        m.add([9000, 100], [100, 9000], 0);
        assert_eq!(m.n_segs, 3);
        assert_eq!((m.segs[0].a, m.segs[0].u, m.segs[0].len), ([-320, 3728], [16384, 0], 8096));
        assert!((m.segs[1].a[0] - m.segs[1].a[1]).abs() < 3 && m.segs[1].len > 11_440);
    }

    #[test]
    fn every_sign_and_screen_can_be_drawn() {
        let mut m = driving();
        let mut line = [0u16; SCREEN as usize];
        for turn in 0..=14 {
            m.turn = turn;
            for zoom in 0..8 {
                let mut p = m.at(0);
                p.pan(-40, 90, zoom);
                for look in [None, Some(p)] {
                    let l = m.frame(0, zoom, look);
                    let mut lit = 0;
                    for y in 0..SCREEN {
                        m.row(&mut line, y, &l, "17:05");
                        lit += line.iter().filter(|&&p| p == FLASH).count();
                    }
                    assert!(lit > 100, "{turn} {zoom} {lit}");
                }
            }
        }
        for flags in [0, ACTIVE | ARRIVED] {
            m.flags = flags;
            (m.places, m.start) = (3, 3);
            for (ms, live, starts) in [(0, true, None), (999, true, Some(1)), (999, false, None)] {
                (0..SCREEN).for_each(|y| m.still(&mut line, y, ms, live, starts));
            }
        }
        m.flags = 0;
        assert_eq!((m.place(220), m.place(300), m.place(30)), (Some(1), Some(2), None));
    }

    #[test]
    fn looking_around() {
        let m = driving();
        let mut p = m.at(0);
        p.pan(10, 0, 0);
        assert!((p.x + 160).abs() <= 1 && p.y == 0, "{p:?}");
        let mut z = 2;
        zoom(&mut z, 1, None);
        zoom(&mut z, -9, Some(&mut p));
        assert_eq!((z, button(138, 392), button(C, 416), button(C, 200)), (0, Some(0), Some(1), None));
    }

    /// `N=100 GAP=80 cargo test -- --ignored speed_of_maps`: N pictures of a busy map, to count instructions.
    #[test]
    #[ignore]
    fn speed_of_maps() {
        let mut m = driving();
        m.take(&msg(b'G', 40, &[5, 0, 0, 0, 0, 0, 0, 0, 0]), 0);
        let gap: i16 = std::env::var("GAP").map_or(30, |n| n.parse().unwrap()); // m between streets
        for i in 0..100i16 {
            let (a, b) = if i < 50 { ([i * gap - 25 * gap, -750], [i * gap - 25 * gap, 750]) } else { ([-750, i * gap - 75 * gap], [750, i * gap - 75 * gap]) };
            m.take(&msg(b'H', 41, &[&[5, 2, (i % 5 == 0) as u8][..], &points(&[a, b])].concat()), 0);
        }
        m.take(&msg(b'J', 42, &[5, 100, 0, 200, 0]), 0);
        let mut line = [0u16; SCREEN as usize];
        let n: u32 = std::env::var("N").map_or(1, |n| n.parse().unwrap());
        for i in 0..n {
            let l = m.frame(i, 2, None);
            (0..SCREEN).for_each(|y| m.row(&mut line, y, &l, "17:05"));
            std::hint::black_box(&line);
        }
        let mut sum = 0xcbf2_9ce4_8422_2325u64;
        for zoom in 0..8 {
            for look in [None, Some(m.at(0))] {
                let l = m.frame(0, zoom, look);
                for y in 0..SCREEN {
                    m.row(&mut line, y, &l, "17:05");
                    line.iter().for_each(|&p| sum = (sum ^ p as u64).wrapping_mul(0x100_0000_01b3));
                }
            }
        }
        println!("{} pieces {sum:x}", m.n_segs);
    }
}
