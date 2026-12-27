//! The self-destruct prank: the crown turned one way, back and one way again on the default face or a selected alien arms it, with nothing
//! on the screen. The next alien, on somebody else's wrist, starts a countdown, a bang, then "just kidding". The same
//! move before that switches it off.
use crate::logic::Text;
use crate::clips::{BOOM_ART, BOOM_PIC};
use crate::view::{self, SCREEN};
use cmf_wp2_ui::motion::{cos, sin};

/// The armed prank lets the alien stand this long, and speak, but not for ever.
const STAND_MS: u32 = 2500;
const SPEAK_MS: u32 = 7000;

/// Does the armed prank go off, `age` after the alien stood there?
pub fn due(age: u32, speaking: bool) -> bool {
    age >= if speaking { SPEAK_MS } else { STAND_MS }
}

/// The secret move: SWINGS turns of the crown, each the other way, with no rest longer than SECRET_MS.
#[derive(Default)]
pub struct Secret {
    /// The last click.
    since: u32,
    swings: u32,
    /// Which way the last counted one went.
    way: i32,
    /// Clicks of the swing so far, with its direction.
    clicks: i32,
}

const SWINGS: u32 = 3;
const SECRET_MS: u32 = 2500;
/// Fewer clicks are a slip.
const SWING: i32 = 2;

impl Secret {
    /// The crown turned by `delta`: is the move complete?
    pub fn turned(&mut self, delta: i32, now: u32) -> bool {
        if now.wrapping_sub(self.since) > SECRET_MS {
            *self = Secret::default();
        }
        self.since = now;
        if delta.signum() == -self.clicks.signum() {
            self.clicks = 0;
        }
        self.clicks = (self.clicks + delta.clamp(-9, 9)).clamp(-99, 99);
        if self.clicks.abs() >= SWING && self.clicks.signum() != self.way {
            self.way = self.clicks.signum();
            self.swings += 1;
        }
        let done = self.swings == SWINGS;
        if done {
            *self = Secret::default();
        }
        done
    }
}

pub const COUNT_MS: u32 = 10_000;
/// The white flash after the countdown.
pub const BANG_MS: u32 = 900;
/// "Just kidding" goes away by itself.
const JOKE_MS: u32 = 6000;
pub const END_MS: u32 = COUNT_MS + BANG_MS + JOKE_MS;

/// The beep at `ms` of the countdown: when it started and how long until the next. They come faster and faster.
pub fn beat(ms: u32) -> (u32, u32) {
    let every = match ms {
        0..=4999 => 1000,
        5000..=7499 => 500,
        7500..=8999 => 250,
        _ => 125,
    };
    (ms - ms % every, every)
}

/// The ring loses its last block over this long as each second starts, in WIPES steps.
const WIPE_MS: u32 = 320;
const WIPES: u32 = 8;
/// Between the middle of the drawing and its ring.
const RING: i32 = 170;

/// What is on screen `ms` after the start: it is drawn again only when this changes.
pub fn look(ms: u32) -> u32 {
    if ms < COUNT_MS {
        let (start, every) = beat(ms);
        let red = 32 - ((ms - start) * 32 / every.min(400)).min(32);
        let left = if ms < 1000 || BOOM_ART.is_none() { 0 } else { WIPES - (ms % 1000 * WIPES / WIPE_MS).min(WIPES) };
        left * 1024 + (COUNT_MS - ms).div_ceil(1000) * 64 + red
    } else if ms < COUNT_MS + BANG_MS {
        32 - (ms - COUNT_MS) * 32 / BANG_MS
    } else {
        10_000
    }
}

