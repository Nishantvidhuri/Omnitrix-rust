// Drawing. One screen buffer, so each part repaints only its own box.
use crate::shapes;
use crate::clips::{FLASH, ON_COLOUR};
use crate::bits::{Bars, EACH, nth};
use crate::letters::{BIG, Letters, SHOE, SMALL};
use crate::logic::{Info, Text};
use crate::clips::{OPENING, OPENING_INKS, PLAIN_SLATE};
use crate::sprites::{AFTER, FORMS, SIDE, SLATE, Sprite};
use cmf_wp2_ui::color::dim565;
use cmf_wp2_ui::geom::polar;
use cmf_wp2_ui::motion::{ease_out, isqrt};
use cmf_wp2_ui::{C, ONE, SIZE, Surface};

/// The picture's box under the clock.
const S: i32 = 248;
const X0: i32 = C - S / 2;
const Y0: i32 = 126;
const TIME_Y: i32 = 62;
/// The time and the date on a default face that is only a picture.
const CLOCK_Y: i32 = 44;
const DATE_Y: i32 = 384;
/// The battery stands left and the steps right, each a picture above its number.
const LEFT: i32 = 84;
const ICON_Y: i32 = 201;
const NUMBER_Y: i32 = 239;
const SOFT: u16 = 0xD6BA;
const WHITE: u16 = 0xFFFF;
const GREY: u16 = 0x8C71;
const OFF: u16 = 0x2124;
pub const RED: u16 = 0xF9A5;

/// How a picture is painted.
#[derive(Clone, Copy)]
enum Ink {
    Own,
    Flat(u16),
    Dim,
}

/// Row `row` of a picture, run by run: the colour, and where it starts and ends.
#[inline(always)]
fn each(sp: &Sprite, row: i32, mut run: impl FnMut(usize, i32, i32)) {
    let mut at = sp.rows[row as usize / 8] as usize;
    if sp.long {
        let (edges, n) = shape(sp, at, row % 8);
        let mut from = 0;
        for (i, &to) in edges[..n].iter().enumerate() {
            run(i & 1, from, to as i32);
            from = to as i32;
        }
        return run(0, from, sp.size);
    }
    // every eighth row is noted, the ones between are stepped over
    for left in (0..=row % 8).rev() {
        let mut x = 0;
        while x < sp.size {
            let r = sp.runs[at];
            at += 1;
            let to = x + (r & 15) as i32 + 1;
            if left == 0 {
                run((r >> 4) as usize, x, to);
            }
            x = to;
        }
    }
}

/// The edges in row `row` of the eight that start at byte `at` of a plain shape: where black starts and ends, in turns.
/// In half bytes (`tight` in studio/codec.mjs): how far each edge moved since the row above, plus 6, or 15 and all anew.
fn shape(sp: &Sprite, at: usize, row: i32) -> ([u16; 30], usize) {
    let (mut edges, mut n, mut i) = ([0u16; 30], 0, at * 2);
    let mut next = || {
        i += 1;
        (sp.runs[(i - 1) / 2] >> ((i - 1) % 2 * 4) & 15) as u16
    };
    for _ in 0..=row {
        let first = next();
        if first == 15 {
            n = next() as usize * 2;
            for e in &mut edges[..n] {
                *e = next() | next() << 4;
                if sp.size > 255 {
                    *e |= next() << 8;
                }
            }
        } else {
            for (k, e) in edges[..n].iter_mut().enumerate() {
                *e = *e + if k == 0 { first } else { next() } - 6;
            }
        }
    }
    (edges, n)
}

/// A picture at `scale` (ONE = the whole box) in a square box. Covers the whole box.
fn blit(s: &mut impl Surface, sp: &Sprite, x0: i32, y0: i32, side: i32, scale: i32, ink: Ink) {
    let size = (side * scale / ONE).clamp(1, side);
    let pad = (side - size) / 2;
    s.rect(x0, y0, side, pad, 0);
    for y in 0..size {
        let (mut from, mut colour) = (x0, 0u16);
        each(sp, y * sp.size / size, |i, sx, _| {
            let c = match ink {
                Ink::Flat(f) if i != 0 => f,
                Ink::Dim => dim565(sp.pal[i], ONE / 3),
                _ => sp.pal[i],
            };
            let x = x0 + pad + sx * size / sp.size;
            if c != colour {
                s.rect(from, y0 + pad + y, x - from, 1, colour);
                (from, colour) = (x, c);
            }
        });
        let end = x0 + pad + size;
        s.rect(from, y0 + pad + y, end - from, 1, colour);
        s.rect(end, y0 + pad + y, x0 + side - end, 1, 0);
    }
    s.rect(x0, y0 + pad + size, side, side - pad - size, 0);
}

/// The picture in its own box: the whole screen when it is set to fill it.
fn form(s: &mut impl Surface, sp: &Sprite, scale: i32, ink: Ink) {
    if sp.full {
        blit(s, sp, 0, 0, SIZE, scale, ink);
    } else {
        blit(s, sp, X0, Y0, S, scale, ink);
    }
}

