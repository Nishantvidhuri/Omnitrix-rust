// Original sounds, made sample by sample in fixed point: `AlienChange`, a dial click
// with a warped tone, for every crown step, and the transform (three rising
// petal notes, a sweep as they burst, a chord as the form appears). Levels stay under half scale and pitches over
// 500 Hz, where the watch's speaker is clean (sdk/docs/speaker-tuning.md).
use crate::boom::{BANG_MS, COUNT_MS, beat};
use crate::clips;
use cmf_wp2_ui::motion::sin;

pub const RATE_KHZ: u8 = 16;
const MS: u32 = 16; // samples per ms
/// The chord's root in each creature's transform, Hz.
const PITCH: [u32; 6] = [523, 587, 659, 740, 831, 932];

/// A sample at `percent` of full volume; squared, so equal steps sound equal.
pub fn quieter(v: i16, percent: u8) -> i16 {
    let p = percent.min(100) as i32;
    (v as i32 * (p * p) / 10_000) as i16
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sound {
    /// "alienchange": the crown chose another creature.
    AlienChange,
    Shift(usize),
    /// The cooldown: the alien's time is over and the screen turns red.
    Cooldown,
    /// The red turns green again.
    Ready,
    /// The alien's own sound, after its transformation; without one it is silent.
    Call(usize),
    /// The self-destruct prank: faster and faster beeps, then a bang.
    Alarm,
    /// The voice that says it was a joke.
    Joke,
    /// Time to drink: two drops, each an octave up.
    Water,
}

fn inc(hz: u32) -> u32 {
    hz * 65536 / (MS * 1000)
}

fn wave(phase: u32, amp: i32, env: i32) -> i32 {
    ((sin(phase as u16) * amp) >> 14) * env / 1024
}

/// A note that starts fast and dies away.
fn note(n: u32, start_ms: u32, ms: u32, hz: u32, amp: i32) -> i32 {
    let (start, len) = (start_ms * MS, ms * MS);
    if n < start || n >= start + len {
        return 0;
    }
    let t = n - start;
    let fall = ((len - t) * 1024 / len) as i32;
    let rise = (t as i32 * 16).min(1024); // 4 ms, no click
    wave(t * inc(hz), amp, fall * fall / 1024 * rise / 1024)
}

/// The burst: 700 to 2100 Hz, swelling and falling.
fn sweep(n: u32, start_ms: u32, ms: u32, amp: i32) -> i32 {
    let (start, len) = (start_ms * MS, ms * MS);
    if n < start || n >= start + len {
        return 0;
    }
    let t = n - start;
    let (a, b) = (inc(700), inc(2100));
    let phase = a * t + (b - a) * (t * t / len) / 2;
    let half = len / 2;
    let env = (if t < half { t } else { len - t }) * 1024 / half;
    wave(phase, amp, env as i32)
}

/// A mechanical click: a burst of noise that dies at once.
fn click(n: u32, start_ms: u32, ms: u32, amp: i32) -> i32 {
    let (start, len) = (start_ms * MS, ms * MS);
    if n < start || n >= start + len {
        return 0;
    }
    let t = n - start;
    let mut h = (n / 2).wrapping_mul(2_654_435_761); // held for two samples: less hiss
    h ^= h >> 15;
    h = h.wrapping_mul(2_246_822_519);
    let fall = ((len - t) * 1024 / len) as i32;
    ((h >> 16) as i32 - 32768) * amp / 32768 * (fall * fall / 1024) / 1024
}

/// A warped tone gliding from `from` to `to` Hz while its pitch wobbles, with a second voice for the alien edge.
fn warble(n: u32, start_ms: u32, ms: u32, from: u32, to: u32, amp: i32) -> i32 {
    let (start, len) = (start_ms * MS, ms * MS);
    if n < start || n >= start + len {
        return 0;
    }
    let t = n - start;
    let glide = inc(from) * t + (inc(to) - inc(from)) * (t * t / len) / 2;
    let wobble = (sin((t * inc(28)) as u16) * 3) as u32; // 28 times a second
    let phase = glide.wrapping_add(wobble);
    let fall = ((len - t) * 1024 / len) as i32;
    let env = fall * (t as i32 * 16).min(1024) / 1024;
    wave(phase, amp, env) + wave(phase.wrapping_mul(2).wrapping_add(t * 60), amp / 2, env)
}

/// A tone sinking from `from` to `to` Hz, like a machine running down.
fn sink(n: u32, start_ms: u32, ms: u32, from: u32, to: u32, amp: i32) -> i32 {
    let (start, len) = (start_ms * MS, ms * MS);
    if n < start || n >= start + len {
        return 0;
    }
    let t = n - start;
    let phase = inc(from) * t - (inc(from) - inc(to)) * (t * t / len) / 2;
    let fall = ((len - t) * 1024 / len) as i32;
    let env = fall * (t as i32 * 8).min(1024) / 1024;
    wave(phase, amp, env) + wave(phase * 3 / 2, amp / 2, env)
}

const STEPS: [i16; 89] = [
    7, 8, 9, 10, 11, 12, 13, 14, 16, 17, 19, 21, 23, 25, 28, 31, 34, 37, 41, 45, 50, 55, 60, 66, 73, 80, 88, 97, 107, 118,
    130, 143, 157, 173, 190, 209, 230, 253, 279, 307, 337, 371, 408, 449, 494, 544, 598, 658, 724, 796, 876, 963, 1060,
    1166, 1282, 1411, 1552, 1707, 1878, 2066, 2272, 2499, 2749, 3024, 3327, 3660, 4026, 4428, 4871, 5358, 5894, 6484,
    7132, 7845, 8630, 9493, 10442, 11487, 12635, 13899, 15289, 16818, 18500, 20350, 22385, 24623, 27086, 29794, 32767,
];

/// Where a sound's bytes are.
#[derive(Clone, Copy)]
enum Clip {
    /// Nowhere: the built-in one plays.
    Made,
    Here(&'static [u8]),
    /// In the watch's storage: where it starts and how long it is.
    Stored(u32, u32),
}

/// From here on `Fetch` reads the aliens' files instead of the sounds'.
pub const ALIENS: u32 = 1 << 24;

/// Some of the stored bytes from here on; empty: they cannot be read.
pub type Fetch = fn(u32) -> &'static [u8];

/// Plays a sound sample by sample, in order: an uploaded clip (IMA ADPCM, low nibble first) or the built-in one.
#[derive(Clone, Copy)]
pub struct Voice {
    sound: Sound,
    clip: Clip,
    fetch: Fetch,
    /// The stored bytes at hand, and where they start in the clip.
    part: (&'static [u8], u32),
    /// Only every so many-th sample is stored; the ones between are made up.
    every: u32,
    n: u32,
    before: i32,
    last: i32,
    step: i32,
}

/// Silence after a clip, so closing the speaker cuts nothing.
const TAIL: u32 = 120 * MS;

impl Voice {
    /// `stored`: is the sound file's content in the watch's storage?
    pub fn new(sound: Sound, stored: bool, fetch: Fetch) -> Voice {
        let here = |c: &'static [u8]| if c.is_empty() { Clip::Made } else { Clip::Here(c) };
        let there = |i: usize| match clips::STORED[i] {
            (at, len) if stored && len > 0 => Clip::Stored(at, len),
            _ => Clip::Made,
        };
        let far = |(at, len): (u32, u32), every: u8| match len {
            1.. if stored => (Clip::Stored(ALIENS + at, len), every),
            _ => (Clip::Made, 1),
        };
        let own = |i: usize| clips::OPEN.get(i).copied().filter(|c| !c.is_empty());
        let (clip, every) = match sound {
            Sound::Water => (Clip::Made, 1),
            // the alien's own opening sound, else the shared one
            Sound::Shift(i) if own(i).is_some() => (here(own(i).unwrap()), 1),
            Sound::Shift(_) => far(clips::SHIFT, clips::EVERY[1]),
            Sound::Cooldown => (there(0), clips::EVERY[2]),
            Sound::AlienChange => far(clips::CHANGE, clips::EVERY[0]),
            Sound::Ready => far(clips::READY, clips::EVERY[3]),
            Sound::Alarm | Sound::Joke => match clips::BOOM_VOICES[(sound == Sound::Joke) as usize] {
                (at, len) if stored && len > 0 => (Clip::Stored(ALIENS + at, len), 1),
                _ => (Clip::Made, 1),
            },
            Sound::Call(i) => match clips::CALLS.get(i) {
                Some(&(at, len)) if stored && len > 0 => (Clip::Stored(ALIENS + at, len), 1),
                _ => (Clip::Made, 1),
            },
        };
        Voice { sound, clip, fetch, part: (&[], 0), every: every as u32, n: 0, before: 0, last: 0, step: 0 }
    }

    /// How many samples it has given.
    pub fn at(&self) -> u32 {
        self.n
    }

    /// A copy taken earlier goes on, from sample `n` at the earliest.
    pub fn from(mut self, n: u32) -> Voice {
        self.part = (&[], 0); // others have used that memory since
        while self.n < n && self.next().is_some() {}
        self
    }

    fn byte(&mut self, at: u32) -> Option<u8> {
        let start = match self.clip {
            Clip::Here(c) => return c.get(at as usize).copied(),
            Clip::Stored(start, _) => start,
            Clip::Made => return None,
        };
        let had = |(part, from): (&'static [u8], u32)| at.checked_sub(from).and_then(|i| part.get(i as usize).copied());
        had(self.part).or_else(|| {
            self.part = ((self.fetch)(start + at), at);
            had(self.part)
        })
    }
}

impl Iterator for Voice {
    type Item = i16;

    fn next(&mut self) -> Option<i16> {
        let n = self.n;
        let under = match (self.sound, self.clip) {
            // the beeps step back behind the voice, the bang does not
            (Sound::Alarm, Clip::Stored(..)) => self.sound.at(n) as i32 / if n < COUNT_MS * MS { 4 } else { 1 },
            _ => return self.sample(),
        };
        if n >= self.sound.len() {
            return None;
        }
        let clip = self.sample().unwrap_or(0) as i32;
        Some((clip + under).clamp(-32768, 32767) as i16)
    }
}

impl Voice {
    fn sample(&mut self) -> Option<i16> {
        let samples = 2 * self.every * match self.clip {
            Clip::Made => 0,
            Clip::Here(c) => c.len() as u32,
            Clip::Stored(_, len) => len,
        };
        let n = self.n;
        self.n += 1;
        if samples == 0 {
            return (n < self.sound.len()).then(|| self.sound.at(n));
        }
        if n >= samples {
            return (n < samples + TAIL).then_some(0);
        }
        let (at, part) = (n / self.every, (n % self.every) as i32);
        if part == 0 {
            let b = self.byte(at / 2)?;
            let code = (if at % 2 == 0 { b & 15 } else { b >> 4 }) as i32;
            let s = STEPS[self.step as usize] as i32;
            let d = (s >> 3) + (code & 1) * (s >> 2) + (code >> 1 & 1) * (s >> 1) + (code >> 2 & 1) * s;
            self.before = self.last;
            self.last = (self.last + if code & 8 != 0 { -d } else { d }).clamp(-32768, 32767);
            self.step = (self.step + [-1, -1, -1, -1, 2, 4, 6, 8][(code & 7) as usize]).clamp(0, 88);
        }
        Some((self.before + (self.last - self.before) * (part + 1) / self.every as i32) as i16)
    }
}

impl Sound {
    /// Samples, with some silence at the end so closing the speaker cuts nothing.
    pub fn len(self) -> u32 {
        MS * match self {
            Sound::AlienChange => 340,
            Sound::Shift(_) => 1220,
            Sound::Cooldown => 1180,
            Sound::Ready => 560,
            Sound::Water => 980,
            Sound::Alarm => COUNT_MS + BANG_MS + 120,
            Sound::Call(_) | Sound::Joke => 0,
        }
    }

    pub fn at(self, n: u32) -> i16 {
        let v = match self {
            Sound::AlienChange => {
                click(n, 0, 14, 12000) + click(n, 40, 10, 7000) + warble(n, 44, 200, 620, 1450, 8500)
            }
            Sound::Shift(_) => {
                let hz = PITCH[if let Sound::Shift(i) = self { i % 6 } else { 0 }];
                let petals = note(n, 0, 130, 659, 6000) + note(n, 75, 130, 880, 5000) + note(n, 150, 150, 1319, 6000);
                let chord = note(n, 540, 560, hz, 4500) + note(n, 540, 560, hz * 3 / 2, 4000) + note(n, 570, 500, hz * 5 / 2, 3000);
                petals + sweep(n, 225, 330, 6000) + chord
            }
            Sound::Call(_) | Sound::Joke => 0,
            Sound::Alarm if n < COUNT_MS * MS => {
                let (start, every) = beat(n / MS);
                note(n - start * MS, 0, every.min(180), if every > 250 { 1175 } else { 1568 }, 11000)
            }
            Sound::Alarm => {
                let n = n - COUNT_MS * MS;
                click(n, 0, BANG_MS, 8500) + sink(n, 0, BANG_MS, 900, 500, 4500)
            }
            Sound::Water => note(n, 0, 110, 740, 7000) + note(n, 90, 260, 1480, 7000) + note(n, 420, 110, 880, 7000) + note(n, 510, 340, 1760, 6500),
            Sound::Ready => note(n, 0, 140, 784, 6000) + note(n, 110, 330, 1175, 7000),
            Sound::Cooldown => {
                note(n, 0, 120, 1175, 5000) + sink(n, 60, 820, 1500, 520, 7000) + note(n, 860, 200, 523, 6000)
            }
        };
        v.clamp(-16000, 16000) as i16
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn volume_scales_and_mutes() {
        assert_eq!((quieter(-32768, 100), quieter(20000, 50), quieter(20000, 0)), (-32768, 5000, 0));
    }

    #[test]
    fn an_uploaded_cooldown_lasts_as_long_as_the_red_blinks() {
        static FILE: [u8; 200_000] = [0x17; 200_000];
        let fetch: Fetch = |at| &FILE[at as usize..][..1024];
        if clips::STORED[0].1 == 0 {
            return;
        }
        let heard = Voice::new(Sound::Cooldown, true, fetch).count() as u32 - TAIL;
        assert!((heard / MS).abs_diff(clips::COOLDOWN_MS) <= 1, "{heard}");
        // thinned out: the same clip lasts longer and ends silent
        let clip: &'static [u8] = &[0x17; 400];
        let voice = |every| Voice { sound: Sound::Cooldown, clip: Clip::Here(clip), fetch, part: (&[], 0), every, n: 0, before: 0, last: 0, step: 0 };
        let full: Vec<i16> = voice(1).collect();
        assert_eq!(full.len() as u32, 800 + TAIL);
        for every in [2, 3] {
            let thin: Vec<i16> = voice(every).collect();
            let k = every as usize;
            assert!(thin.len() as u32 == 800 * every + TAIL && (0..800).all(|i| thin[i * k + k - 1] == full[i]));
            assert!(thin[800 * k..].iter().all(|&v| v == 0));
        }
        // from the storage, in pieces, it is the same; and one that cannot be read just ends
        static MIXED: [u8; 5000] = { let mut m = [0; 5000]; let mut i = 0; while i < 5000 { m[i] = (i * 7 % 251) as u8; i += 1 } m };
        let mut one = voice(2);
        (one.clip, one.fetch) = (Clip::Stored(1000, 3000), |at| &MIXED[at as usize..(at as usize + 700).min(5000)]);
        let mut two = voice(2);
        two.clip = Clip::Here(&MIXED[1000..4000]);
        assert!(one.eq(two));
        let mut gone = voice(1);
        gone.clip = Clip::Stored(0, 100);
        gone.fetch = |_| &[];
        assert_eq!(gone.next(), None);
    }

    #[test]
    fn an_alien_has_its_own_sound_or_none() {
        static FILE: [u8; 400_000] = [0x17; 400_000];
        let fetch: Fetch = |at| &FILE[at.checked_sub(ALIENS).expect("the aliens' file") as usize..][..1024];
        for i in 0..clips::CALLS.len() + 2 {
            let len = clips::CALLS.get(i).map_or(0, |c| c.1);
            let heard = Voice::new(Sound::Call(i), true, fetch).count() as u32;
            assert_eq!(heard, if len > 0 { 2 * len + TAIL } else { 0 });
            assert_eq!(Voice::new(Sound::Call(i), false, fetch).count(), 0);
        }
    }

    #[test]
    fn the_countdown_speaks_over_its_beeps_and_still_bangs() {
        static FILE: [u8; 400_000] = [0x17; 400_000];
        let fetch: Fetch = |at| &FILE[at.checked_sub(ALIENS).expect("the aliens' file") as usize..][..1024];
        let alone: Vec<i16> = Voice::new(Sound::Alarm, false, fetch).collect();
        assert_eq!(alone.len() as u32, Sound::Alarm.len());
        let spoken: Vec<i16> = Voice::new(Sound::Alarm, true, fetch).collect();
        assert_eq!(spoken.len(), alone.len());
        let end = (COUNT_MS * MS) as usize;
        assert!(spoken[end + TAIL as usize..] == alone[end + TAIL as usize..]);
        assert_eq!(spoken[..end] != alone[..end], clips::BOOM_VOICES[0].1 > 0);
        let joke = clips::BOOM_VOICES[1].1;
        assert_eq!(Voice::new(Sound::Joke, true, fetch).count() as u32, if joke > 0 { 2 * joke + TAIL } else { 0 });
        assert_eq!(Voice::new(Sound::Joke, false, fetch).count(), 0);
    }

    #[test]
    fn sounds_are_heard_stay_in_range_and_end_silent() {
        for i in 0..6 {
            for s in [Sound::AlienChange, Sound::Shift(i), Sound::Cooldown, Sound::Ready, Sound::Alarm, Sound::Water] {
                let pcm: Vec<i16> = (0..s.len()).map(|n| s.at(n)).collect();
                let peak = pcm.iter().map(|v| v.unsigned_abs()).max().unwrap_or(0);
                assert!((3000..16000).contains(&peak), "{s:?} peak {peak}");
                assert!(pcm[pcm.len() - 1200..].iter().all(|&v| v == 0), "{s:?} tail");
                let jump = pcm.windows(2).map(|w| (w[1] as i32 - w[0] as i32).abs()).max().unwrap_or(0);
                // the crown's click is meant to be one
                assert!(matches!(s, Sound::AlienChange | Sound::Alarm) || jump < 9000, "{s:?} clicks: {jump}");
                if let Ok(dir) = std::env::var("XS_WAV") {
                    let data: Vec<u8> = pcm.iter().flat_map(|v| v.to_le_bytes()).collect();
                    let mut w = b"RIFF".to_vec();
                    w.extend((36 + data.len() as u32).to_le_bytes());
                    w.extend(b"WAVEfmt \x10\0\0\0\x01\0\x01\0");
                    w.extend(16000u32.to_le_bytes());
                    w.extend(32000u32.to_le_bytes());
                    w.extend(b"\x02\0\x10\0data");
                    w.extend((data.len() as u32).to_le_bytes());
                    w.extend(data);
                    let name = match s {
                        Sound::AlienChange => "alienchange".into(),
                        Sound::Shift(_) => format!("transform-{i}"),
                        Sound::Cooldown => "cooldown".into(),
                        Sound::Ready => "ready".into(),
                        Sound::Water => "water".into(),
                        Sound::Call(_) => "call".into(),
                        Sound::Alarm => "alarm".into(),
                        Sound::Joke => "joke".into(),
                    };
                    std::fs::write(format!("{dir}/{name}.wav"), w).unwrap();
                }
            }
        }
    }
}
