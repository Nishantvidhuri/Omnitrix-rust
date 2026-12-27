//! The speaker of a windowed run: what the app writes comes out of the Mac at real speed, through the loader's 6 KiB
//! queue, so the app is paced as on the watch. Headless runs do not use it. Elsewhere than on macOS it is silent.
use std::collections::VecDeque;
use std::sync::Mutex;

const QUEUE: usize = 6 * 1024;

struct Speaker {
    open: bool,
    rate: u32,
    queue: VecDeque<u8>,
}

static SPEAKER: Mutex<Speaker> = Mutex::new(Speaker { open: false, rate: 0, queue: VecDeque::new() });

fn speaker() -> std::sync::MutexGuard<'static, Speaker> {
    SPEAKER.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn open(rate_khz: u8) -> i32 {
    let rate = u32::from(rate_khz) * 1000;
    let start = {
        let mut s = speaker();
        s.queue.clear();
        s.open = true;
        std::mem::replace(&mut s.rate, rate) != rate
    };
    if start && !device::start(rate) {
        let mut s = speaker();
        (s.open, s.rate) = (false, 0);
        eprintln!("wp2-sim: no sound: the speaker could not be opened");
        return -12;
    }
    0
}

/// Bytes taken; 0 when the queue is full.
pub fn write(data: &[u8]) -> i32 {
    let mut s = speaker();
    if !s.open {
        return -107;
    }
    let n = data.len().min(QUEUE - s.queue.len()) & !1;
    s.queue.extend(&data[..n]);
    n as i32
}

pub fn queued() -> i32 {
    speaker().queue.len() as i32
}

pub fn close() {
    let mut s = speaker();
    s.queue.clear();
    s.open = false;
}

/// The next bytes for the device at `rate`; silence when there are none.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn fill(out: &mut [u8], rate: u32) {
    let mut s = speaker();
    let live = s.rate == rate;
    for b in out {
        *b = if live { s.queue.pop_front().unwrap_or(0) } else { 0 };
    }
}

#[cfg(target_os = "macos")]
mod device {
    use std::ffi::c_void;

    #[repr(C)]
    struct Format {
        rate: f64,
        id: u32,
        flags: u32,
        bytes_per_packet: u32,
        frames_per_packet: u32,
        bytes_per_frame: u32,
        channels: u32,
        bits: u32,
        reserved: u32,
    }

    /// The first fields of AudioQueueBuffer.
    #[repr(C)]
    struct Buffer {
        capacity: u32,
        data: *mut c_void,
        size: u32,
    }

    type Queue = *mut c_void;
    type Callback = extern "C" fn(*mut c_void, Queue, *mut Buffer);

    #[link(name = "AudioToolbox", kind = "framework")]
    unsafe extern "C" {
        fn AudioQueueNewOutput(f: *const Format, cb: Callback, user: *mut c_void, run_loop: *mut c_void, mode: *const c_void, flags: u32, out: *mut Queue) -> i32;
        fn AudioQueueAllocateBuffer(q: Queue, bytes: u32, out: *mut *mut Buffer) -> i32;
        fn AudioQueueEnqueueBuffer(q: Queue, b: *mut Buffer, packets: u32, desc: *const c_void) -> i32;
        fn AudioQueueSetProperty(q: Queue, id: u32, data: *const c_void, size: u32) -> i32;
        fn AudioQueueStart(q: Queue, at: *const c_void) -> i32;
    }

    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        fn CFStringCreateWithCString(alloc: *const c_void, s: *const std::ffi::c_char, encoding: u32) -> *const c_void;
    }

    /// The Mac's own speakers, even when a watch or headset is connected as one. A Mac without them keeps its usual output.
    fn use_own_speakers(q: Queue) -> i32 {
        const CURRENT_DEVICE: u32 = u32::from_be_bytes(*b"aqcd");
        const UTF8: u32 = 0x0800_0100;
        unsafe {
            let uid = CFStringCreateWithCString(std::ptr::null(), c"BuiltInSpeakerDevice".as_ptr(), UTF8);
            AudioQueueSetProperty(q, CURRENT_DEVICE, (&raw const uid).cast(), size_of_val(&uid) as u32)
        }
    }

    extern "C" fn more(user: *mut c_void, q: Queue, b: *mut Buffer) {
        // the buffer is ours until it is enqueued again
        unsafe {
            super::fill(std::slice::from_raw_parts_mut((*b).data as *mut u8, (*b).capacity as usize), user as usize as u32);
            (*b).size = (*b).capacity;
            AudioQueueEnqueueBuffer(q, b, 0, std::ptr::null());
        }
    }

    /// Runs until the simulator quits, silent between sounds. An older one at another rate stays, silent.
    pub fn start(rate: u32) -> bool {
        let f = Format {
            rate: f64::from(rate),
            id: u32::from_be_bytes(*b"lpcm"),
            flags: 4 | 8, // signed integer, packed
            bytes_per_packet: 2,
            frames_per_packet: 1,
            bytes_per_frame: 2,
            channels: 1,
            bits: 16,
            reserved: 0,
        };
        unsafe {
            let mut q = std::ptr::null_mut();
            if AudioQueueNewOutput(&f, more, rate as usize as *mut c_void, std::ptr::null_mut(), std::ptr::null(), 0, &mut q) != 0 {
                return false;
            }
            let picked = use_own_speakers(q);
            if picked != 0 {
                eprintln!("wp2-sim: no Mac speakers ({picked}), using the usual sound output");
            }
            for _ in 0..3 {
                let mut b = std::ptr::null_mut();
                if AudioQueueAllocateBuffer(q, rate / 50 * 2, &mut b) != 0 {
                    return false;
                }
                more(rate as usize as *mut c_void, q, b);
            }
            AudioQueueStart(q, std::ptr::null()) == 0
        }
    }
}

#[cfg(not(target_os = "macos"))]
mod device {
    pub fn start(_rate: u32) -> bool {
        false
    }
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    #[test]
    #[ignore = "needs a sound device"]
    fn the_speaker_takes_sound_at_real_speed() {
        assert_eq!(open(16), 0);
        // 384 ms in all, very quiet
        let tone: Vec<u8> = (0..QUEUE).flat_map(|i| (((i as f32 * 0.2).sin() * 60.0) as i16).to_le_bytes()).collect();
        let (t0, mut at) = (Instant::now(), 0);
        while at < tone.len() || queued() > 0 {
            at += write(&tone[at..]) as usize;
            assert!(t0.elapsed() < Duration::from_secs(3), "stuck at {at}");
            std::thread::sleep(Duration::from_millis(5));
        }
        let ms = t0.elapsed().as_millis();
        assert!((250..900).contains(&ms), "{ms} ms");
        close();
        assert_eq!(write(&tone), -107);
    }
}
