//! Texts of the game window in the five languages of the game. Each text is written where it is used, as
//! `pick([French, English, German, Italian, Spanish])`, and chosen when it is drawn.
use ffx_assets::language_pack::Language;

/// Language of the window: the one chosen in the menu, even while the game is stopped.
pub fn language() -> Language {
    #[cfg(test)]
    if let Some(l) = FORCED.get() { return l; }
    crate::live_language::shown()
}

#[cfg(test)]
thread_local!(pub static FORCED: std::cell::Cell<Option<Language>> = const { std::cell::Cell::new(None) });

pub fn pick<'a>(texts: [&'a str; 5]) -> &'a str {
    texts[match language() { Language::French => 0, Language::English => 1, Language::German => 2, Language::Italian => 3, Language::Spanish => 4 }]
}

/// Each language in its own words, in the order of `Language::ALL`.
pub const LANGUAGE_NAMES: [&str; 5] = ["Français", "English", "Deutsch", "Italiano", "Español"];

/// Face buttons, with the names of the PlayStation versions.
// Controller buttons: characters that the menu font draws as pictures (`font_value::BUTTONS`).
pub const CROSS: &str = "\u{e001}";
pub const CIRCLE: &str = "\u{e002}";
pub const SQUARE: &str = "\u{e003}";
pub const TRIANGLE: &str = "\u{e004}";
pub const L1: &str = "\u{e005}";
pub const R1: &str = "\u{e006}";
pub const L2: &str = "\u{e007}";
pub const R2: &str = "\u{e008}";
pub const L3: &str = "\u{e009}";
pub const R3: &str = "\u{e00a}";
pub const START: &str = "\u{e00b}";
pub const SELECT: &str = "\u{e00c}";
pub const UP_DOWN: &str = "\u{e00d}";
/// Keyboard key that opens the menu.
pub const F2: &str = "\u{e00e}";

/// Unit of memory and file sizes.
pub fn megabytes() -> &'static str { pick(["Mo", "MB", "MB", "MB", "MB"]) }

/// The disc image stops before the end of the disc: sizes in bytes.
pub fn disc_cut_short(have: u64, need: u64) -> String {
    let gb = |b: u64| format!("{:.2}", b as f64 / 1e9);
    let (have, need) = (gb(have), gb(need));
    match language() {
        Language::French => format!("Votre image disque est incomplète : {have} Go au lieu de {need} Go. Le jeu se figerait en route. Copiez de nouveau votre disque."),
        Language::English => format!("Your disc image is incomplete: {have} GB instead of {need} GB. The game would freeze along the way. Please copy your disc again."),
        Language::German => format!("Ihr Disc-Image ist unvollständig: {have} GB statt {need} GB. Das Spiel würde unterwegs hängen bleiben. Bitte kopieren Sie Ihre Disc erneut."),
        Language::Italian => format!("La tua immagine del disco è incompleta: {have} GB invece di {need} GB. Il gioco si bloccherebbe. Copia di nuovo il tuo disco."),
        Language::Spanish => format!("Tu imagen de disco está incompleta: {have} GB en lugar de {need} GB. El juego se bloquearía. Vuelve a copiar tu disco."),
    }
}