/// A form's rim; a picture that fills the screen has none.
fn form_rim(s: &mut impl Surface, sp: &Sprite, lit: i32) {
    if !sp.full {
        rim(s, sp.accent, lit);
    }
}

/// One colour for a cut-out picture; one that fills its square would be a plain block, so it is dimmed instead.
fn shade(sp: &Sprite, c: u16) -> Ink {
    if sp.full {
        Ink::Own // only the picture itself
    } else if sp.cut {
        Ink::Flat(c)
    } else {
        Ink::Dim
    }
}

fn dot(s: &mut impl Surface, i: i32, c: u16) {
    let (x, y) = polar(221, (i * 65536 / 60 - 16384) as u16);
    let w = if i % 5 == 0 { 9 } else { 5 };
    s.rect(x - w / 2, y - w / 2, w, w, c);
}

/// The rim: `lit` of its 60 dots in the accent colour.
pub fn rim(s: &mut impl Surface, accent: u16, lit: i32) {
    for i in 0..60 {
        dot(s, i, if i < lit { accent } else { OFF });
    }
}

/// A line of the clock's letters in the middle, in capitals.
fn letters(s: &mut impl Surface, top: i32, text: &str, l: &Letters, c: u16) {
    let find = |b: u8| l.table.iter().find(|t| t.0 == b.to_ascii_uppercase());
    let wide = |b: u8| find(b).map_or(l.gap * 2, |t| t.1 as i32) + l.gap;
    let mut x = C - text.bytes().map(wide).sum::<i32>() / 2;
    for b in text.bytes() {
        if let Some(t) = find(b) {
            let (mut bars, mut y) = (Bars::new(l, t.2), 0);
            while y < l.height {
                let high = bars.next();
                for bar in bars.all() {
                    s.rect(x + bar[0] as i32, top + y, bar[1] as i32, high, c);
                }
                y += high;
            }
        }
        x += wide(b);
    }
}

pub fn time(s: &mut impl Surface, text: &str, c: u16) {
    s.rect(C - 104, TIME_Y, 208, BIG.height, 0);
    letters(s, TIME_Y, text, &BIG, c);
}

/// Name and position under the form, in the picker.
fn caption(s: &mut impl Surface, pick: usize) {
    s.rect(C - 110, 382, 220, 42, 0);
    letters(s, 382, FORMS[pick].name, &SMALL, WHITE);
    let n = FORMS.len() as i32 - 1; // the aliens
    for i in 0..n {
        let on = i + 1 == pick as i32;
        s.rect(C - n * 8 + i * 16 + 4, 408, 8, 8, if on { FORMS[pick].accent } else { OFF });
    }
}

/// The picker over the default screen: clears the symbol and brings the time.
pub fn open(s: &mut impl Surface, clock: &str) {
    s.rect(0, 0, SIZE, SIZE, 0);
    time(s, clock, WHITE);
}

pub fn face(s: &mut impl Surface, form_at: usize, clock: &str, second: i32) {
    if FORMS[form_at].full {
        return blit(s, FORMS[form_at], 0, 0, SIZE, ONE, Ink::Own);
    }
    s.rect(0, 0, SIZE, SIZE, 0);
    let sp = FORMS[form_at];
    form(s, sp, ONE, Ink::Own);
    time(s, clock, WHITE);
    rim(s, sp.accent, second + 1);
}

/// One picker step: the silhouette replaces the picture in place, no clear.
pub fn pick(s: &mut impl Surface, at: usize) {
    let sp = FORMS[at];
    form(s, sp, if sp.full { ONE } else { ONE * 9 / 10 }, shade(sp, dim565(sp.accent, ONE / 2)));
    if !sp.full {
        caption(s, at);
    }
    form_rim(s, sp, 60);
}

/// The always-on screen: few lit pixels.
pub fn ambient(s: &mut impl Surface, clock: &str) {
    s.rect(0, 0, SIZE, SIZE, 0);
    letters(s, C - 20, clock, &BIG, GREY);
}

/// Where the default face, shrunk to 88 % and cut round, has its pixel `v`.
fn shrunk(v: i32) -> i32 {
    C + (v - C) * 100 / 88
}

/// Which pixels of the shrunk default face's row `y` are bright; `line` is only used to draw it.
fn bright_row(line: &mut [u16], y: i32) -> [u32; 15] {
    let mut on = [0; 15];
    let from = shrunk(y);
    if (0..SIZE).contains(&from) {
        home_row(line, from);
        for x in 0..SIZE {
            let at = shrunk(x);
            if (at - C) * (at - C) + (from - C) * (from - C) < 232 * 232 && is_bright(line[at as usize]) {
                on[x as usize / 32] |= 1 << (x % 32);
            }
        }
    }
    on
}

