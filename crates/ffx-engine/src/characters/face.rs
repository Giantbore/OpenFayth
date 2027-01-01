//! Expressions of the detailed models.
//!
//! The simple models have a painted face: the game lays small pictures on it (`g_TexAnimSlots`) for the eyes that blink and
//! for each expression, and only the jaw is a bone. The detailed models have no such pictures but a face made of bones.
//! Here each picture shown on the simple face becomes a pose of those bones, reached little by little.

use super::*;
use std::sync::Mutex;

/// How much of each expression a face shows, 0 to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Expression { /** Eyes closed. */ pub shut: f32, pub frown: f32, /** Surprise: brows up. */ pub raised: f32, pub sorrow: f32, pub smile: f32 }

const OPEN: Expression = Expression { shut: 0.0, frown: 0.0, raised: 0.0, sorrow: 0.0, smile: 0.0 };
const fn shut(shut: f32) -> Expression { Expression { shut, ..OPEN } }
const fn frown(frown: f32, shut: f32) -> Expression { Expression { frown, shut, ..OPEN } }
const fn raised(raised: f32) -> Expression { Expression { raised, ..OPEN } }
const fn smile(smile: f32, shut: f32) -> Expression { Expression { smile, shut, ..OPEN } }
/// Eyes closed by the laugh, brows up.
const LAUGH: Expression = Expression { shut: 1.0, smile: 1.0, raised: 0.7, ..OPEN };
const SAD: Expression = Expression { sorrow: 1.0, ..OPEN };
/// Share of a closed eye that a sad face lets down, as on the painted pictures.
const SAD_LID: f32 = 0.3;

/// What each picture of the simple faces shows, in the order of their file, for characters 1 to 8.
const PICTURES: [&[Expression]; 8] = [
    &[OPEN, shut(1.0), OPEN, shut(0.45), shut(1.0), frown(1.0, 1.0), OPEN, raised(0.25), raised(0.5), frown(0.2, 0.0), frown(0.45, 0.0), frown(0.7, 0.0),
        frown(1.0, 0.0), OPEN, smile(0.4, 0.4), smile(0.8, 0.8), smile(1.0, 1.0), raised(0.3), raised(0.65), raised(1.0), frown(0.3, 0.0), frown(0.65, 0.0), frown(1.0, 0.0)],
    &[OPEN, shut(1.0), frown(1.0, 0.0), frown(1.0, 0.0), smile(0.5, 0.0), smile(0.5, 0.0), smile(1.0, 1.0), smile(1.0, 1.0), SAD, SAD, raised(1.0), raised(1.0)],
    &[OPEN, shut(1.0)],
    &[OPEN, shut(1.0)],
    &[OPEN, shut(1.0), frown(0.55, 0.0), smile(0.7, 0.0), LAUGH, LAUGH],
    &[OPEN, shut(1.0), frown(1.0, 0.0), smile(0.6, 0.0)],
    &[OPEN, shut(1.0), frown(1.0, 0.0), smile(0.5, 0.0), smile(1.0, 1.0), SAD],
    &[OPEN, shut(1.0), frown(1.0, 0.0), smile(0.6, 0.0)],
];
/// Turn of the upper eyelid that closes the eye, in degrees: where it meets the lower one. Further, it would sink under the
/// cheek and leave its lashes alone in front.
const SHUT_LID: [f32; 8] = [34.0, 38.0, 22.0, 36.0, 20.0, 33.0, 29.0, 24.0];
/// A smile or a frown raises the lower eyelid: they meet higher, by this many degrees.
const MEET_SMILE: f32 = 4.0;
const MEET_FROWN: f32 = 2.0;

const HEADER_PICTURES: u32 = 4; // TexAnimHeader.texturesOffset
const PICTURE_SIZE: u32 = 12;
const PICTURE_TEXELS: u32 = 8;
const CHANNEL_TEXTURE: u32 = 0x20; // texture that the picture is laid on; its place and size are at 8
const PICTURES_MAX: u32 = 32;

