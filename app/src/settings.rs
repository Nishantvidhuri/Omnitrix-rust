//! The hidden settings on the watch. Each is a choice from a list, kept as its place in the list.
use crate::clips::{HOLD_MS, NIGHT_EYES, SLAM};
use crate::logic::Text;
use core::sync::atomic::{AtomicU8, Ordering::Relaxed};

pub const COUNT: usize = 12;
/// So many are kept one behind the other; the last two have a place of their own (main.rs `keep`), so that all else stays where it was.
pub const KEPT: usize = 10;
pub const COOLDOWN: usize = 0;
pub const STAYS: usize = 1;
pub const SLIDE: usize = 2;
pub const SWIPE: usize = 3;
pub const HIT: usize = 4;
pub const NIGHT: usize = 5;
pub const BUZZ: usize = 6;
pub const RUB: usize = 7;
pub const WATER: usize = 8;
pub const MEDS: usize = 9;
/// Does the screen never go off?
pub const SCREEN: usize = 10;
/// Do the phone's messages show?
pub const MESSAGES: usize = 11;

/// Seconds, how sensitive, or minutes; an empty list is a switch.
static LISTS: [(&str, &[u8]); COUNT] = [
    ("COOLDOWN", &[0, 5, 10, 20, 30, 60]),
    ("ALIEN STAYS", &[5, 10, 15, 20, 30, 60]),
    ("GLASS SLIDE", &[]),
    ("GLASS SWIPE", &[]),
    ("SLAM", &[]),
    ("NIGHT EYES", &[]),
    ("VIBRATION", &[]),
    ("RING RUB", &[0, 1, 2, 3]),
    ("WATER", &[0, 30, 60, 90, 120]),
    ("MEDS", &[]),
    ("SCREEN ON", &[]),
    ("MESSAGES", &[]),
];

/// As built in the Studio.
const fn stays() -> u8 {
    match HOLD_MS / 1000 {
        0..=7 => 0,
        8..=12 => 1,
        13..=17 => 2,
        18..=25 => 3,
        26..=45 => 4,
        _ => 5,
    }
}
const FRESH: [u8; COUNT] = [3, stays(), 0, 0, (SLAM > 0) as u8, NIGHT_EYES as u8, 1, 2, 3, 1, 1, 1];

static NOW: [AtomicU8; COUNT] = [
    AtomicU8::new(FRESH[0]),
    AtomicU8::new(FRESH[1]),
    AtomicU8::new(FRESH[2]),
    AtomicU8::new(FRESH[3]),
    AtomicU8::new(FRESH[4]),
    AtomicU8::new(FRESH[5]),
    AtomicU8::new(FRESH[6]),
    AtomicU8::new(FRESH[7]),
    AtomicU8::new(FRESH[8]),
    AtomicU8::new(FRESH[9]),
    AtomicU8::new(FRESH[10]),
    AtomicU8::new(FRESH[11]),
];

fn choices(i: usize) -> u8 {
    (LISTS[i].1.len() as u8).max(2)
}

/// What was kept; a value no list has stays as built.
pub fn load(kept: &[u8]) {
    for (i, &v) in kept.iter().enumerate().take(COUNT) {
        if v < choices(i) {
            NOW[i].store(v, Relaxed);
        }
    }
}

/// What was not changed is kept as such, so that a new build can bring another value.
pub fn kept() -> [u8; COUNT] {
    core::array::from_fn(|i| Some(NOW[i].load(Relaxed)).filter(|&v| v != FRESH[i]).unwrap_or(u8::MAX))
}

/// The last two as the top bits of a byte, set when off.
pub fn top_bits() -> u8 {
    (!on(SCREEN) as u8) << 7 | (!on(MESSAGES) as u8) << 6
}

pub fn load_top(b: u8) {
    NOW[SCREEN].store(1 - (b >> 7), Relaxed);
    NOW[MESSAGES].store(1 - (b >> 6 & 1), Relaxed);
}

/// So many choices on, no farther than the ends; a switch goes over with either turn. `false`: it stays.
pub fn step(i: usize, delta: i16) -> bool {
    let was = NOW[i].load(Relaxed);
    let to = if LISTS[i].1.is_empty() { 1 - was } else { (was as i16 + delta.signum()).clamp(0, choices(i) as i16 - 1) as u8 };
    NOW[i].store(to, Relaxed);
    to != was
}

/// How many choices there are, and up to which one it is set.
pub fn place(i: usize) -> (i32, i32) {
    (choices(i) as i32, NOW[i].load(Relaxed) as i32 + 1)
}

pub fn on(i: usize) -> bool {
    NOW[i].load(Relaxed) != 0
}

/// How sensitive: 0 is off.
pub fn level(i: usize) -> usize {
    NOW[i].load(Relaxed) as usize
}

/// Minutes from one reminder to the next; 0: none.
pub fn water() -> u32 {
    LISTS[WATER].1[level(WATER)] as u32
}

/// Of COOLDOWN or STAYS.
pub fn ms(i: usize) -> u32 {
    let v = NOW[i].load(Relaxed);
    // exactly as built, also when that is not in the list
    if i == STAYS && v == FRESH[i] { HOLD_MS } else { LISTS[i].1[v as usize] as u32 * 1000 }
}

pub fn name(i: usize) -> &'static str {
    LISTS[i].0
}

pub fn value(i: usize) -> Text {
    if i == RUB {
        return Text::word(["OFF", "LOW", "MID", "HIGH"][level(i) & 3]);
    }
    if i == WATER && water() > 0 {
        return Text::minutes(water());
    }
    if i != WATER && !LISTS[i].1.is_empty() && ms(i) > 0 {
        return Text::seconds(ms(i) / 1000);
    }
    Text::word(if on(i) { "ON" } else { "OFF" })
}

#[cfg(test)]
mod tests {
    use super::*;

    // one test: the settings are shared
    #[test]
    fn every_setting_goes_round_and_comes_back_from_the_storage() {
        assert_eq!((ms(COOLDOWN), ms(STAYS)), (20_000, HOLD_MS));
        let first = kept();
        assert_eq!((first, value(COOLDOWN).str(), value(BUZZ).str()), ([u8::MAX; COUNT], "20 S", "ON"));
        // only those that no other test looks at
        for i in [HIT, BUZZ] {
            let was = on(i);
            assert!(step(i, -1));
            assert_eq!((on(i), value(i).str()), (!was, if was { "OFF" } else { "ON" }));
            let changed = kept();
            assert!(step(i, -1));
            assert_eq!(kept(), first);
            load(&changed);
            assert_eq!(on(i), !was);
            assert!(step(i, -1));
        }
        load(&[9, 200, 9, 9, 9, 9, 7, 9, 5, 2]);
        assert_eq!((water(), value(WATER).str()), (90, "90 M"));
        assert_eq!(kept(), first, "nonsense is not taken");
        for i in [SCREEN, MESSAGES] {
            assert!(step(i, 1) && top_bits().count_ones() == 1);
            let bits = top_bits();
            assert!(step(i, 1) && top_bits() == 0);
            load_top(bits | 5);
            assert!(!on(i) && step(i, 1) && kept() == first);
        }
        load(&[]);
        assert_eq!(kept(), first);
        // to the end and not farther
        assert!(step(COOLDOWN, 9) && step(COOLDOWN, 1) && !step(COOLDOWN, 1));
        assert_eq!((place(COOLDOWN), value(COOLDOWN).str()), ((6, 6), "60 S"));
        assert!(step(COOLDOWN, -1) && step(COOLDOWN, -1));
    }
}
