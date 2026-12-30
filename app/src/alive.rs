//! What an alien does while it stands there selected: the GIFs' animations, glowing eyes, and after
//! dark only the eyes. A `Look` is one moment of that; `ms` counts from when the alien appeared.
use crate::{chill, echo, jet, storm};
use crate::chill::Art;
use crate::clips::{ALIVE, ALIEN_X, BRAINSTORM, CHROMASTONE, ECHO as DRAWING, FLASH, GOOP, ICE_RING, JET, SPIDERMONKEY, TITAN};
use crate::logic::rest_ms;
use crate::settings;
#[cfg(test)]
use crate::sprites::FORMS;
use crate::sprites::SIDE;
use crate::view::{self, BAND, SCREEN, cover, mix};
use cmf_wp2_ui::haptic::Pattern;
use cmf_wp2_ui::motion::isqrt;
use cmf_wp2_ui::C;

const ICE: u8 = 1;
const ECHO: u8 = 2;
const SLIME: u8 = 3;
const FLY: u8 = 4;
const GROW: u8 = 5;
const CHROMA: u8 = 6;
const BRAIN: u8 = 7;
const STAR: u8 = 8;
const WEB: u8 = 9;

/// After dark the light goes out this long after the alien appeared, so its effect is still seen.
const DARK_FROM_MS: u32 = 5000;
const LIGHT: u16 = 0xCFF9;

/// Each alien's own buzz: heavy, twice the same, quick wings, a shiver, a crystal's ring, a thought, slow and deep, a wobble, four hands.
pub const HEARTS: [Pattern; 9] = [
    Pattern::new(&[(1000, 260), (0, 160), (1000, 260), (0, 0)]),
    Pattern::new(&[(700, 60), (0, 90), (500, 60), (0, 90), (300, 60), (0, 0)]),
    Pattern::new(&[(600, 35), (0, 45), (600, 35), (0, 45), (600, 35), (0, 45), (600, 35), (0, 0)]),
    Pattern::new(&[(250, 500), (0, 0)]),
    Pattern::new(&[(900, 50), (300, 250), (0, 0)]),
    Pattern::new(&[(400, 40), (0, 200), (400, 40), (0, 60), (400, 40), (0, 0)]),
    Pattern::new(&[(800, 450), (0, 0)]),
    Pattern::new(&[(300, 120), (600, 120), (300, 120), (600, 120), (0, 0)]),
    Pattern::new(&[(800, 45), (0, 55), (800, 45), (0, 160), (800, 45), (0, 55), (800, 45), (0, 0)]),
];
/// And again this often.
pub const HEART_MS: u32 = 3000;

pub fn is_night(hour: u8) -> bool {
    settings::on(settings::NIGHT) && !(6..20).contains(&hour)
}

pub struct Look {
    at: usize,
    what: u8,
    ms: u32,
    /// How far the effect is, of ONE or as said below; also what decides whether to draw again.
    t: i32,
    /// How dark it is, of 32.
    dark: u32,
    /// How bright the eyes are, of 32.
    glow: u32,
    // the alien's middle, width, height and the row below its feet
    cx: i32,
    w: i32,
    h: i32,
    foot: i32,
}

pub fn noise(i: u32) -> u32 {
    let x = (i + 1).wrapping_mul(0x9E37_79B1);
    (x ^ x >> 15).wrapping_mul(0x85EB_CA6B) >> 12
}

impl Look {
    pub fn new(at: usize, ms: u32, night: bool) -> Look {
        Look::when(at, ms.min(rest_ms()), night)
    }

