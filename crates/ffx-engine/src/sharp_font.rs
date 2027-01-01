//! Sharp fonts (player option): the game's letter sheets, redrawn `SMOOTHNESS` times finer with a real
//! font. Each letter keeps the place, the width and the baseline of the original: the layout does not change.
//! A cell without an equivalent (kanas, rare symbols) keeps its drawing.
use crate::{map::Image, menu_textures::Source};
use std::sync::{atomic::{AtomicUsize, Ordering}, Arc, Mutex, OnceLock};

/// Fine sheet texels per game texel.
pub const SMOOTHNESS: usize = 4;
/// Font choices (0 = the game's own). All free: licences in `fonts/`.
pub const NAMES: [&str; 9] = ["Origin", "M PLUS Rounded", "Chakra Petch", "Barlow", "Share Tech", "Rajdhani", "Cabin", "Ubuntu", "Electrolize"];
static FILES: [&[u8]; 8] = [include_bytes!("../fonts/MPLUSRounded1c-Medium.ttf"), include_bytes!("../fonts/ChakraPetch-Medium.ttf"), include_bytes!("../fonts/BarlowSemiCondensed-Medium.ttf"),
    include_bytes!("../fonts/ShareTech-Regular.ttf"), include_bytes!("../fonts/Rajdhani-SemiBold.ttf"), include_bytes!("../fonts/CabinCondensed-Medium.ttf"), include_bytes!("../fonts/UbuntuCondensed-Regular.ttf"), include_bytes!("../fonts/Electrolize-Regular.ttf")];
static READ_BACK: [OnceLock<fontdue::Font>; 8] = [const { OnceLock::new() }; 8];
static CHOICE: AtomicUsize = AtomicUsize::new(0);
/// Choice that stands for the player's own font, after the embedded ones.
pub const PLAYER: usize = NAMES.len();
/// The player's fonts: letters, then digits (damage, counters) if a second file is given.
static OWN: OnceLock<(fontdue::Font, Option<fontdue::Font>)> = OnceLock::new();
/// Reads `font.ttf` (or `.otf`) and, for the digits alone, `font-numbers.ttf` (or `.otf`) in `folder`. Nothing there: no such choice.
pub fn load_player(folder: &std::path::Path) {
    let read = |name: &str| ["ttf", "otf"].iter().find_map(|e| {
        let path = folder.join(format!("{name}.{e}"));
        let bytes = std::fs::read(&path).ok()?;
        let font = own_font(&bytes);
        eprintln!("FONT {}: {}", path.display(), font.as_ref().map_or_else(|e| format!("refused ({e})"), |_| "read".into()));
        font.ok()
    });
    if let Some(letters) = read("font") { let _ = OWN.set((letters, read("font-numbers"))); }
}
/// A font from the player's file: refused without Latin letters and digits, on which the sizes are measured.
fn own_font(bytes: &[u8]) -> Result<fontdue::Font, String> {
    if bytes.len() > 32 << 20 { return Err("larger than 32 MB".into()); }
    let font = fontdue::Font::from_bytes(bytes, Default::default())?;
    if "H0123456789".chars().any(|c| font.lookup_glyph_index(c) == 0 || font.metrics(c, 100.0).height == 0) { return Err("no Latin letters or digits".into()); }
    Ok(font)
}
/// Has the player given a font?
pub fn player() -> bool { OWN.get().is_some() }
/// Number of choices of the menu.
pub fn count() -> usize { NAMES.len() + player() as usize }
pub fn rule(n: usize) { CHOICE.store(n.min(count() - 1), Ordering::Relaxed) }
pub fn active() -> bool { choice() != 0 }
/// Where the replacement font applies (one bit each: subtitles, menus, icons); everywhere by default.
static SCOPE: AtomicUsize = AtomicUsize::new(7);
pub fn scope(subtitles: bool, menus: bool, icons: bool) { SCOPE.store(subtitles as usize | (menus as usize) << 1 | (icons as usize) << 2, Ordering::Relaxed) }
/// Dialogue windows and film captions use the replacement font.
pub fn subtitles() -> bool { active() && SCOPE.load(Ordering::Relaxed) & 1 != 0 }
/// Every other text drawn letter by letter uses it.
pub fn menus() -> bool { active() && SCOPE.load(Ordering::Relaxed) & 2 != 0 }
/// Words and digits baked into the interface sheets, and small icons, are redrawn.
pub fn icons() -> bool { active() && SCOPE.load(Ordering::Relaxed) & 4 != 0 }
pub fn choice() -> usize { CHOICE.load(Ordering::Relaxed) }
/// Font `n` for the digits alone.
pub fn digits_value(n: usize) -> &'static fontdue::Font {
    OWN.get().filter(|_| n == PLAYER).and_then(|o| o.1.as_ref()).unwrap_or_else(|| font_value(n))
}
/// Font `n` (1 to 8, or the player's), read at first use.
pub fn font_value(n: usize) -> &'static fontdue::Font {
    if let Some(o) = OWN.get().filter(|_| n == PLAYER) { return &o.0; }
    let n = n.min(FILES.len());
    READ_BACK[n - 1].get_or_init(|| fontdue::Font::from_bytes(FILES[n - 1], Default::default()).expect("embedded font"))
}


