// Xenoshift: a watch face with six original alien forms. Turn the crown to choose an alien, tap to transform, tap again to go back.
#![cfg_attr(any(target_os = "none", wp2_sim), no_main, cfg_attr(target_os = "none", no_std))]

#[cfg_attr(not(any(target_os = "none", wp2_sim)), allow(dead_code))]
mod alive;
#[cfg_attr(not(any(target_os = "none", wp2_sim)), allow(dead_code))]
mod boom;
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
mod sprites;
#[cfg_attr(not(any(target_os = "none", wp2_sim)), allow(dead_code))]
#[cfg_attr(not(any(target_os = "none", wp2_sim)), allow(dead_code))]
mod slam;
#[cfg_attr(not(any(target_os = "none", wp2_sim)), allow(dead_code))]
mod view;

#[cfg(not(any(target_os = "none", wp2_sim)))]
fn main() {}

#[cfg(any(target_os = "none", wp2_sim))]
mod device {
    use core::sync::atomic::{AtomicBool, AtomicPtr, AtomicU8, AtomicU32, Ordering};
    use crate::logic::{WAVE_MS, COOL_MS, BLINK_MS, CLEAR_MS, FULL_MS, PICK_MS, Did, FADE_FROM_MS, TINT_MS, Mode, Model, Presses, AWAKE_MS, REST_MS, SHIFT_MS, Touch, TUNE_MS, Page, brighter, louder, Info, Text, clock, decode, encode, is_primed, with_primed};
    use crate::alive::{HEART_MS, HEARTS, Look, is_night};
    use crate::boom;
    use crate::chill;
    use crate::slam::{HUSH_MS, Pair, Slam};
    use crate::clips::{BOOM, SLAM, ANIMATE, CLOCK, INFO, OUTLINE, VOLUME, FLASH, SELECT, SOUND_ID, ALIEN_IDS, CALL_FILE, LEAD, OPENING, OPENING_INKS};
    use crate::sound::{quieter, ALIENS, RATE_KHZ, Sound, Voice};
    use crate::{sprites::FORMS, view};
    use cmf_wp2_app::{AOD, Api, BUTTON, CROWN, FROM_SWIPE, HourFormat, MOTION, PAUSE, RESUME, TOUCH_DOWN, TOUCH_MOVE, TOUCH_UP};
    use cmf_wp2_ui::Surface;
    use cmf_wp2_ui::haptic::{Motor, Pattern, TICK};

    cmf_wp2_app::entry!(main);
    cmf_wp2_app::app_icon!();
    cmf_wp2_app::app_features!(cmf_wp2_app::FACE);

    const FRAME_MS: u32 = 33;
    /// How often a selected alien is looked at: its pictures are 40 ms apart.
    const LIVING_MS: u32 = 20;
    /// Two short pulses as the flash grows, a long one as the alien appears.
    const SHIFT: Pattern = Pattern::new(&[(350, 40), (0, 80), (600, 60), (0, 180), (900, 180), (0, 0)]);

    /// The self-destruct prank: with every beep, and at the bang.
    const BEAT: Pattern = Pattern::new(&[(1000, 70), (0, 0)]);
    const ARMED: Pattern = Pattern::new(&[(800, 90), (0, 110), (800, 90), (0, 0)]);
    const UNARMED: Pattern = Pattern::new(&[(700, 450), (0, 0)]);
    const BANG: Pattern = Pattern::new(&[(1000, 900), (0, 0)]);