    fn when(at: usize, ms: u32, night: bool) -> Look {
        let (what, eyes) = ALIVE.get(at.wrapping_sub(1)).copied().unwrap_or_default();
        // one without glowing eyes stays as he is after dark
        let night = night && eyes[0][2] > 0;
        let own = match what {
            ICE => ICE_RING,
            GROW => TITAN,
            ECHO => DRAWING,
            SLIME => GOOP,
            FLY => JET,
            CHROMA => CHROMASTONE,
            BRAIN => BRAINSTORM,
            STAR => ALIEN_X,
            WEB => SPIDERMONKEY,
            _ => Art::Far(0, 1), // needs none
        };
        let what = if own.is_empty() { 0 } else { what };
        let t = match what {
            ICE => chill::at(ms) as i32,
            ECHO if night && ms > DARK_FROM_MS + 800 => (echo::LONG_MS / echo::STEP_MS) as i32,
            ECHO => (ms / echo::STEP_MS) as i32,
            FLY | BRAIN | STAR | SLIME if night && ms > DARK_FROM_MS + 800 => jet::STILL as i32,
            FLY => (ms / jet::STEP_MS) as i32,
            BRAIN | STAR | SLIME => (ms / storm::STEP_MS) as i32,
            CHROMA => (ms.min(storm::LONG_MS) / storm::STEP_MS) as i32,
            WEB => (ms.min(storm::WEB_MS) / storm::STEP_MS) as i32,
            GROW => chill::titan_at(ms) as i32,
            _ => 0,
        };
        let mut l = Look { at, what, ms, t, dark: 0, glow: 0, cx: C, w: SIDE, h: SIDE, foot: BAND.1 };
        match what {
            SLIME => (l.cx, l.w, l.h, l.foot) = chill::SLIME.place((C, C), chill::SLIME.size),
            FLY => {
                let (dx, dy) = jet::place(t as u32);
                (l.cx, l.w, l.h, l.foot) = chill::JETRAY.place((C + dx, C + dy), chill::JETRAY.size);
            }
            CHROMA => (l.cx, l.w, l.h, l.foot) = chill::CHROMA.place(storm::GEM, chill::CHROMA.size),
            WEB => (l.cx, l.w, l.h, l.foot) = chill::MONKEY.place((C, C), chill::MONKEY.size),
            STAR => (l.w, l.h, l.foot) = (182, 369, C + 187),
            BRAIN => (l.cx, l.w, l.h, l.foot) = chill::BRAIN.place((C, C), chill::BRAIN.size),
            GROW => (l.cx, l.w, l.h, l.foot) = chill::titan_box(t as u32),
            ECHO => {
                let size = echo::copies(t as u32).2;
                (l.cx, l.w, l.h, l.foot) = chill::ECHO_PIC.place((C, C), size);
            }
            _ => {}
        }
        if night {
            l.dark = (ms.saturating_sub(DARK_FROM_MS) * 32 / 800).min(32);
        }
        if eyes[0][2] > 0 && !(what == SLIME && l.dark < 32) && !(what == ICE && t < 26) && !(matches!(what, ECHO | CHROMA) && ms < echo::LONG_MS) {
            l.glow = if l.dark == 32 {
                if ms % 1700 < 150 { 0 } else { 32 } // a blink
            } else if what == GROW {
                32 // his are always lit
            } else {
                let g = (ms % 2600).saturating_sub(1500); // now and then
                let up = if g < 350 { g * 32 / 350 } else { (1100 - g).min(350) * 32 / 350 };
                up.max(l.dark)
            };
        }
        l
    }

    /// Changes when more than the eyes has to be drawn again.
    pub fn scene(&self) -> u32 {
        (self.t.unsigned_abs() << 6 | self.dark) ^ (self.at as u32) << 26
    }

    pub fn dark(&self) -> u32 {
        self.dark
    }

    /// The rows that change from one moment to the next: not those of a ring that stands still.
    pub fn band(&self) -> (i32, i32) {
        let r = match self.what {
            FLY | ECHO => C,
            CHROMA | BRAIN => 214,
            _ => 203,
        };
        (C - r, C + r)
    }

    pub fn glow(&self) -> u32 {
        self.glow
    }

    /// How many eyes: Echo Echo is three.
    fn pairs(&self) -> usize {
        if self.what == ECHO { echo::copies(self.t as u32).1 * 2 } else { 2 }
    }

    /// Eye `i`: its middle and size.
    fn eye(&self, i: usize) -> (i32, i32, i32) {
        let [x, y, r] = ALIVE[self.at - 1].1[i % 2].map(i32::from);
        let (dx, dy) = if self.what == ECHO { echo::copies(self.t as u32).0[i / 2] } else { (0, 0) };
        (self.cx + dx - self.w / 2 + x * self.w / 250, self.foot + dy - self.h + y * self.h / 250, r * self.w / SIDE)
    }

