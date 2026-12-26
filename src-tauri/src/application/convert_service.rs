use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::application::color_quantizer::compute_color_reduction;
use crate::application::settings_converter::Creator5SettingsTransformer;
use crate::application::xml_rewriter::QuickXmlModelTransformer;
use crate::domain::errors::ConverterError;
use crate::domain::models::{ConversionOptions, ConversionResult, PlateExportMode};
use crate::domain::ports::{
    ConversionContext, ProfileRepository, SettingsTransformer, ThreeMfArchiveStore,
    TransformedSettings, XmlModelTransformer,
};
use crate::infrastructure::metadata_cache::{CachedThreeMfMetadata, ThreeMfMetadataCache};
use crate::infrastructure::xml_parser::QuickXmlPlateExtractor;

/// Caso de uso de conversion de archivos .3mf hacia Flashforge Creator 5.
pub struct ConvertService<R, A, S, X>
where
    R: ProfileRepository,
    A: ThreeMfArchiveStore,
    S: SettingsTransformer,
    X: XmlModelTransformer,
{
    repo: Arc<R>,
    archive_store: Arc<A>,
    settings_transformer: Arc<S>,
    xml_transformer: Arc<X>,
    metadata_cache: Arc<ThreeMfMetadataCache>,
}

impl<R, A, S> ConvertService<R, A, S, QuickXmlModelTransformer>
where
    R: ProfileRepository,
    A: ThreeMfArchiveStore,
    S: SettingsTransformer,
{
    pub fn new(
        repo: Arc<R>,
        archive_store: Arc<A>,
        settings_transformer: Arc<S>,
        xml_transformer: Arc<QuickXmlModelTransformer>,
        metadata_cache: Arc<ThreeMfMetadataCache>,
    ) -> Self {
        Self {
            repo,
            archive_store,
            settings_transformer,
            xml_transformer,
            metadata_cache,
        }
    }

    fn clean_source_stem(source_path: &Path) -> &str {
        let stem = source_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("modelo");
        [
            "_CREATOR5PRO",
            "_CREATOR5",
            "_AD5MPRO",
            "_AD5M",
            "_AD5X",
        ]
        .iter()
        .find_map(|sfx| stem.strip_suffix(sfx))
        .unwrap_or(stem)
    }

    fn resolve_output_dir(source_path: &Path, output_dir: Option<&str>) -> PathBuf {
        output_dir
            .filter(|d| !d.trim().is_empty())
            .map(PathBuf::from)
            .or_else(|| source_path.parent().map(PathBuf::from))
            .unwrap_or_else(|| PathBuf::from("."))
    }

    pub fn build_output_path(
        source_path: &Path,
        output_dir: Option<&str>,
        file_suffix: &str,
    ) -> PathBuf {
        let clean_stem = Self::clean_source_stem(source_path);
        let out_name = format!("{clean_stem}{file_suffix}.3mf");
        Self::resolve_output_dir(source_path, output_dir).join(out_name)
    }

    pub fn build_split_output_path(
        source_path: &Path,
        output_dir: Option<&str>,
        plate_id: usize,
        file_suffix: &str,
    ) -> PathBuf {
        let clean_stem = Self::clean_source_stem(source_path);
        let out_name = format!("{clean_stem}_P{plate_id}{file_suffix}.3mf");
        Self::resolve_output_dir(source_path, output_dir).join(out_name)
    }

    fn should_strip_entry(name: &str) -> bool {
        if name == "Metadata/cut_information.xml" || name == "Metadata/filament_sequence.json" {
            return true;
        }
        name.starts_with("Metadata/plate_") && name.ends_with(".json")
    }

    fn extract_plate_png_id(name: &str) -> Option<usize> {
        if !name.ends_with(".png") {
            return None;
        }
        for prefix in [
            "Metadata/plate_no_light_",
            "Metadata/plate_",
            "Metadata/top_",
            "Metadata/pick_",
        ] {
            if let Some(rest) = name.strip_prefix(prefix) {
                if let Some(num_str) = rest.strip_suffix(".png") {
                    if let Ok(n) = num_str.parse::<usize>() {
                        return Some(n);
                    }
                }
            }
        }
        None
    }

    fn get_or_load_cached(
        &self,
        source_path: &Path,
    ) -> Result<Arc<CachedThreeMfMetadata>, ConverterError> {
        if let Some(cached) = self.metadata_cache.get(source_path) {
            return Ok(cached);
        }
        let built = Arc::new(QuickXmlPlateExtractor::build_cached_metadata(
            self.archive_store.as_ref(),
            source_path,
        )?);
        self.metadata_cache.insert(source_path, Arc::clone(&built));
        Ok(built)
    }

    pub fn convert_file(
        &self,
        source_path: &Path,
        options: &ConversionOptions,
    ) -> Result<ConversionResult, ConverterError> {
        let cached = self.get_or_load_cached(source_path)?;
        let target_spec = self.repo.get_printer_spec(&options.target_printer_id)?;
        let source_config = &cached.source_config;

        let source_bed = Creator5SettingsTransformer::<R>::parse_bed_bounds(source_config);
        let src_colors =
            Creator5SettingsTransformer::<R>::extract_string_list(source_config, "filament_colour");
        let src_types =
            Creator5SettingsTransformer::<R>::extract_string_list(source_config, "filament_type");
        let src_profiles = Creator5SettingsTransformer::<R>::extract_string_list(
            source_config,
            "filament_settings_id",
        );
        let original_count = src_colors
            .len()
            .max(src_types.len())
            .max(src_profiles.len())
            .max(1);

        let override_color_map: HashMap<usize, String> = options
            .filament_overrides
            .as_deref()
            .unwrap_or(&[])
            .iter()
            .filter_map(|ov| {
                ov.color
                    .as_deref()
                    .and_then(Creator5SettingsTransformer::<R>::normalize_hex_color)
                    .map(|c| (ov.index, c))
            })
            .collect();

        let owned_model_xml;
        let model_xml_bytes: &[u8] = if let Some(ref bytes) = cached.model_xml_bytes {
            bytes.as_slice()
        } else {
            let selected = self
                .archive_store
                .read_selected_entries(source_path, &|name| name == "3D/3dmodel.model")?;
            owned_model_xml = selected
                .into_iter()
                .find(|(k, _)| k == "3D/3dmodel.model")
                .map(|(_, v)| v)
                .ok_or_else(|| ConverterError::InvalidThreeMf("Falta 3D/3dmodel.model".into()))?;
            owned_model_xml.as_slice()
        };

        let all_plate_ids: Vec<usize> = cached
            .model_settings
            .as_ref()
            .filter(|ms| !ms.plates.is_empty())
            .map(|ms| ms.plates.iter().map(|p| p.plater_id).collect())
            .unwrap_or_else(|| vec![1]);

        let available_set: HashSet<usize> = all_plate_ids.iter().copied().collect();
        let effective_plates: Vec<usize> = options
            .selected_plate_ids
            .as_ref()
            .map(|ids| {
                let mut seen = HashSet::new();
                ids.iter()
                    .copied()
                    .filter(|id| available_set.contains(id) && seen.insert(*id))
                    .collect::<Vec<_>>()
            })
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| all_plate_ids.clone());

        let force_disable_support = options
            .designer_overrides
            .as_ref()
            .and_then(|o| o.enable_support)
            == Some(false);

        let write_filtered_archive = |kept_set: Option<&HashSet<usize>>,
                                      out_path: &Path|
         -> Result<(bool, TransformedSettings), ConverterError> {
            let selection = kept_set.map(|set| {
                QuickXmlModelTransformer::compute_plate_filter_selection(
                    &cached.parsed_model_meta,
                    cached.model_settings.as_ref(),
                    set,
                )
            });

            let scan = QuickXmlPlateExtractor::scan_archive_usage_and_supports(
                self.archive_store.as_ref(),
                source_path,
                &cached.parsed_model_meta,
                cached.model_settings.as_ref(),
                Some(model_xml_bytes),
                cached.custom_gcode_bytes(),
                selection.as_ref().map(|s| &s.kept_resource_ids),
                selection.as_ref().map(|s| &s.kept_external_paths),
            );

            // 1. Recorte automatico de filamentos no usados
            let mut active_set: BTreeSet<usize> = scan
                .extruder_weights
                .keys()
                .copied()
                .filter(|&e| e >= 1 && e <= original_count)
                .collect();
            if active_set.is_empty() {
                for s in 1..=original_count {
                    active_set.insert(s);
                }
            }
            let active_list: Vec<usize> = active_set.into_iter().collect();
            let trimmed_unused_count = original_count.saturating_sub(active_list.len());

            // 2. Reduccion perceptual opcional (>4 colores -> 4 cabezales)
            let mut final_active_slots = active_list.clone();
            let mut extruder_remap: HashMap<usize, usize> = HashMap::new();
            let mut merged_sources: HashMap<usize, Vec<(usize, String)>> = HashMap::new();

            if let Some(ref cr) = options.color_reduction {
                let target_k = cr.target_slots.max(1);
                if cr.enabled && active_list.len() > target_k {
                    let weighted: Vec<(usize, String, u64)> = active_list
                        .iter()
                        .map(|&orig_slot| {
                            let base_col = src_colors
                                .get(orig_slot - 1)
                                .filter(|c| !c.trim().is_empty())
                                .cloned()
                                .unwrap_or_else(|| "#FFFFFF".to_string());
                            let eff_col = override_color_map
                                .get(&orig_slot)
                                .cloned()
                                .unwrap_or(base_col);
                            let weight = scan.extruder_weights.get(&orig_slot).copied().unwrap_or(0);
                            (orig_slot, eff_col, weight)
                        })
                        .collect();
                    let plan = compute_color_reduction(&weighted, target_k, &cr.manual_remap);
                    final_active_slots = plan.kept_orig_slots;
                    extruder_remap = plan.slot_remap;
                    merged_sources = plan.merged_sources;
                }
            }

            if extruder_remap.is_empty() && trimmed_unused_count > 0 {
                for (new_idx, &orig_slot) in final_active_slots.iter().enumerate() {
                    extruder_remap.insert(orig_slot, new_idx + 1);
                }
            }

            let needs_remap = extruder_remap.iter().any(|(k, v)| k != v);

            let stripped_entries = vec![
                "Metadata/cut_information.xml".to_string(),
                "Metadata/filament_sequence.json".to_string(),
                "Metadata/plate_*.json".to_string(),
            ];

            let custom_machine_overrides = options
                .custom_printer_preset_name
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(|preset_name| {
                    let overrides =
                        crate::infrastructure::slicer_presets::load_sanitized_preset_overrides(
                            options.custom_printer_preset_slicer.as_deref(),
                            preset_name,
                        );
                    (preset_name.to_string(), overrides)
                });

            let ctx = ConversionContext {
                active_source_slots: Some(final_active_slots),
                extruder_remap: extruder_remap.clone(),
                merged_sources,
                trimmed_unused_count,
                has_painted_supports: scan.has_painted_supports,
                stripped_entries,
                custom_machine_overrides,
            };

            let transformed = self
                .settings_transformer
                .transform_project_settings_with_context(source_config, options, &ctx)?;
            let json_bytes = serde_json::to_vec_pretty(&transformed.config)?;

            let mut replacements: BTreeMap<String, Vec<u8>> = BTreeMap::new();
            replacements.insert("Metadata/project_settings.config".to_string(), json_bytes);

            let (mut new_model_bytes, recentered) =
                self.xml_transformer.rewrite_3dmodel_xml_with_bounds(
                    model_xml_bytes,
                    &cached.parsed_model_meta,
                    cached.model_settings.as_ref(),
                    &cached.instance_world_bounds,
                    source_bed,
                    &target_spec,
                    options.recenter_if_different_bed,
                    kept_set,
                    selection.as_ref(),
                )?;

            if needs_remap {
                let (remapped_model, changed) =
                    QuickXmlModelTransformer::rewrite_mesh_paint_colors(
                        &new_model_bytes,
                        &extruder_remap,
                    )?;
                if changed {
                    new_model_bytes = remapped_model;
                }
            }
            replacements.insert("3D/3dmodel.model".to_string(), new_model_bytes);

            if let Some(ref ms_bytes) = cached.model_settings_bytes {
                let kept_objs = selection.as_ref().map(|s| &s.kept_resource_ids);
                let new_ms_bytes = self.xml_transformer.rewrite_model_settings_xml_filtered(
                    ms_bytes,
                    transformed.enable_support,
                    force_disable_support,
                    transformed.filament_count_final,
                    kept_set,
                    kept_objs,
                    if needs_remap {
                        Some(&extruder_remap)
                    } else {
                        None
                    },
                )?;
                replacements.insert("Metadata/model_settings.config".to_string(), new_ms_bytes);
            }

            if needs_remap {
                let final_colors = Creator5SettingsTransformer::<R>::extract_string_list(
                    &transformed.config,
                    "filament_colour",
                );
                let external_to_check: Option<&HashSet<String>> =
                    selection.as_ref().map(|s| &s.kept_external_paths);

                if let Ok(selected_objs) = self.archive_store.read_selected_entries(
                    source_path,
                    &|name| {
                        if name == "Metadata/custom_gcode_per_layer.xml" {
                            return true;
                        }
                        if name.starts_with("3D/Objects/") && name.ends_with(".model") {
                            return external_to_check
                                .map(|set| set.contains(name))
                                .unwrap_or(true);
                        }
                        false
                    },
                ) {
                    for (entry_name, bytes) in selected_objs {
                        if entry_name == "Metadata/custom_gcode_per_layer.xml" {
                            let (next, changed) =
                                QuickXmlModelTransformer::rewrite_custom_gcode_per_layer_xml(
                                    &bytes,
                                    &extruder_remap,
                                    &final_colors,
                                )?;
                            if changed {
                                replacements.insert(entry_name, next);
                            }
                        } else {
                            let (next, changed) =
                                QuickXmlModelTransformer::rewrite_mesh_paint_colors(
                                    &bytes,
                                    &extruder_remap,
                                )?;
                            if changed {
                                replacements.insert(entry_name, next);
                            }
                        }
                    }
                }
            }

            self.archive_store.copy_and_patch_archive(
                source_path,
                out_path,
                &replacements,
                &|name| {
                    if Self::should_strip_entry(name) {
                        return true;
                    }
                    if let (Some(sel), Some(kset)) = (selection.as_ref(), kept_set) {
                        if name.starts_with("3D/Objects/") && name.ends_with(".model") {
                            return !sel.kept_external_paths.contains(name);
                        }
                        if let Some(png_plate_id) = Self::extract_plate_png_id(name) {
                            if !kset.contains(&png_plate_id)
                                && !sel.kept_thumbnail_paths.contains(name)
                            {
                                return true;
                            }
                        }
                    }
                    false
                },
            )?;

            Ok((recentered, transformed))
        };

        let mut output_paths: Vec<PathBuf> = Vec::new();
        let mut any_recentered = false;
        let mut primary_transformed: Option<TransformedSettings> = None;

        let is_multi_plate_source = all_plate_ids.len() > 1;
        if options.plate_export_mode == PlateExportMode::SplitByPlate && is_multi_plate_source {
            for &pid in &effective_plates {
                let out_path = Self::build_split_output_path(
                    source_path,
                    options.output_dir.as_deref(),
                    pid,
                    &target_spec.file_suffix,
                );
                let mut single_set = HashSet::new();
                single_set.insert(pid);
                let (recentered, tr) = write_filtered_archive(Some(&single_set), &out_path)?;
                if recentered {
                    any_recentered = true;
                }
                if primary_transformed.is_none() {
                    primary_transformed = Some(tr);
                }
                output_paths.push(out_path);
            }
        } else {
            let out_path = Self::build_output_path(
                source_path,
                options.output_dir.as_deref(),
                &target_spec.file_suffix,
            );
            let is_subset = effective_plates.len() < all_plate_ids.len();
            let subset_set: Option<HashSet<usize>> = if is_subset {
                Some(effective_plates.iter().copied().collect())
            } else {
                None
            };
            let (recentered, tr) = write_filtered_archive(subset_set.as_ref(), &out_path)?;
            any_recentered = recentered;
            primary_transformed = Some(tr);
            output_paths.push(out_path);
        }

        let transformed = primary_transformed
            .ok_or_else(|| ConverterError::InvalidThreeMf("No plates selected to convert".into()))?;

        let primary_path = output_paths
            .first()
            .cloned()
            .unwrap_or_else(|| Self::build_output_path(source_path, options.output_dir.as_deref(), &target_spec.file_suffix));

        let output_file_name = primary_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("salida_CREATOR5.3mf")
            .to_string();

        Ok(ConversionResult {
            source_path: source_path.to_string_lossy().to_string(),
            output_path: primary_path.to_string_lossy().to_string(),
            output_file_name,
            output_paths: output_paths
                .into_iter()
                .map(|p| p.to_string_lossy().to_string())
                .collect(),
            exported_plate_count: effective_plates.len(),
            target_printer_name: target_spec.name,
            nozzle_diameter: options.nozzle_diameter.clone(),
            applied_process_profile: transformed.applied_process_profile,
            filament_count_final: transformed.filament_count_final,
            preserved_settings_count: transformed.preserved_settings_count,
            recentered: any_recentered,
            warnings: transformed.warnings,
            report: transformed.report,
        })
    }
}
