//! Contacts, recent calls and a number pad in the look of the other tools. The lists and the call are the watch's own
//! (found in its 1.0.0.73 software): both lists are only read, nothing of them is kept, logged or sent. Once a call
//! has begun the watch opens its own call screen, and ours takes its place (`talk_row`).
use crate::clips::FLASH;
use crate::dial::{self, DARK, GREY, SOFT, TURN, disc, icon};
use crate::disk::{self, Core};
use crate::phone::Line;
use crate::view::{RED, SCREEN, mix, wide_of, word};
use crate::letters::SMALL;
use crate::logic::Text;
use crate::tools;
use cmf_wp2_ui::C;
use cmf_wp2_ui::motion::{cos, sin};

/// What one entry of a list tells.
#[derive(Clone, Copy)]
pub struct Entry {
    pub name: Name,
    pub number: Number,
    /// Only of a recent call: its kind, minute, hour, day and month.
    pub when: Option<[u8; 5]>,
}

impl Entry {
    pub const EMPTY: Self = Entry { name: Name::EMPTY, number: Number::EMPTY, when: None };
}

/// In our letters, and smaller than a `Line`: seven are at hand, on the app's little stack.
#[derive(Clone, Copy)]
pub struct Name {
    buf: [u8; Name::MOST],
    len: u8,
}

impl Name {
    const MOST: usize = 36;
    pub const EMPTY: Self = Name { buf: [0; Self::MOST], len: 0 };

    pub fn of(raw: &[u8]) -> Self {
        let (mut n, line) = (Self::EMPTY, Line::of(raw));
        for (to, &b) in n.buf.iter_mut().zip(line.str().as_bytes()) {
            *to = b;
            n.len += 1;
        }
        n
    }

    pub fn str(&self) -> &str {
        crate::logic::ascii(&self.buf[..self.len as usize])
    }
}

pub const DIGITS: usize = 25;

#[derive(Clone, Copy, PartialEq)]
pub struct Number {
    /// Ends with a 0, as the watch wants it.
    buf: [u8; DIGITS + 1],
    len: u8,
}

impl Number {
    pub const EMPTY: Self = Number { buf: [0; DIGITS + 1], len: 0 };

    /// Up to the first 0.
    pub fn of(raw: &[u8]) -> Self {
        let mut n = Self::EMPTY;
        raw.iter().take_while(|&&b| b != 0).for_each(|&b| n.push(b));
        n
    }

    pub fn push(&mut self, b: u8) {
        if (self.len as usize) < DIGITS && (0x20..0x7F).contains(&b) {
            self.buf[self.len as usize] = b;
            self.len += 1;
        }
    }

    pub fn pop(&mut self) {
        if self.len > 0 {
            self.len -= 1;
            self.buf[self.len as usize] = 0;
        }
    }

    pub fn bytes(&self) -> &[u8] {
        &self.buf[..self.len as usize]
    }

    pub fn raw(&self) -> &[u8; DIGITS + 1] {
        &self.buf
    }

    /// Can it be called?
    pub fn fits(&self) -> bool {
        self.bytes().iter().any(u8::is_ascii_digit)
    }
}

/// The watch's lists, and how an entry lies in them: how many at most, its size, its name and its number.
pub struct Table {
    pub most: usize,
    pub size: usize,
    pub name: usize,
    pub number: (usize, usize),
}
pub static CONTACTS: Table = Table { most: 30, size: 57, name: 0, number: (32, 25) };
pub static RECENT: Table = Table { most: 20, size: 70, name: 2, number: (0x2C, 25) };

impl Table {
    pub fn read(&self, e: &[u8]) -> Entry {
        let number = Number::of(&e[self.number.0..][..self.number.1]);
        let when = (self.size == RECENT.size).then(|| [e[0], e[0x23], e[0x24], e[0x25], e[0x26]]);
        Entry { name: Name::of(&e[self.name..][..32]), number, when }
    }
}

