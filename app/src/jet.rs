//! Jetray's own animation, from the user's GIF, as a loop: the dial turns, he comes in from the left, floats, shoots out
//! to the right and comes back from the left. Only his drawing is a picture (studio/jet.py).
use crate::chill::{self, INK, JETRAY};
use crate::echo::{part, slowing};
use crate::storm::{Dial, cut, dial};
use crate::view::{SCREEN, mix};
use cmf_wp2_ui::motion::sin;
use cmf_wp2_ui::C;

pub const STEP_MS: u32 = 40;
const LOOP_MS: i32 = 2850;
/// Floating, for when only his eyes are left.
pub const STILL: u32 = 1500 / STEP_MS;
/// He is seen this far from the middle, inside the dial.
const INSIDE: i32 = 190;
const FAR: i32 = 390;

/// Where he is from his place.
pub fn place(t: u32) -> (i32, i32) {
    let p = t as i32 * STEP_MS as i32 % LOOP_MS;
    let bob = sin((p * 65536 / 1400) as u16) * 7 / 16384;
    let away = part(p, 2150, 480);
    (slowing(part(p, 150, 700)) * FAR / 256 - FAR - part(p, 1500, 650) * 16 / 256 + away * away / 256 * (FAR + 16) / 256, bob)
}

const DIAL: Dial = Dial { rings: [(232, 5), (220, 8), (192, 4)], long: (178, 214, 3), short: (203, 214, 1), thick: (0, 0) };

/// Row `y`, `t` steps after he was selected.
pub fn row(line: &mut [u16], y: i32, t: u32) {
    let ms = t as i32 * STEP_MS as i32;
    line.fill(0);
    chill::moment(&JETRAY, t);
    if (y - C).abs() < INSIDE {
        // the air rushes past him
        chill::layer(line, y, 0, |w| for i in 0..13 {
            let (at, long) = (C - 156 + i * 26, 60 + i * 37 % 70);
            let x = C + 200 - (ms * (5 + i % 3) / 10 + i * 211) % 560;
            w.stroke((x, at), (x + long, at + (i - 6) / 2), 1 + i % 3, 1, mix(0, INK, 12 + i as u32 * 5 % 12));
        });
        let (dx, bob) = place(t);
        chill::picture(line, y, &JETRAY, (C + dx, C + bob), JETRAY.size, SCREEN, INK);
        cut(line, y, INSIDE);
    }
    dial(line, y, &DIAL, ms * 65536 / 14000, 1);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn he_comes_from_the_left_leaves_to_the_right_and_comes_again() {
        let x = |ms: u32| place(ms / STEP_MS).0;
        assert!(x(0) < -350 && x(400) > x(200) && x(1200).abs() < 3 && x(2400) > 40 && x(2720) > 350);
        assert!(x(2880) < -350 && x(4200).abs() < 3 && x(crate::logic::REST_MS).abs() < 20);
        assert!((160..1500).step_by(40).all(|ms| x(ms + 40) >= x(ms)));
    }

    /// `JET_OUT=file cargo test -- --ignored flight`: one loop, RGB565.
    #[test]
    #[ignore]
    fn flight() {
        let mut out = std::vec::Vec::new();
        for ms in [200, 320, 440, 1200, 1500, 2100, 2320, 2440, 2520, 2720] {
            for y in 0..SCREEN {
                let mut line = [0u16; SCREEN as usize];
                row(&mut line, y, ms / STEP_MS);
                line.iter().for_each(|p| out.extend_from_slice(&p.to_le_bytes()));
            }
        }
        std::fs::write(std::env::var("JET_OUT").unwrap(), out).unwrap();
    }
}
