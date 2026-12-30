//! Chromastone's, Brainstorm's, Alien X's, Goop's and Spidermonkey's own animations, from the user's GIFs, and what they share with Jetray's: a dial and
//! lightning. Chromastone grows out of a glowing gem; Brainstorm's brain lights up until lightning shoots out of his head.
//! Nothing leaves the dial. Only their drawings are pictures (studio/solid.py, studio/starman.py).
use crate::alive::noise;
use crate::chill::{self, Work, BRAIN, CHROMA, INK};
use crate::echo::{BRIGHT, part, ring, slowing};
use crate::view::{SCREEN, mix};
use cmf_wp2_ui::C;
use cmf_wp2_ui::geom::polar;
use cmf_wp2_ui::motion::isqrt;

pub const STEP_MS: u32 = 40;
/// Chromastone stands still from then on; Brainstorm's lightning never does.
pub const LONG_MS: u32 = 3000;
/// The gem's middle; it is also where he grows from.
pub const GEM: (i32, i32) = (C - 1, C + 8);
const LIGHT: u16 = 0x7FF2;
const GEM_LIGHT: u16 = 0xCFF9;

/// A dial: its rings, the twelve long marks and the short ones (from, to, half as wide), and thicker pieces of a ring.
pub struct Dial {
    pub rings: [(i32, i32); 3],
    pub long: (i32, i32, i32),
    pub short: (i32, i32, i32),
    pub thick: (i32, i32),
}
const CHROMA_DIAL: Dial = Dial { rings: [(233, 7), (217, 4), (0, 0)], long: (187, 219, 4), short: (194, 207, 1), thick: (215, 4) };
const BRAIN_DIAL: Dial = Dial { rings: [(233, 5), (218, 3), (0, 0)], long: (198, 231, 3), short: (201, 210, 1), thick: (214, 4) };

/// Lightning: from where over which points, half as large as on the screen.
type Way = [(i8, i8); 4];
const FIRST: [Way; 6] = [
    [(0, 0), (-18, -17), (-38, -28), (-46, -62)],
    [(0, 0), (17, -20), (32, -46), (37, -66)],
    [(0, 0), (22, -14), (50, -32), (68, -36)],
    [(0, 0), (-22, 16), (-46, 28), (-62, 52)],
    [(0, 0), (22, 16), (40, 36), (50, 56)],
    [(0, 0), (24, 12), (52, 26), (74, 34)],
];
const LATE: [Way; 5] = [
    [(-20, -30), (-34, -46), (-42, -58), (-56, -74)],
    [(20, -34), (32, -52), (42, -64), (62, -72)],
    [(-34, -14), (-54, -18), (-66, -14), (-86, -18)],
    [(26, 20), (44, 30), (58, 38), (78, 52)],
    [(-10, 34), (-16, 50), (-24, 62), (-20, 86)],
];
const HAIR: [Way; 6] = [
    [(-16, -52), (-19, -62), (-22, -74), (-26, -90)],
    [(-6, -52), (-9, -66), (-6, -78), (-9, -95)],
    [(7, -52), (11, -64), (8, -78), (12, -95)],
    [(17, -52), (23, -64), (21, -76), (31, -90)],
    [(-30, -50), (-40, -58), (-43, -68), (-57, -76)],
    [(32, -50), (41, -57), (45, -68), (59, -75)],
];
const BIG: [Way; 8] = [
    [(-36, -32), (-60, -38), (-78, -44), (-112, -56)],
    [(38, -32), (62, -36), (80, -46), (114, -56)],
    [(-50, -5), (-72, 1), (-92, -4), (-120, -2)],
    [(46, 0), (66, 6), (88, 0), (120, 3)],
    [(-22, 5), (-46, 24), (-66, 28), (-104, 58)],
    [(28, 9), (50, 28), (62, 42), (100, 64)],
    [(-9, 34), (-14, 52), (-24, 64), (-27, 112)],
    [(14, 30), (18, 54), (30, 68), (34, 112)],
];

/// Row `y` of `d`, turned by `turn` of 65536, over what is there. Its marks are layer `n` of this moment.
pub fn dial(line: &mut [u16], y: i32, d: &Dial, turn: i32, n: usize) {
    for &(r, thick) in &d.rings {
        ring(line, y, (C, C), r, thick, INK);
    }
    if d.long.2 > 0 {
        chill::layer(line, y, n, |w| marks(w, d, turn));
    }
}