/// The watch's software 1.0.0.73, the only one the loader for it runs on.
#[cfg(all(target_os = "none", not(wp2_sim)))]
pub mod watch {
    use super::*;
    use core::mem::transmute;

    use crate::phone::get;

    pub fn connected() -> bool {
        get(0x0C, &mut [0; 128])[0] != 0
    }

    fn list(t: &Table) -> usize {
        // the two are where its call answers; anything else is not believed
        let (what, there) = if t.size == CONTACTS.size { (0x28, 0x3800_7928) } else { (0x29, 0x3800_B294) };
        if get(what, &mut [0; 128])[0] == there { there as usize } else { 0 }
    }

    pub fn count(t: &Table) -> usize {
        match list(t) {
            0 => 0,
            // SAFETY: always there
            at => (unsafe { core::ptr::read_volatile(at as *const u32) } as usize).min(t.most),
        }
    }

    #[inline(never)]
    pub fn entry(t: &Table, i: i32, to: &mut Option<Entry>) {
        *to = None;
        let at = list(t);
        if at == 0 || !(0..count(t) as i32).contains(&i) {
            return;
        }
        let mut e = [0u8; 70];
        for (k, to) in e[..t.size].iter_mut().enumerate() {
            // SAFETY: inside the list
            *to = unsafe { core::ptr::read_volatile((at + 4 + i as usize * t.size + k) as *const u8) };
        }
        *to = Some(t.read(&e[..t.size]));
    }

    /// The watch can also call by a place in its lists, but then a list that changes meanwhile calls someone else.
    pub fn dial(number: &'static Number) -> bool {
        #[repr(C)]
        struct Call {
            kind: u8,
            at: u8,
            delete: u8,
            _pad: u8,
            number: *const u8,
        }
        let c = Call { kind: 2, at: 0, delete: 0, _pad: 0, number: number.raw().as_ptr() };
        // SAFETY: the call its own dialer makes; its Bluetooth thread reads the number later, so that must stay
        unsafe {
            let f: extern "C" fn(u32, *const Call) -> i32 = transmute(0x100E_07B9usize);
            f(0x36, &c) >= 0
        }
    }
}

#[cfg(wp2_sim)]
pub mod watch {
    use super::*;
    const NAMES: [(&str, &str); 7] = [
        ("Sample One", "+10 555 0100"), ("Sample Two", "5550101"), ("A long sample name here", "5550102"), ("Home", "5550103"),
        ("Office", "5550104"), ("\u{0928}\u{092E}\u{0942}\u{0928}\u{093E}", "5550105"), ("Zed", "5550106"),
    ];
    pub fn connected() -> bool {
        option_env!("NO_PHONE").is_none()
    }
    pub fn count(t: &Table) -> usize {
        if option_env!("NO_LISTS").is_some() { 0 } else if t.size == CONTACTS.size { 7 } else { 4 }
    }
    pub fn entry(t: &Table, i: i32, to: &mut Option<Entry>) {
        *to = made_up(t, i as usize);
    }
    fn made_up(t: &Table, i: usize) -> Option<Entry> {
        let (name, number) = *NAMES.get(i).filter(|_| i < count(t))?;
        let mut e = std::vec![0u8; t.size];
        e[t.name..][..name.len()].copy_from_slice(name.as_bytes());
        e[t.number.0..][..number.len()].copy_from_slice(number.as_bytes());
        if t.size == RECENT.size {
            (e[0], e[0x23], e[0x24], e[0x25], e[0x26]) = (i as u8 % 3, 5 + i as u8, 14, 29, 12);
        }
        Some(t.read(&e))
    }
    pub fn dial(number: &'static Number) -> bool {
        crate::phone::dialled(crate::device::sim_now());
        println!("DIAL {:?}", String::from_utf8_lossy(number.bytes()));
        true
    }
}

const SIGN: i32 = 13;

fn width(b: u8) -> i32 {
    if matches!(b, b'+' | b'*' | b'#') { SIGN + 3 } else { wide_of(crate::logic::ascii(&[b]), &SMALL) }
}

