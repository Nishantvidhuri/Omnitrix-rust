// What the app is doing, with no Api: `cargo test` runs it on the computer.

use crate::settings;

/// Selecting: the screen fades to the colour, rests, then fades into the picture.
pub const TINT_MS: u32 = 300;
pub const FADE_FROM_MS: u32 = 1650;
pub const SHIFT_MS: u32 = 2200;
/// Without a tap the picker goes back to the face after this long.
pub const PICK_MS: u32 = 30_000;
/// The screen stays on with an alien for so long at most, to spare the battery.
/// Letters we wrote ourselves as text; anything else gives none. The usual check brings a lot of code along.
pub fn ascii(b: &[u8]) -> &str {
    // SAFETY: ASCII is UTF-8
    if b.is_ascii() { unsafe { core::str::from_utf8_unchecked(b) } } else { "" }
}

pub const AWAKE_MS: u32 = 60_000;
/// One turn of the crown is one alien, however hard: the next counts after the crown was still for this long.
pub const STILL_MS: u32 = 400;
/// An alien stays this long, then powers down to the default face over `DROP_MS`.
pub fn rest_ms() -> u32 {
    settings::ms(settings::STAYS)
}
/// The red blinks for exactly as long as the cooldown sound, then clears into the default face in red.
pub use crate::clips::COOLDOWN_MS as BLINK_MS;
/// The full red stays this long after the last blink.
pub const FULL_MS: u32 = 1000;
pub const CLEAR_MS: u32 = 350;
pub const DROP_MS: u32 = BLINK_MS + FULL_MS + CLEAR_MS;
/// The default face stays red after an alien, clearing from `cool_ms` on. For show: a tap or the crown ends it.
fn charge_ms() -> u32 {
    cool_ms() + WAVE_MS
}
/// The green spreads over the red, a little longer than the sound for it.
pub const WAVE_MS: u32 = 1500;
pub fn cool_ms() -> u32 {
    settings::ms(settings::COOLDOWN)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    /// The watch face: time and the current form.
    Face,
    /// Silhouettes, one per crown step.
    Pick,
    /// The transform animation into `pick`.
    Shift,
    /// Back to the default symbol (form 0).
    Drop,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Did {
    Nothing,
    Stepped,
    Shifting,
    Dropping,
    /// Out of the picker or the red ending, to the default face.
    Left,
}

pub struct Model {
    pub mode: Mode,
    pub form: usize,
    pub pick: usize,
    pub since: u32,
    pub charging: bool,
    /// The colour when an alien is selected.
    pub select: bool,
    /// The red ending: blinking with the cooldown sound, then the default face in red.
    pub animate: bool,
    /// When the crown last moved.
    turned: Option<u32>,
    count: usize,
}

impl Model {
    pub fn new(form: usize, count: usize) -> Model {
        let form = if form < count { form } else { 0 };
        Model { mode: Mode::Face, form, pick: form, since: 0, charging: false, select: true, animate: true, turned: None, count }
    }

    /// The crown moved `delta` detents: one step per turn, only the direction counts.
    pub fn crown(&mut self, delta: i16, now: u32) -> Did {
        if delta == 0 {
            return Did::Nothing;
        }
        let same_turn = self.turned.is_some_and(|t| now.wrapping_sub(t) < STILL_MS);
        self.turned = Some(now);
        // only a tap or a press opens the picker; a turn moves through it
        if same_turn || self.mode != Mode::Pick {
            return Did::Nothing;
        }
        // only the aliens, 1..count: the default face comes back by a tap or by itself
        let n = self.count as i32 - 1;
        let at = self.pick as i32 - 1 + i32::from(delta.signum());
        self.pick = at.rem_euclid(n) as usize + 1;
        self.since = now;
        Did::Stepped
    }

    /// A twist of the ring or a finger sliding around it: each one counts, however soon after the last.
    pub fn dial(&mut self, step: i16, now: u32) -> Did {
        self.turned = None;
        self.crown(step, now)
    }

    /// What the last turn led to is drawn. Clicks of that turn waited meanwhile, so the crown's rest counts from here.
    pub fn drawn(&mut self, now: u32) {
        self.turned = self.turned.map(|_| now);
    }

    /// A tap on the screen: opens the picker, selects in it, ends an alien, and skips the red.
    pub fn tap(&mut self, now: u32) -> Did {
        if self.mode == Mode::Drop || (self.mode == Mode::Face && self.charging) {
            // the green spreads at once; a tap while it does skips that too
            let spreads = self.mode == Mode::Drop || now.wrapping_sub(self.since) < cool_ms();
            self.settle();
            self.charging = spreads;
            self.since = if spreads { now.wrapping_sub(cool_ms()) } else { now };
            return Did::Left;
        }
        self.mode = match self.mode {
            Mode::Shift | Mode::Drop => return Did::Nothing,
            Mode::Face if self.form != 0 => Mode::Drop,
            Mode::Face => {
                self.pick = 1;
                Mode::Pick
            }
            Mode::Pick => Mode::Shift,
        };
        self.charging = false;
        self.since = now;
        if self.mode == Mode::Pick {
            return Did::Stepped;
        }
        let did = if self.mode == Mode::Drop { Did::Dropping } else { Did::Shifting };
        if !(if did == Did::Shifting { self.select } else { self.animate }) {
            self.settle();
        }
        did
    }

    /// The crown was pressed: opens the picker on the default face, goes back to that face from everywhere else.
    pub fn press(&mut self, now: u32) -> Did {
        if self.mode != Mode::Pick {
            return self.tap(now);
        }
        self.form = 0;
        self.settle();
        self.since = now;
        Did::Left
    }

    /// How long the picker stays without a turn.
    pub fn pick_ms(&self) -> u32 {
        PICK_MS
    }

    /// Does the screen stay on for the aliens: all the time in the picker, and with the one selected?
    pub fn awake(&self, now: u32) -> bool {
        self.mode == Mode::Pick || self.mode == Mode::Face && self.form != 0 && now.wrapping_sub(self.since) < AWAKE_MS
    }

    /// Ends what has run out. `true` when the mode changed.
    pub fn tick(&mut self, now: u32) -> bool {
        let age = now.wrapping_sub(self.since);
        match self.mode {
            Mode::Shift if age >= SHIFT_MS => {
                self.form = self.pick;
                self.mode = Mode::Face;
                self.since = now;
                true
            }
            Mode::Pick if age >= self.pick_ms() => {
                (self.form, self.pick) = (0, 0);
                self.mode = Mode::Face;
                self.since = now;
                true
            }
            Mode::Face if self.form != 0 && age >= rest_ms() => {
                self.mode = Mode::Drop;
                self.since = now;
                if !self.animate {
                    self.settle();
                }
                true
            }
            Mode::Face if self.charging && age >= charge_ms() => {
                self.charging = false;
                true
            }
            Mode::Drop if age >= DROP_MS => {
                self.settle();
                self.charging = true;
                self.since = now;
                true
            }
            _ => false,
        }
    }

    /// Drops the picker or finishes the animation at once (a pause, the always-on screen).
    pub fn settle(&mut self) {
        if self.mode == Mode::Shift {
            self.form = self.pick;
        } else if matches!(self.mode, Mode::Drop | Mode::Pick) {
            self.form = 0;
        }
        self.pick = self.form;
        self.mode = Mode::Face;
        self.charging = false;
    }
}

/// A finger that moves further than this, or stays longer, is no tap.
const SLOP: i16 = 24;
const HOLD_MS: u32 = 600;

/// Tells a tap from a swipe or a long press: a tap counts when the finger lifts.
#[derive(Default)]
pub struct Touch {
    down: Option<(i16, i16, u32)>,
}

impl Touch {
    pub fn down(&mut self, x: i16, y: i16, now: u32) {
        self.down = Some((x, y, now));
    }

    pub fn moved(&mut self, x: i16, y: i16) {
        if self.down.is_some_and(|(x0, y0, _)| (x - x0).abs() > SLOP || (y - y0).abs() > SLOP) {
            self.down = None;
        }
    }

    /// The finger lifted: was it a tap?
    pub fn up(&mut self, now: u32) -> bool {
        self.down.take().is_some_and(|d| now.wrapping_sub(d.2) < HOLD_MS)
    }

    pub fn cancel(&mut self) {
        self.down = None;
    }

    /// How long until the finger has rested long enough for a hold.
    pub fn until_held(&self, now: u32) -> Option<u32> {
        self.down.map(|d| HOLD_MS.saturating_sub(now.wrapping_sub(d.2)))
    }

    /// Has the finger rested? Once per touch, and lifting it is then no tap.
    pub fn held(&mut self, now: u32) -> bool {
        let held = self.until_held(now) == Some(0);
        if held {
            self.down = None;
        }
        held
    }
}

/// A finger sliding around the edge of the screen turns the ring: so far of a step, in 1/1024 of the radius. A swipe to
/// the left or right anywhere else is a step too.
#[derive(Default)]
pub struct Rim {
    /// Where the finger came down, until it has swiped.
    from: Option<(i32, i32)>,
    at: Option<(i32, i32)>,
    gone: i32,
    /// Has this touch moved the ring? Then the watch's own swipe means nothing.
    pub spun: bool,
}

/// The first step comes after 30 degrees, the next ones 50 apart.
const FIRST: i32 = 530;
const NOTCH: i32 = 890;

impl Rim {
    pub fn down(&mut self, x: i16, y: i16) {
        self.at = Self::edge(x, y, 165).filter(|_| cfg!(test) || settings::on(settings::SLIDE));
        self.from = Some((x as i32, y as i32)).filter(|_| cfg!(test) || settings::on(settings::SWIPE));
        (self.gone, self.spun) = (0, false);
    }

    /// Close to the edge: a finger on the ring, not a tap on the alien.
    pub fn on(x: i16, y: i16) -> bool {
        Self::edge(x, y, 185).is_some()
    }

    /// 1 a step clockwise, -1 the other way.
    pub fn moved(&mut self, x: i16, y: i16) -> i16 {
        let (Some((a, b)), Some((p, q))) = (self.at, Self::edge(x, y, 150)) else {
            self.at = None; // across the middle it is a swipe
            return self.swiped(x as i32, y as i32);
        };
        self.at = Some((p, q));
        self.gone += (a * q - b * p) * 1024 / (p * p + q * q);
        let need = if self.spun { NOTCH } else { FIRST };
        if self.gone.abs() < need {
            return 0;
        }
        let way = self.gone.signum();
        self.gone -= way * need;
        self.spun = true;
        way as i16
    }

    /// The finger lifted at `x`, `y`. A quick one has reported next to nothing on its way, so what is left of it counts
    /// now: one step, if there was none.
    pub fn lifted(&mut self, x: i16, y: i16) -> i16 {
        if self.spun {
            return 0;
        }
        let known = y > 2; // some report the first row for every lift
        let Some((a, b)) = self.at.filter(|_| known) else {
            return self.swiped(x as i32, if known { y as i32 } else { self.from.map_or(0, |f| f.1) });
        };
        let Some((p, q)) = Self::edge(x, y, 150) else { return self.swiped(x as i32, y as i32) };
        let (cross, dot) = (a * q - b * p, a * p + b * q);
        if cross.abs() * 1024 < dot * FIRST - self.gone * cross.signum() * dot {
            return 0;
        }
        self.spun = true;
        cross.signum() as i16
    }

    /// To the left is the next alien, as if its picture was pulled in. Once for each touch.
    fn swiped(&mut self, x: i32, y: i32) -> i16 {
        let Some((x0, y0)) = self.from else { return 0 };
        let (dx, dy) = (x - x0, y - y0);
        if self.spun || dx.abs() < 32 || dx.abs() < dy.abs() * 3 / 2 {
            return 0;
        }
        self.spun = true;
        -dx.signum() as i16
    }

    fn edge(x: i16, y: i16, from: i32) -> Option<(i32, i32)> {
        let (x, y) = (x as i32 - 233, y as i32 - 233);
        (x * x + y * y >= from * from).then_some((x, y))
    }
}

/// The brightness one crown step on, percent; never too dark to find the way back.
pub fn brighter(bright: u8, delta: i16) -> u8 {
    (bright as i32 + delta as i32 * 5).clamp(20, 100) as u8
}

/// The volume one crown step on, percent.
pub fn louder(volume: u8, delta: i16) -> u8 {
    (volume as i32 + delta as i32 * 5).clamp(0, 100) as u8
}

/// What is kept: the form, the volume set on the watch, the one the app was built with and the brightness.
pub fn encode(form: usize, volume: u8, built: u8, bright: u8) -> [u8; 7] {
    [b'X', b'S', b'3', form as u8, volume, built, bright]
}

/// Kept with the form: the self-destruct prank waits for the next alien.
const PRIMED: u8 = 0x80;

pub fn with_primed(mut kept: [u8; 7], primed: bool) -> [u8; 7] {
    kept[3] = kept[3] & !PRIMED | if primed { PRIMED } else { 0 };
    kept
}

pub fn is_primed(b: &[u8]) -> bool {
    matches!(b, [b'X', b'S', b'3', f, ..] if f & PRIMED != 0)
}

/// The form, the volume and the brightness. An app built with another volume starts with that one.
pub fn decode(b: &[u8], built: u8) -> (usize, u8, u8) {
    let volume = |v: u8, was: u8| if was == built { v.min(100) } else { built };
    match b {
        [b'X', b'S', b'3', f, v, was, l] => ((*f & !PRIMED) as usize, volume(*v, *was), brighter(*l, 0)),
        [b'X', b'S', b'2', f, v, was] => (*f as usize, volume(*v, *was), 100),
        [b'X', b'S', b'1', f] => (*f as usize, built, 100),
        _ => (0, built, 100),
    }
}

/// "09:05", or "9:05" on a 12-hour watch.
pub fn clock(hour: u8, minute: u8, twelve: bool, buf: &mut [u8; 5]) -> &str {
    let h = if twelve { (hour + 11) % 12 + 1 } else { hour };
    *buf = [b'0' + h / 10, b'0' + h % 10, b':', b'0' + minute / 10, b'0' + minute % 10];
    let from = usize::from(twelve && h < 10);
    ascii(&buf[from..])
}

/// A few letters without an allocator.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct Text {
    buf: [u8; 10],
    len: usize,
}

