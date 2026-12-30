//! Page "Captured monsters" of the menu: what the Monster Arena of the Calm Lands has received, place by place. Read only:
//! the numbers come from the game's memory, the names from the disc.
use crate::{settings::Choice, ui_text::pick};
use ffx_rewritten::mods::{CAPTURES, ZONE};
use ps2_rt::frontend::{BTN_BOTTOM, BTN_CROSS, BTN_L1, BTN_LEFT, BTN_R1, BTN_RIGHT, BTN_ROUND, BTN_TOP};
use std::sync::{atomic::Ordering::Relaxed, Mutex};

/// Monsters that can be captured, in the order of the game's list: number, place (index in `places`), species (index in
/// `SPECIES`, or `NONE`).
const NONE: u8 = 255;
const MONSTERS: [(u16, u8, u8); 104] = [
    (1, 2, 0), (2, 4, 0), (3, 6, 0), (4, 6, 0), (5, 8, 0), (6, 3, 1), (7, 5, 1), (8, 9, 1), (9, 0, 2), (10, 2, 2), (11, 4, 2), (12, 6, 2), (13, 7, 2),
    (14, 8, 2), (15, 10, 2), (16, 0, 3), (17, 3, 3), (18, 4, 3), (19, 6, 3), (20, 8, 3), (21, 10, 3), (22, 1, 4), (23, 2, 4), (24, 3, 4), (25, 5, 4), (26,
    6, 4), (27, 9, 4), (28, 0, 5), (29, 4, 5), (30, 7, 5), (31, 1, 6), (32, 4, 6), (33, 6, 6), (34, 8, 6), (35, 2, 7), (36, 5, 7), (37, 6, 7), (38, 10,
    7), (39, 1, NONE), (40, 10, NONE), (44, 3, NONE), (45, 7, NONE), (46, 7, NONE), (47, 11, NONE), (50, 9, NONE), (52, 10, NONE), (54, 10, NONE), (55, 2,
    8), (56, 9, 8), (57, 10, 8), (59, 2, 9), (60, 3, 9), (61, 5, 9), (62, 7, 9), (63, 9, 9), (64, 8, NONE), (65, 11, NONE), (66, 8, NONE), (67, 10, NONE),
    (70, 0, NONE), (73, 10, NONE), (77, 1, 10), (78, 2, 10), (79, 3, 10), (80, 5, 10), (81, 6, 10), (82, 9, 10), (83, 12, 10), (84, 9, NONE), (85, 10,
    NONE), (86, 11, NONE), (87, 6, NONE), (88, 8, NONE), (89, 8, NONE), (90, 12, NONE), (95, 11, NONE), (181, 5, 11), (182, 11, 11), (184, 11, 11), (185,
    4, NONE), (186, 8, NONE), (187, 11, NONE), (188, 12, NONE), (189, 4, NONE), (190, 10, NONE), (193, 2, 12), (194, 10, 12), (207, 5, NONE), (208, 7,
    NONE), (209, 5, NONE), (210, 11, NONE), (214, 3, 13), (215, 9, 13), (216, 11, 13), (217, 6, NONE), (218, 12, 12), (219, 12, NONE), (220, 11, NONE),
    (223, 9, NONE), (224, 12, NONE), (239, 12, 4), (240, 12, 0), (242, 12, 7), (244, 12, NONE)];
/// Creations of the arena, in the order of the game's list, after the monsters: number of the monster.
const CREATIONS: [u16; 35] = [276, 277, 105, 279, 280, 281, 282, 283, 292, 293, 294, 295, 296, 297, 298, 299, 300, 301, 302, 303, 304, 305, 306, 307, 308, 309, 310, 311, 312, 313, 314, 315, 316, 317, 318];
/// One of each monster of the place: rank of the creation, in the order of `places`.
const OF_PLACE: [u8; PLACES] = [16, 20, 21, 25, 27, 30, 34, 17, 24, 33, 23, 28, 31];
/// So many of each monster of the species: rank of the creation, number.
const SPECIES: [(u8, u8); 14] = [(8, 3), (9, 4), (10, 3), (11, 3), (12, 3), (13, 4), (14, 4), (15, 4), (18, 5), (19, 4), (22, 3), (26, 10), (29, 5), (32, 3)];
/// The most of one monster that the arena takes.
const MOST: u8 = 10;
pub const PLACES: usize = 13;
/// First monster file of the disc.
const FILES: u32 = 8711;

