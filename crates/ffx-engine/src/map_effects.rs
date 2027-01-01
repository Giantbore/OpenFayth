//! Effect meshes of the maps (ppp PDT) that `effects_value::read_sprites` did not draw. The game always runs these
//! drawing functions (they advance the scrolling in the work area); only `op1_md_draw` is lost.
//! ref/ffxdecomp/src/game/particle: particle_26CCE0.c (MdlDraw, MdlTsDraw), particle_28D740.c (Mdl2, MdlTs2, MdlTs3),
//! particle_27BC40.c (MdlLoopZ), particle_278C40.c (MdlCameraLoop).
use crate::effects::{scramble, world, packet_faces, product, range_faces, Skin, Ram, Sprite, Sorting, M4};

const MESH_VALUE: u32 = 0x0026_d3a8;
const MESH_UV: u32 = 0x0026_d670;
const MESH_UV2: u32 = 0x0028_dee8;
const MESH_UV3: u32 = 0x0028_ebb0;
const LOOP_Z: u32 = 0x0027_bcb8;
const LOOP_CAMERA: u32 = 0x0027_9770;
const MESH_2: u32 = 0x0028_db58;

/// Resources of the current PDT (T6_LtRes, 0x20 bytes; mesh at +0x1c).
const RESOURCES: u32 = 0x006e_7bf0;
/// g_pppCameraMatrix, g_pppScreenMatrix.
const CAMERA: u32 = 0x006a_3970;
const SCREEN_GAME: u32 = 0x006a_3a70;
const OBJ_BASE: u32 = 0x10;
const OBJ_MATRIX: u32 = 0x50;
const OBJ_WORK: u32 = 0xa0;

pub(crate) fn is_mesh(drawing: u32) -> bool {
    matches!(drawing, MESH_VALUE | MESH_UV | MESH_UV2 | MESH_UV3 | LOOP_Z | LOOP_CAMERA | MESH_2)
}