impl Text {
    pub fn put(&mut self, s: &[u8]) {
        for &b in s {
            if self.len < self.buf.len() {
                self.buf[self.len] = b;
                self.len += 1;
            }
        }
    }

    pub fn number(mut n: u32) -> Text {
        let (mut digits, mut at) = ([0; 10], 10);
        loop {
            at -= 1;
            digits[at] = b'0' + (n % 10) as u8;
            n /= 10;
            if n == 0 {
                break;
            }
        }
        let mut t = Text::default();
        t.put(&digits[at..]);
        t
    }

    /// Steps to walk a day.
    pub fn goal(n: u32) -> Text {
        let mut t = Text::word("GOAL ");
        t.put(Text::number(n).str().as_bytes());
        t
    }

    /// Another number, small behind it.
    pub fn add(&mut self, n: u32) {
        self.put(b" ");
        self.put(Text::number(n).str().as_bytes());
    }

    pub fn percent(n: u8) -> Text {
        let mut t = Text::number(n.min(100) as u32);
        t.put(b"%");
        t
    }

    pub fn word(w: &str) -> Text {
        let mut t = Text::default();
        t.put(w.as_bytes());
        t
    }

    pub fn seconds(n: u32) -> Text {
        let mut t = Text::number(n);
        t.put(b" S");
        t
    }