/// Row `y` of the always-on screen: the default face's outline, dim, with the time and the date in grey. It stands a
/// little lower or higher each minute, so no pixel is lit for hours.
pub fn ambient_row(line: &mut [u16], y: i32, minute: u8, time: &str, info: &Info) {
    const THICK: i32 = 3;
    let y = y - [0, 3, 6, 3, 0, -3, -6, -3][minute as usize % 8];
    let (above, here, below) = (bright_row(line, y - THICK), bright_row(line, y), bright_row(line, y + THICK));
    let edge = dim565(FORMS[0].accent, ONE * 11 / 20);
    let at = |r: &[u32; 15], x: i32| (0..SIZE).contains(&x) && r[x as usize / 32] >> (x % 32) & 1 != 0;
    for (x, p) in line.iter_mut().enumerate() {
        let x = x as i32;
        let inside = at(&above, x) && at(&below, x) && at(&here, x - THICK) && at(&here, x + THICK);
        *p = if at(&here, x) && !inside { edge } else { 0 };
    }
    stamp(line, y, C, CLOCK_Y + 12, time, &BIG, GREY);
    stamp(line, y, C, DATE_Y - 8, info.date.str(), &SMALL, GREY);
}

pub const SCREEN: i32 = SIZE;
const W: usize = SIZE as usize;
/// How far an alien travels: from just outside the screen to the middle.
const TRAVEL: i32 = (SIZE + SIDE) / 2;
/// The rows an alien can cover.
pub const BAND: (i32, i32) = ((SIZE - SIDE) / 2, (SIZE - SIDE) / 2 + SIDE);

/// Is this form an alien standing on the slate?
pub fn on_slate(at: usize) -> bool {
    at != 0 && SLATE.is_some()
}

/// Does selecting this form change what is shown: the uploaded picture, the default face in white, or the alien on
/// the plain colour?
pub fn turns(at: usize) -> bool {
    at != 0 && (AFTER.is_some() || crate::clips::WHITE || ON_COLOUR && on_slate(at))
}

/// Its face is only a picture: no clock, name or rim.
pub fn bare(at: usize) -> bool {
    FORMS[at].full || on_slate(at) || turns(at)
}

/// Lays one row of a picture over `line`, its square `side` wide with the left edge at `x0`.
pub fn lay(line: &mut [u16], sp: &Sprite, row: i32, x0: i32, side: i32, see_through: bool) {
    each(sp, row, |i, from, to| {
        if i != 0 || !see_through {
            let at = |sx: i32| (x0 + sx * side / sp.size).clamp(0, SIZE) as usize;
            line[at(from)..at(to)].fill(sp.pal[i]);
        }
    });
}

/// Row `y` of the slate with aliens on it, each moved sideways by its number.
pub fn scene_row(line: &mut [u16], y: i32, aliens: &[(usize, i32)]) {
    match SLATE {
        _ if PLAIN_SLATE => outline_row(line, y, OPENING[OPENING.len() - 1], OPENING_INKS[OPENING.len() - 1]),
        Some(sp) => lay(line, sp, y * sp.size / SIZE, 0, SIZE, false),
        None => line.fill(0),
    }
    stand(line, y, aliens);
}

/// Row `y` of the aliens alone, over what is there.
fn stand(line: &mut [u16], y: i32, aliens: &[(usize, i32)]) {
    if (BAND.0..BAND.1).contains(&y) {
        for &(at, dx) in aliens {
            figure(line, at, y - BAND.0, (BAND.0 + dx, SIDE, SIDE));
        }
    }
}

/// Row `row` of an alien, `w` wide and `h` high with its left edge at `x0`, over what is there.
pub fn figure(line: &mut [u16], at: usize, row: i32, (x0, w, h): (i32, i32, i32)) {
    if shapes::has(at) {
        shapes::shadow(line, at, row, (x0, w, h), 32);
    } else {
        lay(line, FORMS[at], row * FORMS[at].size / h, x0, w, true);
    }
}

/// Row `y` of the default face: an outline drawing, or its picture.
fn home_row(line: &mut [u16], y: i32) {
    if crate::clips::FACE.is_empty() {
        lay(line, FORMS[0], y * FORMS[0].size / SIZE, 0, SIZE, false);
    } else {
        outline_row(line, y, crate::clips::FACE, crate::clips::FACE_INK);
    }
}

/// Row `y` of a bare face, as it stands once selected.
pub fn face_row(line: &mut [u16], y: i32, at: usize) {
    if crate::clips::WHITE && at != 0 {
        home_row(line, y);
        return whiten(line);
    }
    if ON_COLOUR && on_slate(at) {
        line.fill(FLASH);
        return stand(line, y, &[(at, 0)]);
    }
    let sp = match AFTER {
        Some(sp) if at != 0 => sp,
        _ if on_slate(at) => return scene_row(line, y, &[(at, 0)]),
        _ if at == 0 => return home_row(line, y),
        _ => FORMS[at],
    };
    lay(line, sp, y * sp.size / SIZE, 0, SIZE, false);
}

