import React from "react";
import {
  CheckCircle2,
  ClipboardList,
  ExternalLink,
  FolderSearch,
  Play,
  RefreshCw,
  RotateCcw,
  Upload,
} from "lucide-react";
import { useI18n } from "../../i18n/I18nContext";
import { Badge } from "../atoms/Badge";
import { Button } from "../atoms/Button";
import { SelectControl } from "../atoms/SelectControl";
import { Spinner } from "../atoms/Spinner";
import { ToggleSwitch } from "../atoms/ToggleSwitch";
import { DesignerSummaryGrid } from "../molecules/DesignerSummaryGrid";
import { FilamentChip } from "../molecules/FilamentChip";
import { SettingRow } from "../molecules/SettingRow";
import { WarningBanner } from "../molecules/WarningBanner";
import type {
  BedType,
  ConversionOptions,
  DesignerOverrides,
  DetectedSlicersInfo,
  FilamentBrand,
  FilamentOverride,
  PlateInfo,
  PrinterProfileInfo,
  QueueItem,
  SpeedMode,
} from "../../types/converter";

interface InspectorPanelProps {
  item: QueueItem;
  activePlate: PlateInfo | undefined;
  catalog: PrinterProfileInfo | null;
  slicerInfo: DetectedSlicersInfo | null;
  refreshingSlicers: boolean;
  options: ConversionOptions;
  onRefreshSlicerPresets: () => void;
  onChangeOptions: (patch: Partial<ConversionOptions>) => void;
  onChangeItemOverrides: (patch: Partial<DesignerOverrides>) => void;
  onResetItemOverrides: () => void;
  onChangeFilamentOverride: (
    slotIndex: number,
    patch: Partial<FilamentOverride>
  ) => void;
  onResetFilamentOverrides: () => void;
  onToggleFitToFourColors: (enabled: boolean) => void;
  onChangeColorReductionTarget: (origSlot: number, targetHead: number) => void;
  onOpenReport: () => void;
  onConvertCurrent: () => void;
  onPickAnotherFile: () => void;
  onRevealInFileManager: (path: string) => void;
  onOpenInSlicer: (path: string) => void;
}

