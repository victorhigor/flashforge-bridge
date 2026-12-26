export type BedType = "textured_pei" | "smooth_pei" | "cool_plate";
export type FilamentBrand = "generic" | "flashforge";
export type SpeedMode = "designer" | "printer_profile";
export type WarningLevel = "info" | "warning" | "error";
export type CameraPreset = "perspective" | "top" | "front";
export type PlateExportMode = "single_file" | "split_by_plate";
export type ReportCategory = "preserved" | "mapped" | "adjusted" | "discarded";

export interface ColorReductionConfig {
  enabled: boolean;
  targetSlots: number;
  manualRemap: Record<number, number>;
}

export interface DesignerOverrides {
  layerHeight?: string;
  wallLoops?: string;
  sparseInfillDensity?: string;
  sparseInfillPattern?: string;
  enableSupport?: boolean;
  supportType?: string;
  brimType?: string;
}

export interface FilamentOverride {
  color?: string;
  material?: string;
}

export interface FilamentOverridePayload {
  index: number;
  color?: string;
  material?: string;
}

export interface DetectedSlicerPreset {
  id: string;
  slicer: string;
  name: string;
  inherits?: string;
  isUserPreset: boolean;
  matchedPrinterId?: string;
  matchedNozzle?: string;
}

export interface DetectedSlicersInfo {
  installedSlicers: string[];
  presets: DetectedSlicerPreset[];
}

export interface ConversionOptions {
  targetPrinterId: string;
  nozzleDiameter: string;
  bedType: BedType;
  filamentBrand: FilamentBrand;
  recenterIfDifferentBed: boolean;
  outputDir: string | null;
  selectedPlateIds?: number[];
  plateExportMode?: PlateExportMode;
  designerOverrides?: DesignerOverrides;
  filamentOverrides?: FilamentOverridePayload[];
  speedMode?: SpeedMode;
  colorReduction?: ColorReductionConfig;
  customPrinterPresetName?: string;
  customPrinterPresetSlicer?: string;
}

export interface ConversionWarning {
  level: WarningLevel;
  code: string;
  message: string;
  params?: Record<string, string>;
}

export interface FilamentInfo {
  index: number;
  color: string;
  material: string;
  sourceProfile: string;
  mappedProfile: string;
  nozzleTemp: string | null;
  bedTemp: string | null;
  usedInModel: boolean;
  usageWeight: number;
}

export interface DesignerSettingsSummary {
  layerHeight: string;
  initialLayerHeight: string;
  wallLoops: string;
  sparseInfillDensity: string;
  sparseInfillPattern: string;
  enableSupport: boolean;
  supportType: string;
  supportStyle: string;
  brimType: string;
  seamsOrIroning: string;
  preservedOverrideCount: number;
}

export interface PlateDimensions {
  widthMm: number;
  depthMm: number;
  heightMm: number;
  marginXMm: number;
  marginYMm: number;
  fitsBed: boolean;
}

export interface PlateInfo {
  plateId: number;
  name: string;
  objectCount: number;
  thumbnailDataUrl: string | null;
  dimensions: PlateDimensions;
  objectIds: string[];
}

export interface InspectResult {
  filePath: string;
  fileName: string;
  fileSizeBytes: number;
  modelTitle: string;
  designer: string;
  sourcePrinter: string;
  sourceNozzle: string;
  sourceBedSize: [number, number];
  filaments: FilamentInfo[];
  plates: PlateInfo[];
  designerSettings: DesignerSettingsSummary;
  warnings: ConversionWarning[];
  hasMultiColorOverflow: boolean;
  hasPaintedSupports: boolean;
  hasCustomSpeeds: boolean;
  suggestedFourColorMap: Record<number, number>;
}

export interface MeshPartData {
  partName: string;
  colorHex: string;
  extruderIndex: number;
  positions: Float32Array;
  indices: Uint32Array;
}

export interface PlateMeshPayload {
  plateId: number;
  dimensions: PlateDimensions;
  bedSize: [number, number, number];
  isSimplified: boolean;
  originalTriangleCount: number;
  renderedTriangleCount: number;
  parts: MeshPartData[];
}

export interface MergedSourceColor {
  originalIndex: number;
  color: string;
}

export interface LoadSheetEntry {
  headLabel: string;
  slotIndex: number;
  color: string;
  material: string;
  mappedProfile: string;
  nozzleTemp: string;
  bedTemp: string;
  isUsed: boolean;
  mergedFromSlots: MergedSourceColor[];
}

export interface ReportEntry {
  category: ReportCategory;
  key: string;
  detail: string;
}

export interface ConversionReport {
  loadSheet: LoadSheetEntry[];
  entries: ReportEntry[];
  trimmedUnusedFilaments: number;
  mergedColorCount: number;
  primeTowerDisabled: boolean;
  paintedSupportsEnabled: boolean;
  clampedTemperatures: number;
  speedMode: SpeedMode;
}

export interface ConversionResult {
  sourcePath: string;
  outputPath: string;
  outputFileName: string;
  outputPaths: string[];
  exportedPlateCount: number;
  targetPrinterName: string;
  nozzleDiameter: string;
  appliedProcessProfile: string;
  filamentCountFinal: number;
  preservedSettingsCount: number;
  recentered: boolean;
  warnings: ConversionWarning[];
  report: ConversionReport;
}

export interface BedOptionInfo {
  id: BedType;
  label: string;
  slicerName: string;
}

export interface PrinterProfileSpec {
  id: string;
  name: string;
  displayOrder: number;
  fileSuffix: string;
  bedWidth: number;
  bedDepth: number;
  bedHeight: number;
  bedOriginX: number;
  bedOriginY: number;
  physicalExtruders: number;
  minFilamentSlots: number;
  supportsMultiColorHardware: boolean;
  plateSpacingMm: number;
  nozzles: string[];
  supportedMaterials: string[];
  maxNozzleTemp: number;
  maxBedTemp: number;
}

export interface PrinterProfileInfo {
  printers: PrinterProfileSpec[];
  bedTypes: BedOptionInfo[];
}

export type QueueItemStatus = "pending" | "converting" | "done" | "error";

export interface QueueItem {
  id: string;
  filePath: string;
  status: QueueItemStatus;
  inspect: InspectResult;
  selectedPlateIds: number[];
  plateExportMode: PlateExportMode;
  designerOverrides: DesignerOverrides;
  filamentOverrides: Record<number, FilamentOverride>;
  fitToFourColors: boolean;
  colorReductionMap: Record<number, number>;
  result?: ConversionResult;
  errorMessage?: string;
}

export interface BusyState {
  kind: "inspecting" | "converting" | "refreshing";
  title: string;
  fileName?: string;
  subtitle?: string;
  current?: number;
  total?: number;
}

export type UpdateStatus =
  | "idle"
  | "checking"
  | "available"
  | "downloading"
  | "installing"
  | "error";

export interface UpdateState {
  status: UpdateStatus;
  version?: string;
  notes?: string;
  progressPercent?: number;
  downloadedBytes?: number;
  totalBytes?: number;
  errorMessage?: string;
  dismissed?: boolean;
}