/// Progress of the eyelids per picture of the game: a blink lasts two of them.
const STEP_SHUT: f32 = 0.5;
/// Stiffness of the other features, per picture of the game. They move like a damped spring: they start and stop gently, and
/// the steps of the painted pictures (a frown has four) melt into one movement instead of a stop at each of them.
const SPRING: f32 = 0.36;

impl Expression {
    fn values(&self) -> [f32; 5] { [self.shut, self.frown, self.raised, self.sorrow, self.smile] }
    fn from(v: [f32; 5]) -> Self { Expression { shut: v[0], frown: v[1], raised: v[2], sorrow: v[3], smile: v[4] } }

    /// Expression painted on the simple face of character `id` (1 to 8).
    pub fn painted(ram: &[u8], actor: u32, id: u16) -> Expression {
        let Some(known) = PICTURES.get((id as usize).wrapping_sub(1)) else { return OPEN };
        // A picture laid later hides those it covers: only what the player sees counts.
        let place = |c: u32| { let v = |o: u32| i32::from(u16_(ram, c + o) as i16); (u16_(ram, c + CHANNEL_TEXTURE), v(8), v(10), v(8) + v(12), v(10) + v(14)) };
        let shown = channels_shown(ram, actor);
        let hidden = |k: usize| { let a = place(shown[k].1); shown[k + 1..].iter().any(|l| { let b = place(l.1); b.0 == a.0 && b.1 <= a.1 && b.2 <= a.2 && b.3 >= a.3 && b.4 >= a.4 }) };
        shown.iter().enumerate().filter(|&(k, _)| !hidden(k)).fold(OPEN, |e, (_, &(header, _, texels))| {
            let table = header + u32_(ram, header + HEADER_PICTURES);
            let k = (0..PICTURES_MAX.min(known.len() as u32)).find(|k| header.wrapping_add(u32_(ram, table + PICTURE_SIZE * k + PICTURE_TEXELS)) == texels);
            let (a, b) = (e.values(), k.map_or(OPEN, |k| known[k as usize]).values());
            Expression::from(std::array::from_fn(|i| a[i].max(b[i])))
        })
    }

}

/// An expression on its way to another: what the face shows, and how fast each feature moves.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Features { pub shown: Expression, speed: [f32; 5] }

impl Features {
    pub fn still(shown: Expression) -> Self { Features { shown, speed: [0.0; 5] } }

    /// One picture closer to `to`: exact solution of the critically damped spring, which never goes past its goal from rest.
    pub fn towards(&self, to: &Expression) -> Features {
        let (mut a, b, mut speed) = (self.shown.values(), to.values(), self.speed);
        a[0] += (b[0] - a[0]).clamp(-STEP_SHUT, STEP_SHUT);
        let fade = (-SPRING).exp();
        for i in 1..a.len() {
            let gap = a[i] - b[i];
            let pull = speed[i] + SPRING * gap;
            speed[i] = (speed[i] - SPRING * pull) * fade;
            a[i] = (b[i] + (gap + pull) * fade).clamp(0.0, 1.0);
            if (a[i] - b[i]).abs() < 0.002 && speed[i].abs() < 0.002 { (a[i], speed[i]) = (b[i], 0.0); }
        }
        Features { shown: Expression::from(a), speed }
    }
}

/// Shape of a mouth that speaks, 0 to 1 each: opening, lips rounded ("o"), lips stretched ("ee").
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Mouth { pub open: f32, pub round: f32, pub wide: f32, /** How much the voice leads the jaw, instead of the game. */ pub heard: f32 }

/// Voice being played, as the player hears it: opening, rounding, stretching. `None`: no voice.
static VOICE: Mutex<Option<[f32; 3]>> = Mutex::new(None);
pub(super) fn hear(voice: Option<[f32; 3]>) { *VOICE.lock().unwrap_or_else(|e| e.into_inner()) = voice; }

