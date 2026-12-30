//! Returns the addresses of the vertex and normal tables (sg_getvtex, sg_getnorm).
use crate::prelude::*;

pub fn sg_getvtex(c: &mut Ctx) -> i32 {
    c.int(g_SgVtexTable)
}

pub fn sg_getnorm(c: &mut Ctx) -> i32 {
    c.int(g_SgNormTable)
}

game! {
    F_sg_getvtex => sg_getvtex() -> i32;
    F_sg_getnorm => sg_getnorm() -> i32;
}