/// Row `y` of a number, with the signs our letters lack; its end is what counts when it is too long.
pub fn number(line: &mut [u16], y: i32, cx: i32, top: i32, half: i32, text: &[u8], ink: u16) {
    if !(top..top + SMALL.height).contains(&y) {
        return;
    }
    let mut text = text;
    while text.iter().map(|&b| width(b)).sum::<i32>() > 2 * half {
        text = &text[1..];
    }
    let mut x = cx - text.iter().map(|&b| width(b)).sum::<i32>() / 2;
    for &b in text {
        let w = width(b);
        let mid = x + (w - 3) / 2;
        if matches!(b, b'+' | b'*' | b'#') {
            let dy = (y - top - SMALL.height / 2).abs();
            for d in -6..=6i32 {
                let a = d.abs();
                let on = match b {
                    b'+' => a <= 1 || dy <= 1 && a <= 6,
                    b'*' => (a <= 1 || dy <= 1 || (a - dy).abs() <= 1) && a * a + dy * dy <= 40,
                    _ => a == 3 || a == 2 || dy == 3 || dy == 2,
                };
                if on && dy <= 6 {
                    line[(mid + d) as usize] = ink;
                }
            }
        } else {
            word(line, y, mid, top, crate::logic::ascii(&[b]), ink);
        }
        x += w;
    }
}

/// Without its end when it is wider than that.
fn cut(text: &str, wide: i32) -> &str {
    let mut end = text.len();
    while wide_of(text.get(..end).unwrap_or(""), &SMALL) > wide {
        end -= 1;
    }
    text.get(..end).unwrap_or("")
}

/// Black letters twice as large on the green, or once when they are too many.
fn twice(line: &mut [u16], y: i32, middle: i32, text: &str) {
    if wide_of(text, &SMALL) > 184 {
        return word(line, y, C, middle - SMALL.height / 2, cut(text, 370), 0);
    }
    crate::view::double(line, y, middle - SMALL.height, text, FLASH, 0);
}

/// How high the band of the chosen one reaches, and where the others are.
const BAND: i32 = 46;
const NEXT: i32 = 78;
const FAR: i32 = 42;
pub const CLOSE: (i32, i32, i32) = (C, 418, 22);

/// The height of the row `p` places below the chosen one, in 256ths.
fn place(p: i32) -> i32 {
    let a = p.abs();
    let up = if a <= 256 { NEXT * a / 256 } else { NEXT + FAR * (a - 256) / 256 };
    C + if p < 0 { -up } else { up }
}

/// The names around the chosen one: two above and two below, and one more while they move.
pub const NEAR: usize = 7;
pub struct List<'a> {
    /// Or the recent calls.
    pub contacts: bool,
    pub near: &'a [Option<Entry>; NEAR],
    pub at: i32,
    pub count: i32,
    /// Still so far from its place, in 256ths of a row.
    pub off: i32,
}

pub fn title(e: &Entry) -> (&str, bool) {
    let s = e.name.str();
    (s, !s.is_empty())
}

