//! The reminders to drink water and to take medicine: when they are due, and what they show.
use crate::{chill, med_art, view, water_art};
use cmf_wp2_app::Time;

/// So long it stays and buzzes without a touch, and how often it buzzes.
pub const SHOW_MS: u32 = 60_000;
pub const BUZZ_MS: u32 = 2_000;
/// From this hour until that one nobody is woken.
const QUIET: (u32, u32) = (22 * 60, 8 * 60);
/// The green of the picture.
const GREEN: u16 = 28 << 8 & 0xF800 | 192 << 3 & 0x07E0 | 82 >> 3;

/// Minutes since a day long ago.
pub fn stamp(t: &Time) -> u32 {
    // a year from March on: the leap day is its last
    let (y, m) = if t.month > 2 { (t.year as u32 % 100 + 100, t.month as u32 - 3) } else { (t.year as u32 % 100 + 99, t.month as u32 + 9) };
    (y * 365 + y / 4 + (153 * m + 2) / 5 + t.day as u32) * 1440 + of_day(t)
}

pub fn of_day(t: &Time) -> u32 {
    t.hour as u32 * 60 + t.minute as u32
}

pub fn quiet(minute: u32) -> bool {
    minute >= QUIET.0 || minute < QUIET.1
}

/// Minutes until the next reminder; one that would come at night waits for the morning.
pub fn wait(every: u32, minute: u32) -> u32 {
    let at = (minute + every) % 1440;
    every + if quiet(at) { (QUIET.1 + 1440 - at) % 1440 } else { 0 }
}

/// The medicine's times, also at night.
const DOSES: [u32; 2] = [10 * 60, 22 * 60];
/// Without an answer it comes back after so many minutes, so many times.
pub const AGAIN: u32 = 10;
pub const TRIES: u8 = 6;

/// Minutes until the next medicine, never now.
pub fn dose(minute: u32) -> u32 {
    DOSES.iter().map(|d| (d + 1439 - minute) % 1440 + 1).min().unwrap_or(1440)
}

#[derive(Debug, PartialEq)]
pub enum Left {
    /// Still to come.
    Go,
    /// It should have come while the app was closed.
    Missed,
    /// Nothing useful was kept: start anew.
    Anew,
}

/// A medicine missed for hours is not shown any more: the next one may be near.
pub fn left(due: u32, t: &Time, med: bool) -> Left {
    match due as i64 - stamp(t) as i64 {
        _ if due == 0 => Left::Anew,
        1..=720 => Left::Go,
        -180..=0 if med => Left::Missed,
        -1440..=0 if !med && !quiet(of_day(t)) => Left::Missed,
        _ => Left::Anew,
    }
}

pub fn row(line: &mut [u16], y: i32, med: bool) {
    line.fill(0);
    let half = 233 - (y - 233).abs();
    line[(233 - half).max(0) as usize..(233 + half).max(0) as usize].fill(GREEN);
    let (p, at) = if med { (&chill::PILLS, med_art::AT) } else { (&chill::DRINK, water_art::AT) };
    let (w, h) = p.sides();
    chill::picture(line, y, p, (at.0 + w / 2, at.1 + h / 2), p.size, w, 0);
    if med {
        view::word(line, y, 233, 393, "MEDS", 0);
    }
}

/// The answers: what each says, its minutes (0: taken), and its button.
const ANSWERS: [(&str, u32, (i32, i32), (i32, i32)); 4] =
    [("TAKEN", 0, (93, 373), (68, 168)), ("10 M", 10, (52, 164), (236, 340)), ("30 M", 30, (177, 289), (236, 340)), ("1 H", 60, (302, 414), (236, 340))];

/// The button there.
pub fn answer(x: i32, y: i32) -> Option<u32> {
    ANSWERS.iter().find(|a| (a.2.0 - 6..a.2.1 + 6).contains(&x) && (a.3.0 - 15..a.3.1 + 15).contains(&y)).map(|a| a.1)
}

