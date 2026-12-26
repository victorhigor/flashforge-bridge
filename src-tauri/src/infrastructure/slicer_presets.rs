use std::collections::HashSet;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value};

use crate::domain::models::{DetectedSlicerPreset, DetectedSlicersInfo};

const EXCLUDED_META_KEYS: &[&str] = &[
    "from",
    "type",
    "instantiation",
    "inherits",
    "name",
    "setting_id",
    "version",
    "is_custom_defined",
    "compatible_printers",
    "compatible_printers_condition",
    "renamed_from",
    "printer_settings_id",
    "host_type",
    "print_host",
    "flashforge_serial_number",
    "flashforge_check_code",
    "bambu_serial_number",
    "octoprint_apikey",
];

const SENSITIVE_KEY_SUBSTRINGS: &[&str] = &[
    "apikey",
    "password",
    "token",
    "secret",
    "serial_number",
    "printhost",
    "print_host",
];

/// Devuelve las rutas estandar de configuracion de OrcaSlicer y Orca-Flashforge segun el SO.
pub fn default_slicer_config_roots() -> Vec<(&'static str, PathBuf)> {
    let mut roots: Vec<(&'static str, PathBuf)> = Vec::new();

    #[cfg(target_os = "macos")]
    {
        if let Ok(home) = std::env::var("HOME") {
            let base = Path::new(&home).join("Library").join("Application Support");
            roots.push(("OrcaSlicer", base.join("OrcaSlicer")));
            roots.push(("Orca-Flashforge", base.join("Orca-Flashforge")));
        }
    }

    #[cfg(target_os = "windows")]
    {
        if let Ok(appdata) = std::env::var("APPDATA") {
            let base = PathBuf::from(appdata);
            roots.push(("OrcaSlicer", base.join("OrcaSlicer")));
            roots.push(("Orca-Flashforge", base.join("Orca-Flashforge")));
        }
    }

    #[cfg(target_os = "linux")]
    {
        if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
            if !xdg.trim().is_empty() {
                let base = PathBuf::from(xdg);
                roots.push(("OrcaSlicer", base.join("OrcaSlicer")));
                roots.push(("Orca-Flashforge", base.join("Orca-Flashforge")));
            }
        }
        if let Ok(home) = std::env::var("HOME") {
            let base = Path::new(&home).join(".config");
            let flatpak_orca = Path::new(&home)
                .join(".var/app/io.github.softfever.OrcaSlicer/config/OrcaSlicer");
            let candidates = [
                ("OrcaSlicer", base.join("OrcaSlicer")),
                ("Orca-Flashforge", base.join("Orca-Flashforge")),
                ("OrcaSlicer", flatpak_orca),
            ];
            for (name, path) in candidates {
                if !roots.iter().any(|(_, existing)| existing == &path) {
                    roots.push((name, path));
                }
            }
        }
    }

    roots
}

fn infer_printer_id(text: &str) -> Option<String> {
    let upper = text.to_ascii_uppercase();
    if upper.contains("CREATOR 5 PRO") || upper.contains("C5P") || upper.contains("CREATOR5PRO") {
        Some("creator5_pro".to_string())
    } else if upper.contains("CREATOR 5") || upper.contains("FF C5") || upper.contains("CREATOR5") {
        Some("creator5".to_string())
    } else if upper.contains("AD5X") {
        Some("ad5x".to_string())
    } else if upper.contains("ADVENTURER 5M PRO") || upper.contains("AD5M PRO") || upper.contains("AD5MPRO") {
        Some("ad5m_pro".to_string())
    } else if upper.contains("ADVENTURER 5M") || upper.contains("AD5M") {
        Some("ad5m".to_string())
    } else {
        None
    }
}

fn infer_nozzle_diameter(text: &str) -> Option<String> {
    for nozzle in ["0.25", "0.4", "0.6", "0.8"] {
        if text.contains(nozzle) {
            return Some(nozzle.to_string());
        }
    }
    None
}

fn is_excluded_or_sensitive_key(key: &str) -> bool {
    let lower = key.to_ascii_lowercase();
    if EXCLUDED_META_KEYS.contains(&lower.as_str()) {
        return true;
    }
    if lower.starts_with("printhost_") {
        return true;
    }
    SENSITIVE_KEY_SUBSTRINGS
        .iter()
        .any(|needle| lower.contains(needle))
}

/// Filtra metadatos internos y cualquier credencial/dato de red antes de escribir en el `.3mf`.
pub fn sanitize_machine_preset_overrides(raw: &Map<String, Value>) -> Map<String, Value> {
    raw.iter()
        .filter(|(k, _)| !is_excluded_or_sensitive_key(k))
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect()
}

fn collect_user_machine_json_paths(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let user_dir = root.join("user");
    let Ok(profiles) = std::fs::read_dir(user_dir) else {
        return out;
    };
    for profile_entry in profiles.flatten() {
        let machine_dir = profile_entry.path().join("machine");
        let Ok(files) = std::fs::read_dir(machine_dir) else {
            continue;
        };
        for file_entry in files.flatten() {
            let path = file_entry.path();
            if path
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| e.eq_ignore_ascii_case("json"))
                .unwrap_or(false)
                && path.is_file()
            {
                out.push(path);
            }
        }
    }
    out
}