    pub fn minutes(n: u32) -> Text {
        let mut t = Text::number(n);
        t.put(b" M");
        t
    }

    pub fn pair(a: u32, b: u32) -> Text {
        let mut t = Text::number(a.min(999));
        t.put(b" ");
        t.put(Text::number(b.min(999)).str().as_bytes());
        t
    }

    pub fn date(weekday: u8, day: u8, month: u8) -> Text {
        const DAYS: &[u8; 21] = b"SUNMONTUEWEDTHUFRISAT";
        const MONTHS: &[u8; 36] = b"JANFEBMARAPRMAYJUNJULAUGSEPOCTNOVDEC";
        let (d, m) = ((weekday % 7) as usize * 3, (month.clamp(1, 12) as usize - 1) * 3);
        let mut t = Text::default();
        t.put(&DAYS[d..d + 3]);
        t.put(b" ");
        t.put(&MONTHS[m..m + 3]);
        t.put(b" ");
        t.put(Text::number(day as u32).str().as_bytes());
        t
    }

    pub fn str(&self) -> &str {
        ascii(&self.buf[..self.len])
    }
}

/// What the default face tells besides its picture.
#[derive(Clone, Copy, Default)]
pub struct Info {
    pub date: Text,
    /// Percent, and whether it is charging.
    pub battery: Option<(u8, bool)>,
    pub steps: Option<u32>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_read_well() {
        assert_eq!(Text::date(6, 26, 12).str(), "SAT DEC 26");
        assert_eq!(Text::date(0, 3, 1).str(), "SUN JAN 3");
        Text::date(200, 255, 0);
        assert_eq!((Text::percent(100).str(), Text::percent(7).str(), Text::number(0).str()), ("100%", "7%", "0"));
        assert_eq!(Text::number(u32::MAX).str(), "4294967295");
    }