/// In the order of the journey.
fn places() -> [&'static str; PLACES] {
    ["Besaid", "Kilika", pick(["Route de Mi'ihen", "Mi'ihen Highroad", "Mi'ihen-Straße", "Via Mi'ihen", "Calzada de Miihen"]),
        pick(["Route des Mycorocs", "Mushroom Rock Road", "Pilzfelsen-Straße", "Via Micorocciosa", "Senda de las Rocas Hongo"]),
        pick(["Route de Djose", "Djose Highroad", "Djose-Straße", "Via Djose", "Calzada de Djose"]),
        pick(["Plaine foudroyée", "Thunder Plains", "Donnersteppe", "Piana dei Lampi", "Llanura de los Rayos"]), "Macalania", "Bikanel",
        pick(["Plaine Félicité", "Calm Lands", "Stille Ebene", "Piana della Bonaccia", "Llanura de la Calma"]),
        pick(["Grotte du Priant volé", "Stolen Fayth Cavern", "Höhle des geraubten Asthra", "Grotta dell'Intercessore", "Gruta del orador robado"]),
        pick(["Mont Gagazet", "Mt. Gagazet", "Berg Gagazet", "Monte Gagazet", "Monte Gagazet"]), pick(["Sin", "Sin", "Sin", "Sin", "Sinh"]),
        pick(["Ruines d'Omega", "Omega Ruins", "Omega-Ruinen", "Rovine di Omega", "Ruinas de Omega"])]
}

fn creations() -> &'static str { pick(["Créations de l'arène", "Arena creations", "Züchtungen der Arena", "Creazioni dell'arena", "Creaciones de la arena"]) }

/// Place of the names that the game gives to its maps ("nagi0000").
fn place_of(zone: [u8; 4]) -> Option<usize> {
    Some(match &zone {
        b"bsil" => 0, b"klyt" => 1, b"mihn" => 2, b"kino" => 3, b"djyt" => 4, b"kami" => 5, b"mcfr" | b"maca" | b"mcyt" => 6, b"bika" => 7, b"nagi" => 8, b"mtgz" => 10,
        b"sins" => 11, b"omeg" => 12, _ => return None,
    })
}

/// Letters of the game from 0x30.
const LETTERS: &str = "0123456789 !\"#$%&'()*+,-./:;<=>?ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\] _ abcdefghijklmnopqrstuvwxyz{|} ·  ♪♥ “”— ¡↑↓←→ «° »¿ÀÁÂÄÇÈÉÊËÌÍÎÏÑÒÓÔÖÙÚÛÜßàáâäçèéêëìíîïñòóôöùúûü‚ƒ„…‘’•–";

/// Name in a monster file: the fourth word gives the place of its texts, which open with a header of 0x80 bytes.
fn name_in(file: &[u8]) -> Option<String> {
    let at = u32::from_le_bytes(file.get(12..16)?.try_into().ok()?) as usize + 0x80;
    let text = file.get(at..)?.iter().take(40).take_while(|&&b| b != 0);
    Some(text.filter_map(|&b| LETTERS.chars().nth((b as usize).checked_sub(0x30)?)).collect()).filter(|n: &String| !n.trim().is_empty())
}