fn read_preset_name(map: &Map<String, Value>, path: &Path) -> Option<String> {
    map.get("name")
        .or_else(|| map.get("printer_settings_id"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
        .or_else(|| {
            path.file_stem()
                .and_then(|s| s.to_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToString::to_string)
        })
}

fn read_active_machine_from_conf(root: &Path, slicer: &str) -> Option<String> {
    let conf_name = format!("{slicer}.conf");
    let conf_path = root.join(conf_name);
    let bytes = std::fs::read(conf_path).ok()?;
    let json: Value = serde_json::from_slice(&bytes).ok()?;
    json.get("presets")?
        .get("machine")?
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
}

/// Detecta slicers instalados y perfiles de maquina a partir de un listado explicito de rutas raiz.
pub fn detect_slicers_from_roots(roots: &[(&str, PathBuf)]) -> DetectedSlicersInfo {
    let mut installed_slicers: Vec<String> = Vec::new();
    let mut seen_slicers: HashSet<String> = HashSet::new();
    let mut presets: Vec<DetectedSlicerPreset> = Vec::new();
    let mut seen_presets: HashSet<(String, String)> = HashSet::new();

    for (slicer, root) in roots {
        if !root.is_dir() {
            continue;
        }
        if seen_slicers.insert((*slicer).to_string()) {
            installed_slicers.push((*slicer).to_string());
        }

        for json_path in collect_user_machine_json_paths(root) {
            let Ok(bytes) = std::fs::read(&json_path) else {
                continue;
            };
            let Ok(map) = serde_json::from_slice::<Map<String, Value>>(&bytes) else {
                continue;
            };
            let Some(name) = read_preset_name(&map, &json_path) else {
                continue;
            };
            let key = ((*slicer).to_string(), name.clone());
            if !seen_presets.insert(key) {
                continue;
            }
            let inherits = map
                .get("inherits")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToString::to_string);
            let combined = format!("{} {}", name, inherits.as_deref().unwrap_or(""));
            let matched_printer_id = infer_printer_id(&combined);
            let matched_nozzle = infer_nozzle_diameter(&combined);

            presets.push(DetectedSlicerPreset {
                id: format!("{slicer}::{name}"),
                slicer: (*slicer).to_string(),
                name,
                inherits,
                is_user_preset: true,
                matched_printer_id,
                matched_nozzle,
            });
        }

        if let Some(active_name) = read_active_machine_from_conf(root, slicer) {
            let key = ((*slicer).to_string(), active_name.clone());
            if seen_presets.insert(key) {
                let matched_printer_id = infer_printer_id(&active_name);
                let matched_nozzle = infer_nozzle_diameter(&active_name);
                presets.push(DetectedSlicerPreset {
                    id: format!("{slicer}::{active_name}"),
                    slicer: (*slicer).to_string(),
                    name: active_name,
                    inherits: None,
                    is_user_preset: false,
                    matched_printer_id,
                    matched_nozzle,
                });
            }
        }
    }

    presets.sort_by(|a, b| {
        b.is_user_preset
            .cmp(&a.is_user_preset)
            .then_with(|| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()))
            .then_with(|| a.slicer.cmp(&b.slicer))
    });

    DetectedSlicersInfo {
        installed_slicers,
        presets,
    }
}

/// Busca unicamente dentro de `user/*/machine/*.json` de las raices descubiertas y devuelve
/// los overrides mecanicos sanitizados para `preset_name`.
pub fn load_sanitized_preset_overrides_from_roots(
    roots: &[(&str, PathBuf)],
    slicer_filter: Option<&str>,
    preset_name: &str,
) -> Map<String, Value> {
    let target = preset_name.trim();
    if target.is_empty() {
        return Map::new();
    }

    for (slicer, root) in roots {
        if let Some(filter) = slicer_filter {
            if !filter.trim().is_empty() && !filter.eq_ignore_ascii_case(slicer) {
                continue;
            }
        }
        if !root.is_dir() {
            continue;
        }
        for json_path in collect_user_machine_json_paths(root) {
            let Ok(bytes) = std::fs::read(&json_path) else {
                continue;
            };
            let Ok(map) = serde_json::from_slice::<Map<String, Value>>(&bytes) else {
                continue;
            };
            if let Some(name) = read_preset_name(&map, &json_path) {
                if name == target {
                    return sanitize_machine_preset_overrides(&map);
                }
            }
        }
    }

    Map::new()
}

/// Detecta slicers instalados y sus presets de maquina en el sistema actual.
pub fn detect_installed_slicers() -> DetectedSlicersInfo {
    let roots = default_slicer_config_roots();
    detect_slicers_from_roots(&roots)
}

/// Carga los overrides sanitizados del preset indicado desde las carpetas estandar del sistema.
pub fn load_sanitized_preset_overrides(
    slicer_filter: Option<&str>,
    preset_name: &str,
) -> Map<String, Value> {
    let roots = default_slicer_config_roots();
    load_sanitized_preset_overrides_from_roots(&roots, slicer_filter, preset_name)
}
