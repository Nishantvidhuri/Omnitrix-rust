// The owner's window: the round screen at 1:1 (or --scale) and a status bar.
use crate::out::{on_panel, rgb};
use crate::{Action, End, Sim};
use minifb::{InputCallback, Key, KeyRepeat, MouseButton, MouseMode, Scale, Window, WindowOptions};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};
use wp2_core::font8x8::GLYPHS;
use wp2_core::gfx::{H, W};

const BAR: usize = 40;
/// The crown's buttons, right of the screen.
const SIDE: usize = 92;
const ROW: usize = W + SIDE;
const BEZEL: u32 = 0x161616;

struct Typed(Rc<RefCell<String>>);

impl InputCallback for Typed {
    fn add_char(&mut self, c: u32) {
        if let Some(c) = char::from_u32(c).filter(|c| !c.is_control()) {
            self.0.borrow_mut().push(c);
        }
    }
}

// status bar text: 8x8 ASCII at 1x
fn text(buf: &mut [u32], x: usize, y: usize, s: &str, c: u32) {
    for (i, ch) in s.chars().enumerate() {
        let g = GLYPHS[if (' '..='~').contains(&ch) { ch as usize - 0x20 } else { usize::from(b'?' - 0x20) }];
        for (row, bits) in g.iter().enumerate() {
            for col in 0..8 {
                let px = x + i * 8 + col;
                if bits >> col & 1 != 0 && px < ROW {
                    buf[(y + row) * ROW + px] = c;
                }
            }
        }
    }
}

fn pack([r, g, b]: [u8; 3]) -> u32 {
    u32::from(r) << 16 | u32::from(g) << 8 | u32::from(b)
}

/// Name, top row, height and what it does. Held down, a turn repeats.
const CROWN: [(&str, usize, usize, fn() -> Action); 4] = [
    ("UP", 118, 66, || Action::Crown(-1)),
    ("PRESS", 192, 82, || Action::Button),
    ("DOWN", 282, 66, || Action::Crown(1)),
    ("SLAM", 392, 54, || Action::Accel(crate::script::slam(3000))),
];
const LEFT: usize = W + 8;
const WIDE: usize = SIDE - 16;

/// The crown button at a point of the window.
fn hit(x: f32, y: f32) -> Option<usize> {
    let (x, y) = (x as usize, y as usize);
    CROWN.iter().position(|b| (LEFT..LEFT + WIDE).contains(&x) && (b.1..b.1 + b.2).contains(&y))
}

fn draw_crown(buf: &mut [u32], over: Option<usize>, down: Option<usize>) {
    for y in 0..H {
        buf[y * ROW + W..(y + 1) * ROW].fill(BEZEL);
    }
    text(buf, W + (SIDE - 40) / 2, 98, "CROWN", 0x9090A0);
    for (i, &(name, top, tall, _)) in CROWN.iter().enumerate() {
        let c = if down == Some(i) { 0x18BE39 } else if over == Some(i) { 0x4A4A4A } else { 0x343434 };
        for y in 0..tall {
            // round corners
            let d = 10usize.saturating_sub(y.min(tall - 1 - y)) as f32;
            let cut = (10.0 - (100.0 - d * d).max(0.0).sqrt()) as usize;
            let row = (top + y) * ROW;
            buf[row + LEFT + cut..row + LEFT + WIDE - cut].fill(c);
        }
        let ink = if down == Some(i) { 0 } else { 0xFFFFFF };
        let mid = LEFT + WIDE / 2;
        for k in 0..12 {
            // an arrow up or down, or the crown's round end
            let (y, half) = match i {
                0 => (top + 16 + k, k),
                2 => (top + 38 + k, 11 - k),
                3 => continue,
                _ => (top + 20 + k * 2, ((144 - (k as i32 * 2 - 11).pow(2)).max(0) as f32).sqrt() as usize),
            };
            for y in y..y + if i == 1 { 2 } else { 1 } {
                buf[y * ROW + mid - half..y * ROW + mid + half].fill(ink);
            }
        }
        text(buf, mid - name.len() * 4, if i == 2 { top + 18 } else if i == 3 { top + 23 } else { top + tall - 24 }, name, ink);
    }
}