/// Row `y` of one line of text around `cx` with its top at `top`: black on bright, `light` on dark.
pub fn stamp(line: &mut [u16], y: i32, cx: i32, top: i32, text: &str, l: &Letters, light: u16) {
    if !(top..top + l.height).contains(&y) {
        return;
    }
    let find = |b: u8| l.table.iter().find(|t| t.0 == b);
    let wide = |b: u8| find(b).map_or(l.gap * 2, |t| t.1 as i32);
    let mut x = cx - (text.bytes().map(|b| wide(b) + l.gap).sum::<i32>() - l.gap) / 2;
    for b in text.bytes() {
        if let Some(t) = find(b) {
            let (mut bars, mut left) = (Bars::new(l, t.2), y - top);
            while left >= 0 {
                left -= bars.next();
            }
            for bar in bars.all() {
                let from = (x + bar[0] as i32).clamp(0, SIZE);
                let to = (x + (bar[0] + bar[1]) as i32).clamp(0, SIZE);
                ink(&mut line[from as usize..to.max(from) as usize], light);
            }
        }
        x += wide(b) + l.gap;
    }
}

fn wide(text: &str) -> i32 {
    wide_of(text, &SMALL)
}

pub fn wide_of(text: &str, l: &Letters) -> i32 {
    text.bytes().map(|b| l.table.iter().find(|t| t.0 == b).map_or(l.gap * 2, |t| t.1 as i32) + l.gap).sum()
}

/// Row `y` of a line of small letters around `cx`.
pub fn label(line: &mut [u16], y: i32, cx: i32, top: i32, text: &str) {
    stamp(line, y, cx, top, text, &SMALL, SOFT);
}

/// The same in the middle of the screen.
pub fn small(line: &mut [u16], y: i32, top: i32, text: &str) {
    label(line, y, C, top, text);
}

pub fn word(line: &mut [u16], y: i32, cx: i32, top: i32, text: &str, ink: u16) {
    stamp(line, y, cx, top, text, &SMALL, ink);
}

/// Row `y` of text twice that size, if it fits; the row must be of one colour.
pub fn large(line: &mut [u16], y: i32, top: i32, text: &str) {
    if wide(text) > 205 {
        return small(line, y, top + SMALL.height / 2, text);
    }
    double(line, y, top, text, line[0], SOFT);
}

/// The same on a row that is `plain` where the text goes.
pub fn double(line: &mut [u16], y: i32, top: i32, text: &str, plain: u16, ink: u16) {
    if (top..top + SMALL.height * 2).contains(&y) {
        let mut half = [plain; W];
        stamp(&mut half, top + (y - top) / 2, C / 2, top, text, &SMALL, ink);
        line.iter_mut().enumerate().filter(|(x, _)| half[x / 2] != plain).for_each(|(x, p)| *p = half[x / 2]);
    }
}

/// Row `y` of numbers three times the clock's size.
pub fn huge(line: &mut [u16], y: i32, top: i32, text: &str) {
    if (top..top + BIG.height * 3).contains(&y) {
        let mut third = [0; W];
        stamp(&mut third, (y - top) / 3, C / 3, 0, text, &BIG, 0xFFFF);
        line.iter_mut().enumerate().filter(|(x, _)| third[x / 3] != 0).for_each(|(_, p)| *p = 0xFFFF);
    }
}

#[inline(always)]
fn is_bright(p: u16) -> bool {
    (p >> 11 << 1).max(p >> 5 & 63).max((p & 31) << 1) > 24
}

/// Black on what is bright, `light` on what is dark.
pub fn ink(part: &mut [u16], light: u16) {
    for p in part {
        *p = if is_bright(*p) { 0 } else { light };
    }
}

/// Row `y` of the battery: a frame with a tip, filled as far as it is charged.
fn battery_row(line: &mut [u16], y: i32, percent: u8, charging: bool) {
    let (w, h) = (46, 22);
    let (x, r) = (LEFT - w / 2 - 2, y - ICON_Y - 3);
    if !(0..h).contains(&r) {
        return;
    }
    let mut bar = |from: i32, to: i32, c: u16| {
        if to > from {
            ink(&mut line[(x + from) as usize..(x + to) as usize], c);
        }
    };
    let side = if r == 0 || r == h - 1 { 1 } else { 0 }; // rounded corners
    if r < 2 || r >= h - 2 {
        bar(side, w - side, SOFT);
    } else {
        bar(0, 2, SOFT);
        if (4..h - 4).contains(&r) {
            let c = if charging { FORMS[0].accent } else if percent <= 15 { RED } else { SOFT };
            bar(4, 4 + ((w - 8) * percent.min(100) as i32 / 100).max(2), c);
        }
        bar(w - 2, w, SOFT);
        if (7..h - 7).contains(&r) {
            bar(w + 1, w + 4, SOFT);
        }
    }
}

