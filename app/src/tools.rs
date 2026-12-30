//! The tools menu's six tools: what they know and what they show. main.rs runs them.
use crate::phone::{self, Song, ticker};
use crate::disk::{Core, figures};
use crate::dial::disc;
use crate::logic::Text;
use crate::view::word;
use cmf_wp2_ui::C;

// each is its icon's number
pub const PULSE: u8 = 14;
pub const STEPS: u8 = 15;
pub const STOPWATCH: u8 = 16;
pub const TIMER: u8 = 0;
pub const LIGHT: u8 = 17;
pub const MUSIC: u8 = 18;
/// These two are no tools: to the watch's own menus, and the settings.
/// In the settings: the one way out of the app.
pub const LEAVE: u8 = 19;
pub const SETTINGS: u8 = 27;
/// The drive of the Vela app on the phone (maps.rs).
pub const MAPS: u8 = 28;
/// On the charger: no tool either, and its icon is the last one.
pub const CHARGER: u8 = 21;
/// Set on the dial itself.
pub const VOLUME: u8 = 22;
/// To the three after it, which are the watch's own screens.
pub const CALLS: u8 = 23;
pub const CONTACTS: u8 = 24;
pub const DIALER: u8 = 25;
pub const RECENT: u8 = 26;

pub fn name(which: u8) -> &'static str {
    match which {
        VOLUME => "VOLUME",
        CALLS => "CALLS",
        CONTACTS => "CONTACTS",
        DIALER => "DIALER",
        RECENT => "RECENT",
        PULSE => "PULSE",
        STEPS => "STEPS",
        STOPWATCH => "STOPWATCH",
        TIMER => "TIMER",
        LIGHT => "LIGHT",
        MUSIC => "MUSIC",
        MAPS => "MAPS",
        LEAVE => "EXIT APP",
        SETTINGS => "SETTINGS",
        _ => "BACK",
    }
}

/// The timer's choices, minutes.
pub static MINUTES: [u8; 18] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 15, 20, 25, 30, 45, 60, 90, 120];

/// What a tap on the music's screen asks for.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Key {
    Play,
    Before,
    Next,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tap {
    Back,
    Key(Key),
    /// Start, or stop.
    Go,
    /// The stopwatch back to zero.
    Zero,
    Nothing,
}

/// Where the keys are, and how large.
const KEYS: [(Key, i32, i32, i32); 3] = [(Key::Before, 124, 268, 36), (Key::Next, 342, 268, 36), (Key::Play, C, 268, 46)];
/// The way back.
const CLOSE: (i32, i32, i32) = (C, 384, 24);

#[derive(Clone, Copy)]
pub struct Tools {
    /// The stopwatch runs since, and had so much before; milliseconds of the watch's clock.
    pub since: Option<u32>,
    pub had: u32,
    /// The timer's choice.
    pub choice: usize,
    /// Beats a minute, and is the watch on the wrist?
    pub pulse: (u16, bool),
    /// The phone did not take the last key.
    pub alone: bool,
}

impl Tools {
    pub const fn new() -> Tools {
        Tools { since: None, had: 0, choice: 4, pulse: (0, true), alone: false }
    }

    /// Stopped with a time on it.
    pub fn red(&self) -> bool {
        self.since.is_none() && self.had > 0
    }

    pub fn run(&self, now: u32) -> u32 {
        // the clock goes round; one that was set back counts as no time
        self.had + self.since.map(|s| now.wrapping_sub(s)).filter(|&d| d < 1 << 31).unwrap_or(0)
    }

    pub fn go(&mut self, now: u32) {
        self.had = self.run(now);
        self.since = if self.since.is_some() { None } else { Some(now) };
    }

    pub fn minutes(&self) -> u32 {
        MINUTES[self.choice] as u32
    }

    /// `false`: it was at the end already.
    pub fn turn(&mut self, delta: i16) -> bool {
        let was = self.choice;
        self.choice = (was as i32 + delta.signum() as i32).clamp(0, MINUTES.len() as i32 - 1) as usize;
        was != self.choice
    }

    /// So long a tool stays without a touch.
    pub fn stays(&self, which: u8, timing: bool) -> u32 {
        1000 * match which {
            STOPWATCH if self.since.is_some() => 300,
            TIMER if timing => 300,
            LIGHT => 300,
            PULSE => 120,
            _ => 40,
        }
    }