    /// Memory to work in. It is the icon's: the watch's menu has its own copy, so once the app runs nothing needs that one.
    #[repr(C)]
    struct Ram {
        px: [u16; view::STRIP_PX],
        part: [u8; 1024],
        pcm: [u8; 512],
        file: [u8; cmf_wp2_app::FILE_BATCH],
        work: chill::Work,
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
            Some(at) => (ALIEN_FILES[(at / CALL_FILE) as usize % 3].0, at % CALL_FILE), // a read stops at a file's end
            None => ("sounds.bin", at),
        };
        let got = api.file_read(name, at as usize, part);
        &part[..got.clamp(0, 1024) as usize]
    }

    /// Name, id and what the watch asks for.
    const ALIEN_FILES: [(&str, &str, &str); 3] =
        [("aliens.bin", "aliens.id", "ALIENS FILE 1"), ("aliens2.bin", "aliens2.id", "ALIENS FILE 2"), ("aliens3.bin", "aliens3.id", "ALIENS FILE 3")];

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
    fn rows(api: &'static Api, (from, to): (i32, i32), draw: impl Fn(&mut [u16], i32)) {
        let px = &mut ram().px; // the loader copies it from the app's block
        let dark = DARK.load(Ordering::Relaxed) as u32;
        let mut y = from;
        while y < to {
            let n = (to - y).min(view::STRIP as i32);
            for (i, line) in px.chunks_exact_mut(view::SCREEN as usize).take(n as usize).enumerate() {
                draw(line, y + i as i32);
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

        fn text(&mut self, x: i32, y: i32, s: &str, c: u16) {
            Surface::text(&mut self.0, x, y, s, shade(c));
        }
    }

    fn shade(c: u16) -> u16 {
        let mut p = [c];
        view::cover(&mut p, 0, DARK.load(Ordering::Relaxed) as u32);
        p[0]
    }

    /// Is the self-destruct prank armed? Kept with the settings, as the app can be ended while the watch changes hands.
    static PRIMED: AtomicBool = AtomicBool::new(false);

    fn keep(form: usize, volume: u8, built: u8, bright: u8) -> [u8; 7] {
        with_primed(encode(form, volume, built, bright), PRIMED.load(Ordering::Relaxed))
    }

    /// The minute on the default face, whoever drew it.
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
        api.status_bar(false); // the face shows the time itself
        // Opened as an app, the crown press is ours (picker, back) and a right swipe or two quick presses leave. As the watch face the firmware
        // keeps the press for the app list; it never arrives here.
        api.own_back(!api.on_page());
        api.touch_moves(true); // to tell a swipe from a tap; an older loader refuses, then only the time counts
        let mut touch = Touch::default();
        let mut screen = Dimmed(api);
        let mut motor = Motor::new(api); // off when dropped
        let mut blob = [0u8; 7];
        let n = api.load(&mut blob).clamp(0, 7) as usize;
        let (form, volume, mut bright) = decode(&blob[..n], VOLUME);
        PRIMED.store(BOOM && is_primed(&blob[..n]), Ordering::Relaxed);
        let form = if api.on_page() { form } else { 0 }; // opened as an app, it starts at the default face
        darken(bright);
        // the first of the aliens' files that is not there
        let absent = ALIEN_IDS.iter().zip(&ALIEN_FILES).find(|&(&id, f)| !has_sounds(api, f.1, id)).map(|(_, f)| f.2);
        let mut player = Player { api, voice: None, then: None, from: 0, to: 0, open: false, volume, stored: has_sounds(api, "sounds.id", SOUND_ID), aliens: absent.is_none() };
        let mut tuning: Option<(u32, Page)> = None; // the brightness or volume screen, since the last turn
        let mut presses = Presses::default();
        let mut m = Model::new(form.min(FORMS.len() - 1), FORMS.len());
        m.since = api.now();
        (m.select, m.animate) = (SELECT, ANIMATE);
        let (mut ambient, mut asleep) = (false, false);
        let mut slide: Option<Slide> = None;
        let mut opening: Option<(u32, usize)> = None; // since when, and the picture on screen
        let mut closing: Option<(u32, usize)> = None; // the same backwards, from the picker to the default face
        let mut bomb: Option<u32> = None; // the self-destruct prank, since when
        let mut secret = boom::Secret::default(); // the crown's move that arms it
        let mut same = true; // the alien that stood there already does not set it off, only the next one
        let mut leaving = 0; // the alien it takes away
        let (mut stood, mut lit) = (0, 0); // how long the selected alien was there, and how bright its eyes are
        let mut heart = u32::MAX; // which of its buzzes was the last
        let mut slam = Slam::default(); // a hit on the watch selects like a tap
        let mut feels = false; // does the motion sensor report?
        let mut pair = Pair::default(); // the palm on the screen and the jolt, only together a slam
        let mut chosen = (0, false); // what was on screen at the tap, and whether it was the picker
        let mut ready = false; // has the sound for red to green started?
        let mut cooled = false; // is the red face after an alien drawn?
        let mut tinted = 0; // how much of the colour is on screen
        let mut pulsed = None; // the red blink the motor has marked
        let mut held = false; // is the screen kept on?
        let mut shown = (0u8, -1i32); // minute and second on screen
        let missing = if SOUND_ID != 0 && !player.stored { "SOUNDS FILE" } else { absent.unwrap_or("") };
        if !missing.is_empty() {
            // else the cooldown would only beep, and nobody would know why
            rows(api, (0, view::SCREEN), |line, y| {
                line.fill(0);
                view::large(line, y, 130, "NO SOUNDS");
                view::small(line, y, 215, "INSTALL THE");
                view::small(line, y, 250, missing);
                view::small(line, y, 330, "TAP TO GO ON");
            });
            let from = api.now();
            loop {
                let left = 8000u32.saturating_sub(api.now().wrapping_sub(from));
                match api.event(left) {
                    Some(e) if e.kind == BUTTON => return 0,
                    Some(e) if e.kind == TOUCH_UP => break,
                    Some(_) if left > 0 => {}
                    _ => break,
                }
            }
            m.since = api.now();
        }
        face(api, &m, false);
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
            let mut buf = [0; 5];
            let (text, second, to_second) = now_text(api, &mut buf);
            let at_rest = m.mode == Mode::Face && m.form == 0 && !m.charging && view::bare(0) && !asleep && !ambient && tuning.is_none() && closing.is_none();
            if at_rest && touch.held(now) {
                tuning = Some((now, Page::Brightness));
                motor.play(TICK);
                rows(api, (0, view::SCREEN), |line, y| view::tune_row(line, y, Page::Brightness, bright));
            }
            // the motion sensor only while an alien can be chosen; an older loader refuses, then only a tap selects
            let choosing = SLAM > 0 && m.mode == Mode::Pick && !asleep && !ambient;
            if choosing != feels && !asleep {
                feels = choosing;
                slam.forget();
                pair = Pair::default();
                api.accelerometer(feels);
            }
            // the armed prank waits for an alien
            same &= m.mode == Mode::Face && m.form != 0;
            let primed = BOOM && !same && m.mode == Mode::Face && m.form != 0 && !asleep && !ambient && bomb.is_none() && PRIMED.load(Ordering::Relaxed);
            if primed && boom::due(age, player.voice.is_some()) {
                PRIMED.store(false, Ordering::Relaxed);
                api.save(&keep(m.form, player.volume, VOLUME, bright)); // once
                touch.cancel();
                bomb = Some(now);
                (tinted, pulsed) = (u32::MAX, None);
                player.play(Sound::Alarm);
            }
            // the screen stays on through the animations and the red cooldown
            let hold = !asleep && !ambient && (tuning.is_some() || bomb.is_some() || m.awake(now) || m.charging || matches!(m.mode, Mode::Shift | Mode::Drop));
            if hold != held {
                held = hold;
                api.keep_screen_on(hold);
            }
            let left = match m.mode {
                _ if asleep => u32::MAX,
                _ if ambient => to_second + 1000 * (59 - second.clamp(0, 59)) as u32,
                _ if closing.is_some() => 5,
                Mode::Face if m.charging && cooled && age < COOL_MS => COOL_MS - age, // the red stands still
                Mode::Face if m.charging => FRAME_MS,
                Mode::Face if m.form == 0 && view::bare(0) && LIVE => to_second + 1000 * (59 - second.clamp(0, 59)) as u32,
                Mode::Face if m.form == 0 && view::bare(0) => u32::MAX,
                Mode::Face if m.form == 0 => to_second,
                Mode::Face if view::bare(m.form) => REST_MS.saturating_sub(age),
                Mode::Face => to_second.min(REST_MS.saturating_sub(age)),
                Mode::Pick if slide.is_some() || opening.is_some() => 5,
                Mode::Pick => PICK_MS.saturating_sub(age),
                Mode::Shift | Mode::Drop => FRAME_MS,
            };
            let left = match tuning {
                Some((since, _)) if !asleep && !ambient => TUNE_MS.saturating_sub(now.wrapping_sub(since)),
                _ => left,
            };
            let left = if at_rest { touch.until_held(now).map_or(left, |t| left.min(t)) } else { left };
            let left = if held && m.form != 0 { left.min(AWAKE_MS.saturating_sub(age).max(1)) } else { left };
            let living = m.mode == Mode::Face && view::lives(m.form) && !asleep && !ambient;
            let left = if bomb.is_some() || primed || living { left.min(FRAME_MS) } else { left };
            let left = if player.voice.is_some() { left.min(FRAME_MS) } else { left };
            // the time the last picture took is part of the wait, but the watch needs a moment to show it
            let left = if left == FRAME_MS { if living { LIVING_MS } else { FRAME_MS }.saturating_sub(api.now().wrapping_sub(woke)).max(5) } else { left };
            let event = api.event(motor.wait().map_or(left, |w| w.min(left)));
            woke = api.now();
            if let Some(e) = event {
                let now = api.now();
                if e.kind == TOUCH_DOWN {
                    pair.palm = Some(now);
                }
                if e.kind == MOTION && api.motion().map_or(0, |b| slam.jump(b.samples().iter().map(|s| s.accel))) >= SLAM {
                    pair.jolt = Some(now);
                }
                let slammed = feels && matches!(e.kind, MOTION | TOUCH_DOWN) && pair.met(now) && now.wrapping_sub(m.since) >= HUSH_MS && slide.is_none();
                if slammed {
                    pair = Pair::default();
                    touch.cancel(); // lifting the palm is no tap
                }
                match e.kind {
                    BUTTON if e.x == FROM_SWIPE => {
                        if tuning.is_some() {
                            api.save(&keep(m.form, player.volume, VOLUME, bright));
                        }
                        return 0;
                    }
                    // the secret move on the default face or an alien: only the wearer feels that it is armed (two) or off (one long)
                    CROWN if BOOM && (at_rest || m.mode == Mode::Face && m.form != 0 && !asleep && !ambient) => {
                        if secret.turned(e.delta as i32, now) {
                            let primed = !PRIMED.load(Ordering::Relaxed);
                            PRIMED.store(primed, Ordering::Relaxed);
                            same = true;
                            api.save(&keep(m.form, player.volume, VOLUME, bright));
                            motor.play(if primed { ARMED } else { UNARMED });
                        }
                    }
                    // only the crown stops the countdown; a tap closes the joke
                    CROWN | TOUCH_DOWN | TOUCH_MOVE | TOUCH_UP | BUTTON if bomb.is_some() => {
                        match e.kind {
                            TOUCH_DOWN => touch.down(e.x, e.y, now),
                            TOUCH_MOVE => touch.moved(e.x, e.y),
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
                    // the watch reports no long press, so two quick ones leave
                    BUTTON if !asleep && !ambient && tuning.is_none() && presses.twice(now) => return 0,
                    CROWN if tuning.is_some() => match tuning {
                        Some((_, Page::Volume)) => {
                            let was = player.volume;
                            player.volume = louder(was, e.delta);
                            tuning = Some((now, Page::Volume));
                            if player.volume != was {
                                player.play(Sound::AlienChange);
                                let (a, b) = (view::level(was), view::level(player.volume));
                                for band in [(a.min(b), a.max(b)), view::COUNT] {
                                    rows(api, band, |line, y| view::tune_row(line, y, Page::Volume, player.volume));
                                }
                            }
                        }
                        _ => {
                            let was = bright;
                            bright = brighter(was, e.delta);
                            tuning = Some((now, Page::Brightness));
                            if bright != was {
                                darken(bright);
                                rows(api, (0, view::SCREEN), |line, y| view::tune_row(line, y, Page::Brightness, bright));
                            }
                        }
                    },
                    // brightness, then volume, then done; a tap does it too, as the watch face never gets the press
                    TOUCH_UP | BUTTON if tuning.is_some() => {
                        if e.kind == BUTTON || touch.up(now) {
                            motor.play(TICK);
                            tuning = tuning.and_then(|(_, page)| page.next()).map(|page| (now, page));
                            if let Some((_, page)) = tuning {
                                rows(api, (0, view::SCREEN), |line, y| view::tune_row(line, y, page, player.volume));
                            } else {
                                api.save(&keep(m.form, player.volume, VOLUME, bright));
                                face(api, &m, false);
                            }
                        }
                    }
                    TOUCH_DOWN if !slammed => {
                        touch.down(e.x, e.y, now);
                    }
                    TOUCH_MOVE => touch.moved(e.x, e.y),
                    PAUSE | RESUME => {
                        asleep = e.kind == PAUSE;
                        bomb = None;
                        tuning = None;
                        slide = None;
                        touch.cancel();
                        motor.off();
                        player.stop();
                        m.settle();
                        api.save(&keep(m.form, player.volume, VOLUME, bright));
                        if !asleep {
                            face(api, &m, ambient);
                        }
                    }
                    AOD => {
                        ambient = e.delta != 0;
                        bomb = None;
                        darken(if ambient { 100 } else { bright }); // the always-on screen is dim already
                        if tuning.take().is_some() {
                            api.save(&keep(m.form, player.volume, VOLUME, bright));
                        }
                        touch.cancel();
                        slide = None;
                        motor.off();
                        player.stop();
                        m.settle();
                        face(api, &m, ambient);
                    }
                    CROWN | TOUCH_UP | BUTTON | MOTION | TOUCH_DOWN if !asleep && !ambient && (e.kind != MOTION || slammed) => {
                        let picking = m.mode == Mode::Pick;
                        let before = if picking { m.pick } else { m.form };
                        match match e.kind {
                            CROWN => m.crown(e.delta.saturating_neg(), now), // up, -1, is the next alien: the user's choice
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
                                    slide = old.map(|old| Slide { old, new: m.pick, dir: if e.delta < 0 { 1 } else { -1 }, since: now });
                                    let whole = opening.take().is_some(); // the slide only paints the aliens' rows
                                    if slide.is_none() && before == 0 && !OPENING.is_empty() {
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
            if let Some((since, _)) = tuning {
                if now.wrapping_sub(since) >= TUNE_MS {
                    tuning = None;
                    api.save(&keep(m.form, player.volume, VOLUME, bright));
                    face(api, &m, false);
                }
                continue;
            }
            if let Some(since) = bomb {
                let ms = now.wrapping_sub(since);
                if ms >= boom::END_MS {
                    bomb = None;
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
                    if ms >= COOL_MS && !ready {
                        ready = true;
                        player.play(Sound::Ready);
                    }
                    let u = ms.saturating_sub(COOL_MS);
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
                }
            }
        }
    }
}