impl List<'_> {
    pub fn row(&self, line: &mut [u16], y: i32) {
        line.fill(0);
        // never by 0, not even for nothing: the compiler works this out for the pad too, and there the watch's chip ends the app
        let lit = (self.at + (self.count > 0) as i32) * 60 / self.count.max(1);
        dial::ring(line, y, (222, 230), &|dx, dy| {
            let a = dial::angle(dx, dy);
            let (n, at) = (a / (TURN / 60), a % (TURN / 60));
            if at < 130 { (0, 0) } else { (if n < lit { FLASH } else { DARK }, 8) }
        });
        word(line, y, C, 50, tools::name(if self.contacts { tools::CONTACTS } else { tools::RECENT }), FLASH);
        let up = (y - C).abs();
        if self.count == 0 {
            word(line, y, C, 200, "NOTHING HERE", SOFT);
            word(line, y, C, 240, if self.contacts { "ADD THEM IN THE" } else { "NO CALLS YET" }, GREY);
            if self.contacts {
                word(line, y, C, 270, "PHONE'S WATCH APP", GREY);
            }
        } else {
            if up <= BAND {
                let half = 208 - up;
                line[(C - half - 7) as usize..(C + half + 7) as usize].fill(DARK);
                line[(C - half) as usize..(C + half) as usize].fill(FLASH);
            }
            for (k, e) in self.near.iter().enumerate() {
                let Some(e) = e else { continue };
                let p = (k as i32 - NEAR as i32 / 2) * 256 + self.off;
                if p.abs() > 2 * 256 + 128 {
                    continue;
                }
                let (cy, (name, named)) = (place(p), title(e));
                if p == 0 {
                    match (named, e.when) {
                        (true, _) => twice(line, y, C - 12, name),
                        _ => number(line, y, C, C - 26, 180, e.number.bytes(), 0),
                    }
                    match e.when {
                        Some(w) => when(line, y, C + 18, &w),
                        None if named => number(line, y, C, C + 18, 170, e.number.bytes(), 0),
                        None => {}
                    }
                } else if (y - cy).abs() <= SMALL.height {
                    let ink = if up <= BAND { 0 } else { mix(SOFT, 0, (p.abs() - 128).clamp(0, 512) as u32 / 32) };
                    let half = if p.abs() > 384 { 140 } else { 180 };
                    if named {
                        word(line, y, C, cy - SMALL.height / 2, cut(name, 2 * half), ink);
                    } else {
                        number(line, y, C, cy - SMALL.height / 2, half, e.number.bytes(), ink);
                    }
                }
            }
        }
        disc(line, y, CLOSE, DARK);
        icon(line, y, (CLOSE.0, CLOSE.1), dial::EXIT, FLASH);
    }
}

/// "14:05  29 DEC".
fn when(line: &mut [u16], y: i32, top: i32, w: &[u8; 5]) {
    let mut buf = [0; 5];
    word(line, y, C - 46, top, crate::logic::clock(w[2], w[1], false, &mut buf), 0);
    word(line, y, C + 42, top, Text::date(0, w[3], w[4]).str().get(4..).unwrap_or(""), 0);
}

/// By how many rows a tap at this height moves; 0 is the chosen one.
pub fn tapped(y: i32) -> Option<i32> {
    if (y - C).abs() <= BAND {
        return Some(0);
    }
    [-2, -1, 1, 2].into_iter().find(|&k| (place(k * 256) - y).abs() <= FAR / 2)
}

/// The pad: twelve keys clockwise around, CALL in the middle and at the bottom what takes one back.
pub static KEYS: [u8; 14] = *b"123456789*0#CX";
const KEY: i32 = 31;

/// How far out the keys are, and how large CALL is.
const AROUND: i32 = 180;
const MIDDLE: i32 = 54;
/// Where the number is.
const TYPED: i32 = C - 102;

fn spot(k: usize) -> (i32, i32) {
    if KEYS[k] == b'C' {
        return (C, C);
    }
    // the bottom one is the thirteenth
    let a = (TURN / 2 + (if k == 13 { 0 } else { k as i32 + 1 }) * TURN / 13) % TURN;
    (C + (AROUND * sin(a as u16) >> 14), C - (AROUND * cos(a as u16) >> 14))
}

fn size(k: usize) -> i32 {
    if KEYS[k] == b'C' { MIDDLE } else { KEY }
}

pub fn key(x: i32, y: i32) -> Option<u8> {
    (0..KEYS.len()).find(|&k| {
        let (cx, cy) = spot(k);
        (x - cx).pow(2) + (y - cy).pow(2) <= (size(k) + 8).pow(2)
    }).map(|k| KEYS[k])
}

