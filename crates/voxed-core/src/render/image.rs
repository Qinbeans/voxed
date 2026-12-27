//! A picture in memory, and as PNG.

use crate::error::{Error, Result};

#[derive(Clone, Debug, PartialEq)]
pub struct Image {
    pub width: u32,
    pub height: u32,
    /// Red, green, blue; left to right, top to bottom.
    pub pixels: Vec<[u8; 3]>,
}

impl Image {
    pub fn new(width: u32, height: u32, color: [u8; 3]) -> Self {
        Self {
            width,
            height,
            pixels: vec![color; width as usize * height as usize],
        }
    }

    /// Set a pixel; outside the picture nothing happens.
    pub fn set(&mut self, x: i32, y: i32, color: [u8; 3]) {
        if (0..self.width as i32).contains(&x) && (0..self.height as i32).contains(&y) {
            self.pixels[y as usize * self.width as usize + x as usize] = color;
        }
    }

    pub fn paste(&mut self, other: &Self, left: u32, top: u32) {
        for (row, line) in other.pixels.chunks_exact(other.width as usize).enumerate() {
            let start = (top as usize + row) * self.width as usize + left as usize;
            self.pixels[start..start + line.len()].copy_from_slice(line);
        }
    }

    /// The rows in the middle.
    pub fn cropped(&self, height: u32) -> Self {
        let height = height.min(self.height);
        let start = ((self.height - height) / 2 * self.width) as usize;
        Self {
            width: self.width,
            height,
            pixels: self.pixels[start..start + (height * self.width) as usize].to_vec(),
        }
    }

    /// Average every `factor` x `factor` pixels into one.
    pub fn shrunk(&self, factor: u32) -> Self {
        let (width, height) = (self.width / factor, self.height / factor);
        let mut small = Self::new(width, height, [0; 3]);
        for y in 0..height {
            for x in 0..width {
                let mut sum = [0u32; 3];
                for dy in 0..factor {
                    for dx in 0..factor {
                        let at = (y * factor + dy) * self.width + x * factor + dx;
                        let pixel = self.pixels[at as usize];
                        (0..3).for_each(|i| sum[i] += u32::from(pixel[i]));
                    }
                }
                small.pixels[(y * width + x) as usize] =
                    sum.map(|total| (total / (factor * factor)) as u8);
            }
        }
        small
    }

    pub fn to_png(&self) -> Result<Vec<u8>> {
        let mut out = Vec::new();
        let mut encoder = png::Encoder::new(&mut out, self.width, self.height);
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_depth(png::BitDepth::Eight);
        let written = encoder.write_header().and_then(|mut writer| {
            writer.write_image_data(self.pixels.as_flattened())?;
            writer.finish()
        });
        written.map_err(|error| Error::file(format!("cannot encode the picture: {error}")))?;
        Ok(out)
    }
}
