//! The hidden settings as a dial: every setting is an icon on a ring that the crown turns, and the one at the top can be
//! opened. Then the ring is a gauge of its choices. The tools stand on such a dial too.
use crate::clips::FLASH;
use crate::chill;
use crate::icons::WIDE;
use crate::letters::{BIG, SMALL};
use crate::logic::{STILL_MS, Text, brighter, louder};
use crate::settings::{self, COUNT};
use crate::disk::{self as core, Core};
use crate::tools;
use crate::view::{RED, SCREEN, mix, stamp, wide_of, word};
use cmf_wp2_ui::C;
use cmf_wp2_ui::motion::{cos, isqrt, sin};

/// Behind the settings: what is not kept with them, and the way out.
pub const BRIGHT: u8 = COUNT as u8;
pub const EXIT: u8 = BRIGHT + 1;
/// At most.
const PLACES: i32 = COUNT as i32 + 3;
/// The order around the ring, clockwise from the top.
static ORDER: [u8; PLACES as usize] = [
    BRIGHT,
    settings::SCREEN as u8,
    settings::MESSAGES as u8,
    settings::COOLDOWN as u8,
    settings::STAYS as u8,
    settings::WATER as u8,
    settings::MEDS as u8,
    settings::HIT as u8,
    settings::RUB as u8,
    settings::NIGHT as u8,
    settings::BUZZ as u8,
    settings::SLIDE as u8,
    settings::SWIPE as u8,
    tools::LEAVE,
    EXIT,
];
/// The volume and the tools, the settings as the last of them.
static TOOLS: [u8; 11] = [tools::VOLUME, tools::CALLS, tools::MAPS, tools::PULSE, tools::STEPS, tools::STOPWATCH, tools::TIMER, tools::LIGHT, tools::MUSIC, tools::SETTINGS, EXIT];

static CALLS: [u8; 4] = [tools::CONTACTS, tools::RECENT, tools::DIALER, EXIT];

/// A whole turn.
pub const TURN: i32 = 65536;
/// Turning by one icon, and fanning out at the start.
const TURN_MS: u32 = 180;
const FAN_MS: u32 = 420;
/// The arcs around an open one turn along with its value.
const STEP_ARCS: i32 = TURN / 180;
/// Where the icons are, and how large the one at the top is and the others.
const ORBIT: i32 = 170;
const LARGE: i32 = 38;
const LITTLE: i32 = 25;

pub const DARK: u16 = 0x0962;
pub const LOW: u16 = 0x0B65;
pub const SOFT: u16 = 0xD6BA;
pub const GREY: u16 = 0x7BEF;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Did {
    Nothing,
    Moved,
    Changed(usize),
    Bright(u8),
    Loud(u8),
    /// What was open is closed: time to keep it.
    Closed,
    /// A tool was chosen.
    Tool(u8),
    Leave,
}

pub struct Dial {
    /// The tools, the calls or the settings, and where the last two lead back to.
    order: &'static [u8],
    pub back: Option<u8>,
    /// Not the settings.
    tools: bool,
    /// The place at the top.
    at: i32,
    open: bool,
    /// The ring is still so far from there, at the start of this movement.
    from: i32,
    since: u32,
    lasts: u32,
    fan: bool,
    /// Is what it moved to on screen?
    shown: bool,
    /// When it was opened, when its value last changed and the colour until then.
    opened: u32,
    changed: (u32, u16),
    /// When the crown last moved.
    turned: Option<u32>,
    /// Last touched.
    pub used: u32,
    /// The brightness, on the tools' dial the volume.
    level: u8,
}

/// 0 to 256, fast first.
fn eased(ms: u32, all: u32) -> i32 {
    let left = 256 - (ms.min(all) * 256 / all) as i32;
    256 - left * left / 256 * left / 256
}

impl Dial {
    pub fn new(level: u8, now: u32) -> Dial {
        Dial { order: &ORDER, back: Some(tools::SETTINGS), tools: false, at: 0, open: false, from: 0, since: now, lasts: FAN_MS, fan: true, shown: false, opened: 0, changed: (0, 0), turned: None, used: now, level }
    }

