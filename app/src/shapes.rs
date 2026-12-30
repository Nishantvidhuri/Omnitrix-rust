//! The aliens' black shapes. They are in the watch's storage, four times as fine across and twice as fine down as the
//! screen, so that a pixel on an edge can be partly black: `fine` in studio/codec.mjs, behind the sound in extra.bin.
use crate::sprites::{SHAPES, SHAPE_ROOM, SIDE};
use crate::view::mix;
use core::sync::atomic::{AtomicPtr, Ordering};

/// Room for them: what `chill::Work` leaves, as no picture on the screen needs both.
const ROOM: usize = 20000;
/// So many are kept: at least the two of a slide, better one more that may be next.
const KEPT: usize = if ROOM / SHAPE_ROOM > 4 { 4 } else { ROOM / SHAPE_ROOM };
const _: () = assert!(KEPT >= 2);
/// More edges than this are not in a row.
const EDGES: usize = 30;
/// Every so many rows the edges are written anew.
const GROUP: usize = 8;
/// The starts of those, in bytes.
const HEAD: usize = (SIDE as usize * 2).div_ceil(GROUP) * 2;

/// Reads the file from a byte on: how many it got.
pub type Read = fn(u32, &mut [u8]) -> usize;

pub struct Kept {
    data: [[u8; SHAPE_ROOM]; KEPT],
    /// Which form's shape it is, 0: none; and when it was last used.
    of: [(u8, u32); KEPT],
    clock: u32,
}

impl Kept {
    /// Forgets what is there: the memory held something else.
    pub fn clear(&mut self) {
        (self.of, self.clock) = ([(0, 0); KEPT], 0);
    }
}

static READ: AtomicPtr<()> = AtomicPtr::new(core::ptr::null_mut());

/// Where they come from.
pub fn from(read: Read) {
    READ.store(read as *mut (), Ordering::Relaxed);
}

#[cfg(not(test))]
pub fn read(at: u32, to: &mut [u8]) -> usize {
    let read = READ.load(Ordering::Relaxed);
    if read.is_null() { 0 } else { (unsafe { core::mem::transmute::<*mut (), Read>(read) })(at, to) }
}

#[cfg(test)]
pub fn read(at: u32, to: &mut [u8]) -> usize {
    static FILE: &[u8] = include_bytes!("../../soundpack/extra.bin");
    to.copy_from_slice(&FILE[4 + at as usize..][..to.len()]);
    to.len()
}

/// One app thread, and nothing keeps it.
#[cfg(not(test))]
fn all() -> Option<&'static mut Kept> {
    crate::chill::shapes()
}

/// The tests run side by side: each thread has its own.
#[cfg(test)]
fn all() -> Option<&'static mut Kept> {
    std::thread_local!(static MINE: *mut Kept = std::boxed::Box::leak(std::boxed::Box::new(Kept { data: [[0; SHAPE_ROOM]; KEPT], of: [(0, 0); KEPT], clock: 0 })));
    MINE.with(|k| unsafe { k.as_mut() })
}

/// Is this form a shape in the file?
pub fn has(at: usize) -> bool {
    SHAPES.get(at).is_some_and(|s| s.1 > 0)
}

/// Reads this form's shape unless it is there already, over the one that was not used for longest.
pub fn ready(at: usize) {
    if has(at) {
        bytes(at);
    }
}

fn bytes(at: usize) -> Option<&'static [u8]> {
    let k = all()?;
    let (from, len) = SHAPES[at];
    k.clock += 1;
    let i = k.of.iter().position(|o| o.0 == at as u8).or_else(|| {
        let i = (0..KEPT).min_by_key(|&i| k.of[i].1)?;
        k.of[i].0 = 0;
        // an incomplete one is not drawn: its edges would be anywhere
        (read(from, &mut k.data[i][..len as usize]) == len as usize).then(|| {
            k.of[i].0 = at as u8;
            i
        })
    })?;
    k.of[i].1 = k.clock;
    Some(&k.data[i][..len as usize])
}

/// Goes through the fine rows of a shape.
struct Rows {
    data: &'static [u8],
    edges: [u16; EDGES],
    n: usize,
    /// The next half byte, and the row it belongs to.
    i: usize,
    row: usize,
}

impl Rows {
    fn next(&mut self) -> u16 {
        self.i += 1;
        self.data.get((self.i - 1) / 2).map_or(0, |b| (b >> ((self.i - 1) % 2 * 4) & 15) as u16)
    }

    /// Where black starts and ends in row `to`, in turns. Rows are cheap one after the other.
    fn at(&mut self, to: usize) -> &[u16] {
        if to / GROUP != self.row.wrapping_sub(1) / GROUP || to + 1 < self.row {
            let g = to / GROUP;
            let start = self.data[g * 2] as usize | (self.data[g * 2 + 1] as usize) << 8;
            (self.i, self.row, self.n) = ((HEAD + start) * 2, g * GROUP, 0);
        }
        while self.row <= to {
            self.row += 1;
            let first = self.next();
            if first == 15 {
                self.n = (self.next() as usize * 2).min(EDGES);
                for k in 0..self.n {
                    self.edges[k] = self.next() | self.next() << 4 | self.next() << 8;
                }
            } else {
                for k in 0..self.n {
                    let by = if k == 0 { first } else { self.next() };
                    self.edges[k] = (self.edges[k] + by).wrapping_sub(7);
                }
            }
        }
        &self.edges[..self.n]
    }
}