/// Letters of the Latin font (128x216, 18 per row), in the order of the game's encoding from 0x30. Space: drawing kept.
const LATIN: &str = "0123456789 !\"#$%&'()*+,-./:;<=>?ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\] _ abcdefghijklmnopqrstuvwxyz{|} ·  ♪♥ “”— ¡↑↓←→ «° »¿ÀÁÂÄÇÈÉÊËÌÍÎÏÑÒÓÔÖÙÚÛÜßàáâäçèéêëìíîïñòóôöùúûü‚ƒ„…‘’•– ™ ›§©ª®±²³¼½¾×÷‹…";

/// Group of cells of the same size: origin, cell, cells per row (two letters each), letters.
struct Block { y: usize, l: usize, h: usize, rank: usize, letters: String }

fn blocks(source: Source) -> Vec<Block> {
    let ascii = || (0x20u8..0x7f).map(|c| if c == b'\\' || c == b'~' { ' ' } else { c as char }).collect::<String>();
    match source {
        Source::FontValue(4) => vec![Block { y: 0, l: 14, h: 18, rank: 9, letters: LATIN.into() }],
        // Digits, then three ASCII alphabets (`menus_texte::FONTS_SYMBOLS`).
        Source::Symbols => vec![Block { y: 0, l: 10, h: 12, rank: 12, letters: "0123456789".into() }, Block { y: 0x90, l: 10, h: 12, rank: 12, letters: ascii() },
            Block { y: 0xc0, l: 8, h: 10, rank: 16, letters: ascii() }, Block { y: 0xf0, l: 8, h: 8, rank: 16, letters: ascii() }],
        _ => Vec::new(),
    }
}

/// One sheet per half palette: coverage 0..=255 of the redrawn letters, `None` for the original texels.
struct Sheet { done_value: Vec<bool>, coverage: Vec<u8> }

/// Box (x0, y0, x1, y1) of the lit texels of a cell.
fn ink(pixels: &[u8], l: usize, corner: [usize; 2], cell_value: [usize; 2], half: usize) -> Option<[usize; 4]> {
    let mut b = [usize::MAX, usize::MAX, 0, 0];
    for y in 0..cell_value[1] {
        for x in 0..cell_value[0] {
            let n = (corner[1] + y) * l + corner[0] + x;
            let v = pixels.get(n / 2).copied().unwrap_or(0) >> (4 * (n & 1)) >> (2 * half) & 3;
            if v >= 2 { b = [b[0].min(x), b[1].min(y), b[2].max(x + 1), b[3].max(y + 1)]; }
        }
    }
    (b[2] > 0).then_some(b)
}