    /// The tools' dial with this one at the top.
    pub fn tools(which: u8, volume: u8, now: u32) -> Dial {
        let at = TOOLS.iter().position(|&t| t == which).unwrap_or(0) as i32;
        Dial { order: &TOOLS, back: None, tools: true, at, ..Dial::new(volume, now) }
    }

    pub fn calls(now: u32) -> Dial {
        Dial { order: &CALLS, back: Some(tools::CALLS), tools: true, ..Dial::new(0, now) }
    }

    fn order(&self) -> &'static [u8] {
        self.order
    }

    fn places(&self) -> i32 {
        self.order().len() as i32
    }

    fn step(&self) -> i32 {
        TURN / self.places()
    }

    fn move_for(&mut self, now: u32, lasts: u32) {
        (self.since, self.lasts, self.shown) = (now, lasts, false);
    }

    /// How far the ring still is from its place.
    fn off(&self, now: u32) -> i32 {
        self.from * (256 - eased(now.wrapping_sub(self.since), self.lasts)) / 256
    }

    /// Is there anything new to draw? Counts as drawn.
    pub fn due(&mut self, now: u32) -> bool {
        let due = !self.shown;
        self.shown = now.wrapping_sub(self.since) >= self.lasts;
        due
    }

    pub fn moving(&self) -> bool {
        !self.shown
    }

    pub fn item(&self) -> u8 {
        self.order()[self.at as usize]
    }

    fn go(&mut self, by: i32, now: u32) {
        self.from = self.off(now) + by * self.step();
        self.at = (self.at + by).rem_euclid(self.places());
        self.fan = false;
        self.move_for(now, TURN_MS);
    }

    /// One turn is one place or one choice, however long, as with the aliens; only the brightness and the volume follow every click.
    pub fn crown(&mut self, delta: i16, now: u32) -> Did {
        self.used = now;
        let same_turn = self.in_turn(now);
        self.turned = Some(now);
        if delta == 0 || same_turn && !(self.open && self.fine()) {
            return Did::Nothing;
        }
        if !self.open {
            self.go(-delta.signum() as i32, now); // the same way as the aliens
            return Did::Moved;
        }
        let did = if self.fine() {
            let was = self.level;
            self.level = if self.tools { louder(was, delta) } else { brighter(was, delta) };
            if was == self.level { Did::Nothing } else if self.tools { Did::Loud(self.level) } else { Did::Bright(self.level) }
        } else if { self.changed.1 = self.ink(); settings::step(self.item() as usize, delta) } {
            self.changed.0 = now;
            self.move_for(now, core::WAVE_MS);
            Did::Changed(self.item() as usize)
        } else {
            Did::Nothing
        };
        if did != Did::Nothing {
            self.shown = false;
        }
        did
    }

    /// Red is off.
    fn ink(&self) -> u16 {
        let i = self.item() as usize;
        if i < COUNT && !settings::on(i) && settings::value(i).str() == "OFF" { RED } else { FLASH }
    }

    /// Is it one that follows every click?
    fn fine(&self) -> bool {
        matches!(self.item(), BRIGHT | tools::VOLUME)
    }

    fn in_turn(&self, now: u32) -> bool {
        self.turned.is_some_and(|t| now.wrapping_sub(t) < STILL_MS)
    }

    /// The picture begun at `from` is on screen. Clicks of the same turn waited meanwhile: its rest counts from `now`.
    pub fn drawn(&mut self, from: u32, now: u32) {
        if self.in_turn(from) {
            self.turned = Some(now);
        }
    }

    /// The crown's press, or a tap at `(x, y)`.
    pub fn press(&mut self, tap: Option<(i32, i32)>, now: u32) -> Did {
        (self.used, self.turned) = (now, None);
        if self.open {
            (self.open, self.from, self.fan) = (false, 0, true);
            self.move_for(now, FAN_MS);
            return Did::Closed;
        }
        if let Some((x, y)) = tap.map(|(x, y)| (x - C, y - C)).filter(|(x, y)| x * x + y * y > 120 * 120) {
            self.at = (self.at + (angle(x, y) + self.step() / 2) / self.step()).rem_euclid(self.places());
        }
        if self.item() == EXIT {
            return Did::Leave;
        }
        if self.tools && !self.fine() || self.item() == tools::LEAVE {
            return Did::Tool(self.item());
        }
        (self.open, self.opened, self.changed.0) = (true, now, now.wrapping_sub(core::WAVE_MS));
        self.move_for(now, core::OPEN_MS);
        Did::Moved
    }

    /// What the rows show at `now`: worked out once for a picture.
    pub fn look(&self, now: u32, last: Text) -> Look {
        let (opened, changed) = (now.wrapping_sub(self.opened), now.wrapping_sub(self.changed.0));
        let gone = eased(now.wrapping_sub(self.since), self.lasts);
        let off = self.off(now);
        let mut spots = [(0, 0, 0, 0, 0); PLACES as usize];
        let (places, step) = (self.places(), self.step());
        for (k, spot) in spots.iter_mut().enumerate().take(places as usize) {
            // from the top both ways, so that they fan out to the bottom
            let mut a = (k as i32 - self.at).rem_euclid(places) * step;
            if a > TURN / 2 {
                a -= TURN;
            }
            let a = if self.fan { a * gone / 256 } else { a + off };
            let near = (256 - (a + TURN / 2).rem_euclid(TURN).abs_diff(TURN / 2) as i32 * 256 / step).max(0);
            let (x, y) = (C + (ORBIT * sin(a as u16) >> 14), C - (ORBIT * cos(a as u16) >> 14));
            *spot = (x, y, LITTLE + (LARGE - LITTLE) * near / 256, near / 8, self.order()[k]);
        }
        let item = self.item();
        let (value, name) = match item {
            tools::VOLUME => (Text::percent(self.level), "VOLUME"),
            i if self.tools || i >= EXIT => (Text::word(""), tools::name(i)),
            BRIGHT => (Text::percent(self.level), "BRIGHTNESS"),
            i => (settings::value(i as usize), settings::name(i as usize)),
        };
        let (n, lit) = if item == tools::VOLUME { (20, self.level as i32 / 5) } else if item == BRIGHT { (17, (self.level as i32 - 15) / 5) } else if item >= EXIT || self.tools { (1, 1) } else { settings::place(item as usize) };
        let off_now = value.str() == "OFF";
        let lit = (lit * 60 / n).min(60);
        let core = Core { was: self.changed.1, lit, spin: lit * STEP_ARCS, open: opened, tap: changed, ..Core::new(item, self.ink()) };
        Look { tools: self.tools, step, core: self.open.then_some(core), off, spots, item, value, name, dull: off_now, last }
    }
}