    #[test]
    fn a_tap_or_press_on_red_turns_it_green_and_another_one_skips_that() {
        for go in [Model::tap, Model::press] {
            for standing in [false, true] {
                let mut m = Model::new(3, 6);
                assert_eq!(m.tap(50), Did::Dropping);
                let at = if standing { 99 + DROP_MS } else { 90 };
                assert_eq!(m.tick(at), standing);
                assert_eq!((go(&mut m, at), m.mode, m.form, m.charging), (Did::Left, Mode::Face, 0, true));
                let mut n = Model::new(3, 6);
                n.tap(50);
                n.tick(at);
                go(&mut n, at);
                assert!(!m.tick(at + WAVE_MS - 1) && m.tick(at + WAVE_MS) && !m.charging);
                assert_eq!((go(&mut m, at + 2000), m.mode), (Did::Stepped, Mode::Pick)); // green again: the picker
                assert_eq!((go(&mut n, at + 300), n.charging, n.mode), (Did::Left, false, Mode::Face));
            }
        }
    }

    #[test]
    fn a_press_opens_the_picker_and_goes_back() {
        let mut m = Model::new(0, 6);
        assert_eq!((m.press(100), m.mode, m.pick), (Did::Stepped, Mode::Pick, 1));
        assert_eq!((m.press(200), m.mode, m.form), (Did::Left, Mode::Face, 0));
        m.press(300);
        m.tap(400);
        assert_eq!((m.press(500), m.mode), (Did::Nothing, Mode::Shift)); // the animation runs to its end
        m.tick(400 + SHIFT_MS);
        assert_eq!((m.form, m.press(5000), m.mode), (1, Did::Dropping, Mode::Drop));
    }