/// Names of the monsters then of the creations, in the language of the texts; read once per language.
fn names(language: u8) -> Vec<String> {
    static KNOWN: Mutex<Option<(u8, Vec<String>)>> = Mutex::new(None);
    let mut known = KNOWN.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((l, names)) = &*known { if *l == language { return names.clone(); } }
    let mut disc = std::env::var_os("FFX_ISO").and_then(|p| ffx_assets::iso::Iso::open_data(p.as_ref()).ok());
    let names: Vec<String> = MONSTERS.iter().map(|m| m.0).chain(CREATIONS)
        .map(|n| disc.as_mut().filter(|d| d.inputs.len() > (FILES + n as u32) as usize).and_then(|d| name_in(&d.read_data(FILES + n as u32).ok()?)).unwrap_or_else(|| "?".into())).collect();
    *known = Some((language, names.clone()));
    names
}

fn count(k: usize) -> u8 { CAPTURES[k].load(Relaxed).min(MOST) }

/// "37 / 104": monsters captured at least once.
pub fn summary() -> String { format!("{} / {}", (0..MONSTERS.len()).filter(|&k| count(k) > 0).count(), MONSTERS.len()) }

/// What a creation needs: monsters, and how many of each.
fn needs(creation: usize) -> (Vec<usize>, u8) {
    let of = |keep: &dyn Fn(&(u16, u8, u8)) -> bool| MONSTERS.iter().enumerate().filter(|(_, m)| keep(m)).map(|(k, _)| k).collect();
    if let Some(p) = OF_PLACE.iter().position(|&c| c as usize == creation) { return (of(&|m| m.1 as usize == p), 1); }
    if let Some(s) = SPECIES.iter().position(|&(c, _)| c as usize == creation) { return (of(&|m| m.2 as usize == s), SPECIES[s].1); }
    match creation {
        0 => (of(&|_| true), MOST),
        4 => (of(&|_| true), 5),
        // The three fish of the caves of Gagazet.
        7 => (vec![45, 46, 60], 2),
        _ => (Vec::new(), 0),
    }
}

/// Part done of a creation: (done, needed).
fn progress(creation: usize) -> (usize, usize) {
    let complete = |list: &mut dyn Iterator<Item = usize>| list.filter(|&c| { let (d, n) = progress(c); d >= n }).count();
    let mut by_place = OF_PLACE.iter().map(|&c| c as usize);
    let mut by_species = SPECIES.iter().map(|&(c, _)| c as usize);
    match creation {
        1 => (complete(&mut by_place).min(6), 6),
        2 => (complete(&mut by_place), PLACES),
        3 => (complete(&mut by_place).min(2), 2),
        5 => (complete(&mut by_species).min(2), 2),
        6 => (complete(&mut by_species).min(6), 6),
        _ => { let (monsters, n) = needs(creation); (monsters.iter().filter(|&&k| count(k) >= n).count(), monsters.len()) }
    }
}

/// A line of the page.
pub struct Row { pub name: String, pub value: String, /** Everything is there. */ pub done: bool, /** The player is in this place. */ pub here: bool }

pub enum Next { Nothing, Redraw, Close }

pub struct View { names: Vec<String>, /** Place shown, `PLACES` for the creations; `None`: the list. */ open: Option<usize>, pub line: usize, pub first: usize, place: Option<usize>, visible: usize }

impl View {
    /// Opens on the list, at the place where the player is. `visible`: lines on screen.
    pub fn new(c: &Choice, visible: usize) -> View {
        let place = place_of(ZONE.load(Relaxed).to_le_bytes());
        let mut v = View { names: names(c.language), open: None, line: 0, first: 0, place, visible };
        v.go(place.unwrap_or(0));
        v
    }

    fn of_place(&self, p: usize) -> Vec<usize> { (0..MONSTERS.len()).filter(|&k| MONSTERS[k].1 as usize == p).collect() }

    fn length(&self) -> usize { match self.open { None => PLACES + 1, Some(PLACES) => CREATIONS.len(), Some(p) => self.of_place(p).len() } }

    fn go(&mut self, line: usize) {
        self.line = line;
        self.first = self.first.clamp((line + 1).saturating_sub(self.visible), line);
    }

