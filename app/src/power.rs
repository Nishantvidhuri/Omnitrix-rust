//! The charging face: the diamond of disk.rs as a tank. Energy stands in it as high as the battery is full, with
//! waves and bubbles; what is written on it turns light where the energy has not come yet. Lightning runs around it.
use crate::disk::{OPEN_MS, WHITE};
use crate::tools::Look;
use crate::view::mix;
use cmf_wp2_ui::C;
use cmf_wp2_ui::motion::{isqrt, sin};

/// The tank empties to the battery's level in this time.
const FALL_MS: u32 = 700;
const HIGH: i32 = 196;

fn chance(n: u32) -> u32 {
    let n = (n ^ 0x5BD1).wrapping_mul(0x9E37_79B1);
    n ^ n >> 15
}

/// Does it have to be drawn although nothing else moves?
pub fn falls(open: u32) -> bool {
    open < OPEN_MS + FALL_MS
}

/// Row `y`, `percent` full; `ms` moves it, none: it stands still.
pub fn row(line: &mut [u16], y: i32, look: &Look, percent: i32, ms: Option<u32>) {
    look.row(line, y);
    let (ink, open, up) = (look.core.ink, look.core.open, (y - C).abs());
    if open < OPEN_MS || up >= HIGH {
        return;
    }
    let left = FALL_MS.saturating_sub(open - OPEN_MS) as i32 * 100 / FALL_MS as i32;
    let level = percent + (100 - percent) * left / 100 * left / 100;
    let top = C + HIGH - level * 2 * HIGH / 100;
    let t = ms.unwrap_or(0);
    let round = isqrt(HIGH * HIGH - up * up);
    let half = (C - up).min(round);
    let (empty, shade) = (mix(0, ink, 5), mix(0, ink, 8));
    let deep = mix(ink, 0, ((y - top).clamp(0, 400) / 36) as u32);
    let swing = level < 100 && (y - top).abs() <= 14;
    for x in C - half..C + half {
        let under = if swing {
            // two waves against each other
            let wave = |a: i32, high: i32| sin(a as u16) * high >> 14;
            y - top - wave(x * 330 + t as i32 * 40, 8) - wave(x * 610 - t as i32 * 57, 4)
        } else {
            y - top
        };
        let p = &mut line[x as usize];
        *p = match (under >= 0 || level >= 100, *p) {
            (true, 0) => 0,
            (true, c) if c == ink => if under < 4 && level < 100 { mix(ink, WHITE, 22) } else { deep },
            (true, c) => c,
            (false, 0) => ink,
            (false, c) if c == ink => empty,
            (false, _) => shade,
        };
    }
    let Some(t) = ms else { return };
    // bubbles, each at its own speed
    for i in 0..14 {
        let n = chance(i);
        let r = 3 + (n >> 4 & 3) as i32;
        let (cx, cy) = (C - 130 + (n >> 8) as i32 % 260, C + HIGH - ((t / (7 + (n & 7)) + (n >> 16)) % 392) as i32);
        let dy = (y - cy).abs();
        if dy > r || cy < top + 18 {
            continue;
        }
        let wide = isqrt(r * r - dy * dy);
        for x in (cx - wide).max(C - half)..(cx + wide).min(C + half) {
            let p = &mut line[x as usize];
            if *p == deep {
                *p = mix(deep, WHITE, 13);
            }
        }
    }
    // lightning in the four corners, a new one every moment
    let corner = (y > C) as u32 * 2;
    if (70..184).contains(&up) {
        for side in 0..2 {
            let n = chance(t / 70 * 4 + corner + side);
            if n % 5 > 1 {
                continue;
            }
            // from joint to joint, 14 rows apart
            let (k, on) = (up / 14, up % 14);
            let joint = |k: i32| (chance(n ^ k as u32 * 977) % 23) as i32 - 11;
            let at = (half + round) / 2 + (joint(k) * (14 - on) + joint(k + 1) * on) / 14;
            for d in -5i32..=5 {
                let x = if side == 0 { C + at + d } else { C - at + d };
                let p = &mut line[x as usize];
                *p = if d.abs() < 2 { mix(ink, WHITE, 26) } else { mix(*p, ink, (18 - 3 * d.abs()) as u32) };
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clips::FLASH;
    use crate::disk::Core;
    use crate::logic::Text;

    fn look(open: u32) -> Look {
        let core = Core { open, lit: 30, ..Core::new(crate::tools::CHARGER, FLASH) };
        Look { core, value: Text::percent(64), under: "CHARGING", number: Text::word("22:57"), does: [""; 2], alone: false, trace: None, plays: None, song: crate::phone::Song::NONE, named: 0 }
    }

    #[test]
    fn the_energy_stands_as_high_as_the_battery() {
        let mut line = [0; 466];
        let mut full = |percent, y| {
            row(&mut line, y, &look(5000), percent, None);
            line[233 + 20] == mix(FLASH, 0, ((y - (C + HIGH - percent * 392 / 100)).clamp(0, 400) / 36) as u32)
        };
        assert!(full(50, 300) && !full(50, 160) && full(100, 60) && !full(0, 400) && full(10, 420));
        for percent in 0..=100 {
            for y in 0..466 {
                row(&mut line, y, &look(400 + percent as u32 * 9), percent, Some(percent as u32 * 1777));
            }
        }
    }

    #[test]
    #[ignore]
    fn speed() {
        let (mut line, from) = ([0; 466], std::time::Instant::now());
        for n in 0..200 {
            for y in 0..466 {
                row(&mut line, y, &look(5000), 64, Some(n * 50));
            }
        }
        let new = from.elapsed();
        let from = std::time::Instant::now();
        for _ in 0..200 {
            for y in 0..466 {
                look(5000).row(&mut line, y);
            }
        }
        std::println!("SPEED charging {new:?}, the plain core {:?}", from.elapsed());
    }
}
