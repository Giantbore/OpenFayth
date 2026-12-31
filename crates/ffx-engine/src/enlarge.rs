//! Title screen and logos: these pictures are drawn for 512 columns. They are enlarged once, when they are loaded, so
//! that they look drawn for a large screen instead of showing their pixels or the blur of the GPU filter.
//!
//! 1. A soft cubic enlargement.
//! 2. Each pixel near an outline is averaged along that outline: the steps of slanted and curved lines disappear.
//! 3. The transition across the outline is narrowed, gently: sharp, but still with the soft edge of a drawing.
//!
//! Flat areas and gradients only get the first step: no invented detail.
use crate::map::Image;

/// Enlargement on each side.
const FACTOR: usize = 4;
/// Half length of the average along an outline, in enlarged pixels.
const ALONG: i32 = 7;
/// Distance at which the two sides of an outline are read.
const ACROSS: f32 = 5.0;
/// Share of the width kept by an outline.
const NARROW: f32 = 0.6;
/// Contrast (0..255) from which an outline starts to be treated, and from which it is completely.
const CONTRAST: [f32; 2] = [12.0, 60.0];

type Pixel = [f32; 4];

/// Picture in floating point, colours weighted by the alpha: the hidden colour of transparent pixels must not tint the outlines.
struct Plane { width: usize, height: usize, pixels: Vec<Pixel> }

impl Plane {
    fn new(width: usize, height: usize) -> Plane { Plane { width, height, pixels: vec![[0.0; 4]; width * height] } }

    fn at(&self, x: isize, y: isize) -> &Pixel { &self.pixels[y.clamp(0, self.height as isize - 1) as usize * self.width + x.clamp(0, self.width as isize - 1) as usize] }

    /// Between four pixels.
    fn between(&self, x: f32, y: f32) -> Pixel {
        let (fx, fy) = (x.floor(), y.floor());
        let (tx, ty, x, y) = (x - fx, y - fy, fx as isize, fy as isize);
        let [a, b, c, d] = [self.at(x, y), self.at(x + 1, y), self.at(x, y + 1), self.at(x + 1, y + 1)];
        std::array::from_fn(|k| (a[k] * (1.0 - tx) + b[k] * tx) * (1.0 - ty) + (c[k] * (1.0 - tx) + d[k] * tx) * ty)
    }

    /// Fills the lines on half of the processor cores: the game is running meanwhile.
    fn fill(&mut self, line: impl Fn(usize, &mut [Pixel]) + Sync) {
        let cores = std::thread::available_parallelism().map_or(1, |n| n.get() / 2).clamp(1, 8);
        let (width, block) = (self.width, self.height.div_ceil(cores).max(1));
        std::thread::scope(|s| for (k, lines) in self.pixels.chunks_mut(block * width).enumerate() {
            let line = &line;
            s.spawn(move || for (i, l) in lines.chunks_mut(width).enumerate() { line(k * block + i, l) });
        });
    }
}

/// Weights of the four neighbours (Mitchell-Netravali) at each position inside a source pixel.
fn weights() -> [(isize, [f32; 4]); FACTOR] {
    let w = |x: f32| {
        let x = x.abs();
        if x < 1.0 { (7.0 * x * x * x - 12.0 * x * x + 16.0 / 3.0) / 6.0 } else if x < 2.0 { (-7.0 / 3.0 * x * x * x + 12.0 * x * x - 20.0 * x + 32.0 / 3.0) / 6.0 } else { 0.0 }
    };
    std::array::from_fn(|k| {
        let x = (k as f32 + 0.5) / FACTOR as f32 - 0.5;
        let (first, t) = (x.floor() as isize, x - x.floor());
        (first - 1, [w(t + 1.0), w(t), w(1.0 - t), w(2.0 - t)])
    })
}

fn enlarged(source: &Plane) -> Plane {
    let weights = weights();
    let mut wide = Plane::new(source.width * FACTOR, source.height);
    wide.fill(|y, line| for (x, p) in line.iter_mut().enumerate() {
        let (first, w) = &weights[x % FACTOR];
        *p = std::array::from_fn(|c| (0..4).map(|k| source.at((x / FACTOR) as isize + first + k as isize, y as isize)[c] * w[k]).sum());
    });
    let mut large = Plane::new(wide.width, source.height * FACTOR);
    large.fill(|y, line| {
        let (first, w) = &weights[y % FACTOR];
        for (x, p) in line.iter_mut().enumerate() { *p = std::array::from_fn(|c| (0..4).map(|k| wide.at(x as isize, (y / FACTOR) as isize + first + k as isize)[c] * w[k]).sum()); }
    });
    large
}

/// Direction of the outlines around each source pixel: tensor of the gradient (xx, yy, xy), averaged on the neighbours.
fn outlines(source: &Plane) -> Plane {
    let mut raw = Plane::new(source.width, source.height);
    raw.fill(|y, line| for (x, p) in line.iter_mut().enumerate() {
        let (x, y) = (x as isize, y as isize);
        for c in 0..4 {
            let v = |i: isize, j: isize| source.at(x + i, y + j)[c];
            let gx = (3.0 * (v(1, -1) - v(-1, -1)) + 10.0 * (v(1, 0) - v(-1, 0)) + 3.0 * (v(1, 1) - v(-1, 1))) / 32.0;
            let gy = (3.0 * (v(-1, 1) - v(-1, -1)) + 10.0 * (v(0, 1) - v(0, -1)) + 3.0 * (v(1, 1) - v(1, -1))) / 32.0;
            for (k, g) in [gx * gx, gy * gy, gx * gy].into_iter().enumerate() { p[k] += g; }
        }
    });
    const SOFT: [f32; 5] = [0.07, 0.24, 0.38, 0.24, 0.07];
    let mut soft = Plane::new(source.width, source.height);
    soft.fill(|y, line| for (x, p) in line.iter_mut().enumerate() {
        for (j, wj) in SOFT.iter().enumerate() { for (i, wi) in SOFT.iter().enumerate() {
            let t = raw.at(x as isize + i as isize - 2, y as isize + j as isize - 2);
            for k in 0..3 { p[k] += wi * wj * t[k]; }
        } }
    });
    soft
}