    fn show(&mut self, open: Option<usize>, line: usize) { (self.open, self.first) = (open, 0); self.go(line); }

    pub fn press(&mut self, new: u16) -> Next {
        let press = |b: u16| new & b != 0;
        let n = self.length();
        let turn = |p: usize, back: bool| (p + if back { PLACES } else { 1 }) % (PLACES + 1);
        match self.open {
            _ if press(BTN_TOP) => self.go((self.line + n - 1) % n),
            _ if press(BTN_BOTTOM) => self.go((self.line + 1) % n),
            None if press(BTN_ROUND | BTN_LEFT) => return Next::Close,
            None if press(BTN_CROSS | BTN_RIGHT) => self.show(Some(self.line), 0),
            Some(p) if press(BTN_ROUND | BTN_CROSS) => self.show(None, p),
            Some(p) if press(BTN_L1 | BTN_LEFT) => self.show(Some(turn(p, true)), 0),
            Some(p) if press(BTN_R1 | BTN_RIGHT) => self.show(Some(turn(p, false)), 0),
            _ => return Next::Nothing,
        }
        Next::Redraw
    }

    pub fn in_place(&self) -> bool { self.open.is_some() }

    pub fn title(&self) -> &'static str {
        match self.open { None => title(), Some(PLACES) => creations(), Some(p) => places()[p] }
    }

    pub fn rows(&self) -> Vec<Row> {
        let ratio = |name: String, (done, all): (usize, usize), here: bool| Row { name, value: format!("{done} / {all}"), done: done >= all, here };
        match self.open {
            None => places().iter().enumerate().map(|(p, name)| {
                let monsters = self.of_place(p);
                ratio(name.to_string(), (monsters.iter().filter(|&&k| count(k) > 0).count(), monsters.len()), self.place == Some(p))
            }).chain([ratio(creations().into(), ((0..CREATIONS.len()).filter(|&c| { let (d, n) = progress(c); d >= n }).count(), CREATIONS.len()), false)]).collect(),
            Some(PLACES) => (0..CREATIONS.len()).map(|c| ratio(self.creation(c), progress(c), false)).collect(),
            Some(p) => self.of_place(p).into_iter().map(|k| ratio(self.names[k].clone(), (count(k) as usize, MOST as usize), false)).collect(),
        }
    }

    fn creation(&self, c: usize) -> String { self.names[MONSTERS.len() + c].clone() }

    /// Sentence about the chosen line.
    pub fn help(&self) -> String {
        let one_of_each = pick(["Un de chaque débloque {c}.", "One of each unlocks {c}.", "Je eins davon ergibt {c}.", "Uno di ognuno sblocca {c}.", "Uno de cada desbloquea {c}."]);
        match self.open {
            None if self.line == PLACES => pick(["Ce qu'il manque pour chaque monstre créé par l'arène.", "What is missing for each monster made by the arena.", "Was für jedes Monster der Arena noch fehlt.", "Ciò che manca per ogni mostro creato dall'arena.", "Lo que falta para cada monstruo creado por la arena."]).into(),
            None => one_of_each.replace("{c}", &self.creation(OF_PLACE[self.line] as usize)),
            Some(PLACES) => self.condition(self.line),
            Some(p) => {
                let species = MONSTERS[self.of_place(p)[self.line]].2;
                let Some(&(c, n)) = SPECIES.get(species as usize) else { return one_of_each.replace("{c}", &self.creation(OF_PLACE[p] as usize)) };
                pick(["Son espèce : {n} de chaque débloquent {c}.", "Its species: {n} of each unlock {c}.", "Seine Art: je {n} davon ergeben {c}.", "La sua specie: {n} di ognuno sbloccano {c}.", "Su especie: {n} de cada desbloquean {c}."]).replace("{n}", &n.to_string()).replace("{c}", &self.creation(c as usize))
            }
        }
    }

    fn condition(&self, creation: usize) -> String {
        let of_places = pick(["{n} lieux complets, avec au moins un de chaque monstre.", "{n} complete places, with at least one of each monster.", "{n} vollständige Orte, mit mindestens einem jeder Art.", "{n} luoghi completi, con almeno uno di ogni mostro.", "{n} lugares completos, con al menos uno de cada monstruo."]);
        let of_species = pick(["{n} espèces complètes.", "{n} complete species.", "{n} vollständige Arten.", "{n} specie complete.", "{n} especies completas."]);
        let everywhere = pick(["{n} de chaque monstre, partout.", "{n} of every monster, everywhere.", "Je {n} von allen Monstern.", "{n} di ogni mostro, ovunque.", "{n} de cada monstruo, en todas partes."]);
        let (text, n) = match creation { 0 => (everywhere, 10), 4 => (everywhere, 5), 1 => (of_places, 6), 2 => (of_places, PLACES), 3 => (of_places, 2), 5 => (of_species, 2), 6 => (of_species, 6), _ => ("", 0) };
        if n > 0 { return text.replace("{n}", &n.to_string()); }
        if let Some(p) = OF_PLACE.iter().position(|&c| c as usize == creation) { return format!("{} : {}", places()[p], pick(["un de chaque monstre.", "one of each monster.", "je eins jeder Art.", "uno di ogni mostro.", "uno de cada monstruo."])); }
        // First what is missing.
        let (mut monsters, n) = needs(creation);
        if monsters.iter().any(|&k| count(k) < n) { monsters.retain(|&k| count(k) < n); }
        let list = monsters.iter().map(|&k| self.names[k].as_str()).collect::<Vec<_>>().join(", ");
        format!("{} {list}", pick(["{n} de chaque :", "{n} of each:", "Je {n}:", "{n} di ognuno:", "{n} de cada:"]).replace("{n}", &n.to_string()))
    }
}