fn marks(w: &mut Work, d: &Dial, turn: i32) {
    // alike in all four quarters
    for i in 0..15 {
        let at = |k: i32| ((k * 65536 / 60 + turn) & 0xFFFF) as u16;
        let (from, to, wide) = if i % 5 == 0 { d.long } else { d.short };
        let mut all = [(polar(from, at(i)), polar(to, at(i)), wide), ((0, 0), (0, 0), 0)];
        if d.thick.0 > 0 && matches!(i, 0 | 1 | 6..=8 | 13 | 14) {
            all[1] = (polar(d.thick.0, at(i)), polar(d.thick.0, at(i + 1)), d.thick.1);
        }
        for (mut p, mut q, wide) in all {
            for _ in 0..if wide > 0 { 4 } else { 0 } {
                w.stroke(p, q, wide, 0, INK);
                (p, q) = ((2 * C - p.1, p.0), (2 * C - q.1, q.0));
            }
        }
    }
}

/// Makes everything farther than `r` from the middle black.
pub fn cut(line: &mut [u16], y: i32, r: i32) {
    let dy = y - C;
    let half = if dy.abs() < r { isqrt(r * r - dy * dy) } else { 0 };
    line[..(C - half) as usize].fill(0);
    line[(C + half) as usize..SCREEN as usize].fill(0);
}

/// Lightning along `ways` from (`x`, `y0`), `far` of 256 along. It trembles with `beat`.
fn bolts(w: &mut Work, ways: &[Way], (x, y0): (i32, i32), far: i32, wide: i32, beat: u32, ink: u16) {
    if far == 0 {
        return;
    }
    for (k, way) in ways.iter().enumerate() {
        let n = noise(beat * 64 + k as u32);
        if beat > 0 && n % 7 == 0 {
            continue; // it goes out for a moment
        }
        let at = |i: usize| {
            let shift = if i % 3 == 0 { 0 } else { (n >> (i * 4)) as i32 % 9 - 4 };
            (x + way[i].0 as i32 * 2 + shift, y0 + way[i].1 as i32 * 2 - shift)
        };
        for i in 0..3 {
            let u = (far * 3 - i as i32 * 256).clamp(0, 256);
            if u > 0 {
                let (a, b) = (at(i), at(i + 1));
                w.stroke(a, (a.0 + (b.0 - a.0) * u / 256, a.1 + (b.1 - a.1) * u / 256), (wide - i as i32 / 2).max(1), 0, ink);
                if i == 2 {
                    // it forks
                    let (dx, dy) = ((b.0 - a.0) * u / 512, (b.1 - a.1) * u / 512);
                    let s = if k % 2 == 0 { 1 } else { -1 };
                    w.stroke(a, (a.0 + dx - dy * s, a.1 + dy + dx * s), 1, 0, ink);
                }
            }
        }
    }
}

/// Row `y` of Chromastone, `t` steps after he was selected.
pub fn chroma_row(line: &mut [u16], y: i32, t: u32) {
    let ms = t as i32 * STEP_MS as i32;
    line.fill(0);
    chill::moment(&CHROMA, t);
    chill::layer(line, y, 0, |w| bolts(w, &FIRST, GEM, part(ms, 350, 800), 2, t / 3, mix(0, LIGHT, 32 - part(ms, 1200, 300) as u32 / 8)));
    let u = part(ms, 500, 1400);
    if u > 0 {
        let size = (CHROMA.size * (u * u / 256 * (768 - 2 * u) / 256) / 256).max(24);
        chill::picture(line, y, &CHROMA, GEM, size, SCREEN, INK);
    }
    if (1900..2700).contains(&ms) {
        chill::layer(line, y, 1, |w| bolts(w, &LATE, (C, C), 256, 2, t / 2, LIGHT));
    }
    // the gem, on its corner, flares up while he grows
    let dy = (y - GEM.1).abs();
    if dy < 18 {
        let half = if dy < 9 { 14 } else { 14 * (18 - dy) / 9 };
        let light = part(ms, 0, 400) / 8;
        line[(GEM.0 - half) as usize..(GEM.0 + half) as usize].fill(mix(0, GEM_LIGHT, light as u32));
    }
    cut(line, y, 212);
    dial(line, y, &CHROMA_DIAL, 0, 2);
}

