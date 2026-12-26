use std::collections::HashMap;

/// Plan de reduccion perceptual de colores hacia un numero maximo de cabezales (ej. 4).
#[derive(Debug, Clone, Default)]
pub struct ColorReductionPlan {
    /// Slots originales (base 1) conservados como representantes, ordenados ascendentemente.
    pub kept_orig_slots: Vec<usize>,
    /// Mapa de slot original (base 1) -> slot final (base 1, en `1..=kept_orig_slots.len()`).
    pub slot_remap: HashMap<usize, usize>,
    /// Mapa de slot final (base 1) -> lista de `(orig_slot_1based, hex_color)` fusionados en el.
    pub merged_sources: HashMap<usize, Vec<(usize, String)>>,
}

fn srgb_to_linear(c: f64) -> f64 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// Convierte un color hexadecimal `#RRGGBB` / `RRGGBB` al espacio perceptual OKLab `[L, a, b]`.
pub fn hex_to_oklab(hex: &str) -> [f64; 3] {
    let trimmed = hex.trim();
    let body = trimmed.strip_prefix('#').unwrap_or(trimmed);
    if body.len() < 6 {
        return [0.5, 0.0, 0.0];
    }
    let r = u8::from_str_radix(&body[0..2], 16).unwrap_or(128) as f64 / 255.0;
    let g = u8::from_str_radix(&body[2..4], 16).unwrap_or(128) as f64 / 255.0;
    let b = u8::from_str_radix(&body[4..6], 16).unwrap_or(128) as f64 / 255.0;

    let lr = srgb_to_linear(r);
    let lg = srgb_to_linear(g);
    let lb = srgb_to_linear(b);

    let l = 0.4122214708 * lr + 0.5363325363 * lg + 0.0514459929 * lb;
    let m = 0.2119034982 * lr + 0.6806995451 * lg + 0.1073969566 * lb;
    let s = 0.0883024619 * lr + 0.2817188376 * lg + 0.6299787005 * lb;

    let l_ = l.cbrt();
    let m_ = m.cbrt();
    let s_ = s.cbrt();

    [
        0.2104542553 * l_ + 0.7936177850 * m_ - 0.0040720468 * s_,
        1.9779984951 * l_ - 2.4285922050 * m_ + 0.4505937099 * s_,
        0.0259040371 * l_ + 0.7827717662 * m_ - 0.8086757660 * s_,
    ]
}

pub fn oklab_distance_sq(a: [f64; 3], b: [f64; 3]) -> f64 {
    let dl = a[0] - b[0];
    let da = a[1] - b[1];
    let db = a[2] - b[2];
    dl * dl + da * da + db * db
}

/// Calcula la reduccion de colores activos `(orig_slot_1based, hex_color, usage_weight)` hacia `target_slots`.
/// Permite ademas sobreescrituras manuales `orig_slot -> target_head_1based` dentro de `1..=kept.len()`.
pub fn compute_color_reduction(
    active_slots: &[(usize, String, u64)],
    target_slots: usize,
    manual_remap: &HashMap<usize, usize>,
) -> ColorReductionPlan {
    if active_slots.is_empty() {
        return ColorReductionPlan::default();
    }

    let k = target_slots.max(1);
    if active_slots.len() <= k {
        let mut kept_orig_slots = Vec::with_capacity(active_slots.len());
        let mut slot_remap = HashMap::with_capacity(active_slots.len());
        for (idx, (orig_slot, _, _)) in active_slots.iter().enumerate() {
            kept_orig_slots.push(*orig_slot);
            slot_remap.insert(*orig_slot, idx + 1);
        }
        return ColorReductionPlan {
            kept_orig_slots,
            slot_remap,
            merged_sources: HashMap::new(),
        };
    }

    let labs: Vec<[f64; 3]> = active_slots
        .iter()
        .map(|(_, hex, _)| hex_to_oklab(hex))
        .collect();

    // 1. Elegir primer representante: slot con mayor peso de uso (empate: menor indice original).
    let mut selected_indices: Vec<usize> = Vec::with_capacity(k);
    let first = (0..active_slots.len())
        .max_by(|&a, &b| {
            active_slots[a]
                .2
                .cmp(&active_slots[b].2)
                .then_with(|| active_slots[b].0.cmp(&active_slots[a].0))
        })
        .unwrap_or(0);
    selected_indices.push(first);

    // 2. Farthest-point sampling ponderado por log2(weight + 2) en OKLab.
    while selected_indices.len() < k {
        let mut best_idx = None;
        let mut best_score = -1.0f64;
        for i in 0..active_slots.len() {
            if selected_indices.contains(&i) {
                continue;
            }
            let min_dist = selected_indices
                .iter()
                .map(|&rep| oklab_distance_sq(labs[i], labs[rep]))
                .fold(f64::INFINITY, f64::min);
            let weight_factor = ((active_slots[i].2 as f64) + 2.0).log2().max(1.0);
            let score = min_dist * weight_factor;
            if score > best_score {
                best_score = score;
                best_idx = Some(i);
            }
        }
        match best_idx {
            Some(idx) => selected_indices.push(idx),
            None => break,
        }
    }

    // 3. Ordenar representantes por indice original ascendente -> T0..T3 naturales.
    selected_indices.sort_by_key(|&i| active_slots[i].0);

    let kept_orig_slots: Vec<usize> = selected_indices
        .iter()
        .map(|&i| active_slots[i].0)
        .collect();
    let max_head = kept_orig_slots.len();

    let mut slot_remap: HashMap<usize, usize> = HashMap::with_capacity(active_slots.len());
    let mut merged_sources: HashMap<usize, Vec<(usize, String)>> = HashMap::new();

    for (head_idx, &rep_i) in selected_indices.iter().enumerate() {
        slot_remap.insert(active_slots[rep_i].0, head_idx + 1);
    }

    for i in 0..active_slots.len() {
        let (orig_slot, ref hex, _) = active_slots[i];
        if selected_indices.contains(&i) {
            continue;
        }

        let auto_head = selected_indices
            .iter()
            .enumerate()
            .min_by(|(_, &a), (_, &b)| {
                let da = oklab_distance_sq(labs[i], labs[a]);
                let db = oklab_distance_sq(labs[i], labs[b]);
                da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
            })
            .map(|(head_idx, _)| head_idx + 1)
            .unwrap_or(1);

        let chosen_head = manual_remap
            .get(&orig_slot)
            .copied()
            .filter(|&h| h >= 1 && h <= max_head)
            .unwrap_or(auto_head);

        slot_remap.insert(orig_slot, chosen_head);
        merged_sources
            .entry(chosen_head)
            .or_default()
            .push((orig_slot, hex.clone()));
    }

    for list in merged_sources.values_mut() {
        list.sort_by_key(|(orig_slot, _)| *orig_slot);
    }

    ColorReductionPlan {
        kept_orig_slots,
        slot_remap,
        merged_sources,
    }
}