    #[test]
    fn a_turn_never_opens_the_picker() {
        for form in [0, 3] {
            let mut m = Model::new(form, 6);
            assert_eq!((m.crown(1, 1000), m.crown(-1, 3000), m.mode, m.form), (Did::Nothing, Did::Nothing, Mode::Face, form));
        }
        // nor on the red, which it leaves running
        let mut m = Model::new(3, 6);
        m.tap(50);
        m.tick(50 + DROP_MS);
        assert_eq!((m.crown(1, 100 + DROP_MS), m.mode, m.charging), (Did::Nothing, Mode::Face, true));
    }

    #[test]
    fn the_picker_always_opens_at_the_first_alien() {
        for press in [false, true] {
            let mut m = Model::new(0, 6);
            let open = |m: &mut Model, now| if press { m.press(now) } else { m.tap(now) };
            assert_eq!((open(&mut m, 1000), m.pick), (Did::Stepped, 1));
            m.crown(1, 2000);
            m.crown(1, 3000);
            assert_eq!(m.pick, 3);
            assert!(m.tick(3000 + PICK_MS)); // it closes by itself
            assert_eq!((m.mode, m.form), (Mode::Face, 0));
            assert_eq!((open(&mut m, 60_000), m.pick), (Did::Stepped, 1));
            m.settle();
            assert_eq!((m.mode, m.form, m.tap(90_000), m.pick), (Mode::Face, 0, Did::Stepped, 1));
        }
    }

    #[test]
    fn crown_wraps_both_ways() {
        let mut m = Model::new(0, 6);
        assert_eq!(m.tap(5), Did::Stepped);
        m.crown(-1, 500);
        assert_eq!((m.mode, m.pick, m.form), (Mode::Pick, 5, 0));
        m.crown(1, 1000);
        assert_eq!(m.pick, 1); // past the last alien: the first, never the default face
        m.crown(-1, 2000);
        assert_eq!(m.pick, 5);
        let mut one = Model::new(0, 2);
        one.tap(0);
        one.crown(1, 1000);
        assert_eq!(one.pick, 1);
    }