pub struct Look {
    tools: bool,
    step: i32,
    /// Of what is open.
    core: Option<Core>,
    off: i32,
    /// Where each icon is, how large its disc, how lit of 32 parts, and which.
    spots: [(i32, i32, i32, i32, u8); PLACES as usize],
    item: u8,
    value: Text,
    name: &'static str,
    dull: bool,
    last: Text,
}

/// Clockwise from the top.
pub fn angle(dx: i32, dy: i32) -> i32 {
    let (ax, ay) = (dx.abs(), dy.abs());
    let z = ax.min(ay) * 32768 / ax.max(ay).max(1);
    let a = z * (8192 + (32768 - z) * 2847 / 32768) / 32768; // atan, a quarter of a degree at most beside it
    let a = if ax > ay { TURN / 4 - a } else { a }; // from the vertical
    match (dx >= 0, dy <= 0) {
        (true, true) => a,
        (true, false) => TURN / 2 - a,
        (false, false) => TURN / 2 + a,
        (false, true) => (TURN - a) % TURN,
    }
}

/// How much of a pixel lies inside radius `r`, of 8 parts; `d2`: its distance from the middle, squared.
#[inline(always)]
fn inside(d2: i32, r: i32) -> i32 {
    let in_by = r * r - d2;
    if in_by >= r {
        return 8; // most are, and need no division
    }
    if in_by <= -r {
        return 0;
    }
    ((r * r - d2) * 4 / r + 4).clamp(0, 8)
}