/// Row `y` of the time, the date, the battery and the steps, over the finished default face.
pub fn clock_row(line: &mut [u16], y: i32, time: &str, info: &Info) {
    if crate::clips::CLOCK {
        stamp(line, y, C, CLOCK_Y, time, &BIG, FORMS[0].accent);
        stamp(line, y, C, DATE_Y, info.date.str(), &SMALL, FORMS[0].accent);
    }
    if !(ICON_Y..NUMBER_Y + SMALL.height).contains(&y) {
        return;
    }
    if let Some((percent, charging)) = info.battery {
        battery_row(line, y, percent, charging);
        stamp(line, y, LEFT, NUMBER_Y, Text::percent(percent).str(), &SMALL, SOFT);
    }
    if let Some(steps) = info.steps {
        stamp(line, y, SIZE - LEFT, ICON_Y, "s", &SHOE, SOFT);
        stamp(line, y, SIZE - LEFT, NUMBER_Y, Text::number(steps).str(), &SMALL, SOFT);
    }
}

/// Row `y` of what comes after selecting; a face with a clock is drawn once the colour is gone.
pub fn after_row(line: &mut [u16], y: i32, at: usize) {
    if bare(at) { face_row(line, y, at) } else { line.fill(0) }
}

/// Does this alien stand on the plain colour, where it can do things (`alive`)?
pub fn lives(at: usize) -> bool {
    ON_COLOUR && !crate::clips::WHITE && on_slate(at) && at < FORMS.len()
}

/// Row `y` of what is on screen as an alien is selected: the picker's alien, or a face.
pub fn before_row(line: &mut [u16], y: i32, at: usize, picking: bool) {
    if picking && on_slate(at) {
        scene_row(line, y, &[(at, 0)]);
    } else if picking && FORMS[at].full {
        lay(line, FORMS[at], y * FORMS[at].size / SIZE, 0, SIZE, false);
    } else if !picking && bare(at) {
        face_row(line, y, at);
    } else {
        line.fill(0);
    }
}

/// Row `y` of an outline drawing (`clips::OPENING`): `ink` between its edges, black elsewhere.
pub fn outline_row(line: &mut [u16], y: i32, bands: &[u8], ink: u16) {
    line.fill(0);
    let (mut at, mut first) = (0, 0);
    while (at + 2) * EACH <= bands.len() * 8 {
        let (last, n) = (nth(bands, at), nth(bands, at + 1) as usize);
        if y <= last {
            let x = |i: usize| {
                let (a, b) = (nth(bands, at + 2 + i * 2), nth(bands, at + 3 + i * 2));
                (a + (b - a) * (y - first) / (last - first).max(1)).clamp(0, SIZE) as usize
            };
            for i in (0..n / 2).map(|i| i * 2) {
                let (from, to) = (x(i), x(i + 1));
                line[from..to.max(from)].fill(ink);
            }
            return;
        }
        (at, first) = (at + 2 + n * 2, last + 1);
    }
}

/// The clock over a finished row, `u` of 32 parts gone.
pub fn fading_clock_row(line: &mut [u16], y: i32, time: &str, info: &Info, u: u32) {
    let mut plain = [0u16; W];
    plain.copy_from_slice(line);
    clock_row(line, y, time, info);
    for (p, &q) in line.iter_mut().zip(&plain) {
        *p = mix(*p, q, u);
    }
}

/// The slate with alien `at`, `u` of 32 parts there, inside the shape drawn so far.
pub fn rising_row(line: &mut [u16], y: i32, at: usize, u: u32, ink: u16) {
    if PLAIN_SLATE && at < FORMS.len() {
        // the shape is the slate already: only the alien's own pixels change, in colours mixed once
        if shapes::has(at) {
            shapes::shadow(line, at, y - BAND.0, (BAND.0, SIDE, SIDE), u);
        } else if (BAND.0..BAND.1).contains(&y) {
            let sp = FORMS[at];
            let pal = sp.pal.map(|c| mix(ink, c, u));
            each(sp, (y - BAND.0) * sp.size / SIDE, |colour, from, to| {
                if colour != 0 {
                    let at = |sx: i32| (BAND.0 + sx * SIDE / sp.size).clamp(0, SIZE) as usize;
                    for p in &mut line[at(from)..at(to)] {
                        if *p != 0 {
                            *p = pal[colour];
                        }
                    }
                }
            });
        }
        return;
    }
    let mut full = [0u16; W];
    scene_row(&mut full, y, &[(at, 0)]);
    for (p, &q) in line.iter_mut().zip(&full) {
        if *p != 0 {
            *p = mix(*p, q, u);
        }
    }
}