    #[test]
    fn without_animations_every_change_is_at_once() {
        let mut m = Model::new(0, 6);
        (m.animate, m.select) = (false, false);
        m.tap(0);
        assert_eq!((m.tap(10), m.mode, m.form), (Did::Shifting, Mode::Face, 1));
        assert!(!m.tick(rest_ms() + 9));
        assert!(m.tick(rest_ms() + 10));
        assert_eq!((m.mode, m.form, m.charging), (Mode::Face, 0, false));
        m.tap(rest_ms() * 2);
        m.tap(rest_ms() * 2 + 1);
        assert_eq!((m.tap(rest_ms() * 2 + 5), m.mode, m.form), (Did::Dropping, Mode::Face, 0));
    }

    #[test]
    fn a_hard_spin_is_one_step() {
        let mut m = Model::new(0, 6);
        m.tap(100);
        assert_eq!(m.crown(9, 1000), Did::Stepped);
        for i in 1..40 {
            assert_eq!(m.crown(3, 1000 + i * 30), Did::Nothing);
        }
        assert_eq!(m.pick, 2);
        let still = 1000 + 39 * 30 + STILL_MS;
        assert_eq!((m.crown(7, still), m.pick), (Did::Stepped, 3));
        assert_eq!((m.crown(-7, still + STILL_MS), m.pick), (Did::Stepped, 2));
        // a slow turn, and one whose clicks waited while the watch was drawing
        let at = still + 2 * STILL_MS;
        assert_eq!((m.crown(1, at), m.crown(1, at + 350), m.crown(1, at + 700), m.pick), (Did::Stepped, Did::Nothing, Did::Nothing, 3));
        assert_eq!(m.crown(1, at + 1200), Did::Stepped);
        m.drawn(at + 1700);
        assert_eq!((m.crown(1, at + 1701), m.pick), (Did::Nothing, 4));
    }

    #[test]
    fn a_hold_is_no_tap_and_the_volume_stays_in_range() {
        let mut t = Touch::default();
        t.down(200, 200, 100);
        assert!(!t.held(100 + HOLD_MS - 1) && t.held(100 + HOLD_MS) && !t.held(2000) && !t.up(2000));
        t.down(200, 200, 3000);
        t.moved(300, 200);
        assert!(!t.held(9000));
        assert_eq!((louder(50, 1), louder(98, 1), louder(3, -1)), (55, 100, 0));
        assert_eq!((brighter(100, -1), brighter(25, -9), brighter(95, 4)), (95, 20, 100));
    }

    #[test]
    fn tap_transforms_and_the_form_stays() {
        let mut m = Model::new(0, 6);
        m.tap(100);
        assert_eq!(m.tap(200), Did::Shifting);
        assert_eq!(m.crown(1, 300), Did::Nothing);
        assert_eq!(m.tap(300), Did::Nothing);
        assert!(!m.tick(200 + SHIFT_MS - 1));
        assert!(m.tick(200 + SHIFT_MS));
        assert_eq!((m.mode, m.form), (Mode::Face, 1));
    }

    #[test]
    fn the_screen_stays_on_for_the_aliens_only() {
        let mut m = Model::new(0, 6);
        assert!(!m.awake(0));
        m.tap(100);
        assert!(m.awake(100 + PICK_MS - 1) && !m.tick(100 + PICK_MS - 1));
        m.tap(200);
        assert!(m.tick(200 + SHIFT_MS));
        let since = 200 + SHIFT_MS;
        assert!(m.awake(since) && !m.awake(since + AWAKE_MS));
        m.settle();
        m.form = 0;
        assert!(!m.awake(since));
    }

    #[test]
    fn the_armed_prank_is_kept_with_the_settings() {
        for primed in [false, true] {
            let kept = with_primed(encode(3, 40, 65, 80), primed);
            assert_eq!((is_primed(&kept), decode(&kept, 65)), (primed, (3, 40, 80)));
            assert!(!is_primed(&with_primed(kept, false)));
        }
        assert!(!is_primed(&[]) && !is_primed(b"XS2\xff\x20\x20"));
    }

