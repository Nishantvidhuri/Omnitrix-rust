//! A finger running over the ridges of the ring around the screen: a fine shake that goes on, felt by the accelerometer.
//! A tap is over at once, and a moving hand swings slowly and far. Which way the finger goes cannot be felt.

/// Samples looked at, 25 a second, and how many of them must shake.
const LONG: usize = 13;
const MOST: usize = 10;
/// Off, then from the least to the most sensitive, in mg: how much it must shake and how far it may swing.
const LEVELS: [(i32, i32); 4] = [(i32::MAX, 0), (70, 260), (38, 200), (20, 160)];

#[derive(Default)]
pub struct Rub {
    before: [[i32; 3]; 2],
    /// How much each sample shook, and where the watch was meanwhile.
    shook: [i32; LONG],
    was: [[i32; 3]; LONG],
    n: usize,
    /// The strongest lasting shake so far and how far it swung then, to tune the levels.
    pub best: (i32, i32),
}

impl Rub {
    /// Our own buzz, a finger on the glass, or a new start.
    pub fn hush(&mut self) {
        self.n = 0;
    }

    /// The next sample in mg: has a finger run along the ring by now?
    pub fn feed(&mut self, a: [i16; 3], level: usize) -> bool {
        let a = a.map(i32::from);
        let [q, p] = self.before;
        self.before = [p, a];
        self.n += 1;
        if self.n <= 2 {
            return false;
        }
        let i = self.n % LONG;
        // what is left without the slow part, and that slow part
        self.shook[i] = (0..3).map(|k| (a[k] - 2 * p[k] + q[k]).abs() / 2).max().unwrap_or(0);
        self.was[i] = core::array::from_fn(|k| (a[k] + 2 * p[k] + q[k]) / 4);
        if self.n < LONG + 2 {
            return false;
        }
        let mut sorted = self.shook;
        sorted.sort_unstable();
        let lasting = sorted[LONG - MOST];
        let swing = (0..3).map(|k| {
            let of = self.was.iter().map(|w| w[k]);
            of.clone().max().unwrap_or(0) - of.min().unwrap_or(0)
        }).max().unwrap_or(0);
        if lasting > self.best.0 {
            self.best = (lasting, swing);
        }
        let (least, far) = LEVELS[level.min(3)];
        // a strong shake moves the slow part a little too
        let felt = lasting >= least && swing <= far + lasting;
        if felt {
            self.n = 0;
        }
        felt
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count(level: usize, long: usize, f: impl Fn(usize, i32) -> [i32; 3]) -> usize {
        let (mut r, mut seed) = (Rub::default(), 7u32);
        (0..long).filter(|&i| {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
            let noise = (seed >> 16 & 0xFF) as i32 - 128; // -128..=127
            r.feed(f(i, noise).map(|v| v as i16), level)
        }).count()
    }

    #[test]
    fn a_finger_along_the_ring_is_felt_and_goes_on() {
        let rub = |i: usize, n: i32| [n * 3 / 2 * if i % 2 == 0 { 1 } else { -1 } / 2, n / 3, 1000 + if i % 2 == 0 { 60 } else { -60 }];
        assert!((3..=5).contains(&count(2, 75, rub)), "about one in half a second");
        assert_eq!(count(2, 10, rub), 0, "a short one is none");
        assert_eq!(count(0, 200, rub), 0, "off");
    }

    #[test]
    fn taps_a_still_watch_and_a_moving_hand_are_not() {
        for level in 1..4 {
            assert_eq!(count(level, 500, |_, n| [n / 14, n / 16, 1000 + n / 14]), 0, "still");
            assert_eq!(count(level, 500, |i, n| [n / 14 + if i % 12 == 0 { 900 } else { 0 }, 0, 1000]), 0, "two taps a second");
            // a hand that waves, 1 and 2.5 times a second
            for (long, far) in [(25, 600), (10, 500)] {
                let wave = |i: usize, n: i32| {
                    let t = (i % long) as i32 * 4 * far / long as i32 - 2 * far;
                    [t.abs() - far, n / 10, 1000 - t.abs() / 3]
                };
                assert_eq!(count(level, 500, wave), 0, "{level} {long}");
            }
        }
    }
}