/// The pixels of a row between two circles around the middle: each with where it is from there.
pub fn ring(line: &mut [u16], y: i32, (from, to): (i32, i32), ink: &dyn Fn(i32, i32) -> (u16, i32)) {
    let dy = y - C;
    let (wide, hole) = (isqrt((to + 1) * (to + 1) - dy * dy), isqrt((from - 1) * (from - 1) - dy * dy));
    if dy.abs() > to {
        return;
    }
    for x in (C - wide).max(0)..(C + wide + 1).min(SCREEN) {
        let dx = x - C;
        if dx.abs() < hole {
            continue;
        }
        let d2 = dx * dx + dy * dy;
        let share = inside(d2, to) - inside(d2, from);
        if share > 0 {
            let (c, part) = ink(dx, dy);
            let p = &mut line[x as usize];
            *p = mix(*p, c, (share * part / 2) as u32);
        }
    }
}

pub fn disc(line: &mut [u16], y: i32, (cx, cy, r): (i32, i32, i32), ink: u16) {
    let dy = y - cy;
    if dy.abs() > r {
        return;
    }
    let half = isqrt((r + 1) * (r + 1) - dy * dy);
    // these are wholly inside: only the edge is worked out
    let full = if r - 1 > dy.abs() { isqrt((r - 1) * (r - 1) - dy * dy) } else { 0 };
    let mut edge = |from: i32, to: i32| {
        for x in from.max(0)..to.min(SCREEN) {
            let u = inside((x - cx) * (x - cx) + dy * dy, r);
            let p = &mut line[x as usize];
            *p = if u == 8 { ink } else { mix(*p, ink, u as u32 * 4) };
        }
    };
    edge(cx - half, cx - full);
    edge(cx + full, cx + half + 1);
    line[(cx - full).clamp(0, SCREEN) as usize..(cx + full).clamp(0, SCREEN) as usize].fill(ink);
}

/// Which of the icons: a screen that stays on has the lamp's, the bell came last.
fn picture(which: u8) -> usize {
    match which as usize {
        settings::SCREEN => tools::LIGHT as usize - 2,
        settings::MESSAGES => 18, // the bell
        settings::RUB => settings::SLIDE, // both go around; its own place has the settings' gear
        i if i == tools::SETTINGS as usize => settings::RUB,
        i if i == tools::RECENT as usize => 1, // a clock
        i if i == tools::DIALER as usize => tools::CALLS as usize - 2,
        i if i > settings::MESSAGES => i - 2,
        i => i,
    }
}

/// Row `y` of an icon, its first pixel in the lowest bit.
fn bits_of(which: u8, y: i32) -> u64 {
    if !(0..WIDE as i32).contains(&y) {
        return 0;
    }
    if which == tools::MAPS {
        return crate::pin::row(y as usize);
    }
    let at = (picture(which) * WIDE + y as usize) * WIDE / 8;
    chill::icons().and_then(|b| b.get(at..)?.first_chunk()).map_or(0, |b| u64::from_le_bytes(*b))
}

pub fn icon(line: &mut [u16], y: i32, (cx, cy): (i32, i32), which: u8, ink: u16) {
    let row = y - cy + 16;
    if !(0..32).contains(&row) {
        return;
    }
    let (one, two) = (bits_of(which, row * 2), bits_of(which, row * 2 + 1));
    for i in 0..32 {
        let u = (one >> (i * 2) & 3).count_ones() + (two >> (i * 2) & 3).count_ones();
        if let (1.., Some(p)) = (u, line.get_mut((cx - 16) as usize + i)) {
            *p = mix(*p, ink, u * 8);
        }
    }
}

/// The icon twice as large, its edges softened by the dots around each.
pub fn large_icon(line: &mut [u16], y: i32, top: i32, which: u8, ink: u16) {
    let row = y - top;
    if !(0..WIDE as i32).contains(&row) {
        return;
    }
    let mut sums = [0u32; WIDE + 2];
    for (r, weight) in [(row - 1, 1), (row, 2), (row + 1, 1)] {
        let bits = bits_of(which, r);
        for i in 0..WIDE {
            sums[i + 1] += (bits >> i & 1) as u32 * weight;
        }
    }
    for (p, s) in line[C as usize - WIDE / 2..].iter_mut().zip(sums.windows(3)) {
        let n = s[0] + 2 * s[1] + s[2];
        if n > 2 {
            *p = mix(*p, ink, ((n - 2) * 8 / 3).min(32));
        }
    }
}