pub fn pad_row(line: &mut [u16], y: i32, typed: &Number, held: Option<u8>) {
    line.fill(0);
    dial::ring(line, y, (226, 231), &|dx, dy| (if dial::angle(dx, dy) % (TURN / 3) < TURN / 6 { FLASH } else { DARK }, 8));
    if typed.len == 0 {
        word(line, y, C, TYPED, "DIALER", GREY);
    } else {
        number(line, y, C, TYPED, 108, typed.bytes(), 0xFFFF);
    }
    for (k, &b) in KEYS.iter().enumerate() {
        let (cx, cy) = spot(k);
        if (y - cy).abs() > size(k) + 1 {
            continue;
        }
        let on = held == Some(b);
        match b {
            b'C' => {
                let ready = typed.fits();
                disc(line, y, (cx, cy, MIDDLE), if on { 0xFFFF } else if ready { FLASH } else { DARK });
                dial::large_icon(line, y, cy - 32, tools::DIALER, if ready { 0 } else { FLASH });
            }
            b'X' => {
                disc(line, y, (cx, cy, KEY), if on { FLASH } else { DARK });
                icon(line, y, (cx, cy), dial::EXIT, if on { 0 } else { FLASH });
            }
            _ => {
                disc(line, y, (cx, cy, KEY), FLASH);
                if !on {
                    disc(line, y, (cx, cy, KEY - 2), DARK);
                }
                number(line, y, cx, cy - SMALL.height / 2, KEY, &[b], if on { 0 } else { 0xFFFF });
            }
        }
    }
}

/// Before, while and after calling.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Stage {
    Ask,
    Calling,
    NoPhone,
    Failed,
}

pub fn stage_row(line: &mut [u16], y: i32, stage: Stage, e: &Entry, ms: u32) {
    let ink = if matches!(stage, Stage::Ask | Stage::Calling) { FLASH } else { RED };
    let lit = if stage == Stage::Calling { (ms / 50 % 61) as i32 } else { 60 };
    let core = Core { open: ms, lit, spin: if stage == Stage::Calling { disk::spin(ms) } else { 0 }, ..Core::new(tools::DIALER, ink) };
    if !core.row(line, y) {
        return;
    }
    let lines = match stage {
        Stage::Ask | Stage::Calling => {
            if e.name.str().is_empty() {
                number(line, y, C, 170, 150, e.number.bytes(), 0);
            } else {
                word(line, y, C, 156, cut(e.name.str(), 280), 0);
                number(line, y, C, 192, 140, e.number.bytes(), 0);
            }
            if stage == Stage::Calling {
                return word(line, y, C, 268, "CALLING", 0);
            }
            if (y - BUTTON.1).abs() <= BUTTON.2 {
                let round = cmf_wp2_ui::motion::isqrt(BUTTON.2 * BUTTON.2 - (y - BUTTON.1).pow(2));
                line[(C - BUTTON.0 - round) as usize..(C + BUTTON.0 + round) as usize].fill(0);
            }
            return word(line, y, C, BUTTON.1 - SMALL.height / 2, "CALL", FLASH);
        }
        Stage::NoPhone => ["PHONE IS NOT", "CONNECTED", "FOR CALLS"],
        Stage::Failed => ["NO CALL HERE", "LOOK AT YOUR", "PHONE"],
    };
    for (i, l) in lines.iter().enumerate() {
        word(line, y, C, 184 + 32 * i as i32, l, 0);
    }
}

/// Half its straight part, its middle and its radius.
const BUTTON: (i32, i32, i32) = (54, 288, 32);

/// The way back, with its middle at that height.
pub fn on_close(x: i32, y: i32, at: i32) -> bool {
    (y - at).abs() < 36 && (x - C).abs() < 60
}

pub fn on_call(x: i32, y: i32) -> bool {
    (y - BUTTON.1).abs() <= BUTTON.2 + 6 && (x - C).abs() <= BUTTON.0 + BUTTON.2
}

/// What a tap does during a call.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Talk {
    HangUp,
    Mute,
    Louder,
}
const TALKS: [(Talk, i32, i32, i32); 3] = [(Talk::HangUp, C, 362, 46), (Talk::Mute, 136, 292, 35), (Talk::Louder, 330, 292, 35)];

