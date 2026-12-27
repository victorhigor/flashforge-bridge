use std::collections::HashMap;

/// Umbral de triangulos por placa a partir del cual se simplifica la vista previa 3D.
pub const PREVIEW_SIMPLIFY_THRESHOLD: usize = 600_000;
/// Objetivo aproximado de triangulos al simplificar una placa densa.
pub const PREVIEW_TARGET_TRIANGLES: usize = 350_000;

/// Datos de entrada para una estrategia de simplificacion de malla por clustering de vertices.
pub struct SimplificationInput<'a> {
    pub world_verts: &'a [[f64; 3]],
    pub part_min: [f64; 3],
    pub part_max: [f64; 3],
    pub flip_winding: bool,
    pub target_triangles: usize,
}

/// Resultado del agrupamiento de vertices generado por un `MeshSimplifier`.
pub struct VertexClusterResult {
    pub vert_to_cluster: Vec<u32>,
    pub cluster_positions_world: Vec<[f64; 3]>,
}

/// Estrategia extensible para simplificacion de mallas en la vista previa 3D (OCP/DIP).
pub trait MeshSimplifier {
    fn build_clusters(
        &self,
        input: &SimplificationInput<'_>,
        triangles: &[[u32; 3]],
    ) -> VertexClusterResult;
}

/// Canoniza un triangulo dirigido mediante rotacion ciclica preservando su orientacion (winding).
///
/// A diferencia de ordenar los indices con `sort_unstable`, esta funcion permite deduplicar
/// triangulos identicos `(a, b, c)` / `(b, c, a)` sin descartar la cara opuesta `(a, c, b)`.
pub fn canonical_directed_tri(a: u32, b: u32, c: u32) -> (u32, u32, u32) {
    if a <= b && a <= c {
        (a, b, c)
    } else if b <= a && b <= c {
        (b, c, a)
    } else {
        (c, a, b)
    }
}

/// Cuantiza una normal en 8 octantes direccionales (mas un bucket 8 para normales degeneradas).
///
/// Dos caras opuestas (`n` y `-n`) nunca comparten el mismo octante, incluso en geometrias
/// delgadas e inclinadas como alas, aletas o paredes finas de doble cara.
fn normal_octant_bucket(n: [f64; 3]) -> u8 {
    let len_sq = n[0] * n[0] + n[1] * n[1] + n[2] * n[2];
    if !len_sq.is_finite() || len_sq <= 1e-24 {
        return 8;
    }
    let bx = if n[0] >= 0.0 { 4 } else { 0 };
    let by = if n[1] >= 0.0 { 2 } else { 0 };
    let bz = if n[2] >= 0.0 { 1 } else { 0 };
    bx | by | bz
}

/// Simplificador por grilla espacial consciente de la orientacion de normales (SRP).
///
/// Agrupa vertices por `(celda_x, celda_y, celda_z, octante_normal)` para evitar que las
/// caras frontales y traseras de superficies delgadas colapsen en un mismo vertice.
pub struct NormalAwareGridSimplifier;

impl NormalAwareGridSimplifier {
    fn compute_vertex_normals(
        world_verts: &[[f64; 3]],
        triangles: &[[u32; 3]],
        flip_winding: bool,
    ) -> Vec<[f64; 3]> {
        let v_len = world_verts.len();
        let mut normals = vec![[0.0f64; 3]; v_len];

        for &[i0, i1, i2] in triangles {
            let (a_idx, b_idx, c_idx) = if flip_winding {
                (i0 as usize, i2 as usize, i1 as usize)
            } else {
                (i0 as usize, i1 as usize, i2 as usize)
            };
            if a_idx >= v_len || b_idx >= v_len || c_idx >= v_len {
                continue;
            }
            let a = world_verts[a_idx];
            let b = world_verts[b_idx];
            let c = world_verts[c_idx];
            let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
            let ac = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
            let n = [
                ab[1] * ac[2] - ab[2] * ac[1],
                ab[2] * ac[0] - ab[0] * ac[2],
                ab[0] * ac[1] - ab[1] * ac[0],
            ];
            if !(n[0].is_finite() && n[1].is_finite() && n[2].is_finite()) {
                continue;
            }
            for idx in [a_idx, b_idx, c_idx] {
                normals[idx][0] += n[0];
                normals[idx][1] += n[1];
                normals[idx][2] += n[2];
            }
        }

        normals
    }