/// A value large, what follows its number small beside it.
pub fn value_row(line: &mut [u16], y: i32, top: i32, text: &str, ink: u16) {
    let cut = text.bytes().position(|b| b == b' ' || b == b'%').filter(|&i| i > 0).unwrap_or(text.len());
    let (number, unit) = text.split_at_checked(cut).unwrap_or((text, ""));
    let unit = unit.strip_prefix(' ').unwrap_or(unit);
    let (a, b) = (wide_of(number, &BIG), wide_of(unit, &SMALL));
    let all = if b > 0 { a + 6 + b } else { a };
    stamp(line, y, C - all / 2 + a / 2, top, number, &BIG, ink);
    stamp(line, y, C + all / 2 - b / 2, top + BIG.height - SMALL.height, unit, &SMALL, ink);
}

impl Look {
    pub fn row(&self, line: &mut [u16], y: i32) {
        if let Some(core) = &self.core {
            if core.row(line, y) {
                core::figures(line, y, 206, self.value.str());
                word(line, y, C, 268, self.name, 0);
                if self.item == settings::RUB as u8 {
                    word(line, y, C, 304, self.last.str(), 0); // the strongest rub so far, to choose by
                }
            }
            return;
        }
        line.fill(0);
        ring(line, y, (228, 231), &|_, _| (LOW, 8));
        // the marks turn along; every fifth stands behind an icon
        // and the bright piece at the top stays
        ring(line, y, (212, 224), &|dx, dy| {
            let a = angle(dx, dy);
            let top = self.step / 2 - a.min(TURN - a);
            if top > 0 {
                return (FLASH, (top / 6).min(8));
            }
            let part = (a - self.off).rem_euclid(TURN / 60);
            (LOW, ((90 - part.min(TURN / 60 - part)) / 6).clamp(0, 8))
        });
        // the one at the top over its neighbours
        for on_top in [false, true] {
            for &(x, y0, r, near, which) in &self.spots {
                if r > 0 && (near > 16) == on_top && (y - y0).abs() <= r {
                    disc(line, y, (x, y0, r), mix(DARK, FLASH, near as u32));
                    icon(line, y, (x, y0), which, mix(FLASH, 0, near as u32));
                }
            }
        }
        if self.item == EXIT {
            stamp(line, y, C, 222, self.name, &SMALL, SOFT);
        } else {
            if self.tools {
                large_icon(line, y, 178, self.item, FLASH);
            } else {
                value_row(line, y, 186, self.value.str(), if self.dull { GREY } else { FLASH });
            }
            stamp(line, y, C, 258, self.name, &SMALL, SOFT);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn angles_go_clockwise_from_the_top() {
        for (dx, dy, a) in [(0, -200, 0), (200, 0, 16384), (0, 200, 32768), (-200, 0, 49152), (150, -150, 8192), (-150, -150, 57344)] {
            assert!((angle(dx, dy) - a).abs() < 60, "{dx} {dy}: {}", angle(dx, dy));
        }
        for i in 0..720 {
            let a = i * TURN / 720;
            let (x, y) = (220 * sin(a as u16) >> 14, -(220 * cos(a as u16) >> 14));
            let off = (angle(x, y) - a + TURN / 2).rem_euclid(TURN) - TURN / 2;
            assert!(off.abs() < 420, "{i}: {off}");
        }
    }

    #[test]
    fn it_goes_round_opens_and_leaves() {
        let mut d = Dial::new(100, 0);
        assert!(d.due(10) && d.moving() && d.due(FAN_MS) && !d.due(FAN_MS + 10));
        for i in 0..PLACES {
            assert_eq!(d.at, i);
            assert_eq!(d.crown(-3, 1000 + i as u32 * STILL_MS), Did::Moved); // one at a time, however hard
        }
        assert_eq!((d.at, d.item()), (0, BRIGHT));
        d.press(None, 8000);
        assert_eq!((d.crown(-2, 8100), d.crown(5, 8200), d.crown(1, 8300)), (Did::Bright(90), Did::Bright(100), Did::Nothing));
        assert!(d.press(None, 8400) == Did::Closed && !d.open);
        d.crown(1, 9000);
        assert_eq!((d.item(), d.press(None, 9100)), (EXIT, Did::Leave));
        d.crown(1, 9200);
        assert_eq!(d.press(None, 9300), Did::Tool(tools::LEAVE));
        d.at = 0;
        assert_eq!(d.press(Some((C + ORBIT, C)), 9400), Did::Moved);
        assert_eq!((d.at, d.open), (4, true));
        d.press(None, 9500);
        assert_eq!(d.press(Some((C, C + 20)), 9600), Did::Moved);
        assert_eq!((d.at, d.open), (4, true));
    }

    #[test]
    fn the_tools_open_and_the_settings_are_last() {
        let mut d = Dial::calls(0);
        for which in [tools::CONTACTS, tools::RECENT, tools::DIALER] {
            assert_eq!(d.press(None, 1), Did::Tool(which));
            d.crown(-1, 2);
        }
        assert_eq!((d.press(None, 3), d.back), (Did::Leave, Some(tools::CALLS)));
        assert_eq!(d.press(Some((C + ORBIT, C)), 4), Did::Tool(tools::CONTACTS));
        let mut d = Dial::tools(tools::PULSE, 50, 0);
        assert_eq!(d.press(None, 1), Did::Tool(tools::PULSE));
        d.crown(1, 3);
        assert_eq!(d.press(None, 3), Did::Tool(tools::MAPS));
        d.crown(1, 4);
        assert_eq!(d.press(None, 4), Did::Tool(tools::CALLS));
        d.crown(1, 5);
        // the volume is set right there, click by click
        assert_eq!((d.item(), d.press(None, 6)), (tools::VOLUME, Did::Moved));
        assert_eq!((d.crown(1, 7), d.crown(2, 8), d.crown(-20, 9), d.crown(-1, 9)), (Did::Loud(55), Did::Loud(65), Did::Loud(0), Did::Nothing));
        assert_eq!(d.press(None, 10), Did::Closed);
        d.crown(1, 10);
        assert_eq!(d.press(None, 11), Did::Leave);
        d.crown(1, 20);
        assert_eq!(d.press(None, 21), Did::Tool(tools::SETTINGS));
        assert_eq!(d.press(Some((C + ORBIT, C)), 30), Did::Tool(tools::CALLS)); // a quarter on
    }

    #[test]
    fn a_long_turn_is_one_step() {
        let mut d = Dial::tools(tools::PULSE, 50, 0);
        assert_eq!(d.crown(-1, 1000), Did::Moved);
        for i in 1..60 {
            assert_eq!(d.crown(-3, 1000 + i * 50), Did::Nothing);
        }
        assert_eq!(d.item(), tools::STEPS);
        d.drawn(3990, 4300); // a slow picture does not end the turn
        assert_eq!(d.crown(-1, 4650), Did::Nothing);
        assert_eq!((d.crown(-1, 4650 + STILL_MS), d.item()), (Did::Moved, tools::STOPWATCH));
    }

    #[test]
    fn the_nearest_way_round() {
        let mut d = Dial::new(100, 0);
        d.crown(-1, 1000);
        assert_eq!((d.off(1000), d.off(1000 + TURN_MS)), (d.step(), 0));
        // a second turn in the middle goes on from there
        let half = d.off(1050);
        d.turned = None;
        d.crown(-1, 1050);
        assert_eq!(d.off(1050), half + d.step());
    }

    #[test]
    fn all_its_places_can_be_drawn() {
        let mut d = Dial::new(60, 0);
        for i in 0..PLACES {
            for now in [2000, 2060, 2400] {
                for open in [false, true] {
                    d.open = open && d.item() != EXIT;
                    let look = d.look(now, Text::word(""));
                    let mut lit = 0;
                    for y in 0..SCREEN {
                        let mut line = [0u16; SCREEN as usize];
                        look.row(&mut line, y);
                        lit += line.iter().filter(|&&p| p != 0).count();
                    }
                    assert!(lit > 9000, "{i} {now} {open}: {lit}");
                }
            }
            d.open = false;
            d.crown(-1, 2000);
        }
        for t in 0..TOOLS.len() + CALLS.len() {
            let d = if t < TOOLS.len() { Dial::tools(TOOLS[t], 50, 0) } else { Dial { at: (t - TOOLS.len()) as i32, ..Dial::calls(0) } };
            let look = d.look(2000, Text::word(""));
            for y in 0..SCREEN {
                look.row(&mut [0u16; SCREEN as usize], y);
            }
        }
    }
}
