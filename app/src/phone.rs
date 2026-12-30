//! What the phone tells the watch: the song that plays, and the newest message. The SDK has no call for either text on
//! a drawn screen, so both are read where the watch's own screens read them (sdk/docs/recon.md, "Message list" and
//! abi-1.4.md, "Music"); the addresses are those of 1.0.0.73, the one firmware of this watch that runs apps.
use crate::clips::FLASH;
use crate::disk::Core;
use crate::view::{self, word};
use cmf_wp2_app::{ALARM, AOD, Api, Event, PAUSE, RESUME};
use core::sync::atomic::{AtomicBool, Ordering};
use cmf_wp2_ui::C;

/// The longest text a message has.
const N: usize = 181;

/// A text in the clock's letters.
#[derive(Clone, Copy)]
pub struct Line {
    buf: [u8; N],
    len: usize,
}

impl Line {
    pub const EMPTY: Self = Line { buf: [0; N], len: 0 };

    /// Up to the first 0, in capitals. Empty when most of it is in letters we do not have.
    pub fn of(raw: &[u8]) -> Self {
        let raw = &raw[..raw.iter().position(|&b| b == 0).unwrap_or(raw.len())];
        let (mut l, mut lost) = (Self::EMPTY, 0);
        for part in raw.utf8_chunks() {
            for c in part.valid().chars() {
                let b = match c {
                    '\u{2018}' | '\u{2019}' => b'\'',
                    '\u{2013}' | '\u{2014}' => b'-',
                    '\u{2026}' => b'.',
                    '\n' | '\t' | '_' | '|' | '/' | '(' | ')' | '\u{a0}' => b' ',
                    c if c.is_ascii() => c.to_ascii_uppercase() as u8,
                    _ => {
                        // a letter, not a sign or a face; the full tables of letters are too large for the watch
                        lost += matches!(c as u32, 0xC0..0x2000 | 0x2E80..0xFB00) as usize;
                        continue;
                    }
                };
                if l.len < N && !(b == b' ' && (l.len == 0 || l.buf[l.len - 1] == b' ')) {
                    l.buf[l.len] = b;
                    l.len += 1;
                }
            }
        }
        l.len -= (l.len > 0 && l.buf[l.len - 1] == b' ') as usize;
        if lost > l.len { Self::EMPTY } else { l }
    }

    pub fn str(&self) -> &str {
        crate::logic::ascii(&self.buf[..self.len])
    }
}

#[derive(Clone, Copy)]
pub struct Song {
    pub phone: bool,
    pub playing: bool,
    pub title: Line,
    pub artist: Line,
}

impl Song {
    pub const NONE: Song = Song { phone: false, playing: false, title: Line::EMPTY, artist: Line::EMPTY };
}

/// Row `y` of a text in black, at most `half` to both sides; a longer one goes to and fro.
pub fn ticker(line: &mut [u16], y: i32, top: i32, half: i32, text: &str, ms: u32) {
    if !(top..top + 30).contains(&y) {
        return;
    }
    let over = (view::wide_of(text, &crate::letters::SMALL) - 2 * half).max(0);
    // 30 pixels a second, and a rest at both ends
    let (way, rest) = (over as u32 * 33, 1200);
    let t = ms % (2 * (way + rest));
    let off = if t < rest { 0 } else if t < rest + way { t - rest } else if t < 2 * rest + way { way } else { 2 * (way + rest) - t };
    let off = off as i32 / 33;
    let mut own = [FLASH; view::SCREEN as usize];
    word(&mut own, y, C + over / 2 - off.min(over), top, text, 0);
    for x in (C - half) as usize..(C + half) as usize {
        if own[x] != FLASH {
            line[x] = 0;
        }
    }
}

/// How far the names reach to both sides.
pub const TITLE: i32 = 128;
pub const ARTIST: i32 = 150;

/// Is one of its names wider than its window?
pub fn long(s: &Song) -> bool {
    let wide = |t: &str| view::wide_of(t, &crate::letters::SMALL);
    wide(s.title.str()) > 2 * TITLE || wide(s.artist.str()) > 2 * ARTIST
}