fn sheet(font_value: &fontdue::Font, source: Source, pixels: &[u8], l: usize, h: usize, half: usize) -> Sheet {
    let (lf, hf) = (l * SMOOTHNESS, h * SMOOTHNESS);
    let mut p = Sheet { done_value: vec![false; lf * hf], coverage: vec![0; lf * hf] };
    let capital = font_value.metrics('H', 1000.0).height as f32 / 1000.0;
    for b in blocks(source) {
        let place = |n: usize| [n % (2 * b.rank) / 2 * b.l, b.y + n / (2 * b.rank) * b.h];
        // Height and baseline: those of the game's H (from a digit by default).
        let frame_of_reference = b.letters.chars().position(|c| c == 'H').or(Some(0));
        let Some(r) = frame_of_reference.and_then(|n| ink(pixels, l, place(n), [b.l, b.h], n & 1)) else { continue };
        let (base, body_value) = (r[3] as f32, (r[3] - r[1]) as f32 / capital);
        let (end_value, k) = (body_value * (3 * SMOOTHNESS) as f32, 3.0 * SMOOTHNESS as f32);
        // A single width for the whole font (the one suiting half of the letters): the strokes stay regular.
        let mut reports: Vec<f32> = b.letters.chars().enumerate().filter(|(_, c)| c.is_ascii_alphanumeric() && !"iIlj1".contains(*c))
            .filter_map(|(n, c)| Some((ink(pixels, l, place(n), [b.l, b.h], n & 1)?, font_value.metrics(c, end_value).width as f32 / k)))
            .map(|(e, wide_value)| (e[2] - e[0]) as f32 / wide_value).collect();
        reports.sort_by(f32::total_cmp);
        let common_data = reports.get(reports.len() / 2).copied().unwrap_or(1.0).min(1.3);
        // Game stroke: about two texels; a thin stroke is thickened by one texel of the sheet on each side.
        let (mh, th) = font_value.rasterize('H', end_value);
        let leg = th[mh.height / 4 * mh.width..].iter().take_while(|&&v| v > 127).count() as f32 / k * common_data;
        let boldness = (leg < 1.45) as usize;
        for (n, c) in b.letters.chars().enumerate().filter(|&(n, c)| n & 1 == half && c != ' ' && font_value.lookup_glyph_index(c) != 0) {
            let corner = place(n);
            if corner[1] + b.h > h { continue; }
            let Some(e) = ink(pixels, l, corner, [b.l, b.h], half) else { continue };
            // Drawing three times finer than the sheet, then averaged: width and height are adjusted separately.
            let (m, trait_) = font_value.rasterize(c, end_value);
            if m.width == 0 { continue; }
            let (wide_value, top_value) = (m.width as f32 / k, m.height as f32 / k);
            // Never wider than the original ink; centred.
            let wanted = (e[2] - e[0]) as f32;
            let sx = ((wanted - 2.0 * boldness as f32 / SMOOTHNESS as f32).max(0.5) / wide_value).min(common_data);
            let x0 = e[0] as f32 + (wanted - wide_value * sx) / 2.0;
            // Height: game baseline; an overly high accented capital is reduced, an overly long stem too.
            let (over, under) = (top_value + m.ymin as f32 / k, -m.ymin as f32 / k);
            let sy = ((base - 0.25) / over.max(0.01)).min(1.0);
            // Stem shortened by the game: the whole letter fits within the original height. Rounds overshoot a little.
            let (sy, y0) = if under > (e[3] as f32 - base).max(0.0) + 0.6 { ((e[3] - e[1]) as f32 / top_value, e[1] as f32) } else { (sy, base - over * sy) };
            for y in 0..b.h * SMOOTHNESS {
                for x in 0..b.l * SMOOTHNESS {
                    let o = (corner[1] * SMOOTHNESS + y) * lf + corner[0] * SMOOTHNESS + x;
                    p.done_value[o] = true;
                    // Area of the texel in the original drawing.
                    let edges = |v: usize, start_data: f32, s: f32, size_value: usize| {
                        let f = |v: usize| ((v as f32 / SMOOTHNESS as f32 - start_data) / s * k).clamp(0.0, size_value as f32);
                        (f(v), f(v + 1))
                    };
                    let ((u0, u1), (v0, v1)) = (edges(x, x0, sx, m.width), edges(y, y0, sy, m.height));
                    if u1 <= u0 || v1 <= v0 { continue; }
                    let mut sum_value = 0.0;
                    for v in v0 as usize..(v1.ceil() as usize).min(m.height) {
                        let py = v1.min(v as f32 + 1.0) - v0.max(v as f32);
                        for u in u0 as usize..(u1.ceil() as usize).min(m.width) {
                            sum_value += py * (u1.min(u as f32 + 1.0) - u0.max(u as f32)) * trait_[v * m.width + u] as f32;
                        }
                    }
                    p.coverage[o] = (sum_value * sx * sy / (3.0 * 3.0)).min(255.0) as u8;
                }
            }
            if boldness > 0 {
                for y in 0..b.h * SMOOTHNESS {
                    let start_data = (corner[1] * SMOOTHNESS + y) * lf + corner[0] * SMOOTHNESS;
                    let line_value = p.coverage[start_data..start_data + b.l * SMOOTHNESS].to_vec();
                    for x in 0..line_value.len() { p.coverage[start_data + x] = line_value[x.saturating_sub(boldness)..(x + boldness + 1).min(line_value.len())].iter().copied().max().unwrap_or(0); }
                }
            }
        }
    }
    p
}

type Key = (usize, Source, usize, u64);
static SHEETS: Mutex<Vec<(Key, Arc<Sheet>)>> = Mutex::new(Vec::new());