    pub fn tap(&self, which: u8, x: i32, y: i32) -> Tap {
        let within = |cx: i32, cy: i32, r: i32| (x - cx) * (x - cx) + (y - cy) * (y - cy) <= r * r;
        if which == LIGHT || which == PULSE || which == STEPS || within(CLOSE.0, CLOSE.1, CLOSE.2 + 14) {
            return Tap::Back;
        }
        match which {
            MUSIC => KEYS.iter().find(|k| within(k.1, k.2, k.3 + 8)).map_or(Tap::Nothing, |k| Tap::Key(k.0)),
            STOPWATCH if self.since.is_none() && self.had > 0 && x < C => Tap::Zero,
            _ => Tap::Go,
        }
    }
}

/// "12:34", with hours only when there are any.
pub fn time(seconds: u32) -> Text {
    let s = seconds.min(35_999);
    let two = |n: u32| [b'0' + (n / 10) as u8, b'0' + (n % 10) as u8];
    let (h, [a, b], [c, d]) = (s / 3600, two(s / 60 % 60), two(s % 60));
    let buf = [b'0' + h as u8, b':', a, b, b':', c, d];
    Text::word(crate::logic::ascii(&buf[if h > 0 { 0 } else { 2 }..]))
}

/// One picture of a tool.
#[derive(Clone, Copy)]
pub struct Look {
    pub core: Core,
    /// Large, with what follows a space small behind it.
    pub value: Text,
    pub under: &'static str,
    pub number: Text,
    /// What taps left and right of the middle do; only the first: a tap anywhere.
    pub does: [&'static str; 2],
    pub alone: bool,
    /// The heart's line, moved on by so much of `BEAT`; flat below 0.
    pub trace: Option<i32>,
    /// The music plays: milliseconds.
    pub plays: Option<u32>,
    pub song: Song,
    /// Since the song's name is shown.
    pub named: u32,
}

/// One beat on the heart's line, pixels.
pub const BEAT: i32 = 110;

/// How high the line is there.
fn heart(u: i32) -> i32 {
    match u.rem_euclid(BEAT) {
        u @ 18..=30 => 6 - (u - 24).abs(),
        u @ 40..=44 => (u - 40) * 6,
        u @ 45..=50 => 24 - (u - 44) * 6,
        u @ 51..=54 => (u - 54) * 3,
        u @ 66..=82 => 8 - (u - 74).abs(),
        _ => 0,
    }
}

fn triangle(line: &mut [u16], y: i32, (x, cy): (i32, i32), size: i32, right: bool, ink: u16) {
    let long = (size - (y - cy).abs()) * 3 / 2;
    if long > 0 {
        let (a, b) = if right { (x, x + long) } else { (x - long, x) };
        line[a as usize..b as usize].fill(ink);
    }
}

impl Look {
    pub fn row(&self, line: &mut [u16], y: i32) {
        if !self.core.row(line, y) || self.core.icon == LIGHT {
            return;
        }
        if self.core.icon == MUSIC {
            return self.keys(line, y);
        }
        let cy = if self.trace.is_some() { 186 } else if self.under.is_empty() { 228 } else { 206 };
        figures(line, y, cy, self.value.str());
        if let Some(on) = self.trace {
            let up = 270 - y;
            if (-14..=26).contains(&up) {
                let at = |dx: i32| if on < 0 { 0 } else { heart(dx + on + 44) };
                let mut b = at(-140);
                for dx in -140..140 {
                    let a = b;
                    b = at(dx + 1);
                    if (a.min(b) - 2..=a.max(b) + 2).contains(&up) {
                        line[(C + dx) as usize] = 0;
                    }
                }
            }
            return word(line, y, C, 308, self.under, 0);
        }
        word(line, y, C, 268, self.under, 0);
        word(line, y, C, 304, self.number.str(), 0);
        match self.does {
            [one, ""] => word(line, y, C, 304, one, 0),
            [one, two] => {
                word(line, y, C - 62, 304, one, 0);
                word(line, y, C + 62, 304, two, 0);
            }
        }
    }

