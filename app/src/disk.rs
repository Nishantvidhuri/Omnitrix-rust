//! What every tool and setting stands on: a core that opens from the hourglass into the diamond, 60 blocks around it
//! and arcs at the edge that turn. A new colour spreads from the middle.
use crate::clips::FLASH;
use crate::dial::{self, DARK, TURN, angle, disc, icon};
use crate::letters::{BIG, SMALL};
use crate::view::{RED, mix, stamp, wide_of, word};
use cmf_wp2_ui::C;
use cmf_wp2_ui::motion::isqrt;

/// The core opens for so long, and a new colour spreads for so long.
pub const OPEN_MS: u32 = 350;
pub const WAVE_MS: u32 = 300;
/// The arcs go round once in this time.
const ROUND_MS: u32 = 3000;
const CORE: i32 = 196;
const BLOCKS: (i32, i32) = (204, 221);
const ARCS: (i32, i32) = (226, 231);
const DARK_RED: u16 = 0x3041;
pub const WHITE: u16 = 0xFFFF;
/// The parts of a number that are lit: top, right two, bottom, left two, middle. The last is a dash.
static LIT: [u8; 11] = [0x3F, 0x06, 0x5B, 0x4F, 0x66, 0x6D, 0x7D, 0x07, 0x7F, 0x6F, 0x40];
const DASH: usize = 10;

#[derive(Clone, Copy)]
pub struct Core {
    pub icon: u8,
    /// Its colour, and the one before the last change.
    pub ink: u16,
    pub was: u16,
    /// So many of the 60 blocks are lit.
    pub lit: i32,
    /// Where the arcs are, of a whole turn.
    pub spin: i32,
    /// Since it was opened, and since the last change.
    pub open: u32,
    pub tap: u32,
    /// So much wider than usual.
    pub swell: i32,
}

/// Where the arcs are after `ms`.
pub fn spin(ms: u32) -> i32 {
    (ms % ROUND_MS * TURN as u32 / ROUND_MS) as i32
}

impl Core {
    /// One at rest.
    pub const fn new(icon: u8, ink: u16) -> Core {
        Core { icon, ink, was: ink, lit: 0, spin: 0, open: OPEN_MS, tap: WAVE_MS, swell: 0 }
    }

    /// Does it move by itself?
    pub fn moves(&self) -> bool {
        self.open < OPEN_MS || self.tap < WAVE_MS
    }

    /// Row `y` of it; `false` until there is room for what stands on it.
    pub fn row(&self, line: &mut [u16], y: i32) -> bool {
        let (now, dark, white) = (self.ink, if self.ink == RED { DARK_RED } else { DARK }, self.ink == WHITE);
        let rim = if white { FLASH } else { now };
        let up = (y - C).abs();
        line.fill(0);
        // both rings are the same left and right but for what is lit, so each angle serves two pixels
        blocks(line, y, BLOCKS, self.lit, rim, dark);
        both(line, y, ARCS, &|a| {
            let arc = |a: i32| if (a + TURN - self.spin) % (TURN / 3) < TURN / 6 { rim } else { dark };
            (arc(a), arc(TURN - a))
        });
        if up <= CORE {
            let round = isqrt(CORE * CORE - up * up);
            // from the hourglass's side to the diamond's
            let open = 256 - self.open.min(OPEN_MS) as i32 * 256 / OPEN_MS as i32;
            let open = 256 - open * open / 256;
            let half = ((C - up) * open + (14 + up * 3 / 5) * (256 - open)) / 256 + self.swell;
            let old = if self.tap < WAVE_MS { self.was } else { now };
            if half > round || white && open == 256 {
                disc(line, y, (C, C, CORE), old);
            } else {
                disc(line, y, (C, C, CORE), dark);
                let span = |line: &mut [u16], half: i32, c: u16| line[(C - half).max(0) as usize..(C + half).min(2 * C) as usize].fill(c);
                span(line, half + 5, 0);
                span(line, half, old);
                for x in [C - half - 1, C + half] {
                    line[x as usize] = mix(0, old, 16);
                }
            }
            if self.tap < WAVE_MS {
                let front = (self.tap as i32 * (C + 20)) / WAVE_MS as i32 - up;
                let edge = half.min(round);
                for (reach, c) in [(front, mix(now, 0xFFFF, 20)), (front - 16, now)] {
                    let reach = reach.min(edge);
                    if reach > 0 {
                        line[(C - reach) as usize..(C + reach) as usize].fill(c);
                    }
                }
            }
        }
        if self.open < OPEN_MS {
            return false;
        }
        if !white && self.icon != u8::MAX {
            icon(line, y, (C, 92), self.icon, 0);
        }
        disc(line, y, (C, 384, 24), 0);
        icon(line, y, (C, 384), dial::EXIT, now);
        true
    }
}

