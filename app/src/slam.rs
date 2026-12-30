//! A hit on the watch, seen by the accelerometer: from one sample to the next (40 ms) the acceleration changes a lot.
//! Gravity is in both, so it does not matter how the wrist is held. A flick of the hand does that too, so a slam needs
//! the palm on the screen at the same moment.

/// mg between two samples: a firm pat, a slap, a real slam.
pub const LEVELS: [i32; 3] = [900, 1500, 2400];
/// Our own buzz and the finger that opened the picker or turned the crown shake the watch too.
pub const HUSH_MS: u32 = 450;

/// The palm and the jolt belong together this far apart: the sensor reports only every 200 ms.
const TOGETHER_MS: u32 = 400;

/// When the palm came down and when the watch was jolted.
#[derive(Default)]
pub struct Pair {
    pub palm: Option<u32>,
    pub jolt: Option<u32>,
}

impl Pair {
    /// Both, just now?
    pub fn met(&self, now: u32) -> bool {
        let near = |t: Option<u32>| t.is_some_and(|t| now.wrapping_sub(t) <= TOGETHER_MS);
        near(self.palm) && near(self.jolt)
    }
}

#[derive(Default)]
pub struct Slam {
    last: Option<[i16; 3]>,
}

impl Slam {
    /// The largest change in mg over these samples, oldest first, and from the ones before.
    pub fn jump(&mut self, samples: impl Iterator<Item = [i16; 3]>) -> i32 {
        let mut most = 0;
        for a in samples {
            if let Some(b) = self.last.replace(a) {
                let sq: u32 = a.iter().zip(b).map(|(&a, b)| (a as i32 - b as i32).clamp(-20_000, 20_000).pow(2) as u32).sum();
                most = most.max(cmf_wp2_ui::motion::isqrt(sq as i32));
            }
        }
        most
    }

    /// The sensor was off: the next sample is compared with nothing.
    pub fn forget(&mut self) {
        self.last = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn most(v: &[[i16; 3]]) -> i32 {
        Slam::default().jump(v.iter().copied())
    }

    #[test]
    fn a_slam_stands_out_from_everyday_movement() {
        assert_eq!(most(&[[0, 0, 1000]; 5]), 0, "lying still");
        assert_eq!(most(&[[700, 0, 700]]), 0, "one sample says nothing");
        // turning the wrist over in half a second: 180 degrees in 12 samples
        let turn: Vec<_> = (0..=12).map(|i| { let a = i as f32 * 15f32.to_radians(); [0, (1000. * a.sin()) as i16, (1000. * a.cos()) as i16] }).collect();
        assert!(most(&turn) < LEVELS[0] / 3);
        // a walking arm: 0.6 g either way, twice a second
        let walk: Vec<_> = (0..50).map(|i| [(600. * (i as f32 * 0.04 * 2. * std::f32::consts::TAU).sin()) as i16, 0, 1000]).collect();
        assert!(most(&walk) < LEVELS[0] / 2);
        assert!(most(&[[0, 0, 1000], [200, -100, 2700], [0, 0, 700]]) >= LEVELS[1], "a slap");
    }

    #[test]
    fn a_flick_without_the_palm_is_no_slam() {
        let at = u32::MAX - 100; // the clock wraps in between
        assert!(!Pair { palm: None, jolt: Some(at) }.met(at));
        assert!(!Pair { palm: Some(at), jolt: None }.met(at));
        assert!(Pair { palm: Some(at), jolt: Some(at.wrapping_add(250)) }.met(at.wrapping_add(250)));
        assert!(!Pair { palm: Some(at), jolt: Some(at.wrapping_add(600)) }.met(at.wrapping_add(600)), "a finger that was there already");
    }

    #[test]
    fn a_hit_between_two_batches_counts_and_a_pause_does_not() {
        let mut s = Slam::default();
        assert_eq!(s.jump([[0, 0, 1000]].into_iter()), 0);
        assert_eq!(s.jump([[0, 0, 3000]].into_iter()), 2000);
        s.forget();
        assert_eq!(s.jump([[0, 0, -1000]].into_iter()), 0);
        assert!(s.jump([[i16::MAX; 3], [i16::MIN; 3]].into_iter()) > 30_000, "no overflow");
    }
}