pub fn talk(x: i32, y: i32) -> Option<Talk> {
    TALKS.iter().find(|t| (x - t.1).pow(2) + (y - t.2).pow(2) <= (t.3 + 10).pow(2)).map(|t| t.0)
}

/// The next volume for a tap: up to the loudest, and from there to a quiet one.
pub fn louder((now, most): (u32, u32)) -> u32 {
    if now >= most { (most / 4).max(1) } else { (now + (most / 4).max(1)).min(most) }
}

/// Row `y` of a running call, `ms` after its screen opened; `time`: how long they talk, or what happens instead.
pub fn talk_row(line: &mut [u16], y: i32, call: &crate::phone::Call, who: &(Line, [u8; 25]), time: Text, ms: u32) {
    let (now, most) = call.volume;
    let core = Core { open: ms, lit: (now * 60 / most.max(1)) as i32, spin: disk::spin(ms), ..Core::new(tools::DIALER, FLASH) };
    if !core.row(line, y) {
        return;
    }
    let name = who.0.str();
    if name.is_empty() {
        number(line, y, C, 122, 130, Number::of(&who.1).bytes(), 0);
    } else {
        word(line, y, C, 122, cut(name, 260), 0);
    }
    if time.str().as_bytes().first().is_some_and(u8::is_ascii_digit) {
        disk::figures(line, y, 202, time.str());
    } else {
        word(line, y, C, 190, time.str(), 0); // the figures know few letters
    }
    for (what, cx, cy, r) in TALKS {
        let red = what == Talk::HangUp || what == Talk::Mute && call.muted;
        let ink = if red { 0xFFFF } else { FLASH };
        disc(line, y, (cx, cy, r), if red { RED } else { 0 });
        match what {
            Talk::HangUp => icon(line, y, (cx, cy), tools::DIALER, ink),
            Talk::Louder => icon(line, y, (cx, cy), tools::VOLUME, ink),
            Talk::Mute => mic(line, y - cy, cx, ink, call.muted),
        }
    }
}