/// Row `y` of a value around the height `cy`: numbers of segments, and what follows a space small behind them: a
/// number or a unit. Words are letters.
pub fn figures(line: &mut [u16], y: i32, cy: i32, text: &str) {
    if (y - cy).abs() > 50 {
        return;
    }
    if text.bytes().next().is_some_and(|b| b.is_ascii_uppercase()) {
        return stamp(line, y, C, cy - BIG.height / 2, text, &BIG, 0);
    }
    let cut = text.bytes().position(|b| b == b' ' || b == b'%').unwrap_or(text.len());
    let (number, unit) = text.split_at_checked(cut).unwrap_or((text, ""));
    let unit = unit.strip_prefix(' ').unwrap_or(unit);
    let digit = |b: u8| if b == b'-' { DASH } else { (b.wrapping_sub(b'0') as usize).min(9) };
    let tenth = unit.bytes().next().filter(|b| b.is_ascii_digit());
    let colons = number.bytes().filter(|&b| b == b':').count();
    let (size, small) = if colons > 1 || number.len() > 5 { ((42, 78, 10), 22) } else { ((54, 96, 13), 24) };
    let wide = |b: u8| if b == b':' { small } else { size.0 + 10 };
    let behind = if tenth.is_some() { 28 } else if unit.is_empty() { 0 } else { wide_of(unit, &SMALL) + 4 };
    let mut x = C - (number.bytes().map(wide).sum::<i32>() - 10 + behind) / 2;
    for b in number.bytes() {
        if b == b':' {
            for cy in [cy - size.1 / 5, cy + size.1 / 5] {
                let reach = 8 - (y - cy).abs();
                if reach > 0 {
                    let cx = x + small / 2 - 5;
                    line[(cx - reach) as usize..(cx + reach) as usize].fill(0);
                }
            }
        } else {
            segments(line, y, (x, cy - size.1 / 2), size, digit(b));
        }
        x += wide(b);
    }
    let foot = cy + size.1 / 2;
    match tenth {
        Some(b) => segments(line, y, (x - 2, foot - 44), (24, 44, 7), digit(b)),
        None => word(line, y, x + behind / 2 - 4, foot - SMALL.height, unit, 0),
    }
}

/// Row `y` of the 60 blocks around, `many` of them lit.
pub fn blocks(line: &mut [u16], y: i32, at: (i32, i32), many: i32, rim: u16, dark: u16) {
    let second = TURN / 60;
    both(line, y, at, &|a| {
        let (n, at) = (a / second, a % second);
        if at < second / 8 || at >= second - second / 8 {
            return (0, 0);
        }
        let lit = |n: i32| if n < many { rim } else { dark };
        (lit(n), lit(59 - n))
    });
}

/// The pixels of a row between two circles, right and left at once: `ink` gets the angle on the right.
fn both(line: &mut [u16], y: i32, (from, to): (i32, i32), ink: &dyn Fn(i32) -> (u16, u16)) {
    let dy = y - C;
    if dy.abs() > to {
        return;
    }
    let hole = if from > dy.abs() { isqrt(from * from - dy * dy) } else { 0 };
    let wide = isqrt(to * to - dy * dy).min(C - 1);
    for dx in hole..wide {
        let (mut right, mut left) = ink(angle(dx, dy));
        let d2 = dx * dx + dy * dy;
        if d2 > (to - 1) * (to - 1) || d2 < (from + 1) * (from + 1) {
            (right, left) = (mix(0, right, 16), mix(0, left, 16)); // the edges
        }
        line[(C + dx) as usize] = right;
        line[(C - 1 - dx) as usize] = left;
    }
}

/// Row `y` of a number of seven parts, those that are not lit as a shade.
fn segments(line: &mut [u16], y: i32, (x, top): (i32, i32), (w, h, thick): (i32, i32, i32), n: usize) {
    let row = y - top;
    if !(0..h).contains(&row) {
        return;
    }
    let (lit, r) = (LIT[n], thick / 2);
    let mut part = |i: u8, from: i32, to: i32| {
        if from < to {
            let part = &mut line[from as usize..to as usize];
            let ink = if lit >> i & 1 != 0 { 0 } else { mix(part[0], 0, 3) }; // on one colour
            part.fill(ink);
        }
    };
    let (middle, low) = (h / 2, h - 1 - r);
    for (i, at) in [(0, r), (6, middle), (3, low)] {
        let off = (row - at).abs();
        if off <= r {
            part(i, x + r + 1 + off, x + w - r - 1 - off);
        }
    }
    let (from, to, right, left) = if row < middle { (r, middle, 1, 5) } else { (middle, low, 2, 4) };
    let half = (row - from - 1).min(to - 1 - row).min(r);
    if half >= 0 {
        part(left, x + r - half, x + r + half + 1);
        part(right, x + w - 1 - r - half, x + w - r + half);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::SCREEN;

    #[test]
    fn every_moment_can_be_drawn() {
        let count = |c: &Core, text: &str, ink: u16| {
            let mut n = 0;
            for y in 0..SCREEN {
                let mut line = [0x1234; SCREEN as usize];
                if c.row(&mut line, y) {
                    figures(&mut line, y, 208, text);
                }
                n += line.iter().filter(|&&p| p == ink).count();
            }
            n
        };
        for ink in [FLASH, RED, WHITE] {
            let at = Core::new(0, ink);
            for t in (0..400).step_by(37) {
                for swell in [0, 10] {
                    count(&Core { open: t, swell, lit: 60, ..at }, "", ink);
                    count(&Core { tap: t, swell, was: FLASH, spin: TURN - 1, ..at }, "", ink);
                }
            }
            for text in ["", "OFF", "HIGH", "20 S", "100%", "12:34 5", "1:01:01", "99999", "123456", "---"] {
                assert!(count(&at, text, ink) > 40_000, "{text}");
            }
        }
        assert_eq!(count(&Core::new(0, RED), "8", FLASH), 0);
        assert!(Core { tap: 100, ..Core::new(0, RED) }.moves() && !Core::new(0, RED).moves());
    }
}