    /// The rows of the eyes.
    pub fn eyes(&self) -> (i32, i32) {
        let ((_, a, r), (_, b, s)) = (self.eye(0), self.eye(1));
        let below = self.eye(self.pairs() - 1).1 + r.max(s);
        ((a - r).min(b - s).max(4) - 4, ((a + r).max(below) + 5).min(SCREEN))
    }

    /// The alien `w` wide and `h` high, over what is there.
    fn alien(&self, line: &mut [u16], y: i32, cx: i32, w: i32, h: i32, foot: i32) {
        let row = y - (foot - h);
        if (0..h).contains(&row) {
            view::figure(line, self.at, row, (cx - w / 2, w, h));
        }
    }

    /// The alien, and what goes on behind it.
    fn alien_row(&self, line: &mut [u16], y: i32) {
        self.alien(line, y, self.cx, self.w, self.h, self.foot);
    }

    pub fn row(&self, line: &mut [u16], y: i32) {
        let t = self.t;
        line.fill(FLASH);
        if self.what == ICE {
            chill::row(line, y, t as u32);
        } else if self.what == GROW {
            chill::titan_row(line, y, t as u32);
        } else if self.what == ECHO {
            echo::row(line, y, t as u32);
        } else if self.what == FLY {
            jet::row(line, y, t as u32);
        } else if self.what == CHROMA {
            storm::chroma_row(line, y, t as u32);
        } else if self.what == BRAIN {
            storm::brain_row(line, y, t as u32);
        } else if self.what == STAR {
            storm::star_row(line, y, t as u32);
        } else if self.what == SLIME {
            storm::goop_row(line, y, t as u32);
        } else if self.what == WEB {
            storm::monkey_row(line, y, t as u32);
        } else {
            self.alien_row(line, y);
        }
        if self.dark > 0 {
            cover(line, 0, self.dark);
        }
        if self.glow > 0 {
            for i in 0..self.pairs() {
                let (cx, cy, r) = self.eye(i);
                for (grown, ink) in [(4, mix(0, FLASH, self.glow / 3)), (0, mix(0, LIGHT, self.glow))] {
                    // half as high as wide, only where the alien or the night is black
                    let (rx, d) = (r + grown, (y - cy) * 3 / 2);
                    if r > 0 && d.abs() < rx {
                        let half = isqrt(rx * rx - d * d);
                        let from = (cx - half).clamp(0, SCREEN) as usize;
                        line[from..((cx + half + 1).clamp(0, SCREEN) as usize).max(from)].iter_mut().filter(|p| grown == 0 && **p != FLASH || **p == 0).for_each(|p| *p = ink);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_moment_of_every_alien_can_be_drawn() {
        let mut line = [0u16; SCREEN as usize];
        for at in 1..FORMS.len() {
            for night in [false, true] {
                // the longest stay is a minute
                for ms in (0..10_500).step_by(170).chain((10_500..60_500).step_by(1130)) {
                    let l = Look::when(at, ms, night);
                    (-1..=SCREEN).for_each(|y| l.row(&mut line, y));
                    let (a, b) = l.eyes();
                    assert!(0 <= a && a < b && b <= SCREEN);
                }
            }
        }
    }

    /// `cargo test --release -- --ignored --nocapture speed`: ms on this computer for a hundred full pictures of each kind.
    #[test]
    #[ignore]
    fn speed() {
        let mut line = [0u16; SCREEN as usize];
        let mut time = |name: &str, draw: &mut dyn FnMut(&mut [u16], i32)| {
            if std::env::var("ONLY").is_ok_and(|n| n != name) {
                return;
            }
            let t = std::time::Instant::now();
            (0..100).for_each(|_| (0..SCREEN).for_each(|y| { draw(&mut line, y); std::hint::black_box(&line); }));
            println!("{name} {:.1}", t.elapsed().as_secs_f32() * 1000.0);
        };
        time("wave", &mut |l, y| view::wave_row(l, y, 900, 1500, |l| view::face_row(l, y, 0)));
        time("slide", &mut |l, y| view::scene_row(l, y, &[(1, -90), (2, 200)]));
        time("rise", &mut |l, y| { view::scene_row(l, y, &[]); view::rising_row(l, y, 2, 12, 0x1DE7) });
        let mut dial = crate::dial::Dial::new(100, 0);
        dial.crown(-1, 1000);
        let look = dial.look(1060, crate::logic::Text::word(""));
        time("dial", &mut |l, y| look.row(l, y));
        dial.press(None, 3000);
        let look = dial.look(4000, crate::logic::Text::word(""));
        time("gauge", &mut |l, y| look.row(l, y));
        let core = |icon| crate::disk::Core { lit: 40, spin: 9000, ..crate::disk::Core::new(icon, FLASH) };
        let mut tool = crate::tools::Look { core: core(12), value: crate::logic::Text::word("12:34 5"), under: "PER MINUTE", number: crate::logic::Text::word(""), does: [""; 2], alone: false, trace: Some(20), plays: Some(100), song: crate::phone::Song { title: crate::phone::Line::of(b"A LONG TITLE THAT GOES TO AND FRO"), ..crate::phone::Song::NONE }, named: 3000 };
        time("pulse", &mut |l, y| tool.row(l, y));
        (tool.core, tool.trace) = (core(14), None);
        time("watch", &mut |l, y| tool.row(l, y));
        tool.core = core(16);
        time("music", &mut |l, y| tool.row(l, y));
        time("fade", &mut |l, y| { view::face_row(l, y, 3); view::cover(l, FLASH, 12) });
        for (name, at, ms) in [("echo", 2, 1000), ("rings", 2, 3000), ("ice", 4, 2700), ("goop", 8, 2700), ("monkey", 9, 3000), ("fly", 3, 500), ("chroma", 5, 2300), ("brain", 6, 3000), ("star", 7, 3000), ("grow", 1, 5000)] {
            let look = Look::new(at, ms, false);
            time(name, &mut |l, y| look.row(l, y));
        }
    }

    /// `cargo test --release -- --ignored --nocapture prints`: a fingerprint of each moment, to compare two versions.
    #[test]
    #[ignore]
    fn prints() {
        let mut line = [0u16; SCREEN as usize];
        for at in 1..FORMS.len() {
            for ms in (0..8000).step_by(130) {
                let look = Look::new(at, ms, ms > 6000);
                let mut sum = 0u32;
                for y in 0..SCREEN {
                    look.row(&mut line, y);
                    line.iter().for_each(|&p| sum = sum.wrapping_mul(31).wrapping_add(p as u32));
                    cover(&mut line, 0x1234, 1 + ms / 130 % 31);
                    line.iter().for_each(|&p| sum = sum.wrapping_mul(31).wrapping_add(p as u32));
                }
                println!("print {at} {ms} {sum:08x}");
            }
        }
    }

    #[test]
    fn nothing_changes_outside_the_band() {
        for at in 1..FORMS.len() {
            let row = |ms, y| {
                let mut line = [0u16; SCREEN as usize];
                Look::new(at, ms, false).row(&mut line, y);
                line
            };
            let (from, to) = Look::new(at, 0, false).band();
            for y in (0..from).chain(to..SCREEN) {
                for ms in (0..rest_ms()).step_by(700) {
                    assert!(row(0, y) == row(ms, y), "{at} {ms} {y}");
                }
            }
        }
    }

    #[test]
    fn after_dark_only_the_eyes_are_left() {
        for (i, &(what, eyes)) in ALIVE.iter().enumerate().filter(|a| a.1.1[0][2] > 0) {
            let (l, mut lit) = (Look::new(i + 1, DARK_FROM_MS + 1500, true), 0);
            let mut line = [0u16; SCREEN as usize];
            for y in 0..SCREEN {
                l.row(&mut line, y);
                let n = line.iter().filter(|p| **p != 0).count();
                assert!(n == 0 || (l.eyes().0..l.eyes().1).contains(&y), "{what} {eyes:?}");
                lit += n;
            }
            assert!(lit > 20 && lit < 2500, "{lit}");
        }
        assert!(!is_night(12) && !is_night(6) && !is_night(19));
        assert_eq!(is_night(20) && is_night(5), settings::on(settings::NIGHT));
    }

    #[test]
    fn a_still_alien_is_not_drawn_again() {
        for at in 1..FORMS.len() {
            let (a, b) = (Look::new(at, 3000, false), Look::new(at, 3050, false));
            if !matches!(a.what, ECHO | GROW | FLY | BRAIN | STAR | SLIME) {
                assert_eq!(a.scene(), b.scene());
            }
        }
    }
}