/// One property of a particle object: `k` is its rank in the definition, `prop` its record.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_value(r: &Ram, pdt: u32, e: u32, object: u32, def: u32, k: u32, prop: u32, drawing: u32, mul: [u32; 4], output: &mut Vec<Sprite>, ranks_value: &mut Vec<i32>) {
    let key_value = r.u32(object.wrapping_add(r.u32(def + 0x20)) + 4 * k);
    let resource = r.u32(key_value + 4);
    if resource >= 0xffff { return; }
    let offsets = r.u32(prop + 12);
    let zone = |n: u32| object + OBJ_WORK + r.u32(offsets + 4 * n);
    let color_value = zone(0);
    // MMI_MUL_COLOR: emitter colour 8.7 x multiplier 4.12.
    let tint: [u32; 4] = std::array::from_fn(|i| (r.u16(color_value + 2 * i as u32) as u32 * mul[i]) >> 19 & 0xff);
    if tint[3] == 0 { return; }
    let mesh = r.u32(r.u32(RESOURCES) + 0x20 * resource + 0x1c);
    if mesh == 0 { return; }
    let uni = r.u32(mesh) & 1 != 0;
    let mut matrix = r.matrix(object + OBJ_MATRIX);
    let mut scroll = [0.0; 2];
    let mut anime = None;
    let mut blend_value = 0xff;
    let immediate;
    // Bit 1 of the options: faces sorted one by one (0x80); otherwise the whole model has a single rank.
    let mut per_face = true;
    match drawing {
        // Flags 0x80 (sort table) if the model has bit 1, otherwise 0xC (bit 4: immediate send).
        MESH_VALUE => immediate = !uni,
        // ParticleModelKey.options.flags (+8) bit 2: immediate send.
        MESH_2 => { immediate = r.u8(key_value + 8) & 2 != 0; per_face = r.u8(key_value + 8) & 1 != 0; }
        // ParticleUvMotion in zone 2: u at +0, v at +12.
        MESH_UV => {
            immediate = !uni;
            let w = zone(2);
            scroll = [r.f32(w), r.f32(w + 12)];
        }
        // ParticleUvKey: options at +32 (flags, enable200, useMatrix).
        MESH_UV2 | MESH_UV3 => {
            immediate = r.u8(key_value + 32) & 2 != 0 || drawing == MESH_UV3 && r.u8(key_value + 34) != 0;
            per_face = r.u8(key_value + 32) & 1 != 0;
            let w = zone(2);
            scroll = [r.f32(w), r.f32(w + 12)];
        }
        // ParticleScrollKey: drawId at +32 (0xFF = that of the model), flags +34, useMatrix +37; uv at +4 and +16.
        LOOP_Z => {
            blend_value = r.u8(key_value + 32);
            immediate = r.u8(key_value + 34) & 2 != 0 || r.u8(key_value + 37) != 0;
            per_face = r.u8(key_value + 34) & 1 != 0;
            let w = zone(2);
            scroll = [r.f32(w + 4), r.f32(w + 16)];
        }
        // TextureMotionKey: billboard +32, animate +33, animId +34, drawId +36, mode +38, flag2000 +41.
        // TextureMotionWork: uv at +4 and +16, current image +30, count +31.
        LOOP_CAMERA => {
            blend_value = r.u8(key_value + 36);
            immediate = r.u8(key_value + 38) & 2 != 0 || r.u8(key_value + 41) != 0;
            per_face = r.u8(key_value + 38) & 1 != 0;
            let w = zone(2);
            scroll = [r.f32(w + 4), r.f32(w + 16)];
            anime = (r.u8(key_value + 33) != 0).then(|| (r.u8(key_value + 34), r.u8(w + 30) % r.u8(w + 31).max(1)));
            if r.u8(key_value + 32) != 0 {
                // Model centred on the camera (sky, veils): emitter world, position replaced by that of the camera.
                let Some(m) = world(r, pdt, e) else { return };
                matrix = around_camera(&r.matrix(object + OBJ_BASE), m, &r.matrix(CAMERA), &r.matrix(SCREEN_GAME));
            }
        }
        _ => return,
    }
    // Flag 0x2000 (view matrix): faces clipped and not rejected; the two loops then remove the back-face rejection.
    let slice_value = match drawing {
        MESH_UV3 => r.u8(key_value + 34) != 0,
        LOOP_Z => r.u8(key_value + 37) != 0,
        LOOP_CAMERA => r.u8(key_value + 41) != 0,
        _ => false,
    };
    // Flag 0x10: back faces discarded, except bit 2 of the model.
    let without_dos = r.u32(mesh) & 2 == 0 && !(slice_value && drawing != MESH_UV3);
    // useExtraWork: corrected depth (pppKeZCrct), in zone 3.
    let fix = match drawing { MESH_UV3 => r.u8(key_value + 36) != 0, LOOP_Z => r.u8(key_value + 38) != 0, _ => false };
    let matrix_z = (fix && !slice_value).then(|| r.matrix(zone(3)));
    let skin_value = Skin { blend_value, tint, scroll, anime, points: 0, without_dos, double: None, matrix_z, slice_value };
    let before_value = output.len();
    packet_faces(r, r, &matrix, mesh, &skin_value, e as u16, output);
    // enable200 (fog) and enable100 (fade); the path that clips the faces ignores them.
    let places = match drawing { MESH_2 => [9, 11], MESH_UV2 | MESH_UV3 => [33, 35], LOOP_Z => [35, 36], LOOP_CAMERA => [39, 40], _ => [0, 0] };
    if !slice_value && places[0] != 0 { scramble(r, &mut output[before_value..], r.u8(key_value + places[0]) != 0, r.u8(key_value + places[1]) != 0, true); }
    range_faces(Sorting::choose(immediate, per_face, skin_value.matrix_z.as_ref().unwrap_or(&matrix)), !uni, output, ranks_value);
}

