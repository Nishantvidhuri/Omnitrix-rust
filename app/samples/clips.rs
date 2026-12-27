// Generated (studio/emit.mjs). Do not edit.

/// Uploaded sounds, 16 kHz IMA ADPCM; empty: the built-in one plays.
/// In the aliens' files, like READY.
pub const CHANGE: (u32, u32) = (0,0);
pub static SHIFT: &[u8] = &[];
/// When the red turns green, in the aliens' files behind the prank's voices: start and length; 0: built in.
pub const READY: (u32, u32) = (0,0);
/// In the watch's storage (soundpack/): where COOLDOWN starts and how long it is; 0: built in.
pub const STORED: [(u32, u32); 1] = [(0,0)];
/// The sound file they belong to; 0: none.
pub const SOUND_ID: u32 = 0;
/// Each form's own sound after its transformation, in the aliens' files: start and length; 0: none.
pub static CALLS: &[(u32, u32)] = &[];
/// The files they belong to; every one but the last holds CALL_FILE bytes.
/// The self-destruct prank's voices, behind the aliens' sounds: the countdown and the joke.
pub const BOOM_VOICES: [(u32, u32); 2] = [(0,0), (0,0)];
pub static ALIEN_IDS: &[u32] = &[];
pub const CALL_FILE: u32 = 112000;
/// Only every so many-th sample is stored: CHANGE, SHIFT, COOLDOWN, READY.
pub const EVERY: [u8; 4] = [1,1,1,1];
/// How long it is heard: the red blinks for this long.
pub const COOLDOWN_MS: u32 = 1060;
/// Each form's own opening sound; empty: the shared one, SHIFT.
pub static OPEN: &[&[u8]] = &[];
/// How long an alien stays before the default face returns.
pub const HOLD_MS: u32 = 10000;
/// The red ending: blinking with the cooldown sound, then the default face in red for a moment.
pub const ANIMATE: bool = false;
/// Selecting an alien fills the screen with FLASH, which fades into the picture.
pub const SELECT: bool = true;
pub const FLASH: u16 = 7655;
/// The default face as an outline drawing; empty: its picture in FORMS is used.
pub static FACE: &[u16] = &[];
pub const FACE_INK: u16 = 0;
/// The opening animation, one outline drawing per frame; empty: the first alien is simply there.
/// Bands of rows: last row, number of edges, then each edge's x at the band's first and last row.
pub static OPENING: &[&[u16]] = &[];
pub static OPENING_INKS: &[u16] = &[];
/// So many of them lead over from the default face, whose clock fades meanwhile.
pub const LEAD: usize = 0;
/// The slate is the last picture's shape in one colour.
pub const PLAIN_SLATE: bool = false;
/// Big Chill's animation, packed (studio/ice.py): which of the GIF's pictures are there, how bright, the ring's quarter, and he.
pub static ICE_USE: &[u8] = &[];
pub static ICE_LIGHT: &[u8] = &[];
pub static ICE_RING: &[u8] = &[];
pub static ICE_BODY: &[u8] = &[];
/// Humungousaur's drawing (studio/titan.py).
pub static TITAN: &[u8] = &[];
/// Echo Echo's (studio/echo.py).
pub static ECHO: &[u8] = &[];
/// Jetray's (studio/jet.py).
pub static JET: &[u8] = &[];
/// These: studio/solid.py.
pub static CHROMASTONE: &[u8] = &[];
pub static BRAINSTORM: &[u8] = &[];
pub static GOOP: &[u8] = &[];
pub static SPIDERMONKEY: &[u8] = &[];
/// studio/starman.py.
pub static ALIEN_X: &[u8] = &[];
/// What each alien does once selected (alive.rs), and its two eyes: x and y of 250, and the size in pixels; 0: none.
pub static ALIVE: &[(u8, [[u8; 3]; 2])] = &[];
pub const NIGHT_EYES: bool = true;
/// Hitting the watch selects an alien too: the change in mg that counts as a hit; 0: off.
pub const SLAM: i32 = 1500;
/// The self-destruct prank on a selected alien.
pub const BOOM: bool = true;
/// The countdown's pictures: colour, the full ring with the upright middle, and the middle on its side. None: the big numbers.
pub static BOOM_ART: Option<(u16, &[u16], &[u16])> = None;
/// The picture behind JUST KIDDING: colour, its frame, and a black shape on it: first row, then for every second row the number of edges and the steps between them (255: more follows). None: a winking face.
pub const BOOM_PIC: Option<(u16, &[u16], i32, &[u8])> = None;
/// After selecting an alien the default face shows in white.
pub const WHITE: bool = false;
/// The default face shows the time and the date.
pub const CLOCK: bool = true;
/// How loud the sounds are, percent.
pub const VOLUME: u8 = 50;
/// The always-on screen is the default face as an outline; else only a small clock.
pub const OUTLINE: bool = false;
/// It shows the battery and the steps.
pub const INFO: bool = false;
/// After selecting, the alien stands on the plain FLASH colour.
pub const ON_COLOUR: bool = false;