/// Row `y` of Brainstorm, `t` steps after he was selected.
pub fn brain_row(line: &mut [u16], y: i32, t: u32) {
    let ms = t as i32 * STEP_MS as i32;
    line.fill(0);
    chill::moment(&BRAIN, t);
    chill::picture(line, y, &BRAIN, (C, C), BRAIN.size, SCREEN, mix(0, INK, 13 + (part(ms, 1050, 550) * 19 / 256) as u32));
    // the brain between the halves of his shell
    let dy = y - C;
    let lit = part(ms, 1000, 200);
    if (-92..10).contains(&dy) && lit > 0 {
        let half = if dy < -50 { 47 } else { 47 - (dy + 50) * 25 / 58 };
        chill::picture(line, y, &BRAIN, (C, C), BRAIN.size, half, mix(mix(0, INK, 13), LIGHT, lit as u32 / 8));
    }
    chill::layer(line, y, 0, |w| {
        if (250..1050).contains(&ms) && t % 4 != 0 {
            // a spark in the furrow of his brain
            bolts(w, &[[(0, -42), (1, -26), (-1, -12), (0, 3)]], (C, C), 256, 2, t | 1, LIGHT);
        }
        bolts(w, &HAIR, (C, C), slowing(part(ms, 1350, 350)), 1, t / 2, LIGHT);
        bolts(w, &BIG, (C, C), slowing(part(ms, 1550, 450)), 3, t / 2 + 999, LIGHT);
    });
    cut(line, y, 214);
    dial(line, y, &BRAIN_DIAL, 0, 1);
}

const STAR_DIAL: Dial = Dial { rings: [(233, 9), (201, 6), (0, 0)], long: (198, 226, 3), short: (211, 226, 1), thick: (0, 0) };

/// Row `y` of Alien X, `t` steps after he was selected: he fades in, then a galaxy turns behind him, for as long as he stays.
pub fn star_row(line: &mut [u16], y: i32, t: u32) {
    let ms = t as i32 * STEP_MS as i32;
    line.fill(0);
    let (sky, turn) = (part(ms, 950, 1050), ms % 48000 * 4096 / 3000);
    let at = |r: i32, angle: i32| {
        let p = polar(r * (112 + sky * 9 / 16) / 256, (angle & 0xFFFF) as u16);
        (p.0, p.1)
    };
    chill::moment(&chill::STARMAN[0], t);
    chill::layer(line, y, 0, |w| if sky > 0 {
        // the galaxy: broad faint strands with fine brighter ones between them
        for arm in 0..14 {
            let (wide, light) = if arm % 2 == 0 { (7, 5) } else { (1, 9) };
            let on = |j: i32| at(20 + j * 22, arm * 4681 - j * (3300 - j * 100) + turn);
            let mut a = on(0);
            for j in 1..10 {
                let b = on(j);
                w.stroke(a, b, wide, 0, mix(0, BRIGHT, (light * sky / 256) as u32));
                a = b;
            }
        }
    });
    let seen = part(ms, 0, 850) / 8;
    let half = 70 * chill::STARMAN[0].size / 256;
    for (p, light) in chill::STARMAN.iter().zip([32, 12]) {
        chill::picture(line, y, p, (C, C), p.size, half, mix(0, INK, (light * seen / 32) as u32));
    }
    chill::layer(line, y, 1, |w| for i in 0..if sky > 0 { 40 } else { 0 } {
        let n = noise(i);
        let (x, y0) = at(24 + (n % 168) as i32, (n >> 3) as i32 * 7 + turn);
        // every star has its own beat
        let beat = (t + (n >> 5) % 64) % 64;
        let size = if i % 6 == 0 { 30 } else { 7 + (n >> 9) as i32 % 9 } * (24 + beat.min(64 - beat) as i32) / 56;
        w.stroke((x, y0), (x, y0), size, chill::STAR, mix(0, BRIGHT, sky as u32 / 8));
    });
    cut(line, y, 197);
    dial(line, y, &STAR_DIAL, 0, 2);
}

const GOOP_DIAL: Dial = Dial { rings: [(233, 12), (203, 8), (0, 0)], long: (0, 0, 0), short: (0, 0, 0), thick: (0, 0) };
/// Goop's slime comes, covers him, drains, and he stands free for a moment.
const POUR_MS: i32 = 3300;
const SLIME_MS: i32 = 5600;
const SHINE: u16 = 0x8792;

