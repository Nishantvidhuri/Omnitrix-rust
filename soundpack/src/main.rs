// The sound file: carries Xenoshift's long sounds and copies them into the watch's storage. It is installed under
// Xenoshift's own name, so the files belong to Xenoshift, which replaces it afterwards and streams them from there.
#![cfg_attr(any(target_os = "none", wp2_sim), no_main, cfg_attr(target_os = "none", no_std))]

#[cfg_attr(not(any(target_os = "none", wp2_sim)), allow(dead_code))]
#[allow(dead_code)]
mod draw;

#[cfg(not(any(target_os = "none", wp2_sim)))]
fn main() {}

#[cfg(any(target_os = "none", wp2_sim))]
mod device {
    use crate::draw::{List, Num, update};
    use cmf_wp2_app::{Api, BUTTON, FILE_CHUNK, TOUCH_UP};

    cmf_wp2_app::entry!(main);
    cmf_wp2_app::app_features!(cmf_wp2_app::FACE); // it stays the watch face if Xenoshift was

    /// Id (4 bytes), then the sounds, one after the other (studio/emit.mjs).
    static DATA: &[u8] = include_bytes!(concat!("../", env!("WP2_PACK"), ".bin")); // sounds, aliens, aliens2, aliens3 or extra
    const FILE: &str = concat!(env!("WP2_PACK"), ".bin");

    fn what() -> &'static str {
        match env!("WP2_PACK") {
            "aliens" => "ALIENS 1",
            "aliens2" => "ALIENS 2",
            "aliens3" => "ALIENS 3",
            "extra" => "SHAPES",
            _ => "SOUNDS",
        }
    }
    /// Written last: the id and the length. Xenoshift plays the sounds only when it finds the id it was built with.
    const DONE: &str = concat!(env!("WP2_PACK"), ".id");
    const GREEN: u16 = 0x3EED;
    const RED: u16 = 0xF9A6;
    const GREY: u16 = 0x9CF3;
    const WHITE: u16 = 0xFFFF;

    #[derive(Clone, Copy, PartialEq)]
    enum Step {
        Write(usize),
        Check(usize),
        Saved,
        Failed(i32),
    }

    fn page(api: &Api, step: Step, len: usize) {
        static mut LIST: List = List::new();
        static mut PX: [u16; 466 * 4] = [0; 466 * 4]; // small: the sounds need the room
        let l = unsafe { &mut *core::ptr::addr_of_mut!(LIST) };
        l.n = 0;
        match step {
            Step::Saved => {
                l.text(140, 4, &[what()], GREEN);
                l.text(182, 4, &["SAVED"], GREEN);
                l.text(260, 2, &["NOW INSTALL"], WHITE);
                l.text(286, 2, &["THE NEXT FILE"], WHITE);
            }
            Step::Failed(code) => {
                l.text(150, 3, &["NOT SAVED"], RED);
                l.text(215, 2, &["CODE -", Num::of(code.unsigned_abs()).str()], GREY);
                l.text(290, 2, &["TAP TO TRY AGAIN"], WHITE);
            }
            Step::Write(at) | Step::Check(at) => {
                let half = (at * 50 / len.max(1)) as u32 + if matches!(step, Step::Check(_)) { 50 } else { 0 };
                l.text(150, 3, &["SAVING"], WHITE);
                l.text(182, 3, &[what()], WHITE);
                l.text(250, 4, &[Num::of(half).str(), "%"], GREEN);
            }
        }
        update(None, l, unsafe { &mut *core::ptr::addr_of_mut!(PX) }, |p, x, y, w, h| {
            api.pixels(p, x as i16, y as i16, w as u16, h as u16);
        });
        api.show();
    }

    fn main(api: &'static Api) -> i32 {
        api.status_bar(false);
        let sounds = &DATA[4..];
        let mut done = [0u8; 8];
        done[..4].copy_from_slice(&DATA[..4]);
        done[4..].copy_from_slice(&(sounds.len() as u32).to_le_bytes());
        let mut found = [0u8; 8];
        let mut step = if api.file_read(DONE, 0, &mut found) == 8 && found == done { Step::Check(0) } else { Step::Write(0) };
        api.keep_screen_on(true);
        page(api, step, sounds.len());
        loop {
            let busy = matches!(step, Step::Write(_) | Step::Check(_));
            if let Some(e) = api.event(if busy { 1 } else { u32::MAX }) {
                match e.kind {
                    BUTTON => return 0,
                    TOUCH_UP if matches!(step, Step::Failed(_)) => step = Step::Write(0),
                    _ => {}
                }
                continue;
            }
            let was = step;
            step = match step {
                Step::Write(at) => {
                    if at == 0 {
                        api.file_delete(DONE);
                    }
                    let n = FILE_CHUNK.min(sounds.len() - at);
                    let rc = api.file_write(FILE, &sounds[at..at + n], at > 0);
                    if rc != n as i32 {
                        Step::Failed(rc.min(0))
                    } else if at + n < sounds.len() {
                        Step::Write(at + n)
                    } else {
                        Step::Check(0)
                    }
                }
                Step::Check(at) => {
                    let mut buf = [0u8; 512];
                    let n = buf.len().min(sounds.len() - at);
                    let rc = api.file_read(FILE, at, &mut buf[..n]);
                    if rc != n as i32 || buf[..n] != sounds[at..at + n] {
                        api.file_delete(DONE);
                        Step::Failed(rc.min(0))
                    } else if at + n < sounds.len() {
                        Step::Check(at + n)
                    } else {
                        let rc = api.file_write(DONE, &done, false);
                        if rc == 8 { Step::Saved } else { Step::Failed(rc.min(0)) }
                    }
                }
                s => s,
            };
            let shown = |s: Step| match s {
                Step::Write(at) => at / 8192,
                Step::Check(at) => 1000 + at / 8192,
                _ => 2000,
            };
            if shown(was) != shown(step) || !matches!(step, Step::Write(_) | Step::Check(_)) {
                page(api, step, sounds.len());
            }
            if step == Step::Saved {
                api.keep_screen_on(false);
            }
        }
    }
}
