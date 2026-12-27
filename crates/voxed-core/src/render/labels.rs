//! Text and axis arrows drawn over a picture, so it says for itself what it shows.

use font8x8::legacy::BASIC_LEGACY;

use super::{Camera, Image};

const TEXT: [u8; 3] = [240, 240, 235];
const SHADOW: [u8; 3] = [20, 20, 24];
const AXES: [(char, [u8; 3]); 3] = [
    ('X', [235, 90, 80]),
    ('Y', [110, 210, 100]),
    ('Z', [100, 160, 255]),
];

/// Height of a character, and the width it takes, at scale 1.
pub const GLYPH: i32 = 8;

pub fn text(image: &mut Image, left: i32, top: i32, scale: i32, text: &str) {
    colored_text(image, [left, top], scale, text, TEXT);
}

fn colored_text(image: &mut Image, at: [i32; 2], scale: i32, text: &str, color: [u8; 3]) {
    for (offset, color) in [(1, SHADOW), (0, color)] {
        for (place, letter) in text.chars().enumerate() {
            let glyph = BASIC_LEGACY
                .get(letter as usize)
                .unwrap_or(&BASIC_LEGACY[63]);
            for (row, bits) in glyph.iter().enumerate() {
                for column in (0..8).filter(|column| bits >> column & 1 == 1) {
                    let x = at[0] + (place as i32 * GLYPH + column) * scale + offset;
                    let y = at[1] + row as i32 * scale + offset;
                    for step in 0..scale * scale {
                        image.set(x + step % scale, y + step / scale, color);
                    }
                }
            }
        }
    }
}

/// Which way x, y and z grow, as arrows in the bottom left corner. An axis pointing at the
/// viewer has no direction to show and is left out.
pub fn axes(image: &mut Image, camera: &Camera, scale: i32) {
    let length = f64::from(22 * scale);
    let middle = [
        36.0 * f64::from(scale),
        f64::from(image.height) - 36.0 * f64::from(scale),
    ];
    for (axis, (name, color)) in AXES.into_iter().enumerate() {
        let (right, up) = (camera.right[axis], -camera.up[axis]);
        if right.hypot(up) < 0.1 {
            continue;
        }
        for step in 0..=length as i32 {
            let x = middle[0] + right * f64::from(step);
            let y = middle[1] + up * f64::from(step);
            for thick in 0..scale * scale {
                let (dx, dy) = (thick % scale, thick / scale);
                image.set(x as i32 + dx, y as i32 + dy, color);
            }
        }
        let far = length + f64::from(6 * scale);
        let half = GLYPH * scale / 2;
        let at = [
            (middle[0] + right * far) as i32 - half,
            (middle[1] + up * far) as i32 - half,
        ];
        colored_text(image, at, scale, &name.to_string(), color);
    }
}