    #[test]
    fn picker_times_out_to_the_default_face_across_the_clock_wrap() {
        let mut m = Model::new(0, 6);
        m.tap(u32::MAX - 10);
        assert!(!m.tick(100));
        assert!(m.tick(PICK_MS));
        assert_eq!((m.mode, m.form, m.pick), (Mode::Face, 0, 0));
    }

    #[test]
    fn a_creature_powers_down_to_the_symbol() {
        let mut m = Model::new(2, 6);
        assert!(!m.tick(rest_ms() - 1));
        assert!(m.tick(rest_ms()));
        assert_eq!((m.mode, m.crown(1, rest_ms())), (Mode::Drop, Did::Nothing));
        assert!(m.tick(rest_ms() + DROP_MS));
        assert_eq!((m.mode, m.form, m.pick), (Mode::Face, 0, 0));
        assert!(m.charging && m.tick(rest_ms() * 5)); // the recharge ends once
        assert!(!m.tick(rest_ms() * 5));
    }

    #[test]
    fn only_a_still_short_touch_is_a_tap() {
        let mut t = Touch::default();
        t.down(200, 200, 10);
        t.moved(210, 195);
        assert!(t.up(90));
        assert!(!t.up(95));
        t.down(200, 200, 100);
        t.moved(300, 200);
        t.moved(200, 200);
        assert!(!t.up(200)); // a swipe, even one that comes back
        t.down(200, 200, 300);
        assert!(!t.up(300 + HOLD_MS));
        t.down(200, 200, 300);
        t.cancel();
        assert!(!t.up(320));
    }

    #[test]
    fn an_alien_runs_out_blinks_and_recharges() {
        let mut m = Model::new(3, 6);
        assert!(!m.tick(rest_ms() - 1) && m.tick(rest_ms()));
        assert!(!m.tick(rest_ms() + BLINK_MS) && m.tick(rest_ms() + DROP_MS));
        assert!(m.charging && m.form == 0);
        assert!(m.tick(rest_ms() + DROP_MS + charge_ms()) && !m.charging);
        assert!(!m.tick(rest_ms() * 3));
    }

    #[test]
    fn a_tap_on_an_alien_brings_the_default_face_back() {
        let mut m = Model::new(3, 6);
        assert_eq!((m.tap(50), m.mode), (Did::Dropping, Mode::Drop));
        assert!(m.tick(50 + DROP_MS));
        assert_eq!((m.mode, m.form, m.pick), (Mode::Face, 0, 0));
        assert!(m.tick(50 + DROP_MS + charge_ms()) && !m.charging); // green again
        assert_eq!((m.tap(9000), m.mode, m.pick), (Did::Stepped, Mode::Pick, 1)); // opens the picker
        assert_eq!((m.tap(9100), m.mode), (Did::Shifting, Mode::Shift));
    }

    #[test]
    fn settling_mid_transform_keeps_the_new_form() {
        let mut m = Model::new(0, 6);
        m.tap(0);
        m.tap(1);
        m.settle();
        assert_eq!((m.mode, m.form, m.pick), (Mode::Face, 1, 1));
    }

    #[test]
    fn saved_form_round_trips_and_junk_is_ignored() {
        assert_eq!(decode(&encode(4, 35, 50, 60), 50), (4, 35, 60));
        assert_eq!(decode(&encode(4, 35, 50, 60), 80), (4, 80, 60)); // the slider was moved since
        assert_eq!(decode(b"XS2\x02\x23\x32", 50), (2, 35, 100)); // from version 68
        assert_eq!(decode(b"XS1\x02", 50), (2, 50, 100));
        assert_eq!(decode(b"nope", 50), (0, 50, 100));
        assert_eq!(Model::new(99, 6).form, 0);
    }

    #[test]
    fn clock_formats() {
        let mut b = [0; 5];
        assert_eq!(clock(9, 5, false, &mut b), "09:05");
        assert_eq!(clock(0, 0, true, &mut b), "12:00");
        assert_eq!(clock(21, 7, true, &mut b), "9:07");
    }