pub struct Note {
    pub app: &'static str,
    pub from: Line,
    pub text: Line,
    /// It came under do not disturb.
    pub quiet: bool,
}

const TYPES: [(u8, &str); 12] = [
    (0x00, "MESSAGE"), (0xFD, "PHONE"), (0x0C, "TELEGRAM"), (0x08, "WHATSAPP"), (0x0A, "WHATSAPP"), (0x0D, "MESSENGER"),
    (0x12, "INSTAGRAM"), (0x15, "DISCORD"), (0x14, "LINE"), (0x19, "TWITTER"), (0x1B, "GMAIL"), (0x1D, "OUTLOOK"),
];
pub const ENTRY: usize = 0xFC;

impl Note {
    /// From an entry of the watch's list.
    pub fn of(e: &[u8; ENTRY]) -> Note {
        let app = TYPES.iter().find(|t| t.0 == e[1]).map_or("ALERT", |t| t.1);
        let mut text = Line::of(&e[0x44..]);
        if text.len == 0 {
            text = Line::of(b"NEW MESSAGE. OPEN IT ON YOUR PHONE.");
        }
        Note { app, from: Line::of(&e[8..0x44]), text, quiet: false }
    }
}

/// The lines of a page, and how wide they get.
pub const ROWS: usize = 6;
const WIDE: i32 = 326;
/// The core opens this far for the text.
const BAND: (i32, i32) = (124, 344);
pub const SHOW_MS: u32 = 15_000;

/// Without the long complaint that a slice of text brings along.
fn cut(s: &str, from: usize, to: usize) -> &str {
    s.get(from..to).unwrap_or("")
}

/// The page that begins at `at`: from where to where each line goes; the last value is where the next page begins.
pub fn page(text: &str, mut at: usize) -> ([(usize, usize); ROWS], usize) {
    let (b, mut rows) = (text.as_bytes(), [(0, 0); ROWS]);
    for row in &mut rows {
        while b.get(at) == Some(&b' ') {
            at += 1;
        }
        let (mut end, mut wide, mut space) = (at, 0, None);
        while end < b.len() {
            wide += view::wide_of(cut(text, end, end + 1), &crate::letters::SMALL);
            if wide > WIDE {
                end = space.unwrap_or(end);
                break;
            }
            if b[end] == b' ' {
                space = Some(end);
            }
            end += 1;
        }
        *row = (at, end);
        at = end;
    }
    (rows, at)
}

/// Row `y` of the message `ms` after it came, `left` of 60 blocks before it goes.
pub fn row(line: &mut [u16], y: i32, n: &Note, rows: &[(usize, usize); ROWS], ms: u32, left: i32) {
    let core = Core { open: ms, lit: left, ..Core::new(u8::MAX, FLASH) };
    if !core.row(line, y) {
        return;
    }
    word(line, y, C, 90, n.app, 0);
    // then the middle slides open
    let middle = (BAND.0 + BAND.1) / 2;
    let open = (ms - crate::disk::OPEN_MS).min(200) as i32 * (BAND.1 - middle) / 200;
    let up = y - C;
    if (y - middle).abs() < open {
        let half = cmf_wp2_ui::motion::isqrt((198 * 198 - up * up).max(0));
        line[(C - half) as usize..(C + half) as usize].fill(0);
    }
    if open == BAND.1 - middle {
        let from = n.from.str();
        // a long name ends where the line does
        let mut end = from.len();
        while view::wide_of(cut(from, 0, end), &crate::letters::SMALL) > WIDE - 20 {
            end -= 1;
        }
        word(line, y, C, 134, cut(from, 0, end), FLASH);
        if rows[ROWS - 1].1 < n.text.str().len() && (337..342).contains(&y) {
            [-15, -2, 11].iter().for_each(|x| line[(C + x) as usize..][..5].fill(FLASH)); // there is more
        }
        for (i, r) in rows.iter().enumerate() {
            word(line, y, C, 168 + 28 * i as i32, cut(n.text.str(), r.0, r.1), 0xFFFF);
        }
    }
}

/// The call that runs, for our own screen of it (calls.rs).
#[derive(Clone, Copy)]
pub struct Call {
    /// Since when they talk; none: it still rings there.
    pub since: Option<u32>,
    pub muted: bool,
    /// How loud, and the loudest.
    pub volume: (u32, u32),
}