export const InspectorPanel: React.FC<InspectorPanelProps> = ({
  item,
  activePlate,
  catalog,
  slicerInfo,
  refreshingSlicers,
  options,
  onRefreshSlicerPresets,
  onChangeOptions,
  onChangeItemOverrides,
  onResetItemOverrides,
  onChangeFilamentOverride,
  onResetFilamentOverrides,
  onToggleFitToFourColors,
  onChangeColorReductionTarget,
  onOpenReport,
  onConvertCurrent,
  onPickAnotherFile,
  onRevealInFileManager,
  onOpenInSlicer,
}) => {
  const { t } = useI18n();
  const { inspect, status, result, errorMessage } = item;
  const dims = activePlate?.dimensions;
  const rawMinMargin = dims ? Math.min(dims.marginXMm, dims.marginYMm) : 0;
  const minMargin = Number.isFinite(rawMinMargin)
    ? rawMinMargin.toFixed(1)
    : "0.0";

  const plateDisplayName = activePlate
    ? /^Plate \d+$/i.test(activePlate.name)
      ? t("plates.plateNumber", { number: activePlate.plateId })
      : activePlate.name
    : t("plates.plateNumber", { number: 1 });

  const printerSpec =
    catalog?.printers.find((p) => p.id === options.targetPrinterId) ??
    catalog?.printers[0];

  const printerName = printerSpec?.name ?? "Flashforge Creator 5";
  const shortPrinterName = printerName.replace(/^Flashforge\s+/i, "");

  const printerOptions = (
    catalog?.printers ?? [
      {
        id: "creator5",
        name: "Flashforge Creator 5",
      },
    ]
  ).map((p) => ({
    value: p.id,
    label: p.name.replace(/^Flashforge\s+/i, ""),
  }));

  const nozzleOptions = (
    printerSpec?.nozzles ?? ["0.25", "0.4", "0.6", "0.8"]
  ).map((n) => ({
    value: n,
    label: `${n} mm`,
  }));

  const bedIds: BedType[] = ["textured_pei", "smooth_pei", "cool_plate"];
  const bedOptions = (
    catalog?.bedTypes ?? bedIds.map((id) => ({ id, label: id, slicerName: "" }))
  ).map((b) => {
    const key = `bedTypes.${b.id}`;
    const translated = t(key);
    return {
      value: b.id,
      label: translated === key ? b.label : translated,
    };
  });

  const brandOptions = [
    { value: "generic", label: t("inspector.filamentBrandGeneric") },
    { value: "flashforge", label: t("inspector.filamentBrandFlashforge") },
  ];

  const isConverting = status === "converting";
  const supportsMultiColor = printerSpec?.supportsMultiColorHardware ?? true;

  const speedOptions = [
    { value: "designer", label: t("inspector.speedModeDesigner") },
    { value: "printer_profile", label: t("inspector.speedModePrinter") },
  ];

  const activeSpeedMode: SpeedMode = options.speedMode ?? "designer";

  const slicerPresetOptions = (() => {
    const out: Array<{ value: string; label: string }> = [
      { value: "", label: t("inspector.slicerPresetDefault") },
    ];
    if (!slicerInfo || slicerInfo.presets.length === 0) return out;

    const matching: typeof slicerInfo.presets = [];
    const others: typeof slicerInfo.presets = [];
    for (const p of slicerInfo.presets) {
      const printerMatches =
        !p.matchedPrinterId || p.matchedPrinterId === options.targetPrinterId;
      const nozzleMatches =
        !p.matchedNozzle || p.matchedNozzle === options.nozzleDiameter;
      if (printerMatches && nozzleMatches) {
        matching.push(p);
      } else {
        others.push(p);
      }
    }
    for (const p of matching) {
      out.push({
        value: `${p.slicer}::${p.name}`,
        label: `${p.name} (${p.slicer})`,
      });
    }
    for (const p of others) {
      out.push({
        value: `${p.slicer}::${p.name}`,
        label: `${p.name} (${p.slicer}) ${t("inspector.slicerPresetOtherSuffix")}`,
      });
    }
    return out;
  })();

  const selectedSlicerPresetValue = options.customPrinterPresetName
    ? `${options.customPrinterPresetSlicer ?? ""}::${options.customPrinterPresetName}`
    : "";
  const resolvedSelectedPresetValue = slicerPresetOptions.some(
    (o) => o.value === selectedSlicerPresetValue
  )
    ? selectedSlicerPresetValue
    : slicerPresetOptions.find((o) =>
        options.customPrinterPresetName
          ? o.value.endsWith(`::${options.customPrinterPresetName}`)
          : false
      )?.value ?? "";
  const selectedSlicerPresetLabel = slicerPresetOptions.find(
    (o) => o.value === resolvedSelectedPresetValue
  )?.label;
  const suggestedMap = inspect.suggestedFourColorMap ?? {};
  const hasSuggestedReduction =
    inspect.filaments.length > 4 && Object.keys(suggestedMap).length > 0;

  const reductionRepsByHead = new Map<number, number>();
  const reductionHeadLabels: Array<{ headIndex: number; label: string }> = [];
  if (item.fitToFourColors && hasSuggestedReduction) {
    for (let h = 1; h <= 4; h++) {
      let bestSlot: number | null = null;
      let bestWeight = -1;
      for (const f of inspect.filaments) {
        if (suggestedMap[f.index] === h && f.usageWeight > bestWeight) {
          bestWeight = f.usageWeight;
          bestSlot = f.index;
        }
      }
      if (bestSlot !== null) {
        reductionRepsByHead.set(h, bestSlot);
        const fInfo = inspect.filaments.find((f) => f.index === bestSlot);
        const hex =
          item.filamentOverrides[bestSlot]?.color ?? fInfo?.color ?? "#FFFFFF";
        reductionHeadLabels.push({
          headIndex: h,
          label: `T${h - 1} (${hex.slice(0, 7)})`,
        });
      }
    }
  }

  return (
    <aside className="flex h-full w-full flex-col gap-4 overflow-y-auto border-r border-[#252a36] bg-[#0e1015] p-5 lg:w-[370px] lg:shrink-0">
      <div>
        <div className="flex items-center justify-between gap-2">
          <Badge tone="accent" className="shrink-0">
            {t("inspector.previewBadge")}
          </Badge>
          <span className="min-w-0 truncate text-right text-[11px] text-[#64748b]">
            {t("inspector.sourceLabel", {
              printer: inspect.sourcePrinter,
              nozzle: inspect.sourceNozzle,
            })}
          </span>
        </div>

        <h1 className="mt-2.5 break-words text-xl font-bold leading-snug text-[#f1f5f9]">
          {inspect.modelTitle}
        </h1>
        <p className="mt-0.5 break-words text-xs text-[#94a3b8]">
          {t("inspector.designerLabel", {
            designer: inspect.designer,
            fileName: inspect.fileName,
          })}
        </p>

        {dims && (
          <div className="mt-3 flex items-start gap-2 text-xs leading-relaxed">
            <span
              className={`mt-1.5 h-2 w-2 shrink-0 rounded-full ${
                dims.fitsBed ? "bg-[#34d399]" : "bg-[#f87171]"
              }`}
            />
            <span className={dims.fitsBed ? "text-[#cbd5e1]" : "text-[#fca5a5]"}>
              {dims.fitsBed
                ? t("inspector.fitsBed", {
                    plateName: plateDisplayName,
                    printer: shortPrinterName,
                    margin: minMargin,
                  })
                : t("inspector.exceedsBed", {
                    plateName: plateDisplayName,
                    printer: shortPrinterName,
                    width: dims.widthMm.toFixed(1),
                    depth: dims.depthMm.toFixed(1),
                    height: dims.heightMm.toFixed(1),
                  })}
            </span>
          </div>
        )}
      </div>

      <Button
        size="lg"
        className="w-full"
        disabled={isConverting}
        onClick={onConvertCurrent}
      >
        {isConverting ? (
          <>
            <Spinner size="sm" ariaLabel={t("viewport.loadingAria")} />
            {t("inspector.convertingButton", { printer: shortPrinterName })}
          </>
        ) : (
          <>
            <Play className="h-4 w-4 fill-current" />
            {t("inspector.convertButton", { printer: shortPrinterName })}
          </>
        )}
      </Button>

      {result && status === "done" && (
        <div className="rounded-xl border border-[#34d399]/35 bg-[#34d399]/10 p-3">
          <div className="flex min-w-0 items-center gap-2 text-xs font-semibold text-[#34d399]">
            <CheckCircle2 className="h-4 w-4 shrink-0" />
            <span className="min-w-0 break-words">
              {result.outputPaths.length > 1
                ? t("inspector.conversionDoneSplitTitle", {
                    count: result.outputPaths.length,
                  })
                : t("inspector.conversionDoneTitle", {
                    fileName: result.outputFileName,
                  })}
            </span>
          </div>
          <p className="mt-1 break-words text-[11px] text-[#c7efe0]">
            {t("inspector.conversionDoneSummary", {
              profile: result.appliedProcessProfile,
              filaments: result.filamentCountFinal,
              settings: result.preservedSettingsCount,
            })}
            {result.recentered ? t("inspector.recenteredTag") : ""}
          </p>
          {result.outputPaths.length > 1 && (
            <div className="mt-1.5 flex flex-wrap gap-1">
              {result.outputPaths.map((p) => {
                const name = p.split(/[/\\]/).pop() ?? p;
                return (
                  <span
                    key={p}
                    className="max-w-full break-all rounded bg-[#0b0c10]/60 px-1.5 py-0.5 text-[10px] text-[#a7f3d0]"
                  >
                    {name}
                  </span>
                );
              })}
            </div>
          )}
          <div className="mt-2.5 flex gap-2">
            <Button
              variant="secondary"
              size="sm"
              className="flex-1"
              onClick={() => onRevealInFileManager(result.outputPath)}
            >
              <FolderSearch className="h-3.5 w-3.5" />
              {t("inspector.showInFolder")}
            </Button>
            <Button
              variant="primary"
              size="sm"
              className="flex-1"
              onClick={() => onOpenInSlicer(result.outputPath)}
            >
              <ExternalLink className="h-3.5 w-3.5" />
              {t("inspector.openInSlicer")}
            </Button>
          </div>
          <Button
            variant="ghost"
            size="sm"
            className="mt-1.5 w-full justify-center text-[#a7f3d0] hover:bg-[#34d399]/15"
            onClick={onOpenReport}
          >
            <ClipboardList className="h-3.5 w-3.5" />
            {t("inspector.viewReportButton")}
          </Button>
        </div>
      )}

      {errorMessage && status === "error" && (
        <WarningBanner
          warning={{
            level: "error",
            code: "CONVERSION_ERROR",
            message: errorMessage,
          }}
        />
      )}

      <div className="shrink-0 overflow-x-hidden rounded-xl border border-[#252a36] bg-[#111319] px-3.5 py-1">
        <SettingRow
          label={t("inspector.printerLabel")}
          control={
            <SelectControl
              ariaLabel={t("inspector.printerLabel")}
              value={options.targetPrinterId}
              options={printerOptions}
              onChange={(val) => onChangeOptions({ targetPrinterId: val })}
            />
          }
        />
        <SettingRow
          label={t("inspector.nozzleLabel")}
          control={
            <SelectControl
              ariaLabel={t("inspector.nozzleLabel")}
              value={options.nozzleDiameter}
              options={nozzleOptions}
              onChange={(val) => onChangeOptions({ nozzleDiameter: val })}
            />
          }
        />
        {slicerInfo && slicerInfo.presets.length > 0 && (
          <SettingRow
            stacked
            label={t("inspector.slicerPresetLabel")}
            headerAction={
              <button
                type="button"
                onClick={onRefreshSlicerPresets}
                disabled={refreshingSlicers}
                title={t("inspector.slicerPresetRefreshTooltip")}
                aria-label={t("inspector.slicerPresetRefreshTooltip")}
                className="cursor-pointer rounded-md border border-[#252a36] bg-[#0e1015] p-1 text-[#94a3b8] transition-colors hover:border-[#38bdf8]/50 hover:text-[#f1f5f9] disabled:opacity-50"
              >
                <RefreshCw
                  className={`h-3.5 w-3.5 ${refreshingSlicers ? "animate-spin text-[#38bdf8]" : ""}`}
                />
              </button>
            }
            hint={
              options.customPrinterPresetName
                ? t("inspector.slicerPresetHint")
                : undefined
            }
            control={
              <SelectControl
                className="w-full"
                ariaLabel={t("inspector.slicerPresetLabel")}
                title={selectedSlicerPresetLabel}
                value={resolvedSelectedPresetValue}
                options={slicerPresetOptions}
                onChange={(val) => {
                  if (!val) {
                    onChangeOptions({
                      customPrinterPresetName: undefined,
                      customPrinterPresetSlicer: undefined,
                    });
                    return;
                  }
                  const sep = val.indexOf("::");
                  const slicer = sep >= 0 ? val.slice(0, sep) : undefined;
                  const name = sep >= 0 ? val.slice(sep + 2) : val;
                  onChangeOptions({
                    customPrinterPresetName: name,
                    customPrinterPresetSlicer: slicer || undefined,
                  });
                }}
              />
            }
          />
        )}
        <SettingRow
          label={t("inspector.bedSurfaceLabel")}
          control={
            <SelectControl
              ariaLabel={t("inspector.bedSurfaceLabel")}
              value={options.bedType}
              options={bedOptions}
              onChange={(val) => onChangeOptions({ bedType: val as BedType })}
            />
          }
        />
        <SettingRow
          label={t("inspector.filamentProfileLabel")}
          control={
            <SelectControl
              ariaLabel={t("inspector.filamentProfileLabel")}
              value={options.filamentBrand}
              options={brandOptions}
              onChange={(val) =>
                onChangeOptions({ filamentBrand: val as FilamentBrand })
              }
            />
          }
        />
        <SettingRow
          label={t("inspector.speedModeLabel")}
          hint={
            inspect.hasCustomSpeeds
              ? t("inspector.speedModeCustomHint")
              : undefined
          }
          control={
            <SelectControl
              ariaLabel={t("inspector.speedModeLabel")}
              value={activeSpeedMode}
              options={speedOptions}
              onChange={(val) =>
                onChangeOptions({ speedMode: val as SpeedMode })
              }
            />
          }
        />
        <SettingRow
          label={t("inspector.recenterLabel")}
          hint={t("inspector.recenterHint")}
          control={
            <ToggleSwitch
              ariaLabel={t("inspector.recenterLabel")}
              checked={options.recenterIfDifferentBed}
              onChange={(checked) =>
                onChangeOptions({ recenterIfDifferentBed: checked })
              }
            />
          }
        />
      </div>

      <div>
        <div className="mb-2 flex flex-wrap items-center justify-between gap-x-2 gap-y-1.5">
          <span className="whitespace-nowrap text-xs font-semibold text-[#f1f5f9]">
            {t("inspector.colorsHeading", { count: inspect.filaments.length })}
          </span>
          <div className="flex flex-wrap items-center gap-1.5">
            {Object.values(item.filamentOverrides).some(
              (ov) => ov.color !== undefined || ov.material !== undefined
            ) && (
              <button
                type="button"
                onClick={onResetFilamentOverrides}
                className="inline-flex cursor-pointer items-center gap-1 rounded-md px-1.5 py-0.5 text-[11px] font-medium text-[#38bdf8] transition-colors hover:bg-[#171a22]"
              >
                <RotateCcw className="h-3 w-3" />
                {t("inspector.resetFilamentsButton")}
              </button>
            )}
            {supportsMultiColor &&
              inspect.hasMultiColorOverflow &&
              !item.fitToFourColors && (
                <Badge tone="accent" className="px-2 text-[11px]">
                  {t("inspector.filamentChangeBadge")}
                </Badge>
              )}
            {!supportsMultiColor && inspect.filaments.length > 1 && (
              <Badge tone="warning" className="px-2 text-[11px]">
                {t("inspector.singleExtruderBadge")}
              </Badge>
            )}
          </div>
        </div>
        {hasSuggestedReduction && (
          <div className="mb-2 flex items-center justify-between gap-2 rounded-lg border border-[#252a36] bg-[#111319] px-3 py-2">
            <div className="min-w-0 flex-1">
              <div className="break-words text-[11px] font-semibold text-[#f1f5f9]">
                {t("inspector.fitToFourLabel")}
              </div>
              <div className="break-words text-[10px] text-[#94a3b8]">
                {t("inspector.fitToFourHint")}
              </div>
            </div>
            <ToggleSwitch
              ariaLabel={t("inspector.fitToFourLabel")}
              checked={item.fitToFourColors}
              onChange={onToggleFitToFourColors}
            />
          </div>
        )}
        <div className="flex flex-col gap-1.5">
          {inspect.filaments.map((f) => {
            const targetHead =
              item.fitToFourColors && hasSuggestedReduction
                ? (item.colorReductionMap[f.index] ?? suggestedMap[f.index])
                : undefined;
            const isRep =
              targetHead !== undefined &&
              reductionRepsByHead.get(targetHead) === f.index;

            return (
              <FilamentChip
                key={f.index}
                filament={f}
                isVirtualChangeSlot={supportsMultiColor && f.index > 4}
                override={item.filamentOverrides[f.index]}
                availableMaterials={printerSpec?.supportedMaterials}
                reductionTargetHead={targetHead}
                isReductionRepresentative={isRep}
                reductionHeadLabels={reductionHeadLabels}
                onChangeReductionTarget={(head) =>
                  onChangeColorReductionTarget(f.index, head)
                }
                onChangeColor={(hex) =>
                  onChangeFilamentOverride(f.index, { color: hex })
                }
                onChangeMaterial={(material) =>
                  onChangeFilamentOverride(f.index, { material })
                }
              />
            );
          })}
        </div>
      </div>

      <div>
        <div className="mb-2 flex items-center justify-between gap-2">
          <span className="text-xs font-semibold text-[#f1f5f9]">
            {t("inspector.designerSettingsHeading")}
          </span>
          {Object.values(item.designerOverrides).some(
            (v) => v !== undefined
          ) && (
            <button
              type="button"
              onClick={onResetItemOverrides}
              className="inline-flex cursor-pointer items-center gap-1 rounded-md px-1.5 py-0.5 text-[11px] font-medium text-[#38bdf8] transition-colors hover:bg-[#171a22]"
            >
              <RotateCcw className="h-3 w-3" />
              {t("designerSummary.resetButton")}
            </button>
          )}
        </div>
        <DesignerSummaryGrid
          summary={inspect.designerSettings}
          overrides={item.designerOverrides}
          onChangeOverrides={onChangeItemOverrides}
        />
      </div>

      {inspect.warnings.length > 0 && (
        <div className="flex flex-col gap-2">
          {inspect.warnings.map((w, idx) => (
            <WarningBanner key={`${w.code}-${idx}`} warning={w} />
          ))}
        </div>
      )}

      <div className="mt-auto pt-2">
        <Button
          variant="ghost"
          size="sm"
          className="w-full justify-center"
          onClick={onPickAnotherFile}
        >
          <Upload className="h-3.5 w-3.5" />
          {t("inspector.pickAnotherFile")}
        </Button>
      </div>
    </aside>
  );
};