/// Row vectors: base x world (translation = camera position) x camera x screen.
fn around_camera(base: &M4, mut world: M4, camera: &M4, screen: &M4) -> M4 {
    for i in 0..3 {
        world[3][i] = -(0..3).map(|j| camera[3][j] * camera[i][j]).sum::<f32>();
    }
    product(&product(&product(base, &world), camera), screen)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::effects::RANK_IMMEDIATE;

    const OBJECT: u32 = 0x10_0000;
    const DEF: u32 = 0x11_0000;
    const PROP: u32 = 0x11_0100;
    const KEY: u32 = 0x12_0000;
    const MESH: u32 = 0x13_0000;

    fn write_value(ram: &mut [u8], a: u32, v: &[u8]) { ram[a as usize..a as usize + v.len()].copy_from_slice(v); }
    fn word_value(ram: &mut [u8], a: u32, v: u32) { write_value(ram, a, &v.to_le_bytes()); }
    fn real(ram: &mut [u8], a: u32, v: f32) { write_value(ram, a, &v.to_le_bytes()); }
    fn short(ram: &mut [u8], a: u32, v: u16) { write_value(ram, a, &v.to_le_bytes()); }

    /// A textured triangle, full particle colour, identity matrix, wide screen.
    fn ram() -> Vec<u8> {
        let mut m = vec![0u8; 0x80_0000];
        word_value(&mut m, DEF + 0x20, 0x20);
        word_value(&mut m, OBJECT + 0x20, KEY);
        word_value(&mut m, PROP + 12, PROP + 0x40);
        for (i, v) in [0u32, 0x10, 0x20].iter().enumerate() { word_value(&mut m, PROP + 0x40 + 4 * i as u32, *v); }
        for i in 0..4 { short(&mut m, OBJECT + OBJ_WORK + 2 * i, 0x4000); }
        word_value(&mut m, RESOURCES, 0x14_0000);
        word_value(&mut m, 0x14_0000 + 0x1c, MESH);
        for i in 0..4 { real(&mut m, OBJECT + OBJ_MATRIX + 20 * i, 1.0); }
        // Drawing area: zero centre, wide half-extents.
        for a in [0x0c, 0x1c, 0x2c] { real(&mut m, 0x004f_43a0 + 0x30 + a, 1e7); }
        short(&mut m, MESH + 16, 1); // one face
        word_value(&mut m, MESH + 4, 0x40); // groups
        word_value(&mut m, MESH + 8, 0x200); // vertices
        m[(MESH + 22) as usize] = 0x44;
        for (i, p) in [[0i16, 0, 1], [10, 0, 1], [0, 10, 1]].iter().enumerate() {
            for (j, v) in p.iter().enumerate() { short(&mut m, MESH + 0x200 + 6 * i as u32 + 2 * j as u32, *v as u16); }
        }
        // w = 1: the z line of the matrix carries the homogeneous component.
        real(&mut m, OBJECT + OBJ_MATRIX + 2 * 16 + 12, 1.0);
        real(&mut m, OBJECT + OBJ_MATRIX + 3 * 16 + 12, 0.0);
        let type_faces = crate::effects::FACES_OMD.iter().position(|f| f.1 == 3 && f.2).unwrap() as u8;
        m[(MESH + 0x41) as usize] = type_faces;
        short(&mut m, MESH + 0x42, 1);
        write_value(&mut m, MESH + 0x50, &[128; 12]);
        for i in 0..3 { short(&mut m, MESH + 0x50 + 12 + 2 * i, i as u16); }
        m
    }

    fn play_value(m: &[u8], drawing: u32) -> (Vec<Sprite>, Vec<i32>) {
        let (mut s, mut ranks_value) = (Vec::new(), Vec::new());
        draw_value(&Ram(m), 0, 0, OBJECT, DEF, 0, PROP, drawing, [0x1000; 4], &mut s, &mut ranks_value);
        (s, ranks_value)
    }

    #[test]
    fn fixed_mesh_then_scrolling() {
        let mut m = ram();
        let (s, ranks_value) = play_value(&m, MESH_VALUE);
        assert_eq!((s.len(), ranks_value.len()), (1, 1));
        assert_eq!((s[0].blend_value, ranks_value[0]), (0x44, RANK_IMMEDIATE));
        let w = OBJECT + OBJ_WORK + 0x20;
        real(&mut m, w, 0.5);
        let (t, _) = play_value(&m, MESH_UV);
        assert!(t[0].uv[0][0] > s[0].uv[0][0]);
        // Model with flag 1: sort table.
        word_value(&mut m, MESH, 1);
        assert!(play_value(&m, MESH_VALUE).1[0] >= 0);
    }

    /// op_md_one8 (options without bit 1): rank of the model's origin; op_md_prim_ot: rank of each face.
    #[test]
    fn rank_unique_or_per_face() {
        let mut m = ram();
        // Depth: 768 per unit of vertex z, plus 7680 at the origin; w = 1 everywhere.
        real(&mut m, OBJECT + OBJ_MATRIX + 2 * 16 + 12, 0.0);
        real(&mut m, OBJECT + OBJ_MATRIX + 3 * 16 + 12, 1.0);
        real(&mut m, OBJECT + OBJ_MATRIX + 2 * 16 + 8, 7680.0);
        real(&mut m, OBJECT + OBJ_MATRIX + 3 * 16 + 8, 7680.0);
        let integer = play_value(&m, MESH_2).1[0];
        m[(KEY + 8) as usize] = 1;
        assert_eq!(play_value(&m, MESH_2).1[0] - integer, 10);
    }

    #[test]
    fn color_zero_draw_not() {
        let mut m = ram();
        short(&mut m, OBJECT + OBJ_WORK + 6, 0);
        assert!(play_value(&m, MESH_UV3).0.is_empty());
    }

    #[test]
    fn around_camera_value() {
        let mut un = [[0.0; 4]; 4];
        for i in 0..4 { un[i][i] = 1.0; }
        let mut camera = un;
        camera[3] = [5.0, -2.0, 7.0, 1.0];
        // The model's origin point arrives on the camera: zero in camera frame.
        let m = around_camera(&un, un, &camera, &un);
        assert_eq!(m[3], [0.0, 0.0, 0.0, 1.0]);
    }
}