/// Does a message wait for the default face?
static WAITS: AtomicBool = AtomicBool::new(false);

/// Has the watch been put on its charger since the last look?
static PLUG: AtomicBool = AtomicBool::new(false);

pub fn plugged() -> bool {
    PLUG.swap(false, Ordering::Relaxed)
}

pub fn plug() {
    PLUG.store(true, Ordering::Relaxed);
}

pub fn waits() -> bool {
    WAITS.load(Ordering::Relaxed)
}

/// The next event, without the pause that a message's pop-up makes: it is taken away, and what runs goes on.
pub fn event(api: &Api, wait: u32) -> Option<Event> {
    let e = api.event(wait)?;
    if e.kind != PAUSE {
        return Some(e);
    }
    let mut found = false;
    for i in 0..8 {
        found |= take(found);
        // it is known a moment after the pause, or it is none
        if !found && i == 3 {
            return Some(e);
        }
        match api.event(if found { 250 } else { 15 }) {
            // our call screen takes over from whatever runs
            Some(e) if e.kind == RESUME => return Some(e).filter(|_| on_call()),
            // an alarm must not get lost; the RESUME comes after it
            Some(e) if e.kind == ALARM || e.kind == AOD => return Some(e),
            _ => {}
        }
    }
    back();
    Some(e)
}

#[cfg(all(target_os = "none", not(wp2_sim)))]
mod watch {
    use super::*;
    use core::ptr::read_volatile;
    use core::sync::atomic::{AtomicU8, AtomicU32};

    const LIST: usize = 0x3800_BFD4;
    const POPUPS: usize = 0x3800_FAF4;
    const BOX: u32 = 0x105;
    /// The charger's: it opens when the watch is put on it, and again whenever the screen wakes there.
    const CHARGE: u32 = 262;
    const CALL: u32 = 246;
    /// What the watch's call screen shows: 0 nothing, 1 it rings here, 2 they talk, 3 it rings there.
    const STATE: usize = 0x3804_8570;
    /// Whose the call's screen is, and since when they talk.
    static OURS: AtomicU8 = AtomicU8::new(FREE);
    static SINCE: AtomicU32 = AtomicU32::new(0);
    const FREE: u8 = 0;
    const HERE: u8 = 1;
    const THEIRS: u8 = 2;
    /// The one taken away last, and is it back because ours had no place?
    static LAST: AtomicU32 = AtomicU32::new(BOX);
    static GAVE_UP: AtomicBool = AtomicBool::new(false);
    /// The watch's own health reminders.
    const HEALTH: u8 = 0x29;
    /// The message we know already.
    static SEEN: AtomicU32 = AtomicU32::new(0);

    /// Some of the watch's properties write 504 bytes.
    pub fn get(prop: u32, out: &mut [u32; 128]) -> &[u32; 128] {
        out[0] = 0;
        // SAFETY: the watch's getter of properties, as the loader calls it; only the app's thread comes here
        unsafe { core::mem::transmute::<usize, extern "C" fn(u32, *mut u32) -> i32>(0x100E_082D)(prop, out.as_mut_ptr()) };
        out
    }

    pub fn song() -> Song {
        let o = &mut [0; 128];
        if get(0x31, o)[0] == 0 || get(0x4C, o)[0] == 0 {
            return Song::NONE;
        }
        let playing = get(0x4D, o)[0] != 0;
        // SAFETY: 512 bytes, any of them are fine as bytes
        let b = unsafe { &*(get(0x4F, o) as *const [u32; 128] as *const [u8; 512]) };
        Song { phone: true, playing, title: Line::of(&b[..0x40]), artist: Line::of(&b[0x41..0x81]) }
    }

    /// The newest message of the phone, and a number that tells it from the others.
    #[inline(never)]
    fn newest(e: &mut [u8; ENTRY]) -> Option<u32> {
        for i in 0..10 {
            let mut hash = 0x811C_9DC5u32;
            for (k, to) in e.iter_mut().enumerate() {
                // SAFETY: the watch's own list of ten, always there
                *to = unsafe { read_volatile((LIST + i * ENTRY + k) as *const u8) };
                if k > 0 {
                    hash = (hash ^ *to as u32).wrapping_mul(0x0100_0193);
                }
            }
            if e[0] == 1 && e[1] != HEALTH {
                return Some(hash);
            }
        }
        None
    }