/// A microphone around `cx`, `dy` below its middle; crossed out when it is off.
fn mic(line: &mut [u16], dy: i32, cx: i32, ink: u16, off: bool) {
    let round = |r: i32, dy: i32| cmf_wp2_ui::motion::isqrt((r * r - dy * dy).max(0));
    let mut fill = |from: i32, to: i32| line[(cx + from) as usize..(cx + to) as usize].fill(ink);
    match dy {
        -15..=4 => {
            let half = round(6, if dy < -9 { dy + 9 } else { (dy + 1).max(0) });
            fill(-half, half);
        }
        10..=14 => fill(-1, 1),
        15..=16 => fill(-6, 6),
        _ => {}
    }
    if (-2..=11).contains(&dy) {
        let (out, inner) = (round(11, dy.max(0)), if dy < 10 { round(9, dy.max(0)) } else { 0 });
        fill(-out, -inner);
        fill(inner, out);
    }
    if off && dy.abs() <= 16 {
        fill(dy - 2, dy + 2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entries_are_read_where_the_watch_keeps_them() {
        let mut e = [0u8; 57];
        e[..6].copy_from_slice(b"Sample");
        e[32..38].copy_from_slice(b"+12 34");
        let c = CONTACTS.read(&e);
        assert_eq!((c.name.str(), c.number.bytes(), c.when), ("SAMPLE", &b"+12 34"[..], None));
        let mut e = [0u8; 70];
        (e[0], e[2], e[0x23], e[0x24], e[0x25], e[0x26], e[0x2C]) = (1, b'A', 5, 14, 29, 12, b'7');
        let r = RECENT.read(&e);
        assert_eq!((r.name.str(), r.number.bytes(), r.when), ("A", &b"7"[..], Some([1, 5, 14, 29, 12])));
        // full to the brim, without an end
        assert_eq!(CONTACTS.read(&[b'9'; 57]).number.bytes().len(), 25);
        assert_eq!(CONTACTS.read(&[b'9'; 57]).number.raw()[25], 0);
    }

    #[test]
    fn a_number_is_typed_and_taken_back() {
        let mut n = Number::EMPTY;
        n.pop();
        assert!(!n.fits());
        (0..40).for_each(|_| n.push(b'4'));
        assert_eq!((n.bytes().len(), n.raw()[DIGITS]), (DIGITS, 0));
        (0..40).for_each(|_| n.pop());
        assert_eq!(n.raw(), &[0; DIGITS + 1]);
        n.push(b'*');
        assert!(!n.fits());
        n.push(b'1');
        assert!(n.fits());
    }

    #[test]
    fn every_touch_means_one_thing() {
        for (k, &b) in KEYS.iter().enumerate() {
            let (x, y) = spot(k);
            assert_eq!(key(x, y), Some(b));
            assert!((x - C).pow(2) + (y - C).pow(2) < 205 * 205, "{k} is on the round screen");
        }
        for (k, l) in (0..14).flat_map(|k| (0..k).map(move |l| (k, l))) {
            let ((a, b), (c, d)) = (spot(k), spot(l));
            assert!((a - c).pow(2) + (b - d).pow(2) > (size(k) + size(l) + 16).pow(2), "{k} and {l} are apart");
        }
        assert_eq!(spot(13), (C, C + AROUND));
        assert!(spot(5).1 < 80 && spot(0).0 < C, "clockwise from the bottom");
        assert_eq!((tapped(C), tapped(C - 78), tapped(C + 78), tapped(C - 120), tapped(C + 120), tapped(20)), (Some(0), Some(-1), Some(1), Some(-2), Some(2), None));
        assert!(on_call(C, 288) && !on_call(C, 384) && !on_call(C, 200));
    }

    #[test]
    fn all_can_be_drawn() {
        let mut line = [0u16; SCREEN as usize];
        let long = Entry { name: Name::of(b"A very long sample name of 32 xx"), number: Number::of(b"+*#1234567890123456789012"), when: None };
        let near = [Some(long), None, Some(Entry { name: Name::EMPTY, ..long }), Some(Entry { when: Some([255; 5]), ..long }), Some(long), None, Some(long)];
        for y in 0..SCREEN {
            for off in [-256, -100, 0, 77, 256] {
                for count in [0, 1, 30] {
                    List { contacts: count > 1, near: &near, at: 0, count, off }.row(&mut line, y);
                }
            }
            for held in [None, Some(b'#'), Some(b'C'), Some(b'X')] {
                pad_row(&mut line, y, &long.number, held);
                pad_row(&mut line, y, &Number::EMPTY, held);
            }
            for s in [Stage::Ask, Stage::Calling, Stage::NoPhone, Stage::Failed] {
                for ms in [0, 200, 400, 9999] {
                    stage_row(&mut line, y, s, &long, ms);
                }
            }
        }
    }

    #[test]
    fn a_call_can_be_ended_muted_and_made_louder() {
        assert_eq!((talk(233, 362), talk(136, 292), talk(330, 292), talk(233, 200)), (Some(Talk::HangUp), Some(Talk::Mute), Some(Talk::Louder), None));
        assert_eq!((louder((8, 16)), louder((15, 16)), louder((16, 16)), louder((1, 1)), louder((0, 0))), (12, 16, 4, 1, 1));
        let who = (Line::of(b"A name that is far too long for it"), [0; 25]);
        for (since, muted, volume) in [(None, false, (0, 0)), (Some(1), true, (16, 16))] {
            let call = crate::phone::Call { since, muted, volume };
            for ms in [0, 100, 300, 5000] {
                for y in 0..466 {
                    talk_row(&mut [0; 466], y, &call, &who, Text::word("CALLING"), ms);
                }
            }
        }
        // nobody known
        (0..466).for_each(|y| talk_row(&mut [0; 466], y, &crate::phone::Call { since: None, muted: false, volume: (1, 16) }, &(Line::EMPTY, [0; 25]), Text::word("ENDING"), 900));
    }
}