/// Row `row` of form `at`'s shape, `w` wide and `h` high with the left edge at `x0`: darkens what is there, by `u` of 32 parts.
pub fn shadow(line: &mut [u16], at: usize, row: i32, (x0, w, h): (i32, i32, i32), u: u32) {
    if !(0..h).contains(&row) {
        return;
    }
    let Some(data) = bytes(at) else { return };
    let mut rows = Rows { data, edges: [0; EDGES], n: 0, i: 0, row: 0 };
    // how much blacker each pixel is than the one before it, of 8 parts
    let mut change = [0i8; crate::view::SCREEN as usize + 2];
    let end = crate::view::SCREEN * 4;
    let (mut from, mut to) = (end, 0);
    for k in 0..2 {
        let edges = rows.at(((row * 2 + k) * SIDE / h) as usize);
        for (i, &e) in edges.iter().enumerate() {
            let x = (x0 * 4 + if w == SIDE { e as i32 } else { e as i32 * w / SIDE }).clamp(0, end);
            let (p, part) = ((x / 4) as usize, (x % 4) as i8);
            let way = if i % 2 == 0 { 1 } else { -1 };
            change[p] += way * (4 - part);
            change[p + 1] += way * part;
            (from, to) = (from.min(x), to.max(x));
        }
    }
    if from >= to {
        return;
    }
    let mut black = 0;
    let (mut was, mut dark, mut now) = (0, 0, 0);
    let to = (to as usize / 4 + 1).min(line.len());
    for (p, c) in line[from as usize / 4..to].iter_mut().zip(&change[from as usize / 4..]) {
        black += c;
        if black > 0 {
            if black != dark || *p != was {
                (was, dark) = (*p, black);
                now = if black == 8 && u == 32 { 0 } else { mix(was, 0, black as u32 * u / 8) };
            }
            *p = now;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sprites::FORMS;
    use crate::view::SCREEN;
    use std::vec::Vec;

    #[test]
    fn the_file_is_the_one_the_app_asks_for() {
        let file = include_bytes!("../../soundpack/extra.bin");
        assert_eq!(file[..4], crate::clips::ALIEN_IDS[3].to_le_bytes());
        assert!(SHAPES.iter().all(|s| s.0 as usize + s.1 as usize <= file.len() - 4));
    }

    #[test]
    fn edges_are_smooth_and_the_middle_is_black() {
        for at in (1..FORMS.len()).filter(|&at| has(at)) {
            let (mut full, mut soft) = (0, 0);
            for y in 0..SIDE {
                let mut line = [0xFFFFu16; SCREEN as usize];
                shadow(&mut line, at, y, (80, SIDE, SIDE), 32);
                assert!(line[..80].iter().chain(&line[80 + SIDE as usize..]).all(|&p| p == 0xFFFF));
                full += line.iter().filter(|&&p| p == 0).count();
                soft += line.iter().filter(|&&p| p != 0 && p != 0xFFFF).count();
            }
            assert!(full > 5000 && soft > 500 && soft < full / 2, "{at}: {full} {soft}");
        }
    }

    #[test]
    fn it_is_cut_at_the_screen_and_moves_whole() {
        for at in (1..FORMS.len()).filter(|&at| has(at)) {
            for y in 0..SIDE {
                let row = |x0| {
                    let mut line = [0xFFFFu16; SCREEN as usize];
                    shadow(&mut line, at, y, (x0, SIDE, SIDE), 32);
                    line
                };
                let still = row(0);
                assert_eq!(row(100)[100..], still[..SCREEN as usize - 100]);
                assert_eq!(row(-100)[..SCREEN as usize - 100], still[100..]);
                assert_eq!(row(SCREEN - 100)[SCREEN as usize - 100..], still[..100]);
                assert!(row(SCREEN + 5).iter().chain(&row(-SIDE - 5)).all(|&p| p == 0xFFFF));
            }
        }
    }

    #[test]
    fn any_order_of_forms_and_rows_gives_the_same() {
        let row = |at, y| {
            let mut line = [0xFFFFu16; SCREEN as usize];
            shadow(&mut line, at, y, (80, SIDE, SIDE), 32);
            line
        };
        let forms: Vec<usize> = (1..FORMS.len()).filter(|&at| has(at)).collect();
        let all: Vec<Vec<_>> = forms.iter().map(|&at| (0..SIDE).map(|y| row(at, y)).collect()).collect();
        for y in (0..SIDE).rev().step_by(7) {
            for (i, &at) in forms.iter().enumerate() {
                assert_eq!(row(at, y), all[i][y as usize], "{at} {y}");
            }
        }
    }
}