/// Example in a menu: writes `text_value` with font `n`, baseline at `y`. Returns the width; `draw_value` receives x, y, coverage.
pub fn example(n: usize, text_value: &str, pixels: f32, [x, y]: [f32; 2], mut draw_value: impl FnMut(usize, usize, u8)) -> f32 {
    let (f, mut feather) = (font_value(n), 0.0);
    for c in text_value.chars() {
        let (m, t) = f.rasterize(c, pixels);
        let (left_value, top_value) = ((x + feather + m.xmin as f32) as usize, (y - m.ymin as f32 - m.height as f32) as usize);
        for (i, &v) in t.iter().enumerate().filter(|(_, v)| **v > 0) { draw_value(left_value + i % m.width, top_value + i / m.width, v); }
        feather += m.advance_width;
    }
    feather
}

/// True for the font of the texts.
pub fn latin(source: Source) -> bool { source == Source::FontValue(4) }

/// Offsets of the copies that make an outline of `radius_value` game pixels: a circle, and a smaller one to fill it.
pub fn outline_value(radius_value: f32) -> Vec<(f32, f32)> {
    let circle = |n: usize, r: f32| (0..n).map(move |i| { let (s, c) = (i as f32 * std::f32::consts::TAU / n as f32).sin_cos(); (r * c, r * s) });
    circle(16, radius_value).chain(circle(6, radius_value / 2.0)).collect()
}

/// True if the letters of this source are redrawn.
pub fn known_value(source: Source, l: usize, h: usize) -> bool { matches!((source, l, h), (Source::FontValue(4), 128, 216) | (Source::Symbols, 128, 256)) }

/// Fine sheet coloured by the palette `colors` (16 entries); `csa` odd: second letter of the cells. `fingerprint`: of the pixels.
pub fn image(source: Source, pixels: &[u8], fingerprint: u64, l: usize, h: usize, colors: &[[u8; 4]], csa: u8) -> Image {
    let half = (csa & 1) as usize;
    let number_value = choice().max(1);
    let key_value = (number_value, source, half, fingerprint);
    let p = {
        let mut g = SHEETS.lock().unwrap();
        match g.iter().find(|p| p.0 == key_value) {
            Some(p) => p.1.clone(),
            None => {
                g.retain(|p| p.0 .0 == number_value && (p.0 .1 != source || p.0 .3 == fingerprint));
                g.push((key_value, Arc::new(sheet(font_value(number_value), source, pixels, l, h, half))));
                g.last().unwrap().1.clone()
            }
        }
    };
    let (lf, hf) = (l * SMOOTHNESS, h * SMOOTHNESS);
    let [r, v, b, a] = colors[3 << (2 * half)];
    let mut rgba = Vec::with_capacity(lf * hf * 4);
    for o in 0..lf * hf {
        if p.done_value[o] {
            rgba.extend_from_slice(&[r, v, b, (a as u32 * p.coverage[o] as u32 / 255) as u8]);
        } else {
            let n = o / lf / SMOOTHNESS * l + o % lf / SMOOTHNESS;
            rgba.extend_from_slice(&colors[(pixels[n / 2] >> (4 * (n & 1)) & 15) as usize]);
        }
    }
    Image { width_value: lf as u32, height_value: hf as u32, rgba, key_value: Default::default(), name_value: None }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn own_font_checked() {
        assert!(own_font(FILES[0]).is_ok());
        assert!(own_font(b"not a font").is_err() && own_font(&[]).is_err());
    }

    #[test]
    fn scopes() {
        // With the original font every scope is off, whatever the switches.
        rule(0);
        scope(true, true, true);
        assert!(!subtitles() && !menus() && !icons());
    }

    #[test]
    fn table_latin() {
        // Landmarks of the game's encoding: 0x50 = A, 0x70 = a.
        let c: Vec<char> = LATIN.chars().collect();
        for (code, letter) in [(0x30, '0'), (0x3b, '!'), (0x50, 'A'), (0x69, 'Z'), (0x70, 'a'), (0x89, 'z'), (0x30 + 108, '→'), (0x30 + 121, 'É'), (0x30 + 126, 'Î'), (0x30 + 144, 'é'), (0x30 + 162, '„'), (0x30 + 179, '¼'), (0x30 + 185, '…')] { assert_eq!(c[code - 0x30], letter); }
        assert!(c.len() <= 216, "{}", c.len());
        // All the accented letters of French exist in each font.
        for n in 1..NAMES.len() { for c in "0123456789AZazÀÇÈÉÊÎÔÙàâçèéêëîïôùûü!?'.,:".chars() { assert!(font_value(n).lookup_glyph_index(c) != 0, "{} {c}", NAMES[n]); } }
    }
}