    fn byte(at: usize) -> u8 {
        // SAFETY: the watch's own variables, always there
        unsafe { read_volatile(at as *const u8) }
    }

    /// 2 or 3 while a call runs that was not refused; with a second caller, 4 or 5, the watch's screen stays.
    fn state() -> u8 {
        let s = byte(STATE);
        if s == 0 {
            OURS.store(FREE, Ordering::Relaxed);
            SINCE.store(0, Ordering::Relaxed);
        }
        if s > 3 { 0 } else { s }
    }

    /// Does a call run whose screen is ours?
    pub fn on_call() -> bool {
        state() > 1 && OURS.load(Ordering::Relaxed) == HERE
    }

    fn stock(at: usize, arg: u32) -> u32 {
        // SAFETY: the watch's own functions with one number or none; those of a call only send its service a message
        unsafe { core::mem::transmute::<usize, extern "C" fn(u32) -> u32>(at)(arg) }
    }

    pub fn call(now: u32) -> Option<Call> {
        if !on_call() {
            // a second caller: only the watch's screen can answer that, and it does not open again by itself
            if byte(STATE) != 0 && OURS.load(Ordering::Relaxed) == HERE {
                hand_back();
            }
            return None;
        }
        if state() == 2 && SINCE.load(Ordering::Relaxed) == 0 {
            SINCE.store(now | 1, Ordering::Relaxed);
        }
        // SAFETY: the call service's own record, while it runs
        let service = unsafe { read_volatile(0x3801_7A94 as *const u32) } as usize;
        Some(Call {
            since: Some(SINCE.load(Ordering::Relaxed)).filter(|&s| s != 0),
            muted: service != 0 && byte(service + 4) & 2 != 0,
            volume: (stock(0x101C_ECF7, 5), stock(0x1014_DE65, 0)),
        })
    }

    /// Who it is: the name the phone gave, or the number. Neither is kept.
    pub fn caller() -> (Line, [u8; 25]) {
        let mut raw = [0; 33];
        raw.iter_mut().enumerate().for_each(|(i, b)| *b = byte(0x3804_B314 + i));
        let name = Line::of(&raw[..32]);
        (name, core::array::from_fn(|i| byte(0x3804_8572 + i)))
    }

    pub fn hang_up() {
        stock(0x1005_5BA1, 0);
    }
    pub fn mute() {
        stock(0x1005_5DDD, 0);
    }
    pub fn loud(volume: u32) {
        stock(0x1005_5D85, volume);
    }

    /// The watch's own call screen comes back, for the rest of the call.
    pub fn hand_back() {
        LAST.store(CALL, Ordering::Relaxed);
        back();
    }

    /// Is the watch's own pop-up of a message or the charger open, or that of a call?
    fn open() -> Option<u32> {
        // SAFETY: which pop-ups are open, as the loader reads it
        let ids = unsafe { [read_volatile((POPUPS + 2) as *const u16), read_volatile((POPUPS + 4) as *const u16)] };
        let open = unsafe { read_volatile(POPUPS as *const u8) };
        (0..2).filter(|&i| open >> i & 1 != 0).map(|i| ids[i] as u32).find(|id| matches!(*id, BOX | CHARGE) || *id == CALL && state() > 1 && OURS.load(Ordering::Relaxed) != THEIRS)
    }

    /// What came before is known.
    pub fn known() {
        SEEN.store(newest(&mut [0; ENTRY]).unwrap_or(0), Ordering::Relaxed);
    }

    /// What the loader and its helper in the firmware share: the slot of the running app, and the app to start (its
    /// slot and one) when the loader's screen comes back.

    fn popup(call: usize) {
        // SAFETY: the watch's own calls that open (0x101B_9EEF) and close (0x101B_9EF7) a pop-up; any thread may
        unsafe { core::mem::transmute::<usize, extern "C" fn(u32, u32)>(call)(LAST.load(Ordering::Relaxed), 0) };
    }

