//! Echo Echo's own animation, from the user's GIF: he stands there, cracks spread over him, a burst throws three of him
//! apart, and sound rings go out from each and keep turning. Only his drawing is a picture (studio/echo.py); the rest is drawn here.
use crate::chill::{self, INK, Work};
use crate::view::{SCREEN, mix};
use cmf_wp2_ui::geom::polar;
use cmf_wp2_ui::motion::isqrt;
use cmf_wp2_ui::C;

pub const STEP_MS: u32 = 40;
pub const LONG_MS: u32 = 3000;
/// The three appear in the burst.
const SPLIT_MS: i32 = 800;
pub const BRIGHT: u16 = 0x2FD4;
const SOUND: u16 = 0x26CE;

/// The cracks, half as large as on the screen, from the middle.
const CRACKS: [[(i8, i8); 3]; 11] = [
    [(-8, -34), (-23, -61), (-38, -82)],
    [(-20, -22), (-52, -37), (-72, -62)],
    [(-22, -11), (-47, -6), (-71, -15)],
    [(-32, 23), (-57, 35), (-78, 51)],
    [(-5, 28), (-20, 48), (-33, 78)],
    [(15, 33), (22, 58), (29, 87)],
    [(27, 20), (50, 40), (75, 51)],
    [(35, 3), (52, 10), (71, 10)],
    [(32, -14), (57, -22), (80, -30)],
    [(12, -37), (32, -57), (51, -88)],
    [(1, -28), (0, -46), (3, -63)],
];

/// How far a moment is through `from..from + long`, of 256.
pub fn part(ms: i32, from: i32, long: i32) -> i32 {
    (ms - from).clamp(0, long) * 256 / long
}

/// Fast first, then slower, of 256.
pub fn slowing(t: i32) -> i32 {
    256 - (256 - t) * (256 - t) / 256
}

/// Where his copies stand from the middle, and their size of 256. One until the burst.
pub fn copies(t: u32) -> ([(i32, i32); 3], usize, i32) {
    let ms = t as i32 * STEP_MS as i32;
    if ms < SPLIT_MS {
        return ([(0, 5); 3], 1, 256);
    }
    let u = slowing(part(ms, SPLIT_MS, 1000));
    ([(0, 5 - 104 * u / 256), (-97 * u / 256, 5 + 66 * u / 256), (97 * u / 256, 5 + 66 * u / 256)], 3, 154)
}

fn fill(line: &mut [u16], a: i32, b: i32, ink: u16) {
    let (a, b) = (a.clamp(0, SCREEN), b.clamp(0, SCREEN));
    if a < b {
        line[a as usize..b as usize].fill(ink);
    }
}

/// A ring `thick` wide around (`cx`, `cy`).
pub fn ring(line: &mut [u16], y: i32, (cx, cy): (i32, i32), r: i32, thick: i32, ink: u16) {
    let dy = (y - cy).abs();
    if dy >= r {
        return;
    }
    let (a, i) = (isqrt(r * r - dy * dy), r - thick);
    let b = if i > dy { isqrt(i * i - dy * dy) } else { 0 };
    fill(line, cx - a, cx - b, ink);
    fill(line, cx + b, cx + a, ink);
}

/// A ring with two gaps, `gap` of 256 wide, across the direction `way` (256 long): so one sees it turn.
fn turning(line: &mut [u16], y: i32, (cx, cy): (i32, i32), r: i32, thick: i32, ink: u16, (way, gap): ((i32, i32), i32)) {
    let (dy, i) = (y - cy, r - thick);
    if dy.abs() >= r {
        return;
    }
    let a = isqrt(r * r - dy * dy);
    let b = if i > dy.abs() { isqrt(i * i - dy * dy) } else { 0 };
    for dx in (-a..-b).chain(b..a) {
        if (dx * way.0 + dy * way.1).abs() >= gap * r && (0..SCREEN).contains(&(cx + dx)) {
            line[(cx + dx) as usize] = ink;
        }
    }
}

/// A splinter from `a` to `b`, `wide` to each side where it is widest, `at` of 4 along it; 0: as wide everywhere.
pub fn splinter(line: &mut [u16], y: i32, a: (i32, i32), b: (i32, i32), wide: i32, at: i32, ink: u16) {
    if y < a.1.min(b.1) - wide || y > a.1.max(b.1) + wide {
        return;
    }
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let long = isqrt(dx * dx + dy * dy).max(1);
    // in 16ths
    let (nx, ny) = (-dy * wide * 16 / long, dx * wide * 16 / long);
    let (mx, my) = (a.0 * 16 + dx * 4 * at, a.1 * 16 + dy * 4 * at);
    let (a, b) = ((a.0 * 16, a.1 * 16), (b.0 * 16, b.1 * 16));
    let p = if at == 0 {
        [(a.0 + nx, a.1 + ny), (b.0 + nx, b.1 + ny), (b.0 - nx, b.1 - ny), (a.0 - nx, a.1 - ny)]
    } else {
        [a, (mx + nx, my + ny), b, (mx - nx, my - ny)]
    };
    let (y, mut from, mut to) = (y * 16 + 1, i32::MAX, i32::MIN);
    for i in 0..4 {
        let (p, q) = (p[i], p[(i + 1) % 4]);
        if (p.1 < y) != (q.1 < y) {
            let x = p.0 + (q.0 - p.0) * (y - p.1) / (q.1 - p.1);
            (from, to) = (from.min(x), to.max(x));
        }
    }
    if from <= to {
        fill(line, from >> 4, (to >> 4) + 1, ink);
    }
}