/// The ring's blocks up to `steps` (WIPES a block, clockwise from the top), around the middle, which turns every second.
fn ring_row(line: &mut [u16], y: i32, (ink, up, side): (u16, &[u16], &[u16]), digit: u32, steps: u32) {
    view::outline_row(line, y, up, ink);
    let c = SCREEN / 2;
    let dy = c - y;
    let half = cmf_wp2_ui::motion::isqrt((RING * RING - dy * dy).max(0));
    let inner = (c - half) as usize..(c + half) as usize;
    if digit % 2 == 1 && half > 0 {
        let mut turned = [0u16; SCREEN as usize];
        view::outline_row(&mut turned, y, side, ink);
        line[inner.clone()].copy_from_slice(&turned[inner.clone()]);
    }
    if steps >= 10 * WIPES {
        return;
    }
    let to = (steps * 65536 / (10 * WIPES)) as u16;
    let (s, k) = (sin(to), cos(to));
    for (x, p) in line.iter_mut().enumerate().filter(|(x, p)| **p != 0 && !inner.contains(x)) {
        let dx = x as i32 - c;
        let before = s * dy - k * dx > 0;
        let kept = if to <= 32768 { dx >= 0 && before } else { dx >= 0 || before };
        if !kept {
            *p = 0;
        }
    }
}

/// The picture for the joke, with the words above its shape.
fn joke_row(line: &mut [u16], y: i32, (ink, frame, top, runs): (u16, &[u16], i32, &[u8])) {
    let mut words = [ink; SCREEN as usize];
    view::small(&mut words, y, 70, "JUST");
    view::small(&mut words, y, 97, "KIDDING");
    view::outline_row(line, y, frame, ink);
    line.iter_mut().zip(&words).filter(|(_, w)| **w != ink).for_each(|(p, w)| *p = *w);
    let mut bytes = runs.iter().map(|&b| b as usize);
    for _ in 0..(y - top).max(0) / 2 {
        for _ in 0..bytes.next().unwrap_or(0) {
            while bytes.next() == Some(255) {}
        }
    }
    if y < top {
        return;
    }
    let (mut x, mut from) = (0, None);
    for _ in 0..bytes.next().unwrap_or(0) {
        loop {
            let step = bytes.next().unwrap_or(0);
            x += step;
            if step != 255 {
                break;
            }
        }
        from = match from {
            Some(from) => {
                bar(line, from, x as i32);
                None
            }
            None => Some(x as i32),
        };
    }
}

fn bar(line: &mut [u16], from: i32, to: i32) {
    line[from.clamp(0, SCREEN) as usize..to.clamp(0, SCREEN) as usize].fill(0);
}