    fn estimate_cell_size(input: &SimplificationInput<'_>, triangles: &[[u32; 3]]) -> f64 {
        let max_dim = (input.part_max[0] - input.part_min[0])
            .max(input.part_max[1] - input.part_min[1])
            .max(input.part_max[2] - input.part_min[2])
            .max(1.0);

        let part_tris = triangles.len();
        let step = (part_tris / 256).max(1);
        let v_len = input.world_verts.len();
        let mut edge_sum = 0.0f64;
        let mut edge_cnt = 0usize;

        for idx in (0..part_tris).step_by(step) {
            let tri = triangles[idx];
            let i0 = tri[0] as usize;
            let i1 = tri[1] as usize;
            if i0 < v_len && i1 < v_len {
                let a = input.world_verts[i0];
                let b = input.world_verts[i1];
                let d = ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2))
                    .sqrt();
                if d.is_finite() && d > 1e-7 {
                    edge_sum += d;
                    edge_cnt += 1;
                }
            }
        }

        let avg_edge = if edge_cnt > 0 {
            edge_sum / edge_cnt as f64
        } else {
            max_dim / 200.0
        };
        let ratio = (part_tris as f64 / input.target_triangles.max(1) as f64).max(1.0);
        (avg_edge * ratio.sqrt() * 1.15).max(max_dim / 512.0)
    }
}

