//! Living Atlas: one deterministic world shared by everybody.
//!
//! The world is an endless grid of tiles. `tile(x, y)` is a stage code that depends on nothing but
//! the two coordinates, so every player sees the same land with no server: coordinates are the
//! address. Neighbouring tiles share their landscape through smooth value noise, so a hill country
//! really is made of neighbouring hill tiles, and the map can be walked tile by tile.
use crate::share::StageCode;

/// The 32-bit finaliser of MurmurHash3: every input bit changes about half of the output bits.
fn fmix(mut v: u32) -> u32 {
    v ^= v >> 16;
    v = v.wrapping_mul(0x85EB_CA6B);
    v ^= v >> 13;
    v = v.wrapping_mul(0xC2B2_AE35);
    v ^ (v >> 16)
}

/// Hash of a lattice point. The coordinates are mixed one after the other (a plain XOR of two
/// products made (x, y) and (-x, -y) collide whenever both were odd).
fn h(x: i32, y: i32, salt: u32) -> u32 {
    fmix(fmix(fmix(salt ^ 0x9E37_79B9) ^ x as u32) ^ (y as u32).rotate_left(11))
}

/// Smooth value noise in 0..1 over the tile grid, with `scale` tiles per lattice cell.
fn noise(x: i32, y: i32, scale: i32, salt: u32) -> f32 {
    let (cx, cy) = (x.div_euclid(scale), y.div_euclid(scale));
    let fx = x.rem_euclid(scale) as f32 / scale as f32;
    let fy = y.rem_euclid(scale) as f32 / scale as f32;
    let s = |t: f32| t * t * (3.0 - 2.0 * t);
    let v = |a: i32, b: i32| (h(a, b, salt) & 0xFFFF) as f32 / 65535.0;
    let top = v(cx, cy) + (v(cx + 1, cy) - v(cx, cy)) * s(fx);
    let bot = v(cx, cy + 1) + (v(cx + 1, cy + 1) - v(cx, cy + 1)) * s(fx);
    top + (bot - top) * s(fy)
}

/// The landscape of the land at a tile: regions about five tiles wide with wobbly borders (the
/// grid is warped by smooth noise before it is cut into regions, so the borders are not straight).
pub fn biome(x: i32, y: i32) -> u8 {
    let wx = (noise(x, y, 4, 21) * 3.0) as i32;
    let wy = (noise(x, y, 4, 22) * 3.0) as i32;
    let (rx, ry) = ((x + wx).div_euclid(5), (y + wy).div_euclid(5));
    (h(rx, ry, 1) % crate::NB as u32) as u8
}

/// The stage at world coordinates (x, y).
pub fn tile(x: i32, y: i32) -> StageCode {
    let (x, y) = (x.clamp(-9999, 9999), y.clamp(-9999, 9999));
    let mut c = StageCode {
        seed: h(x, y, 7),
        ..StageCode::default()
    };
    // the four landscapes of the road are the land at the tile and its three neighbours east/south
    c.layout.biomes = [
        biome(x, y),
        biome(x + 1, y),
        biome(x + 1, y + 1),
        biome(x, y + 1),
    ];
    c.layout.twist = (noise(x, y, 7, 2) * 3.99) as u8;
    c.layout.hills = (noise(x, y, 6, 3) * 3.99) as u8;
    c.layout.length = 1;
    c.time = (h(x, y, 11) % 4) as u8;
    c.weather = [255u8, 0, 1, 2][(h(x, y, 13) % 4) as usize];
    c.sanitized()
}

/// A short readable map of the land around (x, y): one letter per tile, by landscape.
pub fn map(x: i32, y: i32, r: i32) -> String {
    let mut s = String::new();
    for j in -r..=r {
        for i in -r..=r {
            let b = biome(x + i, y + j);
            let ch = (b'a' + b % 26) as char;
            s.push(if i == 0 && j == 0 {
                ch.to_ascii_uppercase()
            } else {
                ch
            });
            s.push(' ');
        }
        s.push('\n');
    }
    s
}
