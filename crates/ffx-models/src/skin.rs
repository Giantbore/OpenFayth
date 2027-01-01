//! Skin of FFX's models: list of influences per vertex + CPU reference computation.
//!
//! Game rule (`FUN_00107ec8`, once per object and per image): for each group g,
//! `Mg = Bone(bone) x inverse(Bone(ref_bone))` (row vector, PS2 convention), then
//!   S1: bank[dst] = (x,y,z,1) x Mg                       (rigid)
//!   S2: bank[dst] = (x,y,z,1) x Mg x weight x 1e-4        (OVERWRITES what the previous groups wrote)
//!   S3: bank[dst] += (x,y,z,1) x Mg x weight x 1e-4
//! The groups are processed in the order of the table. `influences` replays this rule without the
//! matrices: the result is a list (group, local position, weight) per vertex, which the GPU
//! combines with the `Mg` palette of each group.

use crate::format::{SkinGroup, Model, WEIGHT_SCALE};

/// 4x4 matrix in PS2 convention: row vector, translation in row 3.
pub type Mat4 = [[f32; 4]; 4];

pub const IDENTITY: Mat4 = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];

/// One contribution of a group (hence of a bone) to a vertex.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Influence {
    /// Index of the skin group (index in the `Mg` matrix palette).
    pub group: u16,
    /// Local position (or normal) to the bone, as stored in the file.
    pub local: [f32; 3],
    /// Weight (1.0 for a rigid vertex, raw weight x 1e-4 otherwise).
    pub weight: f32,
}

/// Role: produce, for each part and each vertex of its bank, the list of influences.
/// Inputs: model, `normals` (false = position bank, true = normal bank).
/// Outputs: `[part][vertex] -> Vec<Influence>` (empty if no group writes this vertex).
/// Origin: `FUN_00123ec4` / `FUN_00124260` (order of the groups = order of writing in the game).
pub fn influences(model: &Model, normals: bool) -> Vec<Vec<Vec<Influence>>> {
    let groups: &[SkinGroup] = if normals { &model.groups_normal } else { &model.groups_position };
    let mut bank: Vec<Vec<Vec<Influence>>> = model
        .parts_value
        .iter()
        .map(|p| vec![Vec::new(); if normals { p.normals_count } else { p.vertices_count } as usize])
        .collect();
    for (g, group) in groups.iter().enumerate() {
        let Some(part) = bank.get_mut(group.part as usize) else { continue };
        let floats = |l: [i16; 3]| [l[0] as f32, l[1] as f32, l[2] as f32];
        for r in &group.rigid {
            part[r.destination as usize] = vec![Influence { group: g as u16, local: floats(r.local), weight: 1.0 }];
        }
        for p in &group.weighted {
            part[p.destination as usize] =
                vec![Influence { group: g as u16, local: floats(p.local), weight: p.weight as f32 * WEIGHT_SCALE }];
        }
        for p in &group.additive {
            part[p.destination as usize].push(Influence {
                group: g as u16,
                local: floats(p.local),
                weight: p.weight as f32 * WEIGHT_SCALE,
            });
        }
    }
    bank
}

/// Role: product of two matrices in row-vector form (`a` applied first, then `b`).
pub fn product(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut r = [[0f32; 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            let mut s = 0f64;
            for k in 0..4 {
                s += a[i][k] as f64 * b[k][j] as f64;
            }
            r[i][j] = s as f32;
        }
    }
    r
}

/// `product` in single precision, written by rows so that the compiler uses the vector unit: about five times faster.
/// For the hundreds of products of a skeleton at each picture; the console computed them with this precision too.
pub fn product_single(a: &Mat4, b: &Mat4) -> Mat4 {
    a.map(|row| std::array::from_fn(|j| row[0] * b[0][j] + row[1] * b[1][j] + row[2] * b[2][j] + row[3] * b[3][j]))
}

/// Role: general inverse of a 4x4 matrix (Gauss-Jordan in f64). `None` if singular.
/// The game uses the rigid inverse (`FUN_002dcf48`): identical for a rotation+translation matrix.
pub fn inverse(m: &Mat4) -> Option<Mat4> {
    let mut a = [[0f64; 8]; 4];
    for i in 0..4 {
        for j in 0..4 {
            a[i][j] = m[i][j] as f64;
        }
        a[i][4 + i] = 1.0;
    }
    for c in 0..4 {
        let pivot = (c..4).max_by(|&x, &y| a[x][c].abs().partial_cmp(&a[y][c].abs()).unwrap())?;
        if a[pivot][c].abs() < 1e-30 {
            return None;
        }
        a.swap(c, pivot);
        let d = a[c][c];
        for j in 0..8 {
            a[c][j] /= d;
        }
        for r in 0..4 {
            if r != c {
                let f = a[r][c];
                for j in 0..8 {
                    a[r][j] -= f * a[c][j];
                }
            }
        }
    }
    let mut r = [[0f32; 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            r[i][j] = a[i][4 + j] as f32;
        }
    }
    Some(r)
}

/// Role: group matrix palette `Mg = Bone(bone) x inverse(Bone(ref_bone))`.
/// Inputs: groups, accessor of the bone matrix (bone -> world matrix of the bone, record +0x90).
/// Outputs: one matrix per group (identity if the bone is missing or if the reference is singular).
pub fn palette(groups: &[SkinGroup], os_matrix: &dyn Fn(u16) -> Option<Mat4>) -> Vec<Mat4> {
    groups
        .iter()
        .map(|g| match (os_matrix(g.os), os_matrix(g.os_ref).and_then(|m| inverse(&m))) {
            (Some(os), Some(ref_inv)) => product(&os, &ref_inv),
            _ => IDENTITY,
        })
        .collect()
}

/// Role: apply the palette to the influences of a vertex (position: w = 1, translation included).
/// Outputs: `None` if the vertex has no influence.
pub fn skine_position(influences: &[Influence], palette: &[Mat4]) -> Option<[f64; 3]> {
    if influences.is_empty() {
        return None;
    }
    let mut sum_value = [0f64; 3];
    for inf in influences {
        let m = palette.get(inf.group as usize)?;
        for j in 0..3 {
            let v = inf.local[0] as f64 * m[0][j] as f64
                + inf.local[1] as f64 * m[1][j] as f64
                + inf.local[2] as f64 * m[2][j] as f64
                + m[3][j] as f64;
            sum_value[j] += v * inf.weight as f64;
        }
    }
    Some(sum_value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_precision_product_agrees() {
        let a: Mat4 = std::array::from_fn(|i| std::array::from_fn(|j| (i * 7 + j * 3) as f32 * 0.37 - 3.0));
        let b: Mat4 = std::array::from_fn(|i| std::array::from_fn(|j| (i * 5 + j * 11) as f32 * -0.21 + 2.0));
        for (x, y) in product(&a, &b).iter().flatten().zip(product_single(&a, &b).iter().flatten()) {
            assert!((x - y).abs() <= 1e-4, "{x} {y}");
        }
    }
}