/// Lays a colour over a finished row, `u` of 32 parts.
pub fn cover(line: &mut [u16], c: u16, u: u32) {
    // most pixels are like the one before
    let (mut was, mut now) = (0, mix(0, c, u));
    for p in line {
        if *p != was {
            (was, now) = (*p, mix(*p, c, u));
        }
        *p = now;
    }
}

/// Takes the colour out of a finished row: its bright parts become white, black stays black.
pub fn whiten(line: &mut [u16]) {
    for p in line {
        let m = (*p >> 11 << 1).max(*p >> 5 & 63).max((*p & 31) << 1);
        let m = (m * 3 / 2).min(63);
        *p = (m / 2) << 11 | m << 5 | m / 2;
    }
}

/// Turns a finished row red, `u` of 32 parts; light stays light and dark stays dark.
pub fn redden(line: &mut [u16], u: u32) {
    for p in line {
        let m = (*p >> 11 << 1).max(*p >> 5 & 63).max((*p & 31) << 1);
        *p = mix(*p, (m / 2) << 11 | (m / 5) << 5 | m / 10, u);
    }
}

/// Light green, the edge of the wave.
const GLOW: u16 = 0xCFF9;

/// How far the green has spread `ms` of `total` into it: slowly at first, and the clock comes up last.
fn reach(ms: u32, total: u32) -> i32 {
    let t = (ms.min(total) * 256 / total) as i32;
    t * (512 + t) * 236 / (256 * 768)
}

/// The rows that differ from any earlier moment of it.
pub fn wave_band(ms: u32, total: u32) -> (i32, i32) {
    let r = reach(ms, total) + GLOWS[0].0;
    ((C - r).max(0), (C + r + 1).min(SIZE))
}

/// How far the glow reaches out of the green, and how light it is, of 32 parts.
const GLOWS: [(i32, u32); 3] = [(26, 8), (16, 18), (8, 29)];

/// Row `y` of the red face turning green, `ms` of `total` into it: a glowing ring spreads from the middle and leaves
/// the green face behind it, which `green` draws. Only the ring itself is mixed, since the watch is slow at that.
pub fn wave_row(line: &mut [u16], y: i32, ms: u32, total: u32, green: impl Fn(&mut [u16])) {
    let (r, dy) = (reach(ms, total), y - C);
    let chord = |r: i32| {
        let d = r * r - dy * dy;
        (d > 0).then(|| { let h = isqrt(d); ((C - h).max(0) as usize, (C + h).min(SIZE) as usize) })
    };
    if crate::clips::FACE.is_empty() || crate::clips::WHITE {
        face_row(line, y, 0);
        redden(line, 32);
    } else {
        let mut ink = [crate::clips::FACE_INK];
        redden(&mut ink, 32);
        outline_row(line, y, crate::clips::FACE, ink[0]);
    }
    if ms == 0 {
        return;
    }
    for (i, (out, u)) in GLOWS.into_iter().enumerate() {
        let Some((a, b)) = chord(r + out) else { continue };
        let (from, to) = chord(r + GLOWS.get(i + 1).map_or(0, |g| g.0)).unwrap_or((b, b));
        cover(&mut line[a..from], GLOW, u);
        cover(&mut line[to..b], GLOW, u);
    }
    if let Some((a, b)) = chord(r) {
        let mut inside = [0; W];
        green(&mut inside);
        line[a..b].copy_from_slice(&inside[a..b]);
    }
}

/// How often the red comes up in `total` ms, about twice a second; the last one stays for the end.
pub const fn blinks(total: u32) -> u32 {
    if total < 750 { 1 } else { (total + 250) / 500 }
}

/// When the red is full for the first time.
pub const fn first_red(total: u32) -> u32 {
    total / (blinks(total) * 2 - 1)
}

/// The way into the first full red, `first` ms long: how dark the alien is, then how red the screen, of 32 parts.
/// Through dark, since green mixed with red turns brown.
pub fn melt(ms: u32, first: u32) -> Option<(u32, u32)> {
    let half = first * 2 / 5;
    if ms >= first {
        None
    } else if ms < half {
        Some((smooth((ms * 256 / half) as i32), 0))
    } else {
        Some((32, smooth(((ms - half) * 256 / (first - half)) as i32)))
    }
}

/// How red the screen is `ms` into the blinking, of 32 parts: starts clear, ends full.
pub fn blink(ms: u32, total: u32) -> u32 {
    let t = ms.min(total) * (blinks(total) * 2 - 1) * 256 / total;
    smooth(if t / 256 % 2 == 0 { t % 256 } else { 256 - t % 256 } as i32)
}

fn smooth(t: i32) -> u32 {
    (t * t * (768 - 2 * t) / (65536 * 8)) as u32
}

/// `a` with `u` of 32 parts of `b`: red and blue in one step, green in the other.
#[inline(always)]
pub fn mix(a: u16, b: u16, u: u32) -> u16 {
    let (a, b, v) = (a as u32, b as u32, 32 - u);
    let rb = ((a & 0xF81F) * v + (b & 0xF81F) * u) >> 5 & 0xF81F;
    let g = ((a & 0x07E0) * v + (b & 0x07E0) * u) >> 5 & 0x07E0;
    (rb | g) as u16
}