fn cracks(w: &mut Work, ms: i32) {
    let (grown, light) = (part(ms, 180, 440) * 3, 32 - part(ms, 800, 220) / 8);
    if grown == 0 || light <= 0 {
        return;
    }
    let ink = mix(0, BRIGHT, light as u32);
    for way in &CRACKS {
        let mut a = (C + 2, C - 6);
        for (i, &(x, y1)) in way.iter().enumerate() {
            let u = (grown - i as i32 * 256).clamp(0, 256);
            if u > 0 {
                let to = (C + x as i32 * 2, C + y1 as i32 * 2);
                let b = (a.0 + (to.0 - a.0) * u / 256, a.1 + (to.1 - a.1) * u / 256);
                w.stroke(a, b, if i == 0 { 2 } else { 1 }, 0, ink);
                a = to;
            }
        }
    }
}

fn burst(line: &mut [u16], y: i32, ms: i32) {
    if !(600..1350).contains(&ms) {
        return;
    }
    let r = 215 * slowing(part(ms, 600, 700)) / 256;
    let inner = (r * 6 / 5 - 95).max(0);
    let light = 32 - part(ms, 1130, 220) / 8;
    let ink = mix(0, BRIGHT, light as u32);
    // the glow in it thins out
    ring(line, y, (C, C), r, r - inner, mix(0, BRIGHT, (20 - part(ms, 650, 450) * 20 / 256).min(light) as u32));
    chill::layer(line, y, 1, |w| for i in 0..=48 {
        let more = [34, 4, 14, 0, 20, 8][i % 6];
        let a = (i * 65536 / 48) as u16;
        w.stroke(polar((inner - more / 2).max(0), a), polar((r * 7 / 8).max(inner) + more, a), 3 + more / 7, 2, ink);
    });
    ring(line, y, (C, C), r, 8, ink);
}

/// Which way a ring's gaps lie at `angle` of 65536, and how wide they are by now, up to `gap`.
fn turned(ms: i32, angle: i32, gap: i32) -> ((i32, i32), i32) {
    let p = polar(256, (angle & 0xFFFF) as u16);
    ((p.0 - C, p.1 - C), part(ms, 2300, 700) * gap / 256)
}

/// The sound rings around the three at `at`, and one from the middle.
fn sound(line: &mut [u16], y: i32, ms: i32, at: &[(i32, i32); 3]) {
    // they stop growing, but never turning, all the same way
    let since = ms.min(LONG_MS as i32) - 1850;
    if since <= 0 {
        return;
    }
    let spin = |i: i32, long: i32| turned(ms, ms * 65 / long + i * 9000, 90);
    for wave in (0..3).rev() {
        // the oldest has gone farthest and is the faintest
        let age = since - (2 - wave) * 330;
        if age > 0 {
            let r = 52 + age * 17 / 100;
            let ink = mix(0, SOUND, (32 - age / 45).max(6) as u32);
            let way = spin(wave, 7);
            at.iter().for_each(|p| turning(line, y, (C + p.0, C + p.1), r, 4, ink, way));
        }
    }
    if since < 400 {
        ring(line, y, (C, C + 5), 24 + since * 27 / 100, 4, mix(0, SOUND, (32 - since / 13) as u32));
    }
    for i in 0..4 {
        if since > 200 + i * 90 {
            let way = spin(i, 4);
            at.iter().for_each(|p| turning(line, y, (C + p.0, C + p.1), 62 + i * 9, 2, SOUND, way));
        }
    }
}

/// Row `y`, `t` steps after he was selected.
pub fn row(line: &mut [u16], y: i32, t: u32) {
    let ms = t as i32 * STEP_MS as i32;
    line.fill(0);
    chill::moment(&chill::ECHO_PIC, t);
    let (at, n, size) = copies(t);
    if n == 3 {
        sound(line, y, ms, &at);
    }
    chill::layer(line, y, 0, |w| cracks(w, ms));
    burst(line, y, ms);
    // the first goes in the flash, the three come out of it
    let light = if n == 1 { 32 - part(ms, 640, 160) / 8 } else { 10 + part(ms, SPLIT_MS, 300) * 22 / 256 };
    for &(x, dy) in &at[..n] {
        chill::picture(line, y, &chill::ECHO_PIC, (C + x, C + dy), size, SCREEN, mix(0, INK, light as u32));
    }
    // the rim, its thick ring turning the other way round than the circles
    crate::storm::cut(line, y, 203);
    ring(line, y, (C, C), 233, 6, chill::RIM);
    turning(line, y, (C, C), 215, 12, chill::RIM, turned(ms, -ms * 12, 40));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn he_becomes_three_and_then_stands_still() {
        if crate::clips::ECHO.is_empty() {
            return;
        }
        let mut line = [0u16; SCREEN as usize];
        let mut n = |t: u32| -> usize { (0..SCREEN).map(|y| { row(&mut line, y, t); line.iter().filter(|p| **p != 0).count() }).sum() };
        let last = LONG_MS / STEP_MS;
        let (one, cracked, flash, three, rings) = (n(0), n(15), n(23), n(45), n(last));
        assert!(one < cracked && cracked < flash && three < flash && three < rings, "{one} {cracked} {flash} {three} {rings}");
        assert_eq!((copies(19).1, copies(20).1, copies(last).0[0]), (1, 3, (0, -99)));
    }

    /// `ECHO_OUT=file cargo test -- --ignored pictures`: the moments of the GIF, one after the other, RGB565.
    #[test]
    #[ignore]
    fn pictures() {
        let mut out = std::vec::Vec::new();
        for ms in (0..3000).step_by(100) {
            for y in 0..SCREEN {
                let mut line = [0u16; SCREEN as usize];
                row(&mut line, y, ms / STEP_MS);
                line.iter().for_each(|p| out.extend_from_slice(&p.to_le_bytes()));
            }
        }
        std::fs::write(std::env::var("ECHO_OUT").unwrap(), out).unwrap();
    }
}