pub fn row(line: &mut [u16], y: i32, ms: u32) {
    let look = look(ms);
    line.fill(0);
    if let (Some(art), true) = (BOOM_ART, ms < COUNT_MS) {
        let digit = look % 1024 / 64;
        ring_row(line, y, art, digit, digit * WIPES + look / 1024);
        // each beep lights it up
        let glow = look % 64 * 3 / 4;
        let mut lit = [art.0];
        view::cover(&mut lit, 0xFFFF, glow);
        line.iter_mut().filter(|p| **p != 0).for_each(|p| *p = lit[0]);
    } else if ms < COUNT_MS {
        view::small(line, y, 74, "SELF DESTRUCT");
        view::huge(line, y, 152, Text::number(look / 64).str());
        let mut back = [0];
        view::cover(&mut back, view::RED, look % 64);
        line.iter_mut().filter(|p| **p == 0).for_each(|p| *p = back[0]);
    } else if ms < COUNT_MS + BANG_MS {
        view::cover(line, 0xFFFF, look);
    } else if let Some(pic) = BOOM_PIC {
        joke_row(line, y, pic);
    } else {
        line.fill(crate::clips::FLASH);
        // a winking face: one round eye, one closed, and a grin
        let round = |d: i32, r: i32| cmf_wp2_ui::motion::isqrt((r * r - d * d).max(0));
        let c = SCREEN / 2;
        let eye = round(y - 120, 16);
        if eye > 0 {
            bar(line, c - 52 - eye, c - 52 + eye);
        }
        if (116..124).contains(&y) {
            bar(line, c + 32, c + 72);
        }
        if (150..210).contains(&y) {
            let grin = round(y - 150, 60);
            bar(line, c - grin, c + grin);
        }
        view::large(line, y, 250, "JUST");
        view::large(line, y, 306, "KIDDING");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn beeps_get_faster_and_fill_the_countdown() {
        let (mut ms, mut last, mut beeps) = (0, 1000, 0);
        while ms < COUNT_MS {
            let (start, every) = beat(ms);
            assert_eq!(start, ms, "no beep is cut short");
            assert!(every <= last);
            (ms, last, beeps) = (ms + every, every, beeps + 1);
        }
        assert_eq!((ms, beeps), (COUNT_MS, 5 + 5 + 6 + 8));
    }

    #[test]
    fn the_ring_loses_one_block_a_second() {
        if BOOM_ART.is_none() {
            return;
        }
        for second in 0..10u32 {
            // the middle of each block, clockwise from the top
            let blocks: Vec<bool> = (0..10u32)
                .map(|b| {
                    let a = ((b * 2 + 1) * 65536 / 20) as u16;
                    let (x, y) = (SCREEN / 2 + sin(a) * 207 / 16384, SCREEN / 2 - cos(a) * 207 / 16384);
                    let mut l = [0u16; SCREEN as usize];
                    row(&mut l, y, second * 1000 + 900);
                    l[x as usize] != 0
                })
                .collect();
            assert_eq!(blocks, (0..10).map(|b| b < 10 - second).collect::<Vec<_>>(), "second {second}");
        }
    }

    #[test]
    fn it_goes_off_after_the_alien_has_spoken() {
        assert!(!due(STAND_MS - 1, false) && due(STAND_MS, false));
        assert!(!due(STAND_MS, true) && due(SPEAK_MS, true));
        assert!(SPEAK_MS < 10_000, "before the shortest stay of an alien ends");
    }

    #[test]
    fn only_the_secret_move_arms_it() {
        let run = |turns: &[(i32, u32)]| {
            let mut s = Secret::default();
            turns.iter().map(|&(d, at)| s.turned(d, (u32::MAX - 500).wrapping_add(at))).collect::<Vec<_>>()
        };
        assert_eq!(run(&[(3, 0), (-3, 600), (3, 1200)]), [false, false, true]);
        assert_eq!(run(&[(-1, 0), (-1, 50), (1, 600), (1, 650), (-1, 1200), (-1, 1250)]).last(), Some(&true));
        assert!(!run(&[(3, 0), (3, 500), (3, 1000), (3, 1500)]).contains(&true), "one way only");
        assert!(!run(&[(3, 0), (-1, 300), (3, 600), (-3, 900)]).contains(&true), "a slip is no turn");
        assert!(!run(&[(3, 0), (-3, 2600), (3, 5200)]).contains(&true), "too slow");
        assert_eq!(run(&[(3, 0), (-3, 300), (3, 600), (-3, 900), (3, 1200), (-3, 1500)]), [false, false, true, false, false, true]);
        }

    #[test]
    fn it_counts_from_ten_to_one_then_flashes() {
        assert_eq!([0, 999, 1000, 9999].map(|ms| look(ms) % 1024 / 64), [10, 10, 9, 1]);
        assert_eq!((look(COUNT_MS), look(END_MS - 1)), (32, 10_000));
        assert!((0..COUNT_MS).all(|ms| look(ms) < 10_000));
        let line = |y, ms| {
            let mut l = [1u16; SCREEN as usize];
            row(&mut l, y, ms);
            l
        };
        assert!(line(230, 990).iter().any(|&p| p != 0), "it shows between the beeps");
        assert!(line(230, 0).iter().any(|&p| p != view::RED), "and on them");
        assert!(line(5, COUNT_MS).iter().all(|&p| p == 0xFFFF));
        let green = BOOM_PIC.map_or(crate::clips::FLASH, |p| p.0);
        assert!((0..SCREEN).any(|y| line(y, END_MS - 1).contains(&0)) && (0..SCREEN).any(|y| line(y, END_MS - 1).contains(&green)));
        assert!((60..125).any(|y| line(y, END_MS - 1)[200..260].contains(&0)) || BOOM_PIC.is_none(), "the words");
        for ms in (0..END_MS).step_by(37) {
            (0..SCREEN).step_by(9).for_each(|y| drop(line(y, ms)));
        }
    }
}