    fn slide(from: i32, to: i32, r: f32) -> i32 {
        let at = |d: i32| { let a = (d as f32).to_radians(); ((233.0 + r * a.cos()) as i16, (233.0 + r * a.sin()) as i16) };
        let (mut rim, mut d, mut sum) = (Rim::default(), from, 0);
        rim.down(at(d).0, at(d).1);
        while d != to {
            d += (to - d).clamp(-7, 7);
            sum += rim.moved(at(d).0, at(d).1) as i32;
        }
        sum
    }

    #[test]
    fn a_finger_around_the_edge_steps_both_ways() {
        for start in [0, 100, 200, 300] {
            assert!((7..=8).contains(&slide(start, start + 360, 215.0)));
            assert!((-8..=-7).contains(&slide(start, start - 360, 180.0)));
        }
        assert_eq!(slide(0, 25, 215.0), 0, "a touch that rolls is no step");
        assert!(Rim::on(20, 233) && Rim::on(233, 440) && !Rim::on(233, 233) && !Rim::on(120, 120));
        assert!(slide(0, 360, 90.0).abs() <= 1, "in the middle it is a swipe at most");
    }

    #[test]
    fn every_step_of_the_dial_counts_and_only_in_the_picker() {
        let mut m = Model::new(0, 11);
        assert_eq!(m.dial(1, 5), Did::Nothing);
        m.tap(10);
        for t in 0..10 {
            assert_eq!(m.dial(1, 20 + t), Did::Stepped);
        }
        assert_eq!(m.pick, 1, "all the way around");
        m.dial(-1, 40);
        assert_eq!(m.pick, 10);
    }

    #[test]
    fn without_moves_the_lift_tells_the_way() {
        let go = |a: (i16, i16), b: (i16, i16)| {
            let mut r = Rim::default();
            r.down(a.0, a.1);
            r.lifted(b.0, b.1)
        };
        assert_eq!((go((233, 20), (440, 200)), go((440, 200), (233, 20))), (1, -1), "along the edge");
        assert_eq!((go((25, 233), (100, 60)), go((233, 445), (420, 330))), (1, -1));
        assert_eq!((go((330, 233), (150, 240)), go((150, 233), (330, 220))), (1, -1), "a swipe");
        assert_eq!((go((330, 233), (150, 0)), go((330, 233), (335, 0))), (1, 0), "a lift without its row");
        assert_eq!((go((233, 233), (240, 238)), go((445, 233), (440, 250)), go((233, 150), (240, 350))), (0, 0, 0), "taps, down");
    }

    #[test]
    fn a_quick_finger_counts_at_the_lift_and_only_once() {
        let go = |a: (i16, i16), moves: &[(i16, i16)], b: (i16, i16)| {
            let mut r = Rim::default();
            r.down(a.0, a.1);
            moves.iter().map(|p| r.moved(p.0, p.1)).sum::<i16>() + r.lifted(b.0, b.1)
        };
        assert_eq!(go((330, 233), &[(322, 234)], (150, 240)), 1);
        assert_eq!(go((330, 233), &[(322, 234), (250, 236)], (150, 240)), 1);
        assert_eq!(go((150, 233), &[], (330, 233)), -1);
        assert_eq!(go((233, 20), &[(250, 21)], (440, 200)), 1, "around the edge");
        assert_eq!(go((440, 200), &[(438, 190)], (233, 20)), -1);
        assert_eq!(go((440, 233), &[(438, 240)], (437, 250)), 0, "a touch on the edge");
    }

    #[test]
    fn a_swipe_is_one_step_and_a_scroll_is_none() {
        let go = |points: &[(i16, i16)]| {
            let mut r = Rim::default();
            r.down(points[0].0, points[0].1);
            points[1..].iter().map(|p| r.moved(p.0, p.1)).sum::<i16>()
        };
        assert_eq!(go(&[(330, 233), (300, 235), (270, 236), (200, 240), (100, 240)]), 1, "to the left: the next one");
        assert_eq!(go(&[(150, 233), (180, 233), (260, 230), (350, 230)]), -1);
        assert_eq!(go(&[(455, 233), (420, 233), (340, 233), (200, 233)]), 1, "from the edge inwards");
        assert_eq!(go(&[(233, 120), (240, 200), (250, 330)]), 0, "down");
        assert_eq!(go(&[(233, 233), (250, 240), (262, 236)]), 0, "a tap that rolls");
    }
}