/// How much of the colour covers the screen, of 32 parts, eased at both ends.
pub fn tint(ms: i32, tint_ms: i32, fade_from: i32, total: i32) -> u32 {
    let t = if ms < fade_from { ms * 256 / tint_ms } else { (total - ms) * 256 / (total - fade_from) };
    smooth(t.clamp(0, 256))
}

/// Where the old and the new alien are, `ms` into a slide. `dir` 1: right to left, -1: left to right.
pub fn slide(ms: i32, total: i32, dir: i32) -> (i32, i32) {
    let new = TRAVEL - TRAVEL * ease_out((ms * ONE / total).clamp(0, ONE)) / ONE;
    (dir * (new - TRAVEL), dir * new)
}

/// Rows drawn at once: enough to be quick, small enough for the app's memory.
pub const STRIP: usize = 4;
pub const STRIP_PX: usize = W * STRIP;

#[cfg(test)]
mod tests {
    use super::*;

    static TWO: Sprite = Sprite {
        name: "T",
        accent: 0,
        pal: [0, 7, 9, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        size: 4,
        full: false,
        cut: true,
        long: false,
        rows: &[0],
        runs: &[0x00, 0x11, 0x20], // see-through, 7, 7, 9
    };

    #[test]
    fn see_through_keeps_what_is_behind_and_edges_clip() {
        let mut line = [5u16; W];
        lay(&mut line, &TWO, 0, 10, 8, true);
        assert_eq!(line[9..19], [5, 5, 5, 7, 7, 7, 7, 9, 9, 5]);
        let mut line = [5u16; W];
        lay(&mut line, &TWO, 0, -4, 8, true);
        assert_eq!(line[..5], [7, 7, 9, 9, 5]);
        lay(&mut line, &TWO, 0, SIZE, 8, true); // off screen: nothing
        assert_eq!(line[W - 1], 5);
    }

    /// `SHAPES_OUT=file cargo test -- --ignored shapes`: every alien in the picker, half risen and alone.
    #[test]
    #[ignore]
    fn shapes() {
        let mut out = std::vec::Vec::new();
        for at in 1..FORMS.len() {
            for y in 0..SIZE {
                let (mut a, mut b) = ([0u16; W], [0u16; W]);
                scene_row(&mut a, y, &[(at, -40), (at % 9 + 1, 250)]);
                scene_row(&mut b, y, &[]);
                rising_row(&mut b, y, at, 16, 0x1DE7);
                a.iter().chain(&b).for_each(|p| out.extend_from_slice(&p.to_le_bytes()));
            }
        }
        std::fs::write(std::env::var("SHAPES_OUT").unwrap(), out).unwrap();
    }

    #[test]
    fn the_tint_rises_rests_and_clears() {
        let at = |ms| tint(ms, 300, 1650, 2200);
        assert_eq!((at(0), at(300), at(1649), at(2200)), (0, 32, 32, 0));
        assert!((1..=1649).all(|ms| at(ms) >= at(ms - 1)) && (1651..=2200).all(|ms| at(ms) <= at(ms - 1)));
    }

    #[test]
    fn colours_cover_blink_and_redden() {
        let picture = [0u16, 0xFFFF, 0x07E0, 0x1234];
        let mut line = picture;
        cover(&mut line, 0x1DE7, 0);
        assert_eq!(line, picture);
        cover(&mut line, 0x1DE7, 32);
        assert_eq!(line, [0x1DE7; 4]);
        let mut line = picture;
        redden(&mut line, 32);
        assert!(line[0] == 0 && line[1] == line[2] && line[1] >> 11 == 31 && line[1] & 0x07E0 < 0x0200);
        for total in [300, 1060, 2500, 8000] {
            let ups = (1..=total).filter(|&ms| blink(ms, total) == 32 && blink(ms - 1, total) < 32).count() as u32;
            assert_eq!((blink(0, total), blink(total, total), ups), (0, 32, blinks(total)), "{total}");
            let full = first_red(total);
            assert_eq!((melt(0, full), melt(full * 2 / 5, full), melt(full, full)), (Some((0, 0)), Some((32, 0)), None));
            assert!(melt(full - 1, full).unwrap().1 >= 31 && blink(full, total) >= 31 && blink(full / 2, total) < 20 && full >= 200, "{total}");
        }
    }

    #[test]
    fn a_selected_alien_stands_on_the_plain_colour() {
        if !ON_COLOUR || SLATE.is_none() {
            return;
        }
        for at in 1..FORMS.len() {
            let (mut top, mut own) = ([0u16; W], 0);
            face_row(&mut top, 0, at);
            assert!(BAND.0 == 0 || top.iter().all(|&p| p == FLASH));
            for y in BAND.0..BAND.1 {
                let mut line = [0u16; W];
                face_row(&mut line, y, at);
                assert_eq!((line[0], line[W - 1]), (FLASH, FLASH));
                own += line.iter().filter(|&&p| p != FLASH).count();
            }
            assert!(own > 2000, "{at}: {own}");
        }
    }

    #[test]
    fn the_clock_is_black_on_bright_and_bright_on_dark() {
        for (under, over) in [(0x1DE7u16, 0u16), (0, FORMS[0].accent)] {
            let (mut n, mut left, mut right) = (0, SIZE, 0);
            for y in 0..SIZE {
                let mut line = [under; W];
                clock_row(&mut line, y, "20:08", &Info { date: Text::date(3, 30, 11), ..Info::default() });
                for (x, &p) in line.iter().enumerate().filter(|(_, p)| **p != under) {
                    assert_eq!(p, over);
                    (n, left, right) = (n + 1, left.min(x as i32), right.max(x as i32));
                }
            }
            assert!(n > 2000 && (left + right - SIZE).abs() < 12 && left > 100, "{n} {left} {right}");
        }
    }

    #[test]
    fn the_always_on_screen_is_mostly_dark() {
        let info = Info { date: Text::date(3, 30, 11), ..Info::default() };
        for minute in 0..60 {
            let (mut lit, mut white) = (0, 0);
            for y in 0..SIZE {
                let mut line = [0xFFFFu16; W];
                ambient_row(&mut line, y, minute, "20:08", &info);
                lit += line.iter().filter(|&&p| p != 0).count();
                white += line.iter().filter(|&&p| p == 0xFFFF).count();
            }
            assert!(white == 0 && lit > 1500 && lit < W * W * 6 / 100, "{minute}: {lit}");
        }
    }

    #[test]
    fn battery_and_steps_stay_in_the_round_screen() {
        let mut lit = [0; 2];
        for (i, percent) in [0u8, 100].into_iter().enumerate() {
            let info = Info { battery: Some((percent, false)), steps: Some(88888), ..Info::default() };
            for y in ICON_Y..NUMBER_Y + SMALL.height {
                let mut line = [0u16; W];
                clock_row(&mut line, y, "", &info);
                for (x, _) in line.iter().enumerate().filter(|(_, p)| **p != 0) {
                    let (dx, dy) = (x as i32 - C, y - C);
                    assert!(dx * dx + dy * dy < 226 * 226 && dx.abs() > 85, "{x} {y}");
                    lit[i] += 1;
                }
            }
        }
        assert!(lit[1] > lit[0] + 400, "{lit:?}");
    }

    #[test]
    fn white_keeps_only_the_light() {
        let mut line = [0, 0x4F65, 0x1DE7, 0xFFFF, 0x0841];
        whiten(&mut line);
        assert!(line[..4] == [0, 0xFFFF, 0xFFFF, 0xFFFF] && line[4] < 0x2000);
    }

    #[test]
    fn outlines_follow_their_edges() {
        // a wedge from 0..466 down to its point at row 100, then nothing
        let wedge = crate::bits::pack(&[100, 2, 0, 233, 466, 233, 465, 0]);
        let row = |y| {
            let mut line = [1u16; W];
            outline_row(&mut line, y, &wedge, 7);
            (line.iter().filter(|&&p| p == 7).count(), line.iter().filter(|&&p| p == 0).count())
        };
        assert_eq!((row(0), row(50), row(100), row(101)), ((466, 0), (234, 232), (0, 466), (0, 466)));
        for frame in crate::clips::OPENING {
            for y in 0..SIZE {
                outline_row(&mut [0; W], y, frame, 7);
            }
        }
    }

    #[test]
    fn a_slide_goes_right_to_left_and_ends_in_the_middle() {
        let (old, new) = slide(0, 350, 1);
        assert!(old == 0 && new >= (SIZE + SIDE) / 2);
        let mid = slide(100, 350, 1);
        assert!(mid.0 < 0 && mid.1 < new && mid.1 > 0);
        assert_eq!(slide(350, 350, 1), (-TRAVEL, 0));
        assert_eq!(slide(350, 350, -1), (TRAVEL, 0));
    }

    #[test]
    fn the_first_alien_does_not_jump_when_the_opening_ends() {
        if !PLAIN_SLATE || !on_slate(1) {
            return;
        }
        let (n, mut last, mut rest) = (OPENING.len() - 1, [0u16; W], [0u16; W]);
        for y in 0..SIZE {
            outline_row(&mut last, y, OPENING[n], OPENING_INKS[n]);
            rising_row(&mut last, y, 1, 32, OPENING_INKS[n]);
            scene_row(&mut rest, y, &[(1, 0)]);
            let off = last.iter().zip(&rest).filter(|(a, b)| a != b).count();
            assert!(off == 0 || (BAND.0..BAND.1).contains(&y), "row {y}: {off}");
        }
    }
}
