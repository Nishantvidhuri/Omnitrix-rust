// What the app is doing, with no Api: `cargo test` runs it on the computer.

/// Selecting: the screen fades to the colour, rests, then fades into the picture.
pub const TINT_MS: u32 = 300;
pub const FADE_FROM_MS: u32 = 1650;
pub const SHIFT_MS: u32 = 2200;
/// Without a tap the picker goes back to the face after this long.
pub const PICK_MS: u32 = 30_000;
/// The screen stays on with an alien for so long at most, to spare the battery.
pub const AWAKE_MS: u32 = 60_000;
/// One turn of the crown is one alien, however hard: the next counts after the crown was still for this long.
const STILL_MS: u32 = 400;
/// An alien stays this long, then powers down to the default face over `DROP_MS`.
pub use crate::clips::HOLD_MS as REST_MS;
/// The red blinks for exactly as long as the cooldown sound, then clears into the default face in red.
pub use crate::clips::COOLDOWN_MS as BLINK_MS;
/// The full red stays this long after the last blink.
pub const FULL_MS: u32 = 1000;
pub const CLEAR_MS: u32 = 350;
pub const DROP_MS: u32 = BLINK_MS + FULL_MS + CLEAR_MS;
/// The default face stays red after an alien, clearing from `COOL_MS` on. For show: a tap or the crown ends it.
pub const CHARGE_MS: u32 = COOL_MS + WAVE_MS;
/// The green spreads over the red, a little longer than the sound for it.
pub const WAVE_MS: u32 = 1500;
pub const COOL_MS: u32 = 20_000;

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

    /// What the last turn led to is drawn. Clicks of that turn waited meanwhile, so the crown's rest counts from here.
    pub fn drawn(&mut self, now: u32) {
        self.turned = self.turned.map(|_| now);
    }

    /// A tap on the screen: opens the picker, selects in it, ends an alien, and skips the red.
    pub fn tap(&mut self, now: u32) -> Did {
        if self.mode == Mode::Drop || (self.mode == Mode::Face && self.charging) {
            // the green spreads at once; a tap while it does skips that too
            let spreads = self.mode == Mode::Drop || now.wrapping_sub(self.since) < COOL_MS;
            self.settle();
            self.charging = spreads;
            self.since = if spreads { now.wrapping_sub(COOL_MS) } else { now };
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
            Mode::Pick if age >= PICK_MS => {
                (self.form, self.pick) = (0, 0);
                self.mode = Mode::Face;
                self.since = now;
                true
            }
            Mode::Face if self.form != 0 && age >= REST_MS => {
                self.mode = Mode::Drop;
                self.since = now;
                if !self.animate {
                    self.settle();
                }
                true
            }
            Mode::Face if self.charging && age >= CHARGE_MS => {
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

/// How long the brightness and volume screens stay after the last turn.
pub const TUNE_MS: u32 = 4000;

/// What the crown sets once a finger has rested on the default face; the next press or tap goes on.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Page {
    Brightness,
    Volume,
}

impl Page {
    pub fn next(self) -> Option<Page> {
        (self == Page::Brightness).then_some(Page::Volume)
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
    core::str::from_utf8(&buf[from..]).unwrap_or("")
}

/// A few letters without an allocator.
#[derive(Clone, Copy, Default)]
pub struct Text {
    buf: [u8; 10],
    len: usize,
}

impl Text {
    fn put(&mut self, s: &[u8]) {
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

    pub fn percent(n: u8) -> Text {
        let mut t = Text::number(n.min(100) as u32);
        t.put(b"%");
        t
    }

    /// `SAT DEC 26`; `weekday` 0 is Sunday.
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
        core::str::from_utf8(&self.buf[..self.len]).unwrap_or("")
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

/// Two crown presses within this time leave the app.
pub const TWICE_MS: u32 = 450;

#[derive(Default)]
pub struct Presses(Option<u32>);

impl Presses {
    /// A crown press; `true` when it is the second of two quick ones.
    pub fn twice(&mut self, now: u32) -> bool {
        let twice = self.0.is_some_and(|last| now.wrapping_sub(last) < TWICE_MS);
        self.0 = (!twice).then_some(now);
        twice
    }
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
        assert!(!m.tick(REST_MS + 9));
        assert!(m.tick(REST_MS + 10));
        assert_eq!((m.mode, m.form, m.charging), (Mode::Face, 0, false));
        m.tap(REST_MS * 2);
        m.tap(REST_MS * 2 + 1);
        assert_eq!((m.tap(REST_MS * 2 + 5), m.mode, m.form), (Did::Dropping, Mode::Face, 0));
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
        assert_eq!((Page::Brightness.next(), Page::Volume.next()), (Some(Page::Volume), None));
    }

    #[test]
    fn only_two_quick_presses_leave() {
        let mut p = Presses::default();
        assert!(!p.twice(u32::MAX - 100));
        assert!(p.twice(200));
        assert!(!p.twice(300));
        assert!(!p.twice(300 + TWICE_MS));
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
        assert!(!m.tick(REST_MS - 1));
        assert!(m.tick(REST_MS));
        assert_eq!((m.mode, m.crown(1, REST_MS)), (Mode::Drop, Did::Nothing));
        assert!(m.tick(REST_MS + DROP_MS));
        assert_eq!((m.mode, m.form, m.pick), (Mode::Face, 0, 0));
        assert!(m.charging && m.tick(REST_MS * 5)); // the recharge ends once
        assert!(!m.tick(REST_MS * 5));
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
        assert!(!m.tick(REST_MS - 1) && m.tick(REST_MS));
        assert!(!m.tick(REST_MS + BLINK_MS) && m.tick(REST_MS + DROP_MS));
        assert!(m.charging && m.form == 0);
        assert!(m.tick(REST_MS + DROP_MS + CHARGE_MS) && !m.charging);
        assert!(!m.tick(REST_MS * 3));
    }

    #[test]
    fn a_tap_on_an_alien_brings_the_default_face_back() {
        let mut m = Model::new(3, 6);
        assert_eq!((m.tap(50), m.mode), (Did::Dropping, Mode::Drop));
        assert!(m.tick(50 + DROP_MS));
        assert_eq!((m.mode, m.form, m.pick), (Mode::Face, 0, 0));
        assert!(m.tick(50 + DROP_MS + CHARGE_MS) && !m.charging); // green again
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
}