pub fn title() -> &'static str { pick(["Monstres capturés", "Captured monsters", "Gefangene Monster", "Mostri catturati", "Monstruos capturados"]) }

/// Under the line of the menu.
pub fn about() -> &'static str { pick(["Où, combien, et ce qui manque pour l'arène de la Plaine Félicité.", "Where, how many, and what the Calm Lands arena still needs.", "Wo, wie viele, und was der Arena der Stillen Ebene fehlt.", "Dove, quanti e cosa manca all'arena della Piana della Bonaccia.", "Dónde, cuántos y qué le falta a la arena de la Calma."]) }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_creation_can_be_reached() {
        for c in &CAPTURES { c.store(0, Relaxed); }
        assert!((0..35).all(|c| progress(c).0 == 0 && progress(c).1 > 0));
        // Besaid: one of each of its four monsters.
        for k in [8, 15, 27, 59] { CAPTURES[k].store(1, Relaxed); }
        assert_eq!((progress(16), progress(3), summary().as_str()), ((4, 4), (1, 2), "4 / 104"));
        for c in &CAPTURES { c.store(10, Relaxed); }
        assert!((0..35).all(|c| { let (d, n) = progress(c); d == n }));
        for c in &CAPTURES { c.store(0, Relaxed); }
        // Each creation has one condition.
        let mut ranks: Vec<u8> = OF_PLACE.iter().copied().chain(SPECIES.map(|s| s.0)).chain(0..8).collect();
        ranks.sort_unstable();
        assert_eq!(ranks, (0..35).collect::<Vec<u8>>());
    }

    #[test]
    fn names_of_the_disc() {
        let mut file = vec![0u8; 0x100];
        file[12] = 0x20;
        file[0xa0..0xa7].copy_from_slice(&[0x54, 0x83, 0x81, 0x74, 0x3a, 0xc1, 0x7c]);
        assert_eq!(name_in(&file).as_deref(), Some("Etre êm"));
        assert_eq!(name_in(&[0; 20]), None);
    }
}