    fn keys(&self, line: &mut [u16], y: i32) {
        if let Some(ms) = self.plays {
            // three bars on both sides of the note, each at its own speed
            for (i, every) in [380, 520, 290].into_iter().enumerate() {
                let at = (ms % every * 2) as i32 - every as i32;
                let high = 5 + at.abs() * 24 / every as i32;
                if (108 - high..108).contains(&y) {
                    for x in [C + 26 + i as i32 * 11, C - 33 - i as i32 * 11] {
                        line[x as usize..x as usize + 7].fill(0);
                    }
                }
            }
        }
        let ink = self.core.ink;
        for (key, x, cy, r) in KEYS {
            disc(line, y, (x, cy, r), 0);
            let bar = |line: &mut [u16], from: i32, high: i32| {
                if (y - cy).abs() < high {
                    line[from as usize..from as usize + 6].fill(ink);
                }
            };
            match key {
                Key::Play if self.plays.is_none() => triangle(line, y, (x - 12, cy), 21, true, ink),
                Key::Play => {
                    bar(line, x - 11, 14);
                    bar(line, x + 5, 14);
                }
                Key::Next => {
                    triangle(line, y, (x - 14, cy), 15, true, ink);
                    bar(line, x + 9, 14);
                }
                Key::Before => {
                    triangle(line, y, (x + 14, cy), 15, false, ink);
                    bar(line, x - 15, 14);
                }
            }
        }
        if self.alone {
            return word(line, y, C, 164, "NO PHONE", 0);
        }
        // a name in letters we do not have, or none at all
        let title = self.song.title.str();
        if title.is_empty() {
            word(line, y, C, 150, if self.plays.is_some() { "PLAYING" } else { "MUSIC" }, 0);
        } else {
            ticker(line, y, 146, phone::TITLE, title, self.named);
        }
        ticker(line, y, 182, phone::ARTIST, self.song.artist.str(), self.named);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stopwatch_adds_up() {
        let mut t = Tools::new();
        t.go(1000);
        assert_eq!(t.run(4500), 3500);
        t.go(5000);
        assert_eq!((t.run(90_000), t.since), (4000, None));
        t.go(100_000);
        assert_eq!(t.run(101_000), 5000);
    }

    #[test]
    fn times_and_choices() {
        assert_eq!((time(0).str(), time(754).str(), time(3600 + 61).str()), ("00:00", "12:34", "1:01:01"));
        let mut t = Tools::new();
        assert_eq!(t.minutes(), 5);
        assert!(t.turn(1) && t.minutes() == 6 && t.turn(-3) && t.minutes() == 5);
        for _ in 0..30 {
            t.turn(1);
        }
        assert!(t.minutes() == 120 && !t.turn(1));
    }

    #[test]
    fn taps_find_their_keys() {
        let mut t = Tools::new();
        assert_eq!(t.tap(MUSIC, 124, 260), Tap::Key(Key::Before));
        assert_eq!((t.tap(MUSIC, 233, 250), t.tap(MUSIC, 342, 280)), (Tap::Key(Key::Play), Tap::Key(Key::Next)));
        assert_eq!((t.tap(MUSIC, 233, 390), t.tap(MUSIC, 60, 80)), (Tap::Back, Tap::Nothing));
        assert_eq!(t.tap(STOPWATCH, 100, 300), Tap::Go);
        t.had = 500;
        assert_eq!((t.tap(STOPWATCH, 100, 300), t.tap(STOPWATCH, 300, 300)), (Tap::Zero, Tap::Go));
        assert_eq!(t.tap(LIGHT, 100, 100), Tap::Back);
    }

    #[test]
    fn every_tool_can_be_drawn() {
        for which in [PULSE, STEPS, STOPWATCH, TIMER, LIGHT, MUSIC] {
            for t in 0..12 {
                let look = Look {
                    core: Core::new(which, crate::clips::FLASH),
                    value: Text::word("1:23:45"),
                    under: name(which),
                    number: Text::word(""),
                    does: ["RESET", "START"],
                    alone: true,
                    trace: (which == PULSE).then_some(t * 10 - 5),
                    plays: Some(t as u32 * 71),
                    song: Song::NONE,
                    named: 0,
                };
                let mut black = 0;
                for y in 0..crate::view::SCREEN {
                    let mut line = [0u16; crate::view::SCREEN as usize];
                    look.row(&mut line, y);
                    black += line[150..316].iter().filter(|&&p| p == 0).count();
                }
                assert!(black > 3000, "{which}: {black}");
            }
        }
    }

    #[test]
    fn the_hearts_line_has_no_gap() {
        assert!((0..BEAT * 2).all(|u| (heart(u) - heart(u + 1)).abs() <= 7));
        assert_eq!((heart(44), heart(0), heart(44 + BEAT)), (24, 0, 24));
    }
}