const ACTOR_TALKS: u32 = 0x4e0; // mouthAutoTalk
const ACTOR_JAW: u32 = 0x4e8; // opening chosen by `Ch_Mouth`, in 1/10 degree
/// Widest opening that `Ch_Mouth` draws at random, in the same unit.
const JAW_MAX: f32 = 70.0;
/// Share of the way made per picture: lips are quick.
const STEP_MOUTH: f32 = 0.6;

impl Mouth {
    /// What the mouth of this actor should do. The game says who speaks, and moves the jaw at random; the voice says how.
    pub fn wanted(ram: &[u8], actor: u32) -> Mouth {
        let voice = if u8_(ram, actor + ACTOR_TALKS) != 0 { *VOICE.lock().unwrap_or_else(|e| e.into_inner()) } else { None };
        match voice {
            Some([open, round, wide]) => Mouth { open, round, wide, heard: 1.0 },
            None => Mouth { open: (u16_(ram, actor + ACTOR_JAW) as i16 as f32 / JAW_MAX).clamp(0.0, 1.0) * 0.6, ..Mouth::default() },
        }
    }

    pub fn towards(&self, to: &Mouth) -> Mouth {
        let near = |a: f32, b: f32| if (b - a).abs() < 0.02 { b } else { a + (b - a) * STEP_MOUTH };
        Mouth { open: near(self.open, to.open), round: near(self.round, to.round), wide: near(self.wide, to.wide), heard: near(self.heard, to.heard) }
    }
}

/// Bones of a detailed face; pairs: left (x > 0) then right.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Face { /** Jaw's turn, compared with that of the others. */ wider: f32, pub lids: [Option<u16>; 2], lower_lids: [Option<u16>; 2], brows: [Option<u16>; 2], corners: [Option<u16>; 2], upper_lip: Option<u16>, lower_lip: Option<u16>, jaw: Option<u16>, shut: f32 }

/// Turn of the jaw for a mouth wide open, in degrees.
const JAW_OPEN: f32 = 12.0;
/// Kimahri's long muzzle hides the same turn: his opens wider.
const KIMAHRI: (u16, f32) = (4, 1.7);

impl Face {
    /// The eight faces were built on the same skeleton: each bone is known by its rest place under the head. `places`: those
    /// of all the bones of the head; `mouth`: those of the bones that hang on the jaw.
    pub fn new(places: &[(u16, [f32; 3])], jaw: u16, mouth: &[(u16, [f32; 3])], id: u16) -> Face {
        let within = |p: &[f32; 3], side: f32, x: [f32; 2], y: [f32; 2], z: [f32; 2]| (x[0]..=x[1]).contains(&(p[0] * side)) && (y[0]..=y[1]).contains(&p[1]) && (z[0]..=z[1]).contains(&p[2]);
        let pair = |x, y, z| [1.0, -1.0].map(|side| places.iter().find(|(_, p)| within(p, side, x, y, z)).map(|p| p.0));
        Face {
            lids: [None; 2],
            lower_lids: pair([310.0, 390.0], [30.0, 45.0], [-860.0, -690.0]),
            brows: pair([440.0, 590.0], [-190.0, -95.0], [-5.0, 30.0]),
            corners: pair([95.0, 195.0], [540.0, 690.0], [-735.0, -715.0]),
            upper_lip: places.iter().find(|(_, p)| within(p, 1.0, [-5.0, 5.0], [490.0, 605.0], [-880.0, -795.0])).map(|p| p.0),
            lower_lip: mouth.iter().filter(|(_, p)| p[0].abs() < 5.0).min_by(|a, b| a.1[2].total_cmp(&b.1[2])).map(|p| p.0),
            jaw: Some(jaw),
            wider: if id == KIMAHRI.0 { KIMAHRI.1 } else { 1.0 },
            shut: SHUT_LID[(id as usize).clamp(1, 8) - 1],
        }
    }