    /// Takes the watch's own pop-up away, if a new one is open; its message then waits for `note`. `again`: the one
    /// just taken, too, should it still be there.
    pub fn take(again: bool) -> bool {
        let Some(which) = open() else {
            GAVE_UP.store(false, Ordering::Relaxed);
            return false;
        };
        if which == CHARGE {
            if GAVE_UP.load(Ordering::Relaxed) {
                return false;
            }
            plug();
        } else if which == CALL {
            OURS.store(HERE, Ordering::Relaxed);
        } else {
            let Some(id) = newest(&mut [0; ENTRY]) else { return false };
            if SEEN.swap(id, Ordering::Relaxed) == id && !again {
                return false;
            }
            WAITS.store(true, Ordering::Relaxed);
        }
        LAST.store(which, Ordering::Relaxed);
        popup(0x101B_9EF7);
        true
    }

    /// Ours has no place on the screen: the watch's own comes back.
    pub fn back() {
        WAITS.store(false, Ordering::Relaxed);
        PLUG.store(false, Ordering::Relaxed);
        GAVE_UP.store(true, Ordering::Relaxed);
        if LAST.load(Ordering::Relaxed) == CALL {
            OURS.store(THEIRS, Ordering::Relaxed);
        }
        popup(0x101B_9EEF);
    }

    /// The message that waits, once; the newest if there were several.
    pub fn note() -> Option<Note> {
        let mut e = [0; ENTRY];
        if !WAITS.swap(false, Ordering::Relaxed) {
            return None;
        }
        newest(&mut e)?;
        Some(Note { quiet: get(9, &mut [0; 128])[0] != 0, ..Note::of(&e) })
    }
}
#[cfg(all(target_os = "none", not(wp2_sim)))]
pub use watch::{back, call, caller, get, hand_back, hang_up, known, loud, mute, note, on_call, song, take};

/// The simulator has no phone: made up.
#[cfg(wp2_sim)]
mod made_up {
    use super::*;
    pub static PLAYS: AtomicBool = AtomicBool::new(true);

    pub fn song() -> Song {
        Song { phone: true, playing: PLAYS.load(Ordering::Relaxed), title: Line::of(b"A sample video with a long title"), artist: Line::of(b"Sample Channel") }
    }
    /// Only for a test of the way a real one takes: one opens a while into every pause, and closes at the second try.
    pub fn take(again: bool) -> bool {
        static TRIES: core::sync::atomic::AtomicU8 = core::sync::atomic::AtomicU8::new(0);
        let Some(after) = option_env!("NOTE_ON_PAUSE").map(|s| s.len() as u8) else { return false };
        let n = TRIES.fetch_add(1, Ordering::Relaxed);
        println!("take {n} {again}");
        let there = n == after || again && n == after + 1;
        WAITS.fetch_or(there, Ordering::Relaxed);
        there
    }
    pub fn back() {
        WAITS.store(false, Ordering::Relaxed);
        println!("back");
    }
    pub fn known() {}
    /// When it was dialled; 0: no call.
    static DIALLED: AtomicU32 = AtomicU32::new(0);
    static MUTED: AtomicBool = AtomicBool::new(false);
    static LOUD: AtomicU32 = AtomicU32::new(8);
    use core::sync::atomic::AtomicU32;
    pub fn dialled(now: u32) {
        DIALLED.store(now | 1, Ordering::Relaxed);
    }
    pub fn on_call() -> bool {
        DIALLED.load(Ordering::Relaxed) != 0
    }
    /// They answer after two seconds.
    pub fn call(now: u32) -> Option<Call> {
        let at = Some(DIALLED.load(Ordering::Relaxed)).filter(|&d| d != 0)?;
        Some(Call { since: Some(at + 2000).filter(|&s| now >= s), muted: MUTED.load(Ordering::Relaxed), volume: (LOUD.load(Ordering::Relaxed), 16) })
    }
    pub fn caller() -> (Line, [u8; 25]) {
        let mut n = [0; 25];
        n[..12].copy_from_slice(b"+10 555 0100");
        (Line::of(if option_env!("NO_NAME").is_some() { b"" } else { b"Sample One" }), n)
    }
    pub fn hang_up() {
        println!("HANG UP");
        DIALLED.store(0, Ordering::Relaxed);
    }
    pub fn mute() {
        println!("MUTE {}", !MUTED.fetch_xor(true, Ordering::Relaxed));
    }
    pub fn loud(volume: u32) {
        println!("LOUD {volume}");
        LOUD.store(volume, Ordering::Relaxed);
    }
    pub fn hand_back() {
        println!("HAND BACK");
        DIALLED.store(0, Ordering::Relaxed);
    }
    /// One comes, without any pause.
    pub fn comes() {
        WAITS.store(true, Ordering::Relaxed);
    }
    pub fn note() -> Option<Note> {
        WAITS.swap(false, Ordering::Relaxed).then(sample)
    }
    fn sample() -> Note {
        let mut e = [0; ENTRY];
        e[1] = 8;
        e[8..21].copy_from_slice(b"Sample Friend");
        let text = b"Are you coming tonight? We start at eight, and please bring the speaker and the long cable, because the old one broke last time. It's going to be fun, see you there!";
        e[0x44..0x44 + text.len()].copy_from_slice(text);
        Note::of(&e)
    }
}
#[cfg(wp2_sim)]
pub use made_up::{PLAYS, back, call, caller, comes, dialled, hand_back, hang_up, known, loud, mute, note, on_call, song, take};