pub fn answers_row(line: &mut [u16], y: i32) {
    line.fill(0);
    view::word(line, y, 233, 197, "SNOOZE", 0xD6BA);
    for (text, minutes, (from, to), (top, end)) in ANSWERS {
        if (top..end).contains(&y) {
            // round corners
            let deep = (24 - (y - top).min(end - 1 - y)).max(0);
            let cut = 24 - cmf_wp2_ui::motion::isqrt(24 * 24 - deep * deep);
            line[(from + cut) as usize..(to - cut) as usize].fill(if minutes == 0 { GREEN } else { 0x2965 });
            view::word(line, y, (from + to) / 2, (top + end) / 2 - 11, text, if minutes == 0 { 0 } else { 0xFFFF });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(month: u8, day: u8, hour: u8, minute: u8) -> Time {
        Time { year: 2026, month, day, hour, minute, ..Time::default() }
    }

    #[test]
    fn it_comes_every_time_but_not_at_night() {
        assert_eq!(wait(90, 10 * 60), 90);
        assert_eq!(wait(90, 20 * 60 + 29), 90, "21:59");
        assert_eq!(wait(90, 21 * 60), 11 * 60, "22:30 becomes 8:00");
        assert_eq!(wait(90, 2 * 60), 6 * 60, "opened at night: 8:00");
        assert_eq!(wait(90, 6 * 60 + 30), 90);
        for minute in 0..1440 {
            for every in [30, 60, 90, 120] {
                let w = wait(every, minute);
                assert!(!quiet((minute + w) % 1440) && (every..=720).contains(&w), "{every} {minute} {w}");
            }
        }
    }

    #[test]
    fn a_closed_app_and_a_restart_keep_the_time() {
        let now = at(12, 29, 14, 0);
        let due = stamp(&now) + 90;
        assert_eq!(left(due, &now, false), Left::Go);
        assert_eq!(left(due, &at(12, 29, 15, 29), false), Left::Go);
        assert_eq!(left(due, &at(12, 29, 15, 30), false), Left::Missed);
        assert_eq!(left(due, &at(12, 30, 6, 0), false), Left::Anew, "not at night");
        assert_eq!(left(0, &now, true), Left::Anew);
        assert_eq!(left(stamp(&now) + 5000, &now, false), Left::Anew, "the clock was moved");
        assert_eq!(left(due, &at(12, 29, 18, 0), true), Left::Missed);
        assert_eq!(left(due, &at(12, 29, 20, 0), true), Left::Anew, "too late for that one");
    }

    #[test]
    fn days_follow_each_other() {
        let mut last = stamp(&Time { year: 2025, month: 12, day: 31, ..Time::default() });
        for year in 2026..2032u16 {
            for (month, days) in [31, if year % 4 == 0 { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31].into_iter().enumerate() {
                for day in 1..=days {
                    let now = stamp(&Time { year, month: month as u8 + 1, day, ..Time::default() });
                    assert_eq!(now, last + 1440, "{year} {month} {day}");
                    last = now;
                }
            }
        }
    }

    #[test]
    fn medicine_at_ten_and_ten() {
        assert_eq!((dose(0), dose(599), dose(600), dose(601), dose(1319), dose(1320), dose(1439)), (600, 1, 720, 719, 1, 720, 601));
    }

    #[test]
    fn every_answer_has_its_button_on_the_round_screen() {
        assert_eq!((answer(233, 118), answer(108, 288), answer(233, 288), answer(358, 288)), (Some(0), Some(10), Some(30), Some(60)));
        assert_eq!((answer(233, 200), answer(233, 430), answer(20, 118)), (None, None, None));
        for (_, _, (from, to), (top, end)) in ANSWERS {
            for (x, y) in [(from, top + 24), (to, top + 24), (from, end - 24), (to, end - 24), (from + 24, top), (to - 24, end)] {
                assert!((x - 233).pow(2) + (y - 233).pow(2) < 233 * 233, "{x} {y}");
            }
        }
        let mut line = [0u16; 466];
        (0..466).for_each(|y| answers_row(&mut line, y));
    }

    #[test]
    fn the_picture_is_a_green_square_with_the_drawing() {
        for med in [false, true] {
        let (mut line, mut black, mut green) = ([0u16; 466], 0, 0);
        for y in 0..466 {
            row(&mut line, y, med);
            let half = 233 - (y - 233).abs();
            let inside = &line[(233 - half) as usize..(233 + half) as usize];
            black += inside.iter().filter(|&&p| p == 0).count();
            green += inside.iter().filter(|&&p| p == GREEN).count();
        }
        assert!((8_000..25_000).contains(&black) && green > 80_000, "{black} {green}");
        }
    }
}