/// Unit direction along the outline that passes at an enlarged pixel, and how clear it is (0..1); `None` far from any outline.
fn outline(tensor: &Plane, x: usize, y: usize) -> Option<([f32; 2], f32)> {
    let place = |v: usize| (v as f32 + 0.5) / FACTOR as f32 - 0.5;
    let [xx, yy, xy, _] = tensor.between(place(x), place(y));
    let total = xx + yy;
    if total < 4.0 { return None; }
    let gap = ((xx - yy) * (xx - yy) + 4.0 * xy * xy).sqrt();
    let angle = 0.5 * (2.0 * xy).atan2(xx - yy);
    Some(([-angle.sin(), angle.cos()], (gap / total).clamp(0.0, 1.0)))
}

/// The same picture, `FACTOR` times larger on each side.
pub fn crisp(image: &Image) -> Image {
    let (width, height) = (image.width_value as usize, image.height_value as usize);
    if width == 0 || height == 0 || image.rgba.len() < 4 * width * height { return Image { width_value: image.width_value, height_value: image.height_value, rgba: image.rgba.clone(), key_value: Default::default(), name_value: None }; }
    let source = Plane { width, height, pixels: image.rgba.chunks_exact(4).take(width * height).map(|p| { let a = p[3] as f32 / 255.0; [p[0] as f32 * a, p[1] as f32 * a, p[2] as f32 * a, p[3] as f32] }).collect() };
    let (large, tensor) = (enlarged(&source), outlines(&source));
    let mut smooth = Plane::new(large.width, large.height);
    smooth.fill(|y, line| for (x, p) in line.iter_mut().enumerate() {
        let here = large.pixels[y * large.width + x];
        let Some((along, clear)) = outline(&tensor, x, y) else { *p = here; continue };
        let (mut sum, mut total) = ([0.0; 4], 0.0);
        // Shorter in corners and small letters, where no direction is clear.
        let reach = ALONG as f32 * clear * clear;
        for k in -ALONG..=ALONG {
            let w = 1.0 - k.abs() as f32 / (reach + 1.0);
            if w <= 0.0 { continue; }
            let v = large.between(x as f32 + along[0] * k as f32, y as f32 + along[1] * k as f32);
            for c in 0..4 { sum[c] += w * v[c]; }
            total += w;
        }
        *p = sum.map(|v| v / total);
    });
    let mut sharp = Plane::new(large.width, large.height);
    sharp.fill(|y, line| for (x, p) in line.iter_mut().enumerate() {
        let here = smooth.pixels[y * smooth.width + x];
        let Some((along, clear)) = outline(&tensor, x, y) else { *p = here; continue };
        let side = |k: f32| smooth.between(x as f32 - along[1] * k, y as f32 + along[0] * k);
        let (a, b) = (side(-ACROSS), side(ACROSS));
        *p = std::array::from_fn(|c| {
            let (v, low, high) = (here[c], a[c].min(b[c]), a[c].max(b[c]));
            // Thin line, brighter or darker than both of its sides: left as it is.
            if v <= low || v >= high { return v; }
            let strength = clear * ((high - low - CONTRAST[0]) / (CONTRAST[1] - CONTRAST[0])).clamp(0.0, 1.0);
            let t = (((v - low) / (high - low) - 0.5) / NARROW + 0.5).clamp(0.0, 1.0);
            v + strength * (low + (high - low) * t * t * (3.0 - 2.0 * t) - v)
        });
    });
    let rgba = sharp.pixels.iter().flat_map(|p| {
        let a = (p[3] / 255.0).clamp(0.0, 1.0);
        let color = |v: f32| if a > 0.0 { (v / a).clamp(0.0, 255.0).round() as u8 } else { 0 };
        [color(p[0]), color(p[1]), color(p[2]), p[3].clamp(0.0, 255.0).round() as u8]
    }).collect();
    Image { width_value: large.width as u32, height_value: large.height as u32, rgba, key_value: Default::default(), name_value: None }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture(width: u32, f: impl Fn(u32) -> [u8; 4]) -> Image {
        Image { width_value: width, height_value: 4, rgba: (0..4 * width).flat_map(|i| f(i % width)).collect(), key_value: Default::default(), name_value: None }
    }

    #[test]
    fn outlines_and_flat_areas() {
        let edge = crisp(&picture(8, |x| if x < 4 { [0, 0, 0, 128] } else { [255, 255, 255, 128] }));
        assert_eq!((edge.width_value, edge.height_value, edge.rgba.len()), (32, 16, 4 * 32 * 16));
        // Flat on both sides, at most two intermediate pixels, never outside the two colours.
        assert!((0..32).all(|x| edge.rgba[4 * x + 3] == 128));
        assert!((0..15).all(|x| edge.rgba[4 * x] == 0) && (17..32).all(|x| edge.rgba[4 * x] == 255));
        // A soft gradient stays a gradient.
        let soft = crisp(&picture(8, |x| [10 * x as u8, 0, 0, 255]));
        assert!((1..32).all(|x| (0..=4).contains(&(soft.rgba[4 * x] as i32 - soft.rgba[4 * x - 4] as i32))));
    }
}