/// Row `y` of Goop, `t` steps after he was selected: slime runs down over him and rises from below, on a loop.
pub fn goop_row(line: &mut [u16], y: i32, t: u32) {
    let ms = t as i32 * STEP_MS as i32 % SLIME_MS;
    line.fill(0);
    chill::picture(line, y, &chill::SLIME, (C, C), chill::SLIME.size, SCREEN, INK);
    if ms < POUR_MS {
        // the sheet at the top, and a drop on a string in every column, each with its own length
        let sheet = 24 + part(ms, 200, 3100) * 110 / 256;
        if y <= sheet {
            line.fill(INK);
        }
        for i in 0..if y > sheet { 14 } else { 0 } {
            let n = noise(i as u32 + 7) as i32;
            let (cx, w) = (if i == 7 { 260 } else { 14 + i * 34 + n % 15 }, 4 + (n >> 5) % 6);
            let long = if i == 7 { 300 } else { 30 + (n >> 4) % 210 };
            let run = part(ms, 250 + (n >> 8) % 900, 2500);
            // round arches between them, some higher than others
            let root = sheet + (n >> 3) % 17;
            let end = root + long * (run * run / 256) / 256 + run / 16;
            let (below, left, gap) = (y - root, end - y, 21 - w);
            let mut half = if left <= 0 {
                continue;
            } else if below < gap {
                w + gap - isqrt(gap * gap - (gap - below.max(0)) * (gap - below.max(0)))
            } else {
                w
            };
            // the drop at its end
            let r = w + 4;
            if below >= gap / 2 && left < 3 * r {
                half = half.max(if left < r { isqrt(r * r - (r - left) * (r - left)) } else { w + 4 * (3 * r - left) / (2 * r) });
            }
            let (from, to) = ((cx - half).max(0), (cx + half).min(SCREEN));
            line[from as usize..to as usize].fill(INK);
            if below > 0 && (r..r * 2).contains(&left) {
                line[(cx - w) as usize..(cx - w + 3) as usize].fill(SHINE);
            }
        }
    }
    // the pool: up over him, then down again
    let up = part(ms, 1950, 1250);
    let level = if ms < POUR_MS + 200 { 450 - 450 * (up * up / 256) / 256 } else { slowing(part(ms, POUR_MS + 200, 1400)) * 460 / 256 };
    if up > 0 && y > level + 35 {
        line.fill(INK); // below all the waves
    } else if up > 0 && y > level - 26 {
        for (i, p) in line.chunks_mut(3).enumerate() {
            let i = i as i32;
            let wave = polar(17, ((i * 900 + ms * 9) & 0xFFFF) as u16).0 - C + polar(9, ((i * 2300 - ms * 14) & 0xFFFF) as u16).0 - C;
            let deep = y - level - wave;
            if deep >= 0 {
                p.fill(if (4..9).contains(&deep) && wave < -9 { SHINE } else { INK });
            }
        }
    }
    cut(line, y, 197);
    dial(line, y, &GOOP_DIAL, 0, 0);
}

const MONKEY_DIAL: Dial = Dial { rings: [(217, 12), (197, 4), (177, 4)], long: (175, 196, 3), short: (181, 196, 1), thick: (0, 0) };
/// Spidermonkey's web stands still from then on.
pub const WEB_MS: u32 = 2200;
/// The tip of his tail, and the hand his web flies to, from the middle.
const TIP: (i32, i32) = (3, -126);
const HAND: (i32, i32) = (139, -63);
/// Where the web's threads end, from the middle: up to the right, and down to the left.
const THREADS: [[(i32, i32); 6]; 2] = [
    [(52, -166), (94, -147), (127, -119), (155, -78), (172, -30), (171, 22)],
    [(-174, -8), (-168, 34), (-153, 70), (-131, 111), (-102, 140), (-62, 163)],
];

/// Row `y` of Spidermonkey, `t` steps after he was selected: web swells on the tip of his tail, flies off, and a net spreads behind him.
pub fn monkey_row(line: &mut [u16], y: i32, t: u32) {
    let ms = t as i32 * STEP_MS as i32;
    line.fill(0);
    chill::moment(&chill::MONKEY, t);
    chill::layer(line, y, 0, |w| web(w, ms));
    chill::picture(line, y, &chill::MONKEY, (C, C), chill::MONKEY.size, SCREEN, INK);
    cut(line, y, 174);
    ring(line, y, (C, C), 233, 7, INK);
    dial(line, y, &MONKEY_DIAL, 0, 1);
}

