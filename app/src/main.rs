// Xenoshift: a watch face with six original alien forms. Turn the crown to choose an alien, tap to transform, tap again to go back.
#![cfg_attr(any(target_os = "none", wp2_sim), no_main, cfg_attr(target_os = "none", no_std))]

#[cfg_attr(not(any(target_os = "none", wp2_sim)), allow(dead_code))]
mod alive;
#[cfg_attr(not(any(target_os = "none", wp2_sim)), allow(dead_code))]
mod bits;
#[cfg(target_os = "none")]
mod copy;
#[cfg_attr(not(any(target_os = "none", wp2_sim)), allow(dead_code))]
mod boom;
mod calls;
#[cfg_attr(not(any(target_os = "none", wp2_sim)), allow(dead_code))]
mod chill;
mod echo;
mod jet;
mod storm;
#[cfg_attr(not(any(target_os = "none", wp2_sim)), allow(dead_code))]
mod letters;
#[cfg_attr(not(any(target_os = "none", wp2_sim)), allow(dead_code))]
mod logic;
#[cfg_attr(not(any(target_os = "none", wp2_sim)), allow(dead_code))]
mod clips;
#[cfg_attr(not(any(target_os = "none", wp2_sim)), allow(dead_code))]
mod sound;
#[cfg_attr(not(any(target_os = "none", wp2_sim)), allow(dead_code))]
mod rub;
#[cfg_attr(not(any(target_os = "none", wp2_sim)), allow(dead_code))]
mod settings;
#[cfg_attr(not(any(target_os = "none", wp2_sim)), allow(dead_code))]
mod dial;
#[cfg_attr(not(any(target_os = "none", wp2_sim)), allow(dead_code))]
mod icons;
#[cfg_attr(not(any(target_os = "none", wp2_sim)), allow(dead_code))]
mod maps;
mod pin;
#[cfg_attr(not(any(target_os = "none", wp2_sim)), allow(dead_code))]
mod tools;
#[cfg_attr(not(any(target_os = "none", wp2_sim)), allow(dead_code))]
mod disk;
#[cfg_attr(not(any(target_os = "none", wp2_sim)), allow(dead_code))]
mod shapes;
mod phone;
mod power;
#[cfg_attr(not(any(target_os = "none", wp2_sim)), allow(dead_code))]
mod sprites;
#[cfg_attr(not(any(target_os = "none", wp2_sim)), allow(dead_code))]
mod slam;
#[cfg_attr(not(any(target_os = "none", wp2_sim)), allow(dead_code))]
mod water;
mod water_art;
mod med_art;
#[cfg_attr(not(any(target_os = "none", wp2_sim)), allow(dead_code))]
mod view;

#[cfg(not(any(target_os = "none", wp2_sim)))]
fn main() {}

#[cfg(any(target_os = "none", wp2_sim))]
mod device {
    use core::sync::atomic::{AtomicBool, AtomicPtr, AtomicU8, AtomicU32, Ordering};
    use crate::logic::{WAVE_MS, cool_ms, BLINK_MS, CLEAR_MS, FULL_MS, Did, FADE_FROM_MS, TINT_MS, Mode, Model, AWAKE_MS, rest_ms, SHIFT_MS, Touch, Rim, Info, Text, clock, decode, encode, is_primed, with_primed};
    use crate::alive::{HEART_MS, HEARTS, Look, is_night};
    use crate::boom;
    use crate::settings;
    use crate::rub::Rub;
    use crate::water::{self, Left};
    use crate::chill;
    use crate::slam::{HUSH_MS, Pair, Slam};
    use crate::clips::{BOOM, SLAM, ANIMATE, CLOCK, INFO, OUTLINE, VOLUME, FLASH, SELECT, SOUND_ID, ALIEN_IDS, CALL_FILE, LEAD, OPENING, OPENING_INKS};
    use crate::sound::{quieter, ALIENS, RATE_KHZ, Sound, Voice};
    use crate::power;
    use crate::maps;
    use crate::dial::{self, Dial};
    use crate::phone::{self, Note, Song};
    use crate::tools::{self, Key, Tap, Tools};
    use crate::disk::{self as corelook, Core};
    use crate::{sprites::FORMS, view};
    use cmf_wp2_app::{ALARM, AOD, Api, Battery, Event, BUTTON, CROWN, FROM_SWIPE, HEART, HourFormat, MEDIA_NEXT, MEDIA_PAUSE, MEDIA_PLAY, MEDIA_PREV, MEDIA_VOLUME_DOWN, MEDIA_VOLUME_UP, MOTION, PAUSE, RESUME, TOUCH_DOWN, TOUCH_MOVE, TOUCH_UP, Time};
    use cmf_wp2_ui::Surface;
    use cmf_wp2_ui::haptic::{Motor, Pattern, TICK};

    cmf_wp2_app::entry!(main);
    cmf_wp2_app::app_icon!();
    cmf_wp2_app::app_features!(cmf_wp2_app::FACE, cmf_wp2_app::MODEL_WP2); // phone.rs has this model's addresses

    /// A hit this hard is a slam, also when it is only switched on here.
    const HARD: i32 = if SLAM > 0 { SLAM } else { 900 };
    const FRAME_MS: u32 = 33;
    /// How often a selected alien is looked at: its pictures are 40 ms apart.
    const LIVING_MS: u32 = 20;
    /// Two short pulses as the flash grows, a long one as the alien appears.
    const SHIFT: Pattern = Pattern::new(&[(350, 40), (0, 80), (600, 60), (0, 180), (900, 180), (0, 0)]);

    /// The self-destruct prank: with every beep, and at the bang.
    const BEAT: Pattern = Pattern::new(&[(1000, 70), (0, 0)]);
    const ARMED: Pattern = Pattern::new(&[(800, 90), (0, 110), (800, 90), (0, 0)]);
    const UNARMED: Pattern = Pattern::new(&[(700, 450), (0, 0)]);
    const DROPS: Pattern = Pattern::new(&[(900, 160), (0, 140), (900, 160), (0, 140), (900, 350), (0, 0)]);
    const BANG: Pattern = Pattern::new(&[(1000, 900), (0, 0)]);

    /// Memory to work in. It is the icon's: the watch's menu has its own copy, so once the app runs nothing needs that one.
    #[repr(C)]
    struct Ram {
        px: [u16; view::STRIP_PX],
        part: [u8; 1024],
        pcm: [u8; 512],
        file: [u8; cmf_wp2_app::FILE_BATCH],
        work: chill::Shared,
    }