#[cfg(not(any(target_os = "none", wp2_sim)))]
fn take(_: bool) -> bool {
    false
}
#[cfg(not(any(target_os = "none", wp2_sim)))]
fn back() {}
#[cfg(not(any(target_os = "none", wp2_sim)))]
fn on_call() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texts_become_letters_we_have() {
        assert_eq!(Line::of("It\u{2019}s on\nnow\0old".as_bytes()).str(), "IT'S ON NOW");
        assert_eq!(Line::of("नमस्ते दोस्त".as_bytes()).str(), "");
        assert_eq!(Line::of("Hi 😀 there".as_bytes()).str(), "HI THERE");
        assert_eq!(Line::of(&[b'a'; 300]).str().len(), N);
        assert_eq!(Line::of(&[b'a', 0xE0, 0xA4]).str(), "A"); // cut in the middle of a letter
    }

    #[test]
    fn a_message_is_read_and_drawn() {
        let mut e = [0xFF; ENTRY];
        (e[0], e[1]) = (1, 0x0C);
        let n = Note::of(&e);
        assert_eq!((n.app, n.from.str(), n.text.str()), ("TELEGRAM", "", "NEW MESSAGE. OPEN IT ON YOUR PHONE."));
        e[8..0x44].fill(b'W');
        e[0x44..].fill(b'W');
        let n = Note::of(&e);
        for ms in (0..900).step_by(30) {
            for y in 0..view::SCREEN {
                row(&mut [0; view::SCREEN as usize], y, &n, &page(n.text.str(), 0).0, ms, 30);
            }
        }
    }

    #[test]
    fn pages_hold_the_whole_text() {
        let text = "ONE TWO THREE FOUR FIVE SIX SEVEN EIGHT ".repeat(5);
        let (mut at, mut all) = (0, vec![]);
        while at < text.trim_end().len() {
            let (rows, next) = page(text.trim_end(), at);
            for r in rows {
                assert!(view::wide_of(&text[r.0..r.1], &crate::letters::SMALL) <= WIDE);
                all.extend(text[r.0..r.1].split_whitespace().map(String::from));
            }
            assert!(next > at);
            at = next;
        }
        assert_eq!(all.join(" "), text.trim_end());
        assert_eq!(page("", 0).1, 0);
    }

    #[test]
    fn a_long_title_stays_in_its_window() {
        for ms in (0..60_000).step_by(170) {
            for y in 140..175 {
                let mut line = [FLASH; view::SCREEN as usize];
                ticker(&mut line, y, 146, 130, &"LONG TITLE ".repeat(6), ms);
                assert!(line[..(C - 130) as usize].iter().chain(&line[(C + 130) as usize..]).all(|&p| p == FLASH));
            }
        }
    }
}