pub fn run(sim: &Sim) -> End {
    let (title, scale) = {
        let st = sim.lock();
        (format!("wp2-sim: {}", st.cfg.app), st.cfg.scale)
    };
    let scale = match scale {
        2 => Scale::X2,
        4 => Scale::X4,
        _ => Scale::X1,
    };
    let mut win = match Window::new(&title, ROW, H + BAR, WindowOptions { scale, ..WindowOptions::default() }) {
        Ok(w) => w,
        Err(e) => {
            eprintln!("wp2-sim: window: {e} (use --headless)");
            return End::Closed;
        }
    };
    win.set_target_fps(60);
    let typed = Rc::new(RefCell::new(String::new()));
    win.set_input_callback(Box::new(Typed(typed.clone())));
    let mut buf = vec![0u32; ROW * (H + BAR)];
    let mut touch: Option<(i16, i16)> = None;
    let mut held: Option<(usize, Instant)> = None; // a crown button, and when it repeats
    let mut wheel = 0f32;
    let mut typing = false;
    let mut was_down = false;
    let mut buzz: (bool, u32, Option<Instant>) = (false, 0, None); // on now, strong ones in a row, since the last
    let mut rate = (Instant::now(), 0u32, 0u32);
    while win.is_open() {
        let mut st = sim.lock();
        // a press starts on the screen; its release may be anywhere, clamped to the screen
        let pos = |mode| win.get_mouse_pos(mode).map(|(x, y)| ((x as i16).min(W as i16 - 1), (y as i16).min(H as i16 - 1)));
        let over = win.get_mouse_pos(MouseMode::Discard).and_then(|(x, y)| hit(x, y));
        let pressed = win.get_mouse_down(MouseButton::Left);
        match held {
            None if pressed && !was_down => {
                if let Some(i) = over {
                    if i == 3 {
                        st.act(Action::Down(233, 233)); // the palm lands on the screen
                    }
                    st.act((CROWN[i].3)());
                    held = Some((i, Instant::now() + Duration::from_millis(600)));
                }
            }
            Some((i, _)) if !pressed => {
                if i == 3 {
                    st.act(Action::Up(233, 233));
                }
                held = None;
            }
            Some((i, at)) if i % 2 == 0 && Instant::now() >= at => {
                st.act((CROWN[i].3)());
                held = Some((i, Instant::now() + Duration::from_millis(450)));
            }
            _ => {}
        }
        let started = pressed && !was_down;
        was_down = pressed;
        match (pressed, touch) {
            (true, None) if started => {
                if let Some(p) = pos(MouseMode::Discard).filter(|p| (p.1 as usize) < H - 1 && (p.0 as usize) < W - 1) {
                    st.act(Action::Down(p.0, p.1));
                    touch = Some(p);
                }
            }
            (false, Some(last)) => {
                let (x, y) = pos(MouseMode::Clamp).unwrap_or(last);
                st.act(Action::Up(x, y));
                touch = None;
            }
            _ => {}
        }
        if let Some((_, dy)) = win.get_scroll_wheel() {
            wheel += dy;
            let steps = (wheel / 2.0).trunc();
            if steps != 0.0 {
                st.act(Action::Crown(-(steps.clamp(-5.0, 5.0) as i16)));
                wheel -= steps * 2.0;
            }
        }
        for k in win.get_keys_pressed(KeyRepeat::Yes) {
            if typing {
                match k {
                    Key::Enter => {
                        let m = std::mem::take(&mut *typed.borrow_mut());
                        if !m.is_empty() {
                            st.act(Action::Msg(m.into_bytes()));
                        }
                        typing = false;
                    }
                    Key::Escape => typing = false,
                    Key::Backspace => {
                        typed.borrow_mut().pop();
                    }
                    _ => {}
                }
                continue;
            }
            match k {
                Key::Escape | Key::B => st.act(Action::Button),
                Key::P => st.act(Action::Pause),
                Key::W => st.act(Action::Alarm),
                Key::A => {
                    let on = !st.aod;
                    st.act(Action::Aod(on));
                }
                Key::M => typing = true,
                Key::Up | Key::Left => st.act(Action::Crown(-1)),
                Key::Down | Key::Right => st.act(Action::Crown(1)),
                _ => {}
            }
        }
        if !typing {
            typed.borrow_mut().clear();
        }
        st.pump();
        if let Some(e) = st.end {
            return e;
        }
        let dim = st.paused;
        let panel = st.panel();
        for (i, &c) in panel.iter().enumerate() {
            buf[i / W * ROW + i % W] = if !on_panel(i % W, i / W) {
                BEZEL
            } else if dim {
                pack(rgb(c).map(|v| v / 3))
            } else {
                pack(rgb(c))
            };
        }
        if rate.0.elapsed().as_secs_f32() >= 1.0 {
            rate = (Instant::now(), st.shows - rate.1, st.shows);
        }
        buf[ROW * H..].fill(0x202020);
        let mut line1 = format!("{:>3} fps  {:>6.1} s", rate.2, st.now() as f32 / 1000.0);
        let vib = match (st.motor, st.last_vibrate) {
            (Some((d, hz)), _) => format!("  VIBRATE {d}/1000 {hz} Hz"),
            (None, Some((d, hz, rc))) => format!("  vib {d}/1000 {hz} Hz rc {rc}"),
            _ => String::new(),
        };
        line1 += &vib;
        if st.keep_on {
            line1 += "  keep-on";
        }
        if st.paused {
            line1 += "  PAUSED (P)";
        }
        if st.aod {
            line1 += "  ALWAYS-ON (A)";
        }
        let line2 = if typing {
            format!("message> {}_", typed.borrow())
        } else {
            st.sent.back().map_or("A: always-on  P: pause  Esc/B: button".into(), |m| format!("sent: {m}"))
        };
        let strong = st.motor.is_some_and(|m| m.0 >= 600);
        if buzz.2.is_some_and(|t| t.elapsed().as_millis() > 2000) {
            (buzz.1, buzz.2) = (0, None);
        }
        if strong {
            buzz.1 += !buzz.0 as u32;
            buzz.2 = Some(Instant::now());
        }
        buzz.0 = strong;
        let red = if st.motor.is_some() { 0xFF5040 } else { 0xC0C0C0 };
        drop(st);
        sim.notify();
        draw_crown(&mut buf, over, held.map(|h| h.0));
        if buzz.1 > 0 {
            text(&mut buf, LEFT + 6, 370, &format!("BUZZ x{}", buzz.1.min(99)), 0xFFD040);
        }
        text(&mut buf[ROW * H..], 8, 8, &line1, red);
        text(&mut buf[ROW * H..], 8, 24, &line2, 0x9090A0);
        if win.update_with_buffer(&buf, ROW, H + BAR).is_err() {
            break;
        }
    }
    End::Closed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_crown_buttons_are_where_they_are_drawn() {
        for (i, b) in CROWN.iter().enumerate() {
            assert_eq!(hit((LEFT + WIDE / 2) as f32, (b.1 + b.2 / 2) as f32), Some(i));
        }
        assert_eq!((hit(233.0, 233.0), hit((LEFT + 5) as f32, 20.0)), (None, None));
        let mut buf = vec![0u32; ROW * (H + BAR)];
        draw_crown(&mut buf, Some(0), Some(2));
        if let Ok(path) = std::env::var("CROWN_PNG") {
            let mut e = png::Encoder::new(std::fs::File::create(path).unwrap(), ROW as u32, H as u32);
            e.set_color(png::ColorType::Rgb);
            let px: Vec<u8> = buf[..ROW * H].iter().flat_map(|c| [(c >> 16) as u8, (c >> 8) as u8, *c as u8]).collect();
            e.write_header().unwrap().write_image_data(&px).unwrap();
        }
    }
}