    /// What the bones do, added to their rest position.
    pub fn pose(&self, e: &Expression, m: &Mouth) -> Vec<Move> {
        let mut moves = Vec::new();
        let mut turn = |bone: Option<u16>, turn: [f32; 3], own: f32| if let Some(bone) = bone { moves.push(Move { bone, turn, own }) };
        for (k, side) in [(0, 1.0), (1, -1.0)] {
            turn(self.lids[k], [self.shut * (e.shut + SAD_LID * e.sorrow * (1.0 - e.shut)) - (MEET_SMILE * e.smile + MEET_FROWN * e.frown) * e.shut - 4.0 * e.raised * (1.0 - e.shut) + 3.0 * e.frown * (1.0 - e.shut), 0.0, 0.0], 0.0);
            turn(self.lower_lids[k], [-9.0 * e.smile - 4.0 * e.frown, 0.0, 0.0], 0.0);
            turn(self.brows[k], [5.0 * e.frown - 8.0 * e.raised - 2.0 * e.smile - 2.0 * e.sorrow, 0.0, side * (13.0 * e.sorrow - 9.0 * e.frown)], 0.0);
            turn(self.corners[k], [0.0, side * (26.0 * m.round - 18.0 * m.wide - 9.0 * e.smile), side * (9.0 * e.sorrow + 5.0 * e.frown - 20.0 * e.smile)], 0.0);
        }
        turn(self.upper_lip, [-9.0 * m.open - 7.0 * m.wide + 3.0 * m.round, 0.0, 0.0], 0.0);
        turn(self.lower_lip, [7.0 * self.wider * m.open + 6.0 * m.wide - 3.0 * m.round, 0.0, 0.0], 0.0);
        turn(self.jaw, [JAW_OPEN * self.wider * m.open * (1.0 - 0.3 * m.round) + 1.5 * m.wide, 0.0, 0.0], m.heard);
        moves
    }
}

/// A bone turned around its own axes, in degrees. `own`: for a bone that the game moves too, how much this turn replaces that
/// of the game (0 to 1).
#[derive(Clone, Copy, Debug)]
pub(super) struct Move { pub bone: u16, pub turn: [f32; 3], pub own: f32 }

impl Move {
    pub fn matrix(&self) -> Mat4 {
        let [(sx, cx), (sy, cy), (sz, cz)] = self.turn.map(|a| a.to_radians().sin_cos());
        let x = [[1.0, 0.0, 0.0, 0.0], [0.0, cx, sx, 0.0], [0.0, -sx, cx, 0.0], [0.0, 0.0, 0.0, 1.0]];
        let y = [[cy, 0.0, -sy, 0.0], [0.0, 1.0, 0.0, 0.0], [sy, 0.0, cy, 0.0], [0.0, 0.0, 0.0, 1.0]];
        let z = [[cz, sz, 0.0, 0.0], [-sz, cz, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];
        product(&product(&x, &y), &z)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_frown_starts_and_stops_gently() {
        // The steps of Tidus' painted frown, three pictures each.
        let goals = [0.2, 0.45, 0.7].into_iter().flat_map(|v| [v; 3]).chain([1.0; 24]);
        let mut f = Features::default();
        let brows: Vec<f32> = goals.map(|v| { f = f.towards(&frown(v, 0.0)); f.shown.frown }).collect();
        let steps: Vec<f32> = std::iter::once(brows[0]).chain(brows.windows(2).map(|w| w[1] - w[0])).collect();
        let fastest = steps.iter().copied().fold(0.0, f32::max);
        assert!(steps.iter().all(|&s| s >= 0.0) && *brows.last().unwrap() == 1.0);
        assert!(steps[0] < fastest / 2.0 && steps[24] < fastest / 10.0);
        assert!(steps.windows(2).all(|w| (w[1] - w[0]).abs() < 0.04), "no jolt: {steps:?}");
    }

    #[test]
    fn a_blink_stays_quick() {
        let f = Features::default().towards(&shut(1.0)).towards(&shut(1.0));
        assert_eq!(f.shown.shut, 1.0);
    }
}
