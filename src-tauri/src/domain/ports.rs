use std::collections::{BTreeMap, HashMap};
use std::path::Path;

use serde_json::{Map, Value};

use crate::domain::errors::ConverterError;
use crate::domain::models::{
    BedBounds, ConversionOptions, ConversionReport, ConversionWarning, FilamentBrand, PlateInfo,
    PlateMeshPayload, PrinterProfileInfo, PrinterProfileSpec, ResolvedFilamentProfile,
    ResolvedProcessProfile,
};

/// Repositorio abstracto de perfiles de impresoras, procesos y filamentos.
pub trait ProfileRepository: Send + Sync {
    fn catalog(&self) -> PrinterProfileInfo;
    fn get_printer_spec(&self, printer_id: &str) -> Result<PrinterProfileSpec, ConverterError>;
    fn get_machine_profile(
        &self,
        printer_id: &str,
        nozzle: &str,
    ) -> Result<Map<String, Value>, ConverterError>;
    fn find_closest_process_profile(
        &self,
        printer_id: &str,
        nozzle: &str,
        target_layer_height: f64,
    ) -> Result<ResolvedProcessProfile, ConverterError>;
    fn resolve_filament_profile(
        &self,
        printer_id: &str,
        nozzle: &str,
        brand: FilamentBrand,
        material_type: &str,
        source_profile_name: &str,
    ) -> Result<ResolvedFilamentProfile, ConverterError>;
}

/// Almacen de lectura y escritura de contenedores .3mf (ZIP).
pub trait ThreeMfArchiveStore: Send + Sync {
    fn read_archive(&self, path: &Path) -> Result<BTreeMap<String, Vec<u8>>, ConverterError>;
    fn write_archive(
        &self,
        path: &Path,
        entries: &BTreeMap<String, Vec<u8>>,
    ) -> Result<(), ConverterError>;
    fn read_selected_entries(
        &self,
        path: &Path,
        predicate: &(dyn Fn(&str) -> bool + Sync),
    ) -> Result<BTreeMap<String, Vec<u8>>, ConverterError>;
    fn copy_and_patch_archive(
        &self,
        source_path: &Path,
        output_path: &Path,
        replacements: &BTreeMap<String, Vec<u8>>,
        remove_predicate: &(dyn Fn(&str) -> bool + Sync),
    ) -> Result<(), ConverterError>;
}

/// Contexto adicional calculado al escanear el archivo .3mf antes de transformar los ajustes.
#[derive(Debug, Clone, Default)]
pub struct ConversionContext {
    /// Slots originales (base 1) que permanecen activos tras recorte y/o reduccion de colores.
    pub active_source_slots: Option<Vec<usize>>,
    /// Mapa de extrusor original (base 1) -> extrusor final (base 1).
    pub extruder_remap: HashMap<usize, usize>,
    /// Mapa de slot final (base 1) -> lista de `(orig_slot_1based, hex_color)` fusionados.
    pub merged_sources: HashMap<usize, Vec<(usize, String)>>,
    pub trimmed_unused_count: usize,
    pub has_painted_supports: bool,
    pub stripped_entries: Vec<String>,
    /// Preset personalizado del slicer: `(nombre_exacto_preset, overrides_sanitizados)`.
    pub custom_machine_overrides: Option<(String, Map<String, Value>)>,
}

/// Resultado de transformar `Metadata/project_settings.config`.
#[derive(Debug, Clone)]
pub struct TransformedSettings {
    pub config: Map<String, Value>,
    pub applied_process_profile: String,
    pub filament_count_final: usize,
    pub preserved_settings_count: usize,
    pub enable_support: bool,
    pub warnings: Vec<ConversionWarning>,
    pub report: ConversionReport,
}

/// Transformador de configuracion JSON del proyecto.
pub trait SettingsTransformer: Send + Sync {
    fn transform_project_settings(
        &self,
        source_config: &Map<String, Value>,
        options: &ConversionOptions,
    ) -> Result<TransformedSettings, ConverterError>;

    fn transform_project_settings_with_context(
        &self,
        source_config: &Map<String, Value>,
        options: &ConversionOptions,
        _ctx: &ConversionContext,
    ) -> Result<TransformedSettings, ConverterError> {
        self.transform_project_settings(source_config, options)
    }
}

/// Transformador de archivos XML del proyecto (`3dmodel.model` y `model_settings.config`).
pub trait XmlModelTransformer: Send + Sync {
    fn rewrite_3dmodel_xml(
        &self,
        entries: &BTreeMap<String, Vec<u8>>,
        source_bed: BedBounds,
        target_spec: &PrinterProfileSpec,
        recenter_if_different_bed: bool,
    ) -> Result<(Vec<u8>, bool), ConverterError>;

    fn rewrite_model_settings_xml(
        &self,
        xml_bytes: &[u8],
        enable_support: bool,
        filament_slot_count: usize,
    ) -> Result<Vec<u8>, ConverterError>;
}

/// Datos estructurales extraidos del modelo 3MF para inspeccion.
#[derive(Debug, Clone)]
pub struct ParsedModelMetadata {
    pub title: String,
    pub designer: String,
    pub plates: Vec<PlateInfo>,
}

/// Extractor de metadatos de placas, dimensiones y mallas 3D.
pub trait PlateMeshExtractor: Send + Sync {
    fn extract_plates_and_metadata(
        &self,
        entries: &BTreeMap<String, Vec<u8>>,
        source_bed: BedBounds,
        target_spec: &PrinterProfileSpec,
        recenter_if_different_bed: bool,
    ) -> Result<ParsedModelMetadata, ConverterError>;

    fn extract_plate_mesh(
        &self,
        entries: &BTreeMap<String, Vec<u8>>,
        plate_id: usize,
        source_bed: BedBounds,
        target_spec: &PrinterProfileSpec,
        filament_colors: &[String],
        recenter_if_different_bed: bool,
    ) -> Result<PlateMeshPayload, ConverterError>;
}

/// Operaciones del sistema operativo para mostrar o abrir archivos convertidos.
pub trait SystemOpener: Send + Sync {
    fn reveal_in_file_manager(&self, path: &Path) -> Result<(), ConverterError>;
    fn open_in_slicer(&self, path: &Path) -> Result<(), ConverterError>;
}
