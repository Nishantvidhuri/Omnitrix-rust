//! Numbers packed into as few bits as they need, the lowest first: the letters and the outline drawings.
use crate::letters::Letters;

/// The `wide` (at most 9) bits from bit `at` on; 0 behind the end.
#[inline(never)]
pub fn bits(b: &[u8], at: usize, wide: u32) -> u32 {
    let byte = |i: usize| b.get(at / 8 + i).copied().unwrap_or(0) as u32;
    (byte(0) | byte(1) << 8) >> (at % 8) & ((1 << wide) - 1)
}

/// How an outline's numbers are packed.
pub const EACH: usize = 9;

/// The `i`th number of an outline drawing.
pub fn nth(b: &[u8], i: usize) -> i32 {
    bits(b, i * EACH, EACH as u32) as i32
}

/// Goes down a letter: the bars of its rows, each told by what changed (art/letters.py).
pub struct Bars {
    of: &'static [u8],
    at: usize,
    n: usize,
    bars: [u8; 8],
}

impl Bars {
    pub fn new(l: &Letters, at: u16) -> Bars {
        Bars { of: l.rows, at: at as usize, n: 0, bars: [0; 8] }
    }

    /// What lies ahead, 25 bits at least: read once for a whole step, as this is done for every row.
    #[inline(always)]
    fn ahead(of: &[u8], at: usize) -> u32 {
        let four = of.get(at / 8..).and_then(|b| b.first_chunk::<4>());
        four.map_or(0, |b| u32::from_le_bytes(*b)) >> (at % 8)
    }

    /// The next bars; so many rows are alike.
    pub fn next(&mut self) -> i32 {
        let mut w = Self::ahead(self.of, self.at);
        let mut rows = w & 3;
        (w, self.at) = (w >> 2, self.at + 2);
        if rows == 0 {
            rows = w & 63;
            (w, self.at) = (w >> 6, self.at + 6);
        }
        self.at += 1;
        if w & 1 == 1 {
            self.n = ((w >> 1 & 7) as usize * 2).min(8);
            self.at += 3;
            self.bars = [0; 8];
        }
        w = Self::ahead(self.of, self.at);
        for v in &mut self.bars[..self.n.min(8)] {
            let by = w & 3;
            (w, self.at) = (w >> 2, self.at + 2);
            if by == 3 {
                *v = (Self::ahead(self.of, self.at) & 63) as u8;
                self.at += 6;
                w = Self::ahead(self.of, self.at);
            } else {
                *v = (*v + by as u8).wrapping_sub(1);
            }
        }
        rows.max(1) as i32
    }

    /// Where each starts and how wide it is.
    pub fn all(&self) -> &[[u8; 2]] {
        self.bars[..self.n.min(8)].as_chunks().0
    }
}

#[cfg(test)]
pub fn pack(v: &[u16]) -> Vec<u8> {
    let mut b = vec![0u8; (v.len() * EACH).div_ceil(8)];
    for (i, &v) in v.iter().enumerate() {
        (0..EACH).filter(|k| v >> k & 1 == 1).for_each(|k| b[(i * EACH + k) / 8] |= 1 << ((i * EACH + k) % 8));
    }
    b
}