/// The net, the web's thread and what it comes from.
fn web(w: &mut Work, ms: i32) {
    let thread = |w: &mut Work, a: (i32, i32), b: (i32, i32), wide: i32, ink: u16| {
        w.stroke((C + a.0, C + a.1), (C + b.0, C + b.1), wide, 0, ink);
    };
    let net = slowing(part(ms, 1300, 800));
    if net > 0 {
        let ink = mix(0, INK, 21);
        for ends in &THREADS {
            let on = |i: usize, far: i32| (ends[i].0 * far / 256, ends[i].1 * far / 256);
            for i in 0..6 {
                // the first one starts beyond his face
                let from = if i == 0 { 130 } else { 50 };
                if net > from {
                    thread(w, on(i, from), on(i, net), 1, ink);
                }
                // the cross threads sag towards the middle
                for far in [118, 158, 200, 240] {
                    if i < 5 && far <= net && (i > 0 || far > 130) {
                        let (a, b) = (on(i, far), on(i + 1, far));
                        let low = ((a.0 + b.0) * 15 / 32, (a.1 + b.1) * 15 / 32);
                        thread(w, a, low, 1, ink);
                        thread(w, low, b, 1, ink);
                    }
                }
            }
        }
    }
    let shot = part(ms, 1000, 250);
    if shot > 0 {
        // two strands twisted around each other
        let on = |i: i32, side: i32| {
            let off = polar(7 * (8 - i).min(5).min(i * 3) / 5, (i * 13000 & 0xFFFF) as u16).0 - C;
            (TIP.0 + (HAND.0 - TIP.0) * i / 8 + off * side / 2, TIP.1 + (HAND.1 - TIP.1) * i / 8 - off * side)
        };
        for i in 0..8 * shot / 256 {
            for side in [-1, 1] {
                thread(w, on(i, side), on(i + 1, side), 1, INK);
            }
        }
        // and what flies on
        let (from, to) = (part(ms, 1350, 300), part(ms, 1150, 200));
        if from < to {
            for (x, y0) in [(150, -100), (165, -88), (160, -72), (175, -58)] {
                let at = |u: i32| (80 + (x - 80) * u / 256, -88 + (y0 + 88) * u / 256);
                thread(w, at(from), at(to), 2, BRIGHT);
            }
        }
    } else {
        let grown = part(ms, 100, 850);
        if grown > 0 {
            let end = (C + TIP.0 + 34 * grown / 256, C + TIP.1 + 40 * grown / 256);
            w.stroke((C + TIP.0 - 4, C + TIP.1 - 3), end, 2 + grown * 8 / 256, 2, mix(INK, LIGHT, grown as u32 / 8));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_crosses_the_dial() {
        type Draw = fn(&mut [u16], i32, u32);
        let all: [(Draw, i32); 8] = [(monkey_row, 174), (goop_row, 197), (star_row, 197), (chroma_row, 212), (brain_row, 214), (crate::jet::row, 190), (crate::echo::row, 203), (chill::row, 203)];
        for (i, (row, r)) in all.into_iter().enumerate() {
            let outside = |t| -> std::vec::Vec<u16> {
                (0..SCREEN).flat_map(|y| {
                    let mut line = [0u16; SCREEN as usize];
                    row(&mut line, y, t);
                    line.into_iter().enumerate().filter(move |(x, _)| (*x as i32 - C).pow(2) + (y - C).pow(2) > (r + 2).pow(2)).map(|(_, p)| p)
                }).collect()
            };
            let calm = outside(0);
            // Jetray's and Echo Echo's rings turn: there only the ring's own colors may be
            let turns = matches!(i, 5 | 6);
            for t in [27, 60, 90] {
                let now = outside(t);
                assert!(if turns { now.iter().all(|p| calm.contains(p)) } else { now == calm }, "{i} {t}");
            }
        }
    }

    /// `STORM_OUT=file cargo test -- --ignored storms`: both, moment by moment, RGB565.
    #[test]
    #[ignore]
    fn storms() {
        let mut out = std::vec::Vec::new();
        for row in [chroma_row, brain_row, star_row, goop_row, monkey_row] {
            for ms in (0..5600).step_by(100) {
                for y in 0..SCREEN {
                    let mut line = [0u16; SCREEN as usize];
                    row(&mut line, y, ms / STEP_MS);
                    line.iter().for_each(|p| out.extend_from_slice(&p.to_le_bytes()));
                }
            }
        }
        std::fs::write(std::env::var("STORM_OUT").unwrap(), out).unwrap();
    }
}
