//! sg_setvtex_and_normal: selects the indexed-vertex position and normal tables (tu_041, 0x123844-0x124058).
use crate::prelude::*;

// Globals not listed in addr.txt: g_SgVtexTable (sptr, at 0x00580e00) and
// g_SgNormTable (sptr, at 0x00580e04).
const G_SG_VTEX_TABLE: u32 = 0x00580e00;
const G_SG_NORM_TABLE: u32 = 0x00580e04;

/// Selects the tables that the indexed vertex functions read. The callers
/// ignore the result, which the original does not set (hence no result here).
pub fn sg_setvtex_and_normal(c: &mut Ctx, positions: u32, normals: u32) {
    c.set_word(G_SG_VTEX_TABLE, positions);
    c.set_word(G_SG_NORM_TABLE, normals);
}

game! {
    F_sg_setvtex_and_normal => sg_setvtex_and_normal(u32, u32);
}
