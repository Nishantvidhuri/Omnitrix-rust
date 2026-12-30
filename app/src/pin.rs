// Generated from Tabler Icons' map-pin, (c) Pawel Kuna, MIT licence.

/// The map's icon in the app, as the shapes file stays as it is: 64 x 64 as the others (icons.rs), but only the right
/// half, from the middle on, and every other row.
static PIN: [u32; 32] = [
    0x0, 0x0, 0x3ff, 0x3fff, 0xfff0, 0x7fc00, 0xfe000, 0x3f8000,
    0x7e0000, 0xfc001f, 0xf800ff, 0x1f003ff, 0x1f003f0, 0x3e007c0, 0x3e007c0, 0x3e007c0,
    0x1f007e0, 0x1f003ff, 0xf800ff, 0xfc003f, 0x7e0000, 0x3f8000, 0xfe000, 0x7f800,
    0x1fe00, 0x7f80, 0x1fe0, 0x7f8, 0x1ff, 0x7f, 0x1f, 0x0,
];

pub fn row(y: usize) -> u64 {
    let half = PIN[y / 2 % 32];
    (half as u64) << 32 | half.reverse_bits() as u64
}