impl MeshSimplifier for NormalAwareGridSimplifier {
    fn build_clusters(
        &self,
        input: &SimplificationInput<'_>,
        triangles: &[[u32; 3]],
    ) -> VertexClusterResult {
        let v_len = input.world_verts.len();
        if v_len == 0 || triangles.is_empty() {
            return VertexClusterResult {
                vert_to_cluster: Vec::new(),
                cluster_positions_world: Vec::new(),
            };
        }

        let normals = Self::compute_vertex_normals(input.world_verts, triangles, input.flip_winding);
        let cell_size = Self::estimate_cell_size(input, triangles);
        let inv_cell = 1.0 / cell_size;
        let pmin = input.part_min;
        let cap = input.target_triangles.min(v_len);

        let mut cell_map: HashMap<(i32, i32, i32, u8), u32> = HashMap::with_capacity(cap);
        let mut cluster_sum: Vec<[f64; 3]> = Vec::with_capacity(cap);
        let mut cluster_cnt: Vec<u32> = Vec::with_capacity(cap);
        let mut vert_to_cluster: Vec<u32> = Vec::with_capacity(v_len);

        for (v_idx, &v) in input.world_verts.iter().enumerate() {
            let ix = ((v[0] - pmin[0]) * inv_cell).floor() as i32;
            let iy = ((v[1] - pmin[1]) * inv_cell).floor() as i32;
            let iz = ((v[2] - pmin[2]) * inv_cell).floor() as i32;
            let n_bucket = normal_octant_bucket(normals[v_idx]);

            let cid = if let Some(&id) = cell_map.get(&(ix, iy, iz, n_bucket)) {
                let s = &mut cluster_sum[id as usize];
                s[0] += v[0];
                s[1] += v[1];
                s[2] += v[2];
                cluster_cnt[id as usize] += 1;
                id
            } else {
                let id = cluster_sum.len() as u32;
                cell_map.insert((ix, iy, iz, n_bucket), id);
                cluster_sum.push(v);
                cluster_cnt.push(1);
                id
            };
            vert_to_cluster.push(cid);
        }

        let cluster_positions_world = cluster_sum
            .iter()
            .zip(cluster_cnt.iter())
            .map(|(sum, &cnt)| {
                let inv = 1.0 / cnt.max(1) as f64;
                [sum[0] * inv, sum[1] * inv, sum[2] * inv]
            })
            .collect();

        VertexClusterResult {
            vert_to_cluster,
            cluster_positions_world,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn test_canonical_directed_tri_preserves_opposite_winding() {
        assert_eq!(canonical_directed_tri(0, 1, 2), (0, 1, 2));
        assert_eq!(canonical_directed_tri(1, 2, 0), (0, 1, 2));
        assert_eq!(canonical_directed_tri(2, 0, 1), (0, 1, 2));

        // La cara opuesta debe tener una clave canonica distinta
        assert_eq!(canonical_directed_tri(0, 2, 1), (0, 2, 1));
        assert_eq!(canonical_directed_tri(2, 1, 0), (0, 2, 1));
        assert_eq!(canonical_directed_tri(1, 0, 2), (0, 2, 1));
        assert_ne!(
            canonical_directed_tri(0, 1, 2),
            canonical_directed_tri(0, 2, 1)
        );
    }

    #[test]
    fn test_thin_double_sided_sheet_keeps_opposite_faces_separate() {
        // Dos laminas paralelas separadas 0.5 mm (simula un ala delgada con caras +Z y -Z).
        // Con target_triangles bajo, el cell_size supera ampliamente 0.5 mm.
        let nx = 16usize;
        let ny = 16usize;
        let stride = nx + 1;
        let sheet_width = 80.0;
        let sheet_depth = 80.0;
        let thickness = 0.5;

        let mut verts = Vec::new();
        let mut tris = Vec::new();

        // Cara superior (+Z): z = thickness
        for iy in 0..=ny {
            for ix in 0..=nx {
                let x = (ix as f64 / nx as f64) * sheet_width;
                let y = (iy as f64 / ny as f64) * sheet_depth;
                verts.push([x, y, thickness]);
            }
        }
        let back_offset = verts.len() as u32;
        // Cara inferior (-Z): z = 0.0
        for iy in 0..=ny {
            for ix in 0..=nx {
                let x = (ix as f64 / nx as f64) * sheet_width;
                let y = (iy as f64 / ny as f64) * sheet_depth;
                verts.push([x, y, 0.0]);
            }
        }

        for iy in 0..ny {
            for ix in 0..nx {
                let a = (iy * stride + ix) as u32;
                let b = a + 1;
                let c = a + stride as u32;
                let d = c + 1;
                // Winding +Z en la cara superior
                tris.push([a, b, d]);
                tris.push([a, d, c]);
                // Winding -Z en la cara inferior
                let ba = back_offset + a;
                let bb = back_offset + b;
                let bc = back_offset + c;
                let bd = back_offset + d;
                tris.push([ba, bd, bb]);
                tris.push([ba, bc, bd]);
            }
        }

        let input = SimplificationInput {
            world_verts: &verts,
            part_min: [0.0, 0.0, 0.0],
            part_max: [sheet_width, sheet_depth, thickness],
            flip_winding: false,
            target_triangles: 64,
        };

        let result = NormalAwareGridSimplifier.build_clusters(&input, &tris);
        assert_eq!(result.vert_to_cluster.len(), verts.len());

        // Ningun vertice de la cara superior debe fusionarse con uno de la cara inferior
        let front_clusters: HashSet<u32> = result.vert_to_cluster[..back_offset as usize]
            .iter()
            .copied()
            .collect();
        let back_clusters: HashSet<u32> = result.vert_to_cluster[back_offset as usize..]
            .iter()
            .copied()
            .collect();
        assert!(
            front_clusters.is_disjoint(&back_clusters),
            "Front and back faces of thin sheet must not share clusters"
        );

        // Ambos lados deben conservar triangulos validos con normales opuestas (+Z y -Z)
        let mut seen = HashSet::new();
        let mut pos_z_tris = 0usize;
        let mut neg_z_tris = 0usize;
        for &[i0, i1, i2] in &tris {
            let c0 = result.vert_to_cluster[i0 as usize];
            let c1 = result.vert_to_cluster[i1 as usize];
            let c2 = result.vert_to_cluster[i2 as usize];
            if c0 == c1 || c1 == c2 || c0 == c2 {
                continue;
            }
            if !seen.insert(canonical_directed_tri(c0, c1, c2)) {
                continue;
            }
            let a = result.cluster_positions_world[c0 as usize];
            let b = result.cluster_positions_world[c1 as usize];
            let c = result.cluster_positions_world[c2 as usize];
            let nz = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
            if nz > 1e-6 {
                pos_z_tris += 1;
            } else if nz < -1e-6 {
                neg_z_tris += 1;
            }
        }
        assert!(pos_z_tris > 0, "Expected surviving +Z triangles");
        assert!(neg_z_tris > 0, "Expected surviving -Z triangles");
        assert_eq!(pos_z_tris, neg_z_tris);
    }
}