    /// One app thread, and each part has one user that never holds it over another call.
    fn ram() -> &'static mut Ram {
        #[cfg(not(wp2_sim))]
        {
            const { assert!(size_of::<Ram>() + 16 <= 27664 && align_of::<Ram>() <= 4) };
            unsafe { &mut *app_icon_ram().as_mut_ptr().add(16).cast() } // behind its 16-byte description
        }
        #[cfg(wp2_sim)]
        {
            static mut RAM: core::mem::MaybeUninit<Ram> = core::mem::MaybeUninit::zeroed();
            unsafe { &mut *core::ptr::addr_of_mut!(RAM).cast() }
        }
    }

    /// Feeds the speaker a little at a time from the main loop. Without a speaker the app just stays silent.
    struct Player {
        api: &'static Api,
        voice: Option<Voice>,
        /// Plays when the voice has ended by itself.
        then: Option<Sound>,
        /// The part of `PCM` the speaker has not taken yet.
        from: usize,
        to: usize,
        open: bool,
        /// Percent.
        volume: u8,
        /// Is the sound file's content in the watch's storage?
        stored: bool,
        /// And the aliens' own sounds?
        aliens: bool,
    }

    static API: AtomicPtr<Api> = AtomicPtr::new(core::ptr::null_mut());

    /// Stored sound from `at` on, 1 KB at a time: about 8 ms for 128 ms of sound.
    fn fetch(at: u32) -> &'static [u8] {
        let part = &mut ram().part;
        let Some(api) = (unsafe { API.load(Ordering::Relaxed).as_ref() }) else { return &[] };
        let (name, at) = match at.checked_sub(ALIENS) {
            Some(at) => (ALIEN_FILES[(at / CALL_FILE) as usize % 4].0, at % CALL_FILE), // a read stops at a file's end
            None => ("sounds.bin", at),
        };
        let got = api.file_read(name, at as usize, part);
        &part[..got.clamp(0, 1024) as usize]
    }

    /// Name, id and what the watch asks for.
    const ALIEN_FILES: [(&str, &str, &str); 4] =
        [("aliens.bin", "aliens.id", "ALIENS FILE 1"), ("aliens2.bin", "aliens2.id", "ALIENS FILE 2"), ("aliens3.bin", "aliens3.id", "ALIENS FILE 3"), ("extra.bin", "extra.id", "SHAPES FILE")];

    /// Has the sound file this app was built with been there?
    fn has_sounds(api: &'static Api, name: &str, want: u32) -> bool {
        API.store(api as *const Api as *mut Api, Ordering::Relaxed);
        let mut id = [0; 8];
        want != 0 && api.file_read(name, 0, &mut id) == 8 && id[..4] == want.to_le_bytes()
    }

    impl Player {
        fn play(&mut self, s: Sound) {
            self.stop(); // drops what the last sound still had queued: a fast crown does not smear them together
            self.open = self.volume > 0 && self.api.audio_open(RATE_KHZ) == 0;
            let stored = if matches!(s, Sound::Call(_) | Sound::Alarm | Sound::Joke | Sound::Ready | Sound::AlienChange) { self.aliens } else { self.stored };
            self.voice = self.open.then(|| Voice::new(s, stored, fetch));
            self.pump();
        }

        fn pump(&mut self) {
            let pcm = &mut ram().pcm; // the loader reads it from the app's block, not the stack
            for _ in 0..32 { // half a second at most: a sound that repeats must leave time for the screen
                let Some(voice) = &mut self.voice else { return };
                if self.from == self.to {
                    (self.from, self.to) = (0, 0);
                    for v in voice.take(256) {
                        let v = quieter(v, self.volume); // the speaker itself only knows full and off
                        pcm[self.to..self.to + 2].copy_from_slice(&v.to_le_bytes());
                        self.to += 2;
                    }
                    if self.to == 0 {
                        if self.api.audio_queued() <= 0 {
                            let then = self.then.take();
                            self.stop();
                            if let Some(s) = then {
                                self.play(s);
                            }
                        }
                        return;
                    }
                }
                match self.api.audio_write(&pcm[self.from..self.to]) {
                    0 => return, // the queue is full
                    took if took > 0 => self.from += took as usize,
                    _ => return self.stop(),
                }
            }
        }

        fn stop(&mut self) {
            (self.voice, self.then) = (None, None);
            (self.from, self.to) = (0, 0);
            if self.open {
                self.api.audio_close();
                self.open = false;
            }
        }
    }

    fn now_text<'a>(api: &Api, buf: &'a mut [u8; 5]) -> (&'a str, i32, u32) {
        let t = api.time().unwrap_or_default();
        let twelve = api.hour_format() == Some(HourFormat::Twelve);
        (clock(t.hour, t.minute, twelve, buf), t.second as i32, 1000 - (t.millis as u32).min(999))
    }

    fn info(api: &Api) -> Info {
        let t = api.time().unwrap_or_default();
        let mut i = Info { date: Text::date(t.weekday, t.day, t.month), ..Info::default() };
        if INFO {
            i.battery = api.battery().map(|b| (b.percent, b.charging));
            i.steps = api.steps().map(|s| s.today);
        }
        i
    }

    /// Puts rows together off screen, a few at a time, so nothing flickers.
    #[inline(always)]
    fn rows<F: Fn(&mut [u16], i32)>(api: &'static Api, band: (i32, i32), draw: F) {
        /// SAFETY: `f` is the `F` below, which outlives the call.
        unsafe fn call<F: Fn(&mut [u16], i32)>(f: *const (), line: &mut [u16], y: i32) {
            unsafe { (*f.cast::<F>())(line, y) }
        }
        // one copy of the loop for all the pictures; a `dyn` would bring a table for each
        every_row(api, band, (&raw const draw).cast(), call::<F>)
    }

    #[inline(never)]
    fn every_row(api: &'static Api, (from, to): (i32, i32), f: *const (), draw: unsafe fn(*const (), &mut [u16], i32)) {
        let px = &mut ram().px; // the loader copies it from the app's block
        let dark = DARK.load(Ordering::Relaxed) as u32;
        let mut y = from;
        while y < to {
            let n = (to - y).min(view::STRIP as i32);
            for (i, line) in px.chunks_exact_mut(view::SCREEN as usize).take(n as usize).enumerate() {
                unsafe { draw(f, line, y + i as i32) };
                if dark > 0 {
                    view::cover(line, 0, dark);
                }
            }
            api.pixels(px, 0, y as i16, view::SCREEN as u16, n as u16);
            y += n;
        }
        api.show();
    }

    /// The slate and what stands on it.
    fn scene(api: &'static Api, band: (i32, i32), aliens: &[(usize, i32)]) {
        rows(api, band, |line, y| view::scene_row(line, y, aliens));
    }

    /// One alien leaving and the next one coming in.
    struct Slide {
        old: usize,
        new: usize,
        dir: i32,
        since: u32,
    }

    const SLIDE_MS: u32 = 350;
    /// The whole opening animation, however many pictures it has; a slow screen skips some.
    const OPENING_MS: u32 = 700 + 35 * LEAD as u32;

    /// Does the default face change by the minute?
    const LIVE: bool = CLOCK || INFO;
    /// How much of 32 parts is taken from every pixel. The watch keeps its panel's brightness to itself, but on this kind
    /// of screen a darker pixel gives less light.
    static DARK: AtomicU8 = AtomicU8::new(0);

    fn darken(percent: u8) {
        DARK.store(32 - (percent as u32 * 32 / 100) as u8, Ordering::Relaxed);
    }

    /// The watch, drawn on at the brightness set.
    struct Dimmed(&'static Api);

    impl Surface for Dimmed {
        fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u16) {
            Surface::rect(&mut self.0, x, y, w, h, shade(c));
        }

        // the clock's own letters are drawn as rows; this one would bring a whole font along
        fn text(&mut self, _: i32, _: i32, _: &str, _: u16) {}
    }

    fn shade(c: u16) -> u16 {
        let mut p = [c];
        view::cover(&mut p, 0, DARK.load(Ordering::Relaxed) as u32);
        p[0]
    }

    /// Is the self-destruct prank armed? Kept with the settings, as the app can be ended while the watch changes hands.
    static PRIMED: AtomicBool = AtomicBool::new(false);

    /// What the settings behind it are.
    const MARK: usize = 7;
    const BASE: usize = MARK + 1 + settings::KEPT + 9;
    /// Behind it: when the timer ends.
    const KEPT: usize = BASE + 4;
    /// The settings are in today's order.
    const OURS: u8 = 2;
    /// And the ring's sensitivity and the water are among them.
    const NEWER: u8 = 4;
    /// The medicine too, and then when both reminders come next and how often the medicine had no answer.
    const NEWEST: u8 = 8;
    /// When the next water and medicine reminders come (`water::stamp`); 0: none.
    static DUE: [AtomicU32; 2] = [AtomicU32::new(0), AtomicU32::new(0)];
    const MED: usize = 1;
    static TRIED: AtomicU8 = AtomicU8::new(0);
    /// When the timer ends (`seconds`); 0: it does not run.
    static TIMER: AtomicU32 = AtomicU32::new(0);
    /// It takes its turn among the reminders.
    const TIME_UP: usize = 2;

    fn seconds(t: &Time) -> u32 {
        (water::stamp(t) - 45_000_000) * 60 + t.second as u32 // years from now it still fits
    }

    /// Is the timer at its end?
    fn time_up(api: &Api) -> bool {
        let ends = TIMER.load(Ordering::Relaxed);
        ends != 0 && api.time().is_some_and(|t| seconds(&t) >= ends)
    }

    fn wanted(which: usize) -> bool {
        if which == MED { settings::on(settings::MEDS) } else { settings::water() > 0 }
    }

    /// The watch keeps one alarm for the app, also while it is closed: the one that comes first.
    fn arm(api: &Api) {
        let t = api.time().unwrap_or_default();
        let ms = DUE.iter().map(|d| d.load(Ordering::Relaxed)).filter(|&d| d != 0).min().map(|d| {
            // a little after the minute begins
            (d.saturating_sub(water::stamp(&t)).min(1440) * 60_000 + 1500).saturating_sub(t.second as u32 * 1000).max(1500)
        });
        let timer = Some(TIMER.load(Ordering::Relaxed)).filter(|&e| e != 0).map(|e| (e.saturating_sub(seconds(&t)) * 1000 + 200).saturating_sub(t.millis as u32).max(200));
        api.alarm(ms.into_iter().chain(timer).min().unwrap_or(0));
    }

    /// A reminder comes in `wait` minutes, or at its next regular time.
    fn plan(api: &Api, which: usize, wait: Option<u32>) {
        let t = api.time().unwrap_or_default();
        let minute = water::of_day(&t);
        let wait = wait.unwrap_or_else(|| if which == MED { water::dose(minute) } else { water::wait(settings::water(), minute) });
        DUE[which].store(if wanted(which) { water::stamp(&t) + wait } else { 0 }, Ordering::Relaxed);
        arm(api);
    }

    /// What ended a reminder.
    struct Seen {
        /// An event that is not its own.
        other: Option<Event>,
        /// The watch's alarm came meanwhile.
        alarmed: bool,
        /// Minutes until the medicine comes again; 0: it is taken.
        answer: Option<u32>,
    }

    /// Shows a reminder until a tap, a press or its end. The medicine's picture leads to its answers.
    /// The timer's end flashes red and green.
    fn time_is_up(api: &'static Api, age: u32) {
        const FLASH_MS: u32 = 600;
        let ink = |n: u32| if n % 2 == 0 { view::RED } else { FLASH };
        let n = age / FLASH_MS;
        let core = Core { was: ink(n + 1), lit: 60, spin: corelook::spin(age), open: age, tap: age % FLASH_MS, ..Core::new(tools::TIMER, ink(n)) };
        let look = tools::Look { core, value: Text::word("00:00"), under: "TIME IS UP", number: Text::word(""), does: ["TAP", ""], alone: false, trace: None, plays: None, song: Song::NONE, named: 0 };
        rows(api, (0, view::SCREEN), |line, y| look.row(line, y));
    }

    fn remind(api: &'static Api, motor: &mut Buzz, player: &mut Player, which: usize) -> Seen {
        let (med, up) = (which == MED, which == TIME_UP);
        let sound = if up { Sound::Ready } else { Sound::Water };
        let mut from = api.now();
        let (mut down, mut round, mut asking) = (None, 0, false);
        let mut seen = Seen { other: None, alarmed: false, answer: None };
        api.keep_screen_on(true);
        if up {
            time_is_up(api, 0);
        } else {
            rows(api, (0, view::SCREEN), |line, y| water::row(line, y, med));
        }
        motor.play(DROPS);
        player.play(sound);
        loop {
            motor.update();
            player.pump();
            let age = api.now().wrapping_sub(from);
            if age >= water::SHOW_MS {
                break;
            }
            if !asking && age / water::BUZZ_MS != round {
                round = age / water::BUZZ_MS;
                motor.play(DROPS);
                if round == 2 || which != 0 && round % 5 == 0 || up && round < 5 {
                    player.play(sound); // the water's only twice
                }
            }
            if up {
                time_is_up(api, age);
            }
            let left = if player.voice.is_some() { FRAME_MS } else if up { 20 } else { 250 };
            let Some(e) = phone::event(api, motor.wait().map_or(left, |w| w.min(left))) else { continue };
            match e.kind {
                ALARM => seen.alarmed |= age < 1000, // later it is for the next one
                TOUCH_DOWN => down = Some((e.x as i32, e.y as i32)), // one that lay there before is no answer
                TOUCH_UP => {
                    let Some((x, y)) = down.take() else { continue };
                    if !med {
                        break;
                    }
                    if asking {
                        seen.answer = water::answer(x, y);
                        if seen.answer.is_some() {
                            break;
                        }
                    } else {
                        (asking, from) = (true, api.now());
                        motor.off();
                        player.stop();
                        rows(api, (0, view::SCREEN), water::answers_row);
                    }
                }
                BUTTON => {
                    seen.answer = med.then_some(water::AGAIN);
                    break;
                }
                PAUSE | RESUME | AOD => {
                    seen.other = Some(e);
                    break;
                }
                _ => {}
            }
        }
        motor.off();
        player.stop();
        seen
    }

    /// Shows a message of the phone; the event that ended it, if it was not for the message.
    fn notice(api: &'static Api, motor: &mut Buzz, n: &Note) -> Option<Event> {
        let (began, mut from, mut down) = (api.now(), api.now(), false);
        let (mut lines, mut next) = phone::page(n.text.str(), 0);
        let mut still = None;
        api.keep_screen_on(true);
        if !n.quiet {
            motor.play(SHIFT);
        }
        let end = loop {
            motor.update();
            let now = api.now();
            let (ms, stood) = (now.wrapping_sub(began), now.wrapping_sub(from));
            if stood >= phone::SHOW_MS {
                break None;
            }
            // the blocks around it go out one by one
            let left = 60 - (stood * 60 / phone::SHOW_MS) as i32;
            let moves = ms < 700;
            if moves || still != Some(left) {
                rows(api, (0, view::SCREEN), |line, y| phone::row(line, y, n, &lines, ms, left));
                still = Some(left);
            }
            let wait = if moves { 5 } else { 125 };
            let Some(e) = phone::event(api, motor.wait().map_or(wait, |w| w.min(wait))) else { continue };
            match e.kind {
                TOUCH_DOWN => down = true,
                // on to the next page, or away
                TOUCH_UP if core::mem::take(&mut down) => {
                    motor.play(TICK);
                    if next >= n.text.str().len() || e.y > 350 {
                        break None;
                    }
                    (lines, next) = phone::page(n.text.str(), next);
                    (from, still) = (api.now(), None);
                }
                BUTTON => break None,
                PAUSE | RESUME | AOD | ALARM => break Some(e),
                _ => {}
            }
        };
        motor.off();
        end
    }

    fn power(api: &Api) -> Option<Battery> {
        #[cfg(wp2_sim)] // asked for with the alarm key
        if SHOWS_CHARGER.load(Ordering::Relaxed) {
            return Some(Battery { percent: 64, charging: true, full: false, charger: true });
        }
        api.battery().filter(|b| b.charger)
    }
    #[cfg(wp2_sim)]
    static SHOWS_CHARGER: AtomicBool = AtomicBool::new(false);

    /// On the charger, in place of the watch's own screen: until it is taken off or touched, or by the event given.
    fn charge(api: &'static Api, motor: &mut Buzz, bright: u8) -> Option<Event> {
        let began = api.now();
        let (mut used, mut rests, mut down, mut still, mut looked) = (began, false, false, None, None);
        api.keep_screen_on(settings::on(settings::SCREEN));
        let end = loop {
            motor.update();
            let now = api.now();
            let age = now.wrapping_sub(began);
            let b = match looked {
                Some((t, b)) if now.wrapping_sub(t) < 1000 => b,
                _ => {
                    let Some(b) = power(api) else { break None };
                    looked = Some((now, b));
                    b
                }
            };
            if phone::waits() {
                if settings::on(settings::MESSAGES) {
                    phone::plug(); // and then on with this
                    break None;
                }
                phone::note();
            }
            if !rests && now.wrapping_sub(used) >= DIM_MS && settings::on(settings::SCREEN) {
                (rests, still) = (true, None);
                darken((bright / 2).max(15));
            }
            let full = b.full || b.percent >= 100;
            let mut buf = [0; 5];
            let (text, _, to_second) = now_text(api, &mut buf);
            let has = if full { 60 } else { b.percent as u32 * 60 / 100 };
            // the blocks still missing fill up again and again; dimmed, one step a second, so that it still looks alive
            let runs_on = !full;
            let moves = power::falls(age) || runs_on && !rests;
            let slow = if rests { age / 1000 * 60 } else { age };
            let runs = if runs_on { (slow / 60 % (68 - has)).min(60 - has) } else { 0 };
            let ink = if b.percent <= 15 { view::RED } else { FLASH };
            let core = Core { lit: (has + runs) as i32, spin: if runs_on { corelook::spin(slow) } else { 0 }, open: age, ..Core::new(tools::CHARGER, ink) };
            let look = tools::Look { core, value: Text::percent(b.percent), under: if full { "FULL" } else { "CHARGING" }, number: Text::word(text), does: [""; 2], alone: false, trace: None, plays: None, song: phone::Song::NONE, named: 0 };
            let key = (b.percent, full, look.number, if runs_on { slow } else { 0 });
            if moves || still != Some(key) {
                rows(api, (0, view::SCREEN), |line, y| power::row(line, y, &look, b.percent as i32, runs_on.then_some(slow)));
                still = (!moves).then_some(key);
            }
            let left = if moves { 50u32.saturating_sub(api.now().wrapping_sub(now)).max(1) } else { (1000 - age % 1000).min(to_second).max(5) };
            let Some(e) = phone::event(api, motor.wait().map_or(left, |w| w.min(left))) else { continue };
            if matches!(e.kind, PAUSE | RESUME | AOD | ALARM) {
                if e.kind == ALARM {
                    phone::plug();
                }
                break Some(e);
            }
            used = api.now();
            if core::mem::take(&mut rests) {
                darken(bright); // as on the clock, the first touch only lights it up
                still = None;
                continue;
            }
            match e.kind {
                TOUCH_DOWN => down = true,
                TOUCH_UP if core::mem::take(&mut down) => break None,
                BUTTON => break None,
                _ => {}
            }
        };
        #[cfg(wp2_sim)]
        SHOWS_CHARGER.store(false, Ordering::Relaxed);
        darken(bright);
        end
    }

    /// How a tool ended: back to the menu, nobody touched it for long or the timer is up, or by an event that is not its own.
    enum End {
        Back,
        Over,
        /// The finger that opened it lies there still: on to the menu.
        Held,
        Other(Event),
    }

    /// Runs one of the tools; `finger`: since when one lies on the screen that opened it.
    fn tool(api: &'static Api, motor: &mut Buzz, which: u8, kit: &mut Tools, mut finger: Option<u32>, save: &dyn Fn()) -> End {
        let clock = || api.time().unwrap_or_default();
        let ms = || {
            let t = clock();
            seconds(&t).wrapping_mul(1000).wrapping_add(t.millis.min(999) as u32) // only for differences
        };
        let (mut used, mut down) = (api.now(), None);
        let mut still = None; // what is on screen, once nothing moves
        let (mut beat, began) = (api.now(), api.now());
        let first = if which == tools::LIGHT { corelook::WHITE } else if which == tools::STOPWATCH && kit.red() { view::RED } else { FLASH };
        let (mut ink, mut was, mut tapped) = (first, first, began.wrapping_sub(corelook::WAVE_MS)); // the colour, the one before, since when
        // the song, when it was looked up, since when it has this name, and when a key was pressed
        let (mut song, mut looked, mut named, mut pressed) = (Song::NONE, None::<u32>, began, None::<u32>);
        (kit.pulse, kit.alone) = ((0, true), false);
        api.keep_screen_on(true);
        if which == tools::PULSE {
            api.heart_rate(true);
        }
        if which == tools::LIGHT {
            darken(100);
        }
        let end = loop {
            motor.update();
            let now = api.now();
            let ends = TIMER.load(Ordering::Relaxed);
            let timing = which == tools::TIMER && ends != 0;
            if time_up(api) || now.wrapping_sub(used) >= kit.stays(which, timing) {
                break End::Over;
            }
            if finger.is_some_and(|p| now.wrapping_sub(p) >= MENU_HOLD_MS) {
                break End::Held;
            }
            let age = now.wrapping_sub(began);
            // once a second; a key takes the phone a moment
            if which == tools::MUSIC && looked.is_none_or(|t| now.wrapping_sub(t) >= 1000) {
                looked = Some(now);
                let new = phone::song();
                let playing = if pressed.is_some_and(|t| now.wrapping_sub(t) < 2000) { song.playing } else { new.playing };
                let renamed = new.title.str() != song.title.str();
                if renamed {
                    named = now;
                }
                if renamed || new.artist.str() != song.artist.str() || playing != song.playing || new.phone != song.phone {
                    still = None;
                }
                song = Song { playing, ..new };
                kit.alone = !song.phone;
            }
            let mut core = Core { open: age, ..Core::new(which, first) };
            let mut look = tools::Look { core, value: Text::word(""), under: "", number: Text::word(""), does: [""; 2], alone: kit.alone, trace: None, plays: None, song, named: now.wrapping_sub(named) };
            // does it move, and when it does not, what tells one picture from the next
            let (moves, key) = match which {
                tools::PULSE => {
                    #[cfg(wp2_sim)] // the simulator has no heart
                    if now.wrapping_sub(used) > 2000 {
                        kit.pulse = (72, true);
                    }
                    let (rate, worn) = kit.pulse;
                    core.spin = corelook::spin(age);
                    if rate == 0 {
                        look.value = Text::word("---");
                        look.trace = Some(-1);
                        look.under = if worn { "MEASURING" } else { "PUT IT ON" };
                        core.ink = if worn { FLASH } else { view::RED };
                    } else {
                        let every = 60_000 / rate.clamp(30, 240) as u32;
                        if now.wrapping_sub(beat) >= every {
                            beat = now;
                        }
                        let since = now.wrapping_sub(beat);
                        look.value = Text::number(rate as u32);
                        look.under = "PER MINUTE";
                        look.trace = Some((since * tools::BEAT as u32 / every) as i32);
                        core.lit = rate.min(200) as i32 * 60 / 200;
                        core.swell = 10 * 260u32.saturating_sub(since) as i32 / 260;
                    }
                    (true, 0)
                }
                tools::STEPS => {
                    // they count up as it opens
                    const COUNT_MS: u32 = 900;
                    let s = api.steps().unwrap_or_default();
                    let left = (COUNT_MS + corelook::OPEN_MS).saturating_sub(age).min(COUNT_MS);
                    let gone = 1000 - (left * 1000 / COUNT_MS) * (left * 1000 / COUNT_MS) / 1000;
                    let walked = s.today.min(4_000_000) * gone / 1000;
                    look.value = Text::number(walked);
                    look.under = if s.today >= s.goal && s.goal > 0 { "GOAL REACHED" } else { "STEPS" };
                    look.number = Text::goal(s.goal);
                    core.lit = (walked * 60 / s.goal.max(1)).min(60) as i32;
                    core.spin = corelook::spin(age.min(COUNT_MS + corelook::OPEN_MS));
                    (left > 0, s.today)
                }
                tools::STOPWATCH => {
                    let run = kit.run(ms());
                    look.value = tools::time((run / 1000) as u32);
                    if run < 3_600_000 {
                        look.value.add((run / 100 % 10) as u32);
                    }
                    core.lit = if run > 0 { (run / 1000 % 60) as i32 + 1 } else { 0 };
                    core.spin = corelook::spin(run);
                    core.ink = if kit.red() { view::RED } else { FLASH };
                    look.does = if kit.since.is_some() { ["STOP", ""] } else if run > 0 { ["RESET", "START"] } else { ["START", ""] };
                    (kit.since.is_some(), 0)
                }
                tools::TIMER if timing => {
                    let t = clock();
                    let (to, whole) = (ends.saturating_sub(seconds(&t)), kit.minutes() * 60);
                    look.value = tools::time(to);
                    look.does = ["CANCEL", ""];
                    core.lit = (to.min(whole) * 60).div_ceil(whole) as i32;
                    core.spin = dial::TURN - corelook::spin(age); // it counts back
                    if to <= 10 {
                        core.ink = view::RED;
                        core.swell = 10 * 300u32.saturating_sub(t.millis as u32) as i32 / 300;
                    }
                    (true, 0)
                }
                tools::TIMER => {
                    look.value = tools::time(kit.minutes() * 60);
                    look.does = ["START", ""];
                    core.lit = kit.minutes().min(60) as i32;
                    core.spin = kit.choice as i32 * dial::TURN / 30;
                    (false, kit.choice as u32)
                }
                tools::MUSIC => {
                    if kit.alone {
                        core.ink = view::RED;
                    }
                    let playing = song.playing && !kit.alone;
                    if playing {
                        look.plays = Some(age);
                        core.spin = corelook::spin(age);
                    }
                    core.lit = 60;
                    (playing || !kit.alone && phone::long(&song), 0)
                }
                _ => {
                    core.lit = 60;
                    (false, 0)
                }
            };
            if core.ink != ink {
                (was, ink, tapped) = (ink, core.ink, now);
            }
            (core.was, core.tap) = (was, now.wrapping_sub(tapped));
            look.core = core;
            let moves = moves || core.moves();
            if moves || still != Some(key) {
                rows(api, (0, view::SCREEN), |line, y| look.row(line, y));
                still = (!moves).then_some(key);
            }
            let left = if moves { 50u32.saturating_sub(api.now().wrapping_sub(now)).max(1) } else { finger.map_or(1000, |p| MENU_HOLD_MS.saturating_sub(now.wrapping_sub(p)).max(1)) };
            let Some(e) = phone::event(api, motor.wait().map_or(left, |w| w.min(left))) else { continue };
            if e.kind != HEART {
                used = api.now();
            }
            if matches!(e.kind, TOUCH_UP | CROWN) {
                finger = None;
            }
            match e.kind {
                HEART => kit.pulse = (e.delta.max(0) as u16, e.x != 0),
                BUTTON => break End::Back,
                PAUSE | RESUME | AOD | ALARM => break End::Other(e),
                CROWN if which == tools::TIMER && !timing => {
                    if kit.turn(-e.delta) {
                        still = None;
                        motor.play(TICK);
                    }
                }
                CROWN if which == tools::MUSIC => {
                    kit.alone = api.media_key(if e.delta < 0 { MEDIA_VOLUME_UP } else { MEDIA_VOLUME_DOWN }) != 0 && !cfg!(wp2_sim);
                    motor.play(TICK);
                }
                TOUCH_DOWN => down = Some((e.x as i32, e.y as i32)),
                TOUCH_UP => {
                    let Some((x, y)) = down.take() else { continue };
                    let tap = kit.tap(which, x, y);
                    if tap != Tap::Nothing {
                        (was, tapped) = (ink, api.now()); // it spreads from the middle even without a new colour
                        motor.play(TICK);
                    }
                    match tap {
                        Tap::Back => break End::Back,
                        Tap::Key(k) => {
                            let key = match k {
                                Key::Play if song.playing => MEDIA_PAUSE,
                                Key::Play => MEDIA_PLAY,
                                Key::Before => MEDIA_PREV,
                                Key::Next => MEDIA_NEXT,
                            };
                            let sent = api.media_key(key) == 0 || cfg!(wp2_sim);
                            if sent && k == Key::Play {
                                (song.playing, pressed) = (!song.playing, Some(api.now()));
                                #[cfg(wp2_sim)]
                                phone::PLAYS.store(song.playing, Ordering::Relaxed);
                            }
                            kit.alone = !sent;
                            still = None;
                        }
                        Tap::Go | Tap::Zero if which == tools::STOPWATCH => {
                            if tap == Tap::Go {
                                kit.go(ms());
                            } else {
                                kit.had = 0;
                            }
                        }
                        Tap::Go => {
                            TIMER.store(if timing { 0 } else { seconds(&clock()) + kit.minutes() * 60 }, Ordering::Relaxed);
                            save();
                        }
                        Tap::Zero | Tap::Nothing => {}
                    }
                }
                _ => {}
            }
        };
        if which == tools::PULSE {
            api.heart_rate(false);
        }
        end
    }

    /// Contacts, recent calls or the number pad, until it is left or a call covers it.
    #[inline(never)]
    /// Ours instead of the watch's call screen, for as long as the call runs. A crown press gives the watch's back.
    fn talking(api: &'static Api, motor: &mut Buzz, bright: u8) -> Option<Event> {
        use crate::calls::{self, Talk};
        /// A call that does not end after this lets one try again.
        const ENDS_MS: u32 = 4000;
        let (began, mut used, mut rests) = (api.now(), api.now(), false);
        let (mut down, mut hung, mut key) = (None, None::<u32>, None);
        api.keep_screen_on(settings::on(settings::SCREEN));
        darken(bright);
        let end = loop {
            motor.update();
            let now = api.now();
            let Some(call) = phone::call(now) else { break None };
            hung = hung.filter(|&h| now.wrapping_sub(h) < ENDS_MS);
            if !rests && now.wrapping_sub(used) >= DIM_MS && settings::on(settings::SCREEN) {
                rests = true;
                darken((bright / 2).max(15));
            }
            let age = now.wrapping_sub(began);
            let time = match call.since {
                _ if hung.is_some() => Text::word("ENDING"),
                Some(s) => tools::time(now.wrapping_sub(s) / 1000),
                None => Text::word("CALLING"),
            };
            // while it opens each picture, then one a second or when something changes
            let next = (if age < 400 { age } else { age / 1000 + 1000 }, time, call.muted, call.volume);
            if key != Some(next) {
                key = Some(next);
                let who = phone::caller(); // the name can come later than the call
                rows(api, (0, view::SCREEN), |line, y| calls::talk_row(line, y, &call, &who, time, age));
            }
            let Some(e) = phone::event(api, if age < 400 { 5 } else { 100 }) else { continue };
            let mut louder = None;
            match e.kind {
                RESUME => {
                    key = None; // the watch's own is gone again
                    continue;
                }
                PAUSE | AOD | ALARM => break Some(e),
                TOUCH_DOWN => down = calls::talk(e.x as i32, e.y as i32),
                TOUCH_UP => match down.take().filter(|&t| calls::talk(e.x as i32, e.y as i32) == Some(t)) {
                    Some(Talk::HangUp) if hung.is_none() => {
                        phone::hang_up();
                        hung = Some(now);
                    }
                    Some(Talk::Mute) => phone::mute(),
                    Some(Talk::Louder) => louder = Some(calls::louder(call.volume)),
                    _ => continue,
                },
                CROWN => louder = Some((call.volume.0 as i32 - e.delta.signum() as i32).clamp(1, call.volume.1.max(1) as i32) as u32),
                BUTTON => {
                    phone::hand_back();
                    break None;
                }
                _ => continue,
            }
            used = now;
            if core::mem::take(&mut rests) {
                darken(bright);
            }
            if e.kind != TOUCH_DOWN {
                motor.play(TICK);
            }
            if let Some(v) = louder.filter(|&v| v != call.volume.0) {
                phone::loud(v);
            }
        };
        darken(bright);
        end
    }

    /// The simulator's call is timed by it.
    #[cfg(wp2_sim)]
    pub fn sim_now() -> u32 {
        SIM_NOW.load(Ordering::Relaxed)
    }
    #[cfg(wp2_sim)]
    static SIM_NOW: AtomicU32 = AtomicU32::new(0);

    /// The maps: shows the drive that Vela on the phone navigates, for as long as it goes on.
    #[inline(never)]
    fn maps(api: &'static Api, motor: &mut Buzz) -> End {
        use crate::maps::{Cue, Map, Pose};
        #[cfg(not(wp2_sim))]
        use cmf_wp2_app::memory::Memory;
        const ASK_MS: u32 = 3000;
        /// The phone tells every second; after so long it is out of reach.
        const STALE_MS: u32 = 6000;
        const LOOK_MS: u32 = 15_000;
        const START_MS: u32 = 30_000;
        const ALONE_MS: u32 = 300_000;
        const PICTURE_MS: u32 = 50;
        #[cfg(not(wp2_sim))]
        let Ok(mut room) = Memory::open(api).and_then(|m| m.take(size_of::<Map>()..=size_of::<Map>())) else {
            rows(api, (0, view::SCREEN), |line, y| {
                line.fill(0);
                view::small(line, y, 220, "NO MEMORY NOW");
            });
            while api.event(3000).is_some_and(|e| !matches!(e.kind, BUTTON | TOUCH_DOWN)) {}
            return End::Back;
        };
        #[cfg(wp2_sim)] // which lends none
        let mut room = std::vec![0u64; size_of::<Map>() / 8 + 1];
        // SAFETY: zeroed, aligned, ours alone, and a map is plain numbers for which 0 is a value
        let m = unsafe { &mut *room.as_mut_slice().as_mut_ptr().cast::<Map>() };
        let began = api.now();
        let (mut used, mut drawn) = (began, began.wrapping_sub(PICTURE_MS));
        let (mut asked, mut heard) = (None::<u32>, None::<u32>);
        let (mut zoom, mut look, mut looked) = (2, None::<Pose>, began);
        // the finger: where it came down, where it was last, whether it drags
        let mut finger = None::<((i32, i32), (i32, i32), bool)>;
        let mut starts = None::<(u8, u32)>;
        let (mut live, mut draw) = (false, true);
        api.keep_screen_on(true);
        loop {
            motor.update();
            let now = api.now();
            let mut buf = [0; cmf_wp2_app::MSG_MAX];
            while let Some(msg) = api.recv(&mut buf) {
                let Some(cue) = m.take(msg, now) else { continue };
                (heard, draw) = (Some(now), true);
                if cue != Cue::None {
                    (look, finger) = (None, None); // the turn must be seen
                    motor.0.play(match cue {
                        Cue::Soon => BEAT,
                        Cue::Arrived => DROPS,
                        _ => ARMED,
                    });
                }
            }
            let is_live = heard.is_some_and(|t| now.wrapping_sub(t) < STALE_MS);
            if live != is_live {
                (live, draw) = (is_live, true);
                if !live {
                    m.anew();
                }
            }
            if !m.synced && asked.is_none_or(|t| now.wrapping_sub(t) >= ASK_MS) {
                m.anew();
                api.send(maps::ASK);
                asked = Some(now);
            }
            if starts.is_some_and(|(_, t)| m.active() || m.failed() || now.wrapping_sub(t) > START_MS) {
                (starts, draw) = (None, true);
            }
            let drives = live && m.drives();
            if live && m.active() {
                used = now;
            }
            if time_up(api) || now.wrapping_sub(used) >= ALONE_MS {
                return End::Over;
            }
            if !drives || finger.is_none() && now.wrapping_sub(looked) >= LOOK_MS {
                draw |= look.is_some();
                look = None;
            }
            let ms = now.wrapping_sub(began);
            draw |= drives && look.is_none() && m.glides(now) || !drives && ms < corelook::OPEN_MS + 100;
            let rest = PICTURE_MS.saturating_sub(now.wrapping_sub(drawn));
            if draw && rest == 0 {
                (draw, drawn) = (false, now);
                if drives {
                    let show = m.frame(now, zoom, look);
                    let t = api.time().unwrap_or_default();
                    let (hour, minute, twelve) = m.arrives(t.hour, t.minute);
                    let mut buf = [0; 5];
                    let arrival = clock(hour, minute, twelve, &mut buf);
                    rows(api, (0, view::SCREEN), |line, y| m.row(line, y, &show, arrival));
                } else {
                    rows(api, (0, view::SCREEN), |line, y| m.still(line, y, ms, live, starts.map(|s| s.0)));
                }
            }
            let wait = if draw || drives { rest.clamp(5, 20) } else { 100 };
            let Some(e) = phone::event(api, motor.wait().map_or(wait, |w| w.min(wait))) else { continue };
            used = now;
            let at = (e.x as i32, e.y as i32);
            match e.kind {
                BUTTON => return End::Back,
                // a message's pop-up is gone again; what the phone sent meanwhile may be lost
                PAUSE | RESUME if !phone::on_call() => {
                    m.anew();
                    (asked, finger, draw) = (None, None, true);
                }
                PAUSE | RESUME | AOD | ALARM => return End::Other(e),
                CROWN if drives => {
                    maps::zoom(&mut zoom, e.delta.signum() as i32, look.as_mut());
                    (looked, draw) = (now, true);
                }
                TOUCH_DOWN => {
                    (finger, looked) = (Some((at, at, false)), now);
                }
                TOUCH_MOVE if drives => {
                    if let Some((down, last, drags)) = &mut finger {
                        *drags |= (at.0 - down.0).abs().max((at.1 - down.1).abs()) >= 12;
                        if *drags {
                            look.get_or_insert(m.at(now)).pan(at.0 - last.0, at.1 - last.1, zoom);
                            (*last, looked, draw) = (at, now, true);
                        }
                    }
                }
                TOUCH_UP => {
                    let Some(((x, y), _, false)) = finger.take() else { continue };
                    (looked, draw) = (now, true);
                    if drives {
                        match look.and_then(|_| maps::button(x, y)) {
                            Some(1) => look = None,
                            Some(b) => maps::zoom(&mut zoom, 1 - b as i32, look.as_mut()),
                            None => look = look.or(Some(m.at(now))),
                        }
                    } else if live && !m.active() {
                        let Some(place) = m.place(y).filter(|_| starts.is_none()) else { continue };
                        if api.send(&[b'n', b'1', b'A', place]) >= 0 {
                            starts = Some((place, now));
                        }
                    } else if maps::on_close(x, y) {
                        return End::Back;
                    }
                    motor.play(TICK);
                }
                _ => {}
            }
        }
    }

    fn calling(api: &'static Api, motor: &mut Buzz, which: u8) -> End {
        use crate::calls::{self, Entry, List, NEAR, Number, Stage, watch};
        /// The names move on in so long; no sooner does a click of the crown count again.
        const MOVE_MS: u32 = 140;
        /// So long 0 is held for a +.
        const PLUS_MS: u32 = 600;
        /// By then the watch shows its call screen.
        const QUIET_MS: u32 = 10_000;
        const ALONE_MS: u32 = 60_000;
        static mut CALLED: Number = Number::EMPTY;
        let t = if which == tools::CONTACTS { &calls::CONTACTS } else { &calls::RECENT };
        let pad = which == tools::DIALER;
        // off the little stack: the sounds' reader fills this anew each time, and none is read in here
        const { assert!(size_of::<[Option<Entry>; NEAR]>() <= 1024 && align_of::<Option<Entry>>() == 1) };
        let near = unsafe { &mut *(&raw mut ram().part).cast::<core::mem::MaybeUninit<[Option<Entry>; NEAR]>>() }.write([None; NEAR]);
        let mut chosen = Entry::EMPTY; // the pad's number is typed there
        let mut stage = None::<Stage>;
        let (mut at, mut from, mut count, mut fresh) = (0i32, 0, 0, !pad);
        let (mut since, mut used) = (api.now(), api.now());
        let (mut down, mut held, mut plus) = (None::<(i32, i32)>, None::<u8>, false);
        let mut draw = true;
        api.keep_screen_on(true);
        loop {
            motor.update();
            let now = api.now();
            if time_up(api) || now.wrapping_sub(used) >= ALONE_MS {
                return End::Over;
            }
            if core::mem::take(&mut fresh) {
                count = watch::count(t) as i32;
                at = at.min(count - 1).max(0);
                for (i, to) in (at - NEAR as i32 / 2..).zip(near.iter_mut()) {
                    watch::entry(t, i, to);
                }
                draw = true;
            }
            let ms = now.wrapping_sub(since);
            #[cfg(wp2_sim)]
            {
                SIM_NOW.store(now, Ordering::Relaxed);
                if stage == Some(Stage::Calling) && ms > 700 && phone::on_call() {
                    return End::Over;
                }
            }
            if stage == Some(Stage::Calling) && ms > QUIET_MS {
                (stage, since) = (Some(Stage::Failed), now);
                continue;
            }
            let left = MOVE_MS.saturating_sub(ms) as i32;
            let off = from * left / MOVE_MS as i32 * left / MOVE_MS as i32;
            if core::mem::take(&mut draw) {
                rows(api, (0, view::SCREEN), |line, y| match stage {
                    Some(s) => calls::stage_row(line, y, s, &chosen, ms),
                    None if pad => calls::pad_row(line, y, &chosen.number, held),
                    None => List { contacts: which == tools::CONTACTS, near, at, count, off }.row(line, y),
                });
                if stage.map_or(off != 0, |s| s == Stage::Calling || ms <= corelook::OPEN_MS) {
                    draw = true;
                }
            }
            let wait = if draw { 5 } else if held == Some(b'0') { 50 } else { 1000 };
            let e = phone::event(api, motor.wait().map_or(wait, |w| w.min(wait)));
            if held == Some(b'0') && !plus && api.now().wrapping_sub(since) >= PLUS_MS {
                plus = true;
                chosen.number.push(b'+');
                motor.play(TICK);
                draw = true;
            }
            let Some(e) = e else { continue };
            used = api.now();
            let mut by = 0;
            match e.kind {
                PAUSE | RESUME | AOD | ALARM => return End::Other(e),
                BUTTON if stage.is_none() => return End::Back,
                CROWN if stage.is_none() && !pad && off == 0 => by = -(e.delta.signum() as i32),
                TOUCH_DOWN => {
                    down = Some((e.x as i32, e.y as i32));
                    if pad && stage.is_none() {
                        held = calls::key(e.x as i32, e.y as i32);
                        if held.is_some() {
                            (since, plus, draw) = (used, false, true);
                            motor.play(TICK);
                        }
                    }
                    continue;
                }
                TOUCH_UP | BUTTON => {
                    let spot = down.take();
                    if e.kind == TOUCH_UP && spot.is_none() {
                        continue;
                    }
                    let (x, y) = spot.unwrap_or((0, 0));
                    if let Some(s) = stage {
                        let call = e.kind == TOUCH_UP && s == Stage::Ask && calls::on_call(x, y) && calls::on_call(e.x as i32, e.y as i32);
                        // beside the way back nothing happens, before and while it calls
                        if e.kind == TOUCH_UP && !call && !calls::on_close(x, y, 384) && matches!(s, Stage::Ask | Stage::Calling) {
                            continue;
                        }
                        motor.play(TICK);
                        (stage, since, from, fresh, draw) = (None, used, 0, !pad, true);
                        if call {
                            // SAFETY: one app thread, and the watch has long read the number of the call before
                            let n = unsafe { &mut *core::ptr::addr_of_mut!(CALLED) };
                            *n = chosen.number;
                            stage = Some(if !watch::connected() { Stage::NoPhone } else if n.fits() && watch::dial(n) { Stage::Calling } else { Stage::Failed });
                        }
                        continue;
                    }
                    if pad {
                        let k = held.take();
                        draw = true;
                        if k.is_none() || plus || calls::key(e.x as i32, e.y as i32) != k {
                            continue; // it slid off, or was the +
                        }
                        match k.unwrap_or(0) {
                            b'C' if chosen.number.fits() => (stage, since) = (Some(Stage::Ask), used),
                            b'C' => {}
                            b'X' if chosen.number.bytes().is_empty() => return End::Back,
                            b'X' => chosen.number.pop(),
                            k => chosen.number.push(k),
                        }
                        continue;
                    }
                    let moved = y - e.y as i32;
                    if moved.abs() > 30 {
                        by = if moved.abs() < 60 { moved.signum() } else { (moved / 60).clamp(-3, 3) };
                    } else if calls::on_close(x, y, calls::CLOSE.1) {
                        motor.play(TICK);
                        return End::Back;
                    } else {
                        by = calls::tapped(y).unwrap_or(0);
                        if let (Some(0), Some(e)) = (calls::tapped(y), &near[NEAR / 2]) {
                            motor.play(TICK);
                            (chosen, stage, since, draw) = (*e, Some(Stage::Ask), used, true);
                        }
                    }
                }
                _ => {}
            }
            let to = (at + by).clamp(0, (count - 1).max(0));
            if to != at {
                motor.play(TICK);
                (from, since, at, fresh) = ((to - at) * 256, used, to, true);
            }
        }
    }

    fn keep(form: usize, volume: u8, built: u8, bright: u8) -> [u8; KEPT] {
        let mut b = [0; KEPT];
        b[..MARK].copy_from_slice(&with_primed(encode(form, volume, built, bright), PRIMED.load(Ordering::Relaxed)));
        b[MARK] = OURS | NEWER | NEWEST;
        b[MARK + 1..][..settings::KEPT].copy_from_slice(&settings::kept()[..settings::KEPT]);
        for (to, due) in b[BASE - 9..BASE - 1].chunks_exact_mut(4).zip(&DUE) {
            to.copy_from_slice(&due.load(Ordering::Relaxed).to_le_bytes());
        }
        b[BASE - 1] = TRIED.load(Ordering::Relaxed) | settings::top_bits();
        b[BASE..].copy_from_slice(&TIMER.load(Ordering::Relaxed).to_le_bytes());
        b
    }

    /// The motor, unless the vibration is switched off.
    struct Buzz(Motor);

    impl Buzz {
        fn play(&mut self, p: Pattern) {
            if settings::on(settings::BUZZ) {
                self.0.play(p);
            }
        }
        fn update(&mut self) {
            self.0.update();
        }
        fn wait(&self) -> Option<u32> {
            self.0.wait()
        }
        fn off(&mut self) {
            self.0.off();
        }
    }

    /// How long the settings stay without a touch, and how long the finger rests on the default face to get there.
    const MENU_MS: u32 = 20_000;
    const MENU_HOLD_MS: u32 = 2000;

    /// The minute on the default face, whoever drew it.
    /// The default face is dimmed so long after the last touch.
    const DIM_MS: u32 = 20_000;
    static DRAWN: AtomicU8 = AtomicU8::new(u8::MAX);

    /// What of a living alien is on screen; MAX: something else.
    static SCENE: AtomicU32 = AtomicU32::new(u32::MAX);

    fn face(api: &'static Api, m: &Model, ambient: bool) {
        if !ambient && m.form != 0 && view::lives(m.form) {
            // straight into its animation: its plain picture would flash up in between
            let look = Look::new(m.form, api.now().wrapping_sub(m.since), is_night(api.time().map_or(12, |t| t.hour)));
            SCENE.store(look.scene(), Ordering::Relaxed);
            return rows(api, (0, view::SCREEN), |line, y| look.row(line, y));
        }
        SCENE.store(u32::MAX, Ordering::Relaxed);
        let mut buf = [0; 5];
        let (text, second, _) = now_text(api, &mut buf);
        if !ambient && view::bare(m.form) {
            let clock = LIVE && m.form == 0;
            let info = info(api);
            DRAWN.store(api.time().map_or(0, |t| t.minute), Ordering::Relaxed);
            return rows(api, (0, view::SCREEN), |line, y| {
                view::face_row(line, y, m.form);
                if clock {
                    view::clock_row(line, y, text, &info);
                }
            });
        }
        if ambient {
            DRAWN.store(api.time().map_or(0, |t| t.minute), Ordering::Relaxed);
        }
        if ambient && OUTLINE && view::bare(0) {
            let (info, minute) = (info(api), DRAWN.load(Ordering::Relaxed));
            return rows(api, (0, view::SCREEN), |line, y| view::ambient_row(line, y, minute, text, &info));
        }
        let mut screen = Dimmed(api);
        if ambient { view::ambient(&mut screen, text) } else { view::face(&mut screen, m.form, text, second) }
        api.show();
    }

    /// On so many of the last pictures the alien comes up: animations slow down there, and without it they seem to hang.
    const RISE: usize = (OPENING.len() - LEAD) * 9 / 20;

    /// Picture `at` of the opening animation. On the first ones the default face's clock fades away, on the last ones `alien` appears.
    fn frame(api: &'static Api, at: usize, alien: usize) {
        let risen = (at + 1 + RISE).saturating_sub(OPENING.len()) as u32 * 32 / RISE.max(1) as u32;
        let mut buf = [0; 5];
        let fading = LIVE && at < LEAD;
        let (text, live) = if fading { (now_text(api, &mut buf).0, Some(info(api))) } else { ("", None) };
        rows(api, (0, view::SCREEN), |line, y| {
            view::outline_row(line, y, OPENING[at], OPENING_INKS[at]);
            if risen > 0 {
                view::rising_row(line, y, alien, risen, OPENING_INKS[at]);
            }
            if let Some(info) = &live {
                view::fading_clock_row(line, y, text, info, (at as u32 + 1) * 32 / (LEAD as u32 + 1));
            }
        });
    }

    /// Does the opening animation play backwards from the picker, with `pick` on screen, to the face now?
    fn closes(m: &Model, pick: usize) -> bool {
        m.mode == Mode::Face && m.form == 0 && !m.charging && view::bare(0) && view::on_slate(pick) && !OPENING.is_empty()
    }

    /// When an animation starts: now, or as if a while ago if it turns the other one around halfway.
    fn turned(other: Option<(u32, usize)>, now: u32) -> u32 {
        other.map_or(now, |(since, _)| now.wrapping_sub(OPENING_MS.saturating_sub(now.wrapping_sub(since))))
    }

    fn main(api: &'static Api) -> i32 {
        cmf_wp2_app::lend_file_buffer(&mut ram().file);
        chill::lend(&mut ram().work);
        crate::shapes::from(|at, to| match unsafe { API.load(Ordering::Relaxed).as_ref() } {
            Some(api) => api.file_read(ALIEN_FILES[3].0, at as usize, to).max(0) as usize,
            None => 0,
        });
        api.status_bar(false); // the face shows the time itself
        // Opened as an app, the crown press is ours (picker, back) and only EXIT APP in the settings leaves. As the watch face the firmware
        // keeps the press for the app list; it never arrives here.
        api.own_back(!api.on_page());
        api.swipe_back(false);
        api.touch_moves(true); // to tell a swipe from a tap; an older loader refuses, then the lift has to do
        let mut touch = Touch::default();
        let mut screen = Dimmed(api);
        let mut motor = Buzz(Motor::new(api)); // off when dropped
        let mut blob = [0u8; KEPT];
        let n = api.load(&mut blob).clamp(0, KEPT as i32) as usize;
        // built before the settings, or with others
        if n >= BASE && blob[MARK] & NEWEST != 0 {
            settings::load(&blob[MARK + 1..][..settings::KEPT]);
            for (from, due) in blob[BASE - 9..BASE - 1].chunks_exact(4).zip(&DUE) {
                due.store(u32::from_le_bytes([from[0], from[1], from[2], from[3]]), Ordering::Relaxed);
            }
            TRIED.store(blob[BASE - 1] & 31, Ordering::Relaxed);
            settings::load_top(blob[BASE - 1]);
            // the timer went on while the app was closed; one that ended long ago is forgotten
            let ends = u32::from_le_bytes([blob[BASE], blob[BASE + 1], blob[BASE + 2], blob[BASE + 3]]);
            let now = seconds(&api.time().unwrap_or_default());
            TIMER.store(if n == KEPT && ends + 600 > now && ends < now + 3 * 3600 { ends } else { 0 }, Ordering::Relaxed);
        } else if n > MARK + 9 && blob[MARK] & NEWER != 0 {
            settings::load(&blob[MARK + 1..][..9]);
        } else if n > MARK + 7 && blob[MARK] & OURS != 0 {
            settings::load(&blob[MARK + 1..][..7]); // what came after those was empty there, not chosen
        }
        let (form, volume, mut bright) = decode(&blob[..n.min(7)], VOLUME);
        PRIMED.store(BOOM && is_primed(&blob[..n.min(7)]), Ordering::Relaxed);
        let form = if api.on_page() { form } else { 0 }; // opened as an app, it starts at the default face
        darken(bright);
        // the first of the aliens' files that is not there
        let absent = ALIEN_IDS.iter().zip(&ALIEN_FILES).find(|&(&id, f)| id != 0 && !has_sounds(api, f.1, id)).map(|(_, f)| f.2);
        let mut player = Player { api, voice: None, then: None, from: 0, to: 0, open: false, volume, stored: has_sounds(api, "sounds.id", SOUND_ID), aliens: absent.is_none() };
        let mut menu: Option<Dial> = None; // the tools, or the settings among them
        let mut kit = Tools::new();
        let mut rub = Rub::default(); // a finger along the ring is the next alien
        let mut touched = api.now().wrapping_sub(5000); // when a finger was last on the glass
        let mut spot = (0, 0); // where the finger came down on them
        let mut pressed: Option<u32> = None; // since when a finger rests that came down on the default face
        let mut m = Model::new(form.min(FORMS.len() - 1), FORMS.len());
        m.since = api.now();
        (m.select, m.animate) = (SELECT, ANIMATE);
        let (mut ambient, mut asleep) = (false, false);
        let mut slide: Option<Slide> = None;
        let mut opening: Option<(u32, usize)> = None; // since when, and the picture on screen
        let mut closing: Option<(u32, usize)> = None; // the same backwards, from the picker to the default face
        let mut bomb: Option<u32> = None; // the self-destruct prank, since when
        let mut secret = boom::Secret::default(); // the crown's move that arms it
        let mut leaving = 0; // the alien it takes away
        let (mut stood, mut lit) = (0, 0); // how long the selected alien was there, and how bright its eyes are
        let mut heart = u32::MAX; // which of its buzzes was the last
        let mut slam = Slam::default(); // a hit on the watch selects like a tap
        let mut feels = false; // does the motion sensor report?
        let mut rim = Rim::default(); // a finger around the edge
        let mut pair = Pair::default(); // the palm on the screen and the jolt, only together a slam
        let mut chosen = (0, false); // what was on screen at the tap, and whether it was the picker
        let mut ready = false; // has the sound for red to green started?
        let mut cooled = false; // is the red face after an alien drawn?
        let mut tinted = 0; // how much of the colour is on screen
        let mut pulsed = None; // the red blink the motor has marked
        let mut held = false; // is the screen kept on?
        let mut shown = (0u8, -1i32); // minute and second on screen
        {
            let missing = if SOUND_ID != 0 && !player.stored { "SOUNDS FILE" } else { absent.unwrap_or("") };
            if !missing.is_empty() {
                // else the cooldown would only beep, and nobody would know why
                rows(api, (0, view::SCREEN), |line, y| {
                    line.fill(0);
                    view::large(line, y, 130, if missing == ALIEN_FILES[3].2 { "NO ALIENS" } else { "NO SOUNDS" });
                    view::small(line, y, 215, "INSTALL THE");
                    view::small(line, y, 250, missing);
                    view::small(line, y, 330, "TAP TO GO ON");
                });
                let from = api.now();
                loop {
                    let left = 8000u32.saturating_sub(api.now().wrapping_sub(from));
                    match api.event(left) {
                        Some(e) if matches!(e.kind, BUTTON | TOUCH_UP) => break,
                        Some(_) if left > 0 => {}
                        _ => break,
                    }
                }
                m.since = api.now();
            }
            face(api, &m, false);
        }
        let started = api.now();
        phone::known();
        // since when we are covered, and when to look for a pop-up of the watch next
        let (mut covered, mut peek) = (0, 0);
        let (mut used, mut rests) = (api.now(), false);
        let mut taken: Option<u32> = None; // when a pop-up was taken away while we were covered
        let mut waiting = [false; 2]; // the reminders that wait for a quiet moment
        let mut carried: Option<Event> = None; // what ended the last one
        let mut by_alarm = false; // did the watch open the app for it?
        {
            let t = api.time().unwrap_or_default();
            for which in [0, MED] {
                match water::left(DUE[which].load(Ordering::Relaxed), &t, which == MED) {
                    Left::Go if wanted(which) => {}
                    Left::Missed if wanted(which) => waiting[which] = true,
                    _ => {
                        TRIED.fetch_and(if which == MED { 0 } else { u8::MAX }, Ordering::Relaxed);
                        plan(api, which, None);
                    }
                }
            }
            if waiting == [false; 2] && !time_up(api) {
                arm(api); // a restart of the watch forgets it
            }
            api.save(&keep(m.form, player.volume, VOLUME, bright));
        }
        let mut woke = api.now();
        let mut dimmed = 0;
        loop {
            motor.update();
            player.pump();
            if m.mode != Mode::Pick {
                opening = None;
            }
            if m.mode != Mode::Face || asleep || ambient {
                closing = None;
            }
            let now = api.now();
            let age = now.wrapping_sub(m.since);
            let resting = matches!(m.mode, Mode::Face | Mode::Pick) && !m.charging && !asleep && !ambient && bomb.is_none()
                && menu.is_none() && slide.is_none() && opening.is_none() && closing.is_none() && player.voice.is_none() && !phone::on_call();
            if let (true, Some(which)) = (resting, if time_up(api) { Some(TIME_UP) } else { [MED, 0].into_iter().find(|&w| waiting[w]) }) {
                if which == TIME_UP {
                    TIMER.store(0, Ordering::Relaxed);
                    arm(api);
                } else {
                    waiting[which] = false;
                }
                // the medicine without an answer comes again, for an hour
                let tried = TRIED.load(Ordering::Relaxed);
                let last = tried >= water::TRIES;
                if which == MED {
                    TRIED.store(if last { 0 } else { tried + 1 }, Ordering::Relaxed);
                }
                if which != TIME_UP {
                    plan(api, which, (which == MED && !last).then_some(water::AGAIN));
                }
                api.save(&keep(m.form, player.volume, VOLUME, bright)); // before: the app can be ended while it shows
                touch.cancel();
                pressed = None;
                let fresh = api.now().wrapping_sub(started) < 1500; // else the app was open already and stays
                let seen = remind(api, &mut motor, &mut player, which);
                if let Some(minutes) = seen.answer {
                    TRIED.store(0, Ordering::Relaxed);
                    plan(api, MED, Some(minutes).filter(|&m| m > 0));
                    api.save(&keep(m.form, player.volume, VOLUME, bright));
                    motor.play(TICK);
                }
                if (seen.alarmed && fresh || by_alarm) && seen.other.is_none() && waiting == [false; 2] && !api.on_page() {
                    api.keep_screen_on(false);
                    return 0; // the watch had only opened the app for this
                }
                by_alarm &= waiting != [false; 2];
                (carried, held) = (seen.other, true);
                m.since = api.now().wrapping_sub(age); // the alien's time stood still
                SCENE.store(u32::MAX, Ordering::Relaxed);
                if m.mode == Mode::Pick {
                    scene(api, (0, view::SCREEN), &[(m.pick, 0)]);
                } else {
                    face(api, &m, false);
                }
                continue;
            }
            if asleep && now.wrapping_sub(peek) as i32 >= 0 {
                if taken.is_some_and(|at| now.wrapping_sub(at) >= 1200) {
                    // another screen of the watch covers us
                    taken = None;
                    phone::back();
                }
                if phone::take(taken.is_some()) {
                    taken = taken.or(Some(now)); // RESUME follows
                }
                // with the panel dark no event tells of it; a taken one gets a moment to close
                peek = now + if taken.is_some() { 250 } else if now.wrapping_sub(covered) < 2000 { 20 } else { 200 };
            }
            if !asleep && !ambient && carried.is_none() && phone::call(now).is_some() {
                touch.cancel();
                player.stop();
                (pressed, rests, bomb, menu, slide) = (None, false, None, None, None);
                m.settle();
                carried = talking(api, &mut motor, bright);
                (used, held) = (api.now(), true);
                face(api, &m, false);
                continue;
            }
            let mut buf = [0; 5];
            let (text, second, to_second) = now_text(api, &mut buf);
            let at_rest = m.mode == Mode::Face && m.form == 0 && !m.charging && view::bare(0) && !asleep && !ambient && menu.is_none() && closing.is_none() && bomb.is_none();
            // a message is shown on the default face only, and waits for it
            if let Some(n) = if at_rest && pressed.is_none() { phone::note().filter(|_| settings::on(settings::MESSAGES)) } else { None } {
                touch.cancel();
                if core::mem::take(&mut rests) {
                    darken(bright);
                }
                (carried, held) = (notice(api, &mut motor, &n), true);
                used = api.now();
                face(api, &m, false);
                continue;
            }
            // the charger's screen comes with the charger, and again when nobody uses the clock
            if at_rest && pressed.is_none() && (phone::plugged() || !rests && now.wrapping_sub(used) >= DIM_MS) && power(api).is_some() {
                touch.cancel();
                rests = false;
                (carried, held) = (charge(api, &mut motor, bright), settings::on(settings::SCREEN));
                used = api.now();
                face(api, &m, false);
                continue;
            }
            if at_rest && touch.held(now) {
                motor.play(TICK);
                // what the phone plays comes before the menu
                if phone::song().playing {
                    let end = tool(api, &mut motor, tools::MUSIC, &mut kit, pressed.take(), &|| ());
                    darken(bright);
                    held = true;
                    touch.cancel();
                    match end {
                        End::Back | End::Held => {}
                        End::Over => {
                            face(api, &m, false);
                            continue;
                        }
                        End::Other(e) => {
                            carried = Some(e);
                            face(api, &m, false);
                            continue;
                        }
                    }
                }
                (pressed, menu) = (None, Some(Dial::tools(tools::VOLUME, player.volume, api.now())));
                motor.play(SHIFT);
                continue;
            }
            let hits = settings::on(settings::HIT);
            let rubs = settings::level(settings::RUB);
            // the motion sensor only while an alien can be chosen; an older loader refuses, then only a tap selects
            let choosing = m.mode == Mode::Pick && (hits || rubs > 0) && !asleep && !ambient;
            if choosing != feels && !asleep {
                feels = choosing;
                slam.forget();
                if feels {
                    rub = Rub::default();
                }
                pair = Pair::default();
                api.accelerometer(feels);
            }
            // the screen stays on through the animations and the red cooldown
            let hold = !asleep && !ambient && (settings::on(settings::SCREEN) || menu.is_some() || bomb.is_some() || m.awake(now) || m.charging || matches!(m.mode, Mode::Shift | Mode::Drop));
            // a screen that never goes off is dimmed when nobody uses it: for the battery, and so that nothing burns in
            let idle = now.wrapping_sub(used);
            if at_rest && !rests && idle >= DIM_MS && settings::on(settings::SCREEN) {
                rests = true;
                darken((bright / 2).max(15));
                face(api, &m, false);
            }
            if hold != held {
                held = hold;
                api.keep_screen_on(hold);
            }
            let left = match m.mode {
                _ if asleep => u32::MAX,
                _ if ambient => to_second + 1000 * (59 - second.clamp(0, 59)) as u32,
                _ if closing.is_some() => 5,
                Mode::Face if m.charging && cooled && age < cool_ms() => cool_ms() - age, // the red stands still
                Mode::Face if m.charging => FRAME_MS,
                Mode::Face if m.form == 0 && view::bare(0) && LIVE => to_second + 1000 * (59 - second.clamp(0, 59)) as u32,
                Mode::Face if m.form == 0 && view::bare(0) => u32::MAX,
                Mode::Face if m.form == 0 => to_second,
                Mode::Face if view::bare(m.form) => rest_ms().saturating_sub(age),
                Mode::Face => to_second.min(rest_ms().saturating_sub(age)),
                Mode::Pick if slide.is_some() || opening.is_some() => 5,
                Mode::Pick => m.pick_ms().saturating_sub(age),
                Mode::Shift | Mode::Drop => FRAME_MS,
            };
            let left = match &menu {
                Some(d) if !asleep && !ambient => if d.moving() { 5 } else { MENU_MS.saturating_sub(now.wrapping_sub(d.used)) },
                _ => left,
            };
            let left = if at_rest { touch.until_held(now).map_or(left, |t| left.min(t)) } else { left };
            let left = if m.form != 0 && m.awake(now) { left.min(AWAKE_MS.saturating_sub(age).max(1)) } else { left };
            let living = m.mode == Mode::Face && view::lives(m.form) && !asleep && !ambient;
            let left = if bomb.is_some() || living { left.min(FRAME_MS) } else { left };
            let left = if player.voice.is_some() { left.min(FRAME_MS) } else { left };
            // the time the last picture took is part of the wait, but the watch needs a moment to show it
            let left = if left == FRAME_MS { if living { LIVING_MS } else { FRAME_MS }.saturating_sub(api.now().wrapping_sub(woke)).max(5) } else { left };
            let left = if at_rest && !rests { left.min(DIM_MS.saturating_sub(idle).max(5)) } else { left };
            let left = if asleep { left.min(peek.saturating_sub(api.now()).max(5)) } else { left };
            // the back swipe is off; only between the aliens it goes to the one before
            api.swipe_back(m.mode == Mode::Pick && menu.is_none() && !asleep && settings::on(settings::SWIPE));
            let event = carried.take().or_else(|| phone::event(api, motor.wait().map_or(left, |w| w.min(left))));
            api.swipe_back(false);
            woke = api.now();
            if event.as_ref().is_some_and(|e| e.kind != MOTION) {
                used = woke;
                if core::mem::take(&mut rests) {
                    darken(bright);
                    face(api, &m, false);
                    // the first touch or press only lights the clock up; without its start, the finger's lift is no tap
                    if event.as_ref().is_some_and(|e| matches!(e.kind, TOUCH_DOWN | BUTTON)) {
                        continue;
                    }
                }
            }
            if event.as_ref().is_some_and(|e| e.kind == ALARM) {
                let now = api.time().map_or(0, |t| water::stamp(&t));
                for which in [0, MED] {
                    let due = DUE[which].load(Ordering::Relaxed);
                    waiting[which] |= wanted(which) && due != 0 && due <= now + 1;
                }
                #[cfg(wp2_sim)] // the simulator's alarm comes when it is asked for: a message, the charger, water and medicine in turns
                if waiting == [false; 2] && !time_up(api) {
                    static TURN: AtomicU8 = AtomicU8::new(0);
                    match TURN.fetch_add(1, Ordering::Relaxed) as usize % 4 {
                        0 => {
                            phone::comes();
                            continue;
                        }
                        1 => {
                            SHOWS_CHARGER.store(true, Ordering::Relaxed);
                            phone::plug();
                            continue;
                        }
                        i => waiting[i - 2] = true,
                    }
                }
                if waiting == [false; 2] && !time_up(api) {
                    arm(api); // it was shown already, or the clock was moved
                }
                by_alarm = woke.wrapping_sub(started) < 1500;
                continue;
            }
            if let Some(e) = event {
                let now = api.now();
                let picking = m.mode == Mode::Pick;
                match e.kind {
                    TOUCH_DOWN => pressed = at_rest.then_some(now),
                    TOUCH_UP | CROWN | PAUSE | AOD => pressed = None,
                    _ => {}
                }
                let on_rim = picking && e.kind == TOUCH_DOWN && Rim::on(e.x, e.y);
                if e.kind == TOUCH_DOWN && !on_rim {
                    pair.palm = Some(now);
                }
                // a finger around the edge or across the screen goes both ways
                let mut step = 0;
                if e.kind == TOUCH_DOWN {
                    rim.down(e.x, e.y);
                }
                if e.kind == TOUCH_MOVE {
                    touch.moved(e.x, e.y);
                    if picking && opening.is_none() {
                        step = rim.moved(e.x, e.y);
                    }
                }
                if e.kind == TOUCH_UP && picking && opening.is_none() {
                    step = rim.lifted(e.x, e.y);
                    if step != 0 {
                        touch.cancel();
                    }
                }
                // the watch took the finger for its back swipe: to the right is the alien before
                if e.kind == BUTTON && e.x == FROM_SWIPE && picking && !rim.spun && settings::on(settings::SWIPE) {
                    (rim.spun, step) = (true, -1);
                }
                if let (MOTION, Some(b)) = (e.kind, api.motion()) {
                    if hits && slam.jump(b.samples().iter().map(|s| s.accel)) >= HARD {
                        pair.jolt = Some(now);
                    }
                    // our own buzz and sound, and a finger on the glass, shake the watch too
                    if !picking || now.wrapping_sub(touched) < 500 || now.wrapping_sub(m.since) < HUSH_MS || player.voice.is_some() || slide.is_some() || opening.is_some() {
                        rub.hush();
                    } else if rubs > 0 {
                        for s in b.samples() {
                            step |= rub.feed(s.accel, rubs) as i16;
                        }
                    }
                }
                if matches!(e.kind, TOUCH_DOWN | TOUCH_MOVE | TOUCH_UP | CROWN) {
                    touched = now;
                }
                let slammed = hits && feels && matches!(e.kind, MOTION | TOUCH_DOWN) && pair.met(now) && now.wrapping_sub(m.since) >= HUSH_MS && slide.is_none();
                if slammed {
                    pair = Pair::default();
                    touch.cancel(); // lifting the palm is no tap
                }
                match e.kind {
                    CROWN | TOUCH_DOWN | TOUCH_MOVE | TOUCH_UP | BUTTON if menu.is_some() => {
                        let d = menu.as_mut().unwrap();
                        let did = match e.kind {
                            CROWN => d.crown(e.delta, now),
                            BUTTON => d.press(None, now),
                            TOUCH_UP if touch.up(now) => d.press(Some(spot), now),
                            TOUCH_DOWN => {
                                touch.down(e.x, e.y, now);
                                spot = (e.x as i32, e.y as i32);
                                dial::Did::Nothing
                            }
                            _ => dial::Did::Nothing,
                        };
                        match did {
                            dial::Did::Bright(v) => {
                                bright = v;
                                darken(bright);
                            }
                            dial::Did::Loud(v) => {
                                player.volume = v;
                                player.play(Sound::AlienChange); // so loud
                            }
                            dial::Did::Closed => {
                                api.save(&keep(m.form, player.volume, VOLUME, bright));
                            }
                            dial::Did::Changed(i @ settings::WATER..=settings::MEDS) => plan(api, i - settings::WATER, None),
                            _ => {}
                        }
                        if !matches!(did, dial::Did::Nothing | dial::Did::Loud(_)) {
                            motor.play(TICK);
                        }
                        match did {
                            // the settings and the calls lead back to the tools
                            dial::Did::Leave if d.back.is_some() => {
                                let to = d.back.unwrap_or(0);
                                api.save(&keep(m.form, player.volume, VOLUME, bright));
                                menu = Some(Dial::tools(to, player.volume, now));
                            }
                            dial::Did::Tool(tools::SETTINGS) => menu = Some(Dial::new(bright, now)),
                            // the only way out; from the watch's face that is the crown's press
                            dial::Did::Tool(tools::LEAVE) if !api.on_page() => {
                                api.save(&keep(m.form, player.volume, VOLUME, bright));
                                return 0;
                            }
                            dial::Did::Tool(tools::LEAVE) | dial::Did::Leave => {
                                menu = None;
                                face(api, &m, false);
                            }
                            dial::Did::Tool(tools::CALLS) => menu = Some(Dial::calls(now)),
                            dial::Did::Tool(which) => {
                                let save = || {
                                    arm(api);
                                    api.save(&keep(m.form, player.volume, VOLUME, bright));
                                };
                                let end = if which == tools::MAPS { maps(api, &mut motor) } else if (tools::CONTACTS..=tools::RECENT).contains(&which) { calling(api, &mut motor, which) } else { tool(api, &mut motor, which, &mut kit, None, &save) };
                                darken(bright);
                                held = true;
                                menu = None;
                                match end {
                                    End::Back if (tools::CONTACTS..=tools::RECENT).contains(&which) => menu = Some(Dial::calls(api.now())),
                                    End::Back => menu = Some(Dial::tools(which, player.volume, api.now())),
                                    End::Over | End::Held => face(api, &m, false),
                                    End::Other(e) => {
                                        carried = Some(e);
                                        face(api, &m, false);
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                    BUTTON if e.x == FROM_SWIPE && step == 0 => {} // no way back
                    // the secret move on the default face or an alien: only the wearer feels that it is armed (two) or off (one long)
                    CROWN if BOOM && (at_rest || m.mode == Mode::Face && m.form != 0 && !asleep && !ambient) => {
                        if secret.turned(e.delta as i32, now) {
                            let primed = !PRIMED.load(Ordering::Relaxed);
                            PRIMED.store(primed, Ordering::Relaxed);
                            api.save(&keep(m.form, player.volume, VOLUME, bright));
                            motor.0.play(if primed { ARMED } else { UNARMED }); // the only sign there is
                        }
                    }
                    // only the crown stops the countdown; a tap closes the joke
                    CROWN | TOUCH_DOWN | TOUCH_MOVE | TOUCH_UP | BUTTON if bomb.is_some() => {
                        match e.kind {
                            TOUCH_DOWN => touch.down(e.x, e.y, now),
                            _ => {}
                        }
                        let joke = bomb.is_some_and(|b| now.wrapping_sub(b) >= boom::COUNT_MS + boom::BANG_MS);
                        if e.kind == BUTTON || e.kind == TOUCH_UP && touch.up(now) && joke {
                            bomb = None;
                            motor.off();
                            player.stop();
                            m.since = now;
                            face(api, &m, false);
                        }
                    }
                    TOUCH_DOWN if !slammed => {
                        if !on_rim {
                            touch.down(e.x, e.y, now); // the finger's own lifting is no tap
                        }
                    }
                    TOUCH_MOVE if step == 0 => {}
                    PAUSE | RESUME => {
                        asleep = e.kind == PAUSE;
                        (covered, peek, taken) = (now, now, None);
                        bomb = None;
                        menu = None;
                        slide = None;
                        touch.cancel();
                        motor.off();
                        player.stop();
                        m.settle();
                        api.save(&keep(m.form, player.volume, VOLUME, bright));
                        if !asleep {
                            arm(api);
                            face(api, &m, ambient);
                        }
                    }
                    AOD => {
                        ambient = e.delta != 0;
                        bomb = None;
                        darken(if ambient { 100 } else { bright }); // the always-on screen is dim already
                        if menu.take().is_some() {
                            api.save(&keep(m.form, player.volume, VOLUME, bright));
                        }
                        touch.cancel();
                        slide = None;
                        motor.off();
                        player.stop();
                        m.settle();
                        face(api, &m, ambient);
                    }
                    CROWN | TOUCH_UP | BUTTON | MOTION | TOUCH_DOWN | TOUCH_MOVE if !asleep && !ambient && (e.kind != MOTION || slammed || step != 0) => {
                        let picking = m.mode == Mode::Pick;
                        let before = if picking { m.pick } else { m.form };
                        match match e.kind {
                            CROWN => m.crown(e.delta.saturating_neg(), now), // up, -1, is the next alien: the user's choice
                            _ if step != 0 && !slammed => m.dial(step, now),
                            BUTTON => m.press(now),
                            _ if (slammed || touch.up(now)) && opening.is_none_or(|(_, on)| on < OPENING.len() && on + 3 >= OPENING.len()) => m.tap(now), // no choice before the alien is there
                            _ => Did::Nothing,
                        } {
                            Did::Stepped => {
                                motor.play(TICK);
                                player.play(Sound::AlienChange);
                                if view::on_slate(m.pick) {
                                    // after selecting, the uploaded picture is on screen, not the alien
                                    let old = (view::on_slate(before) && (picking || !view::turns(before))).then_some(before);
                                    slide = old.map(|old| Slide { old, new: m.pick, dir: if e.kind == CROWN { -e.delta.signum() as i32 } else { step as i32 }, since: now });
                                    let whole = opening.take().is_some(); // the slide only paints the aliens' rows
                                    if slide.is_none() && before == 0 && !OPENING.is_empty() {
                                        crate::shapes::ready(m.pick);
                                        opening = Some((turned(closing.take(), now), usize::MAX));
                                    } else if slide.is_none() || whole {
                                        scene(api, (0, view::SCREEN), &[(m.pick, 0)]);
                                    }
                                } else {
                                    let covered = if picking { FORMS[before].full } else { view::bare(before) };
                                    if covered && !FORMS[m.pick].full {
                                        view::open(&mut screen, text);
                                    }
                                    view::pick(&mut screen, m.pick);
                                    api.show();
                                }
                            }
                            // the armed prank: the alien chosen never comes, the countdown does, and the clock after it
                            Did::Shifting if BOOM && PRIMED.swap(false, Ordering::Relaxed) => {
                                m.settle();
                                (m.form, m.pick) = (0, 0);
                                api.save(&keep(0, player.volume, VOLUME, bright)); // once
                                (slide, opening, closing) = (None, None, None);
                                touch.cancel();
                                bomb = Some(now);
                                (tinted, pulsed) = (u32::MAX, None);
                                player.play(Sound::Alarm);
                            }
                            Did::Shifting => {
                                (chosen, tinted) = ((before, picking), 0);
                                slide = None;
                                motor.play(SHIFT);
                                player.play(Sound::Shift(m.pick));
                                player.then = Some(Sound::Call(m.pick));
                                if !m.select {
                                    api.save(&keep(m.form, player.volume, VOLUME, bright));
                                    face(api, &m, false);
                                }
                            }
                            Did::Dropping => {
                                motor.play(TICK);
                                (chosen, tinted, pulsed) = ((before, false), 0, None); // the red grows out of the alien's screen
                                if m.animate {
                                    player.play(Sound::Cooldown);
                                } else {
                                    api.save(&keep(0, player.volume, VOLUME, bright));
                                    face(api, &m, false);
                                }
                            }
                            Did::Left => {
                                slide = None;
                                (cooled, ready) = (false, false); // the green spreads, with its sound
                                motor.play(TICK);
                                api.save(&keep(0, player.volume, VOLUME, bright));
                                if picking && closes(&m, before) {
                                    leaving = before;
                                    closing = Some((turned(opening.take(), now), usize::MAX));
                                } else if !(m.charging && view::bare(0)) {
                                    face(api, &m, false);
                                }
                            }
                            Did::Nothing => {}
                        }
                        if e.kind == CROWN {
                            m.drawn(api.now());
                        }
                    }
                    _ => {}
                }
                continue;
            }
            if asleep {
                continue;
            }
            let now = api.now();
            if let Some(d) = &mut menu {
                if d.due(now) {
                    // the strongest rub so far and its swing, to choose the level by
                    let look = d.look(now, Text::pair(rub.best.0 as u32, rub.best.1 as u32));
                    rows(api, (0, view::SCREEN), |line, y| look.row(line, y));
                    d.drawn(now, api.now());
                }
                if now.wrapping_sub(d.used) >= MENU_MS {
                    menu = None;
                    api.save(&keep(m.form, player.volume, VOLUME, bright));
                    face(api, &m, false);
                }
                continue;
            }
            if let Some(since) = bomb {
                let ms = now.wrapping_sub(since);
                if ms >= boom::END_MS {
                    bomb = None;
                    used = now; // the clock after it is not dimmed at once
                    m.since = now;
                    face(api, &m, false);
                    continue;
                }
                let joke = boom::COUNT_MS + boom::BANG_MS;
                let beat = if ms < boom::COUNT_MS { boom::beat(ms).0 } else if ms < joke { boom::COUNT_MS } else { joke };
                if pulsed != Some(beat) {
                    pulsed = Some(beat);
                    if beat == joke {
                        player.play(Sound::Joke);
                    } else {
                        motor.play(if beat < boom::COUNT_MS { BEAT } else { BANG });
                    }
                }
                if boom::look(ms) != tinted {
                    tinted = boom::look(ms);
                    rows(api, (0, view::SCREEN), |line, y| boom::row(line, y, ms));
                }
                continue;
            }
            let (was, before) = (m.mode, m.pick);
            if m.tick(now) {
                pulsed = None;
                slide = None;
                if m.mode == Mode::Drop {
                    (chosen, tinted) = ((m.form, false), 0);
                    if ambient {
                        m.settle(); // no animation on the always-on screen
                        api.save(&keep(0, player.volume, VOLUME, bright));
                    } else {
                        player.play(Sound::Cooldown);
                    }
                    continue;
                }
                if matches!(was, Mode::Drop | Mode::Pick) || (was == Mode::Face && !m.animate) {
                    api.save(&keep(0, player.volume, VOLUME, bright));
                }
                if m.charging && view::bare(0) && !ambient {
                    (cooled, ready) = (false, false); // the last red frame comes from the charge
                    continue;
                }
                if was == Mode::Shift {
                    api.save(&keep(m.form, player.volume, VOLUME, bright)); // at once: the app can be ended without notice
                }
                if was == Mode::Pick && !ambient && closes(&m, before) {
                    leaving = before;
                    closing = Some((now, usize::MAX));
                } else {
                    face(api, &m, ambient);
                }
                continue;
            }
            if living {
                stood = now.wrapping_sub(m.since);
                let look = Look::new(m.form, stood, is_night(api.time().map_or(12, |t| t.hour)));
                if SCENE.swap(look.scene(), Ordering::Relaxed) != look.scene() {
                    // the ring around him mostly stands still: only when the light goes out it changes too
                    let band = if look.dark() == dimmed { look.band() } else { (0, view::SCREEN) };
                    dimmed = look.dark();
                    rows(api, band, |line, y| look.row(line, y));
                } else if look.glow() != lit {
                    rows(api, look.eyes(), |line, y| look.row(line, y));
                }
                lit = look.glow();
                if heart != stood / HEART_MS {
                    heart = stood / HEART_MS;
                    motor.play(HEARTS[(m.form - 1) % HEARTS.len()]);
                }
                continue;
            }
            heart = u32::MAX;
            if let Some((since, on)) = closing {
                let at = (now.wrapping_sub(since) as usize * OPENING.len()) / OPENING_MS as usize;
                if at >= OPENING.len() {
                    closing = None;
                    face(api, &m, false);
                } else if at != on {
                    closing = Some((since, at));
                    frame(api, OPENING.len() - 1 - at, leaving);
                }
                continue;
            }
            match m.mode {
                Mode::Shift => {
                    let ms = now.wrapping_sub(m.since);
                    let u = view::tint(ms as i32, TINT_MS as i32, FADE_FROM_MS as i32, SHIFT_MS as i32);
                    if u != tinted {
                        tinted = u;
                        let look = Look::new(m.pick, 0, false);
                        rows(api, (0, view::SCREEN), |line, y| {
                            if ms < FADE_FROM_MS {
                                view::before_row(line, y, chosen.0, chosen.1);
                            } else if view::lives(m.pick) {
                                look.row(line, y);
                            } else {
                                view::after_row(line, y, m.pick);
                            }
                            view::cover(line, FLASH, u);
                        });
                    }
                }
                Mode::Drop => {
                    let ms = now.wrapping_sub(m.since);
                    let blinking = ms < BLINK_MS;
                    let melt = view::melt(ms, view::first_red(BLINK_MS));
                    let u = if let Some((dark, red)) = melt { 100 + dark + red } else if blinking { view::blink(ms, BLINK_MS) } else { 32 - ((ms - BLINK_MS).saturating_sub(FULL_MS) * 32 / CLEAR_MS).min(32) };
                    if blinking {
                        let nth = ms * (view::blinks(BLINK_MS) * 2 - 1) / BLINK_MS / 2;
                        if pulsed != Some(nth) {
                            pulsed = Some(nth);
                            motor.play(TICK);
                        }
                    }
                    if u != tinted {
                        tinted = u;
                        let look = Look::new(chosen.0, stood, is_night(api.time().map_or(12, |t| t.hour)));
                        rows(api, (0, view::SCREEN), |line, y| {
                            // the alien dims, the red glows up; the red picture shows from the first full red on
                            if let Some((dark, red)) = melt {
                                if view::lives(chosen.0) && !chosen.1 {
                                    look.row(line, y);
                                } else {
                                    view::before_row(line, y, chosen.0, chosen.1);
                                }
                                view::cover(line, 0, dark);
                                return view::cover(line, view::RED, red);
                            }
                            view::after_row(line, y, 0);
                            view::redden(line, 32);
                            view::cover(line, view::RED, u);
                        });
                    }
                }
                Mode::Face if m.charging && !ambient => {
                    let ms = now.wrapping_sub(m.since);
                    if ms >= cool_ms() && !ready {
                        ready = true;
                        player.play(Sound::Ready);
                    }
                    let u = ms.saturating_sub(cool_ms());
                    if view::bare(0) && (u != tinted || !cooled) {
                        let band = if cooled { view::wave_band(u, WAVE_MS) } else { (0, view::SCREEN) };
                        (tinted, cooled) = (u, true);
                        let mut buf = [0; 5];
                        let (text, _, _) = now_text(api, &mut buf);
                        let info = info(api);
                        rows(api, band, |line, y| {
                            view::wave_row(line, y, u, WAVE_MS, |line| {
                                view::face_row(line, y, 0);
                                if LIVE {
                                    view::clock_row(line, y, text, &info);
                                }
                            });
                        });
                    }
                }
                Mode::Face if view::bare(m.form) && !ambient => {
                    let minute = api.time().map_or(0, |t| t.minute);
                    if LIVE && m.form == 0 && DRAWN.load(Ordering::Relaxed) != minute {
                        face(api, &m, false);
                    }
                }
                Mode::Face => {
                    let mut buf = [0; 5];
                    let (text, second, _) = now_text(api, &mut buf);
                    let minute = api.time().map_or(0, |t| t.minute);
                    if ambient {
                        if DRAWN.load(Ordering::Relaxed) != minute {
                            face(api, &m, true);
                        }
                    } else if shown != (minute, second) {
                        if shown.0 != minute {
                            view::time(&mut screen, text, 0xFFFF);
                        }
                        view::rim(&mut screen, FORMS[m.form].accent, second + 1);
                        api.show();
                    }
                    shown = (minute, second);
                }
                Mode::Pick => {
                    if let Some((since, on)) = opening {
                        let at = (now.wrapping_sub(since) as usize * OPENING.len()) / OPENING_MS as usize;
                        if at >= OPENING.len() {
                            opening = None;
                            scene(api, (0, view::SCREEN), &[(m.pick, 0)]);
                        } else if at != on {
                            opening = Some((since, at));
                            frame(api, at, m.pick);
                        }
                    }
                    if let Some(s) = &slide {
                        let ms = now.wrapping_sub(s.since);
                        let (old, new) = view::slide(ms as i32, SLIDE_MS as i32, s.dir);
                        scene(api, view::BAND, &[(s.old, old), (s.new, new)]);
                        if ms >= SLIDE_MS {
                            slide = None;
                        }
                    }
                    if slide.is_none() && opening.is_none() {
                        // the ones beside it, before a turn asks for them
                        crate::shapes::ready(m.pick);
                        crate::shapes::ready(m.pick + 1);
                        crate::shapes::ready(m.pick.wrapping_sub(1));
                    }
                }
            }
        }
    }
}
