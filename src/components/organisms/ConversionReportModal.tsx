import React, { useEffect, useId, useMemo, useRef, useState } from "react";
import { Check, ClipboardCopy, X } from "lucide-react";
import { useI18n } from "../../i18n/I18nContext";
import { Badge } from "../atoms/Badge";
import { Button } from "../atoms/Button";
import { ColorSwatch } from "../atoms/ColorSwatch";
import type { ConversionResult, ReportCategory } from "../../types/converter";

interface ConversionReportModalProps {
  open: boolean;
  result: ConversionResult | null;
  onClose: () => void;
}

const CATEGORY_ORDER: ReportCategory[] = [
  "preserved",
  "mapped",
  "adjusted",
  "discarded",
];

function categoryTone(category: ReportCategory): "accent" | "success" | "warning" | "neutral" {
  switch (category) {
    case "preserved":
      return "success";
    case "mapped":
      return "accent";
    case "adjusted":
      return "warning";
    case "discarded":
      return "neutral";
  }
}

export const ConversionReportModal: React.FC<ConversionReportModalProps> = ({
  open,
  result,
  onClose,
}) => {
  const { t } = useI18n();
  const dialogRef = useRef<HTMLDialogElement | null>(null);
  const titleId = useId();
  const [activeTab, setActiveTab] = useState<"load_sheet" | "report">("load_sheet");
  const [selectedCategory, setSelectedCategory] = useState<ReportCategory | "all">("all");
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    const dialog = dialogRef.current;
    if (!dialog) return;

    if (open && result) {
      if (!dialog.open) {
        dialog.showModal();
      }
    } else if (dialog.open) {
      dialog.close();
    }
  }, [open, result]);

  useEffect(() => {
    if (!open) {
      setCopied(false);
      setActiveTab("load_sheet");
      setSelectedCategory("all");
    }
  }, [open]);

  const counts = useMemo(() => {
    const map: Record<ReportCategory, number> = {
      preserved: 0,
      mapped: 0,
      adjusted: 0,
      discarded: 0,
    };
    if (!result) return map;
    for (const entry of result.report.entries) {
      map[entry.category] = (map[entry.category] ?? 0) + 1;
    }
    return map;
  }, [result]);

  const filteredEntries = useMemo(() => {
    if (!result) return [];
    if (selectedCategory === "all") return result.report.entries;
    return result.report.entries.filter((e) => e.category === selectedCategory);
  }, [result, selectedCategory]);

  const handleCopyLoadSheet = async () => {
    if (!result) return;
    const lines: string[] = [
      `${result.outputFileName} — ${result.targetPrinterName} (${result.nozzleDiameter} mm)`,
      `Profile: ${result.appliedProcessProfile}`,
      "",
      ...result.report.loadSheet.map((slot) => {
        const merged =
          slot.mergedFromSlots.length > 0
            ? ` [merged: ${slot.mergedFromSlots.map((m) => `#${m.originalIndex} ${m.color}`).join(", ")}]`
            : "";
        const usedTag = slot.isUsed ? "" : " (unused/padding)";
        return `${slot.headLabel}: ${slot.material} ${slot.color} | ${slot.mappedProfile} | Nozzle ${slot.nozzleTemp || "-"} °C / Bed ${slot.bedTemp || "-"} °C${merged}${usedTag}`;
      }),
    ];
    try {
      await navigator.clipboard.writeText(lines.join("\n"));
      setCopied(true);
      window.setTimeout(() => setCopied(false), 2000);
    } catch {
      // Fallback silencioso si el portapapeles no esta disponible
    }
  };

  if (!result) return null;

  const { report } = result;

  return (
    <dialog
      ref={dialogRef}
      aria-labelledby={titleId}
      onCancel={(e) => {
        e.preventDefault();
        onClose();
      }}
      onClose={() => {
        if (open) onClose();
      }}
      onClick={(e) => {
        if (e.target === dialogRef.current) {
          onClose();
        }
      }}
      className="m-auto max-h-[86vh] w-[min(94vw,680px)] rounded-2xl border border-[#252a36] bg-[#111319] p-0 text-[#f1f5f9] shadow-2xl backdrop:bg-[#0b0c10]/75 backdrop:backdrop-blur-sm"
    >
      <div className="flex max-h-[86vh] flex-col p-6">
        <div className="flex items-start justify-between gap-3">
          <div className="min-w-0">
            <h2
              id={titleId}
              className="text-base font-bold tracking-tight text-[#f1f5f9]"
            >
              {t("report.title")}
            </h2>
            <p className="mt-0.5 truncate text-xs text-[#94a3b8]">
              {t("report.subtitle", {
                fileName: result.outputFileName,
                printer: result.targetPrinterName,
              })}
            </p>
          </div>
          <button
            type="button"
            onClick={onClose}
            aria-label={t("report.closeAria")}
            className="cursor-pointer rounded-lg p-1.5 text-[#94a3b8] transition-colors hover:bg-[#171a22] hover:text-[#f1f5f9]"
          >
            <X className="h-4 w-4" />
          </button>
        </div>

        <div className="mt-4 flex flex-wrap gap-1.5">
          {report.trimmedUnusedFilaments > 0 && (
            <Badge tone="neutral">
              {t("report.chipTrimmed", { count: report.trimmedUnusedFilaments })}
            </Badge>
          )}
          {report.mergedColorCount > 0 && (
            <Badge tone="accent">
              {t("report.chipMerged", { count: report.mergedColorCount })}
            </Badge>
          )}
          {report.primeTowerDisabled && (
            <Badge tone="success">{t("report.chipPrimeTowerOff")}</Badge>
          )}
          {report.paintedSupportsEnabled && (
            <Badge tone="accent">{t("report.chipPaintedSupports")}</Badge>
          )}
          {report.clampedTemperatures > 0 && (
            <Badge tone="warning">
              {t("report.chipClampedTemps", { count: report.clampedTemperatures })}
            </Badge>
          )}
        </div>

        <div className="mt-4 flex gap-1 rounded-xl border border-[#252a36] bg-[#0e1015] p-1 text-xs">
          <button
            type="button"
            onClick={() => setActiveTab("load_sheet")}
            className={`flex-1 cursor-pointer rounded-lg px-3 py-1.5 font-medium transition-colors ${
              activeTab === "load_sheet"
                ? "bg-[#3b82f6] text-white"
                : "text-[#94a3b8] hover:text-[#f1f5f9]"
            }`}
          >
            {t("report.tabLoadSheet")}
          </button>
          <button
            type="button"
            onClick={() => setActiveTab("report")}
            className={`flex-1 cursor-pointer rounded-lg px-3 py-1.5 font-medium transition-colors ${
              activeTab === "report"
                ? "bg-[#3b82f6] text-white"
                : "text-[#94a3b8] hover:text-[#f1f5f9]"
            }`}
          >
            {t("report.tabDetails", { count: report.entries.length })}
          </button>
        </div>

        <div className="mt-4 min-h-0 flex-1 overflow-y-auto pr-1">
          {activeTab === "load_sheet" ? (
            <div className="flex flex-col gap-2">
              {report.loadSheet.map((slot) => (
                <div
                  key={slot.slotIndex}
                  className={`flex flex-col gap-2 rounded-xl border p-3 text-xs ${
                    slot.isUsed
                      ? "border-[#252a36] bg-[#0e1015]"
                      : "border-[#252a36]/60 bg-[#0e1015]/50 opacity-70"
                  }`}
                >
                  <div className="flex flex-wrap items-center justify-between gap-2">
                    <div className="flex items-center gap-2.5">
                      <span className="rounded-md bg-[#1e293b] px-2 py-0.5 font-mono text-[11px] font-bold text-[#38bdf8]">
                        {slot.headLabel}
                      </span>
                      <ColorSwatch color={slot.color} label={slot.color} size="md" />
                      <div>
                        <div className="flex items-center gap-1.5 font-semibold text-[#f1f5f9]">
                          <span>{slot.material}</span>
                          <span className="font-mono text-[11px] font-normal text-[#94a3b8]">
                            {slot.color}
                          </span>
                          {!slot.isUsed && (
                            <span className="rounded bg-[#252a36] px-1.5 py-0.5 text-[10px] text-[#94a3b8]">
                              {t("report.paddingTag")}
                            </span>
                          )}
                        </div>
                        <div className="text-[11px] text-[#94a3b8]">
                          {slot.mappedProfile}
                        </div>
                      </div>
                    </div>

                    <div className="flex items-center gap-3 font-mono text-[11px] text-[#cbd5e1]">
                      <span>
                        {t("report.nozzleTempLabel")}:{" "}
                        <strong>{slot.nozzleTemp ? `${slot.nozzleTemp}°C` : "—"}</strong>
                      </span>
                      <span>
                        {t("report.bedTempLabel")}:{" "}
                        <strong>{slot.bedTemp ? `${slot.bedTemp}°C` : "—"}</strong>
                      </span>
                    </div>
                  </div>

                  {slot.mergedFromSlots.length > 0 && (
                    <div className="flex flex-wrap items-center gap-1.5 border-t border-[#252a36] pt-2 text-[11px] text-[#94a3b8]">
                      <span>{t("report.mergedFromLabel")}</span>
                      {slot.mergedFromSlots.map((m) => (
                        <span
                          key={m.originalIndex}
                          className="inline-flex items-center gap-1 rounded-md border border-[#252a36] bg-[#111319] px-1.5 py-0.5 font-mono text-[10px] text-[#cbd5e1]"
                        >
                          <ColorSwatch color={m.color} size="sm" />
                          #{m.originalIndex} {m.color}
                        </span>
                      ))}
                    </div>
                  )}
                </div>
              ))}
            </div>
          ) : (
            <div className="flex flex-col gap-3">
              <div className="flex flex-wrap gap-1.5">
                <button
                  type="button"
                  onClick={() => setSelectedCategory("all")}
                  className={`cursor-pointer rounded-lg border px-2.5 py-1 text-[11px] font-medium transition-colors ${
                    selectedCategory === "all"
                      ? "border-[#38bdf8] bg-[#38bdf8]/15 text-[#7dd3fc]"
                      : "border-[#252a36] bg-[#0e1015] text-[#94a3b8] hover:text-[#f1f5f9]"
                  }`}
                >
                  {t("report.filterAll")} ({report.entries.length})
                </button>
                {CATEGORY_ORDER.map((cat) => (
                  <button
                    key={cat}
                    type="button"
                    onClick={() => setSelectedCategory(cat)}
                    className={`cursor-pointer rounded-lg border px-2.5 py-1 text-[11px] font-medium transition-colors ${
                      selectedCategory === cat
                        ? "border-[#38bdf8] bg-[#38bdf8]/15 text-[#7dd3fc]"
                        : "border-[#252a36] bg-[#0e1015] text-[#94a3b8] hover:text-[#f1f5f9]"
                    }`}
                  >
                    {t(`report.categories.${cat}`)} ({counts[cat]})
                  </button>
                ))}
              </div>

              {filteredEntries.length === 0 ? (
                <div className="rounded-xl border border-[#252a36] bg-[#0e1015] p-6 text-center text-xs text-[#64748b]">
                  {t("report.emptyCategory")}
                </div>
              ) : (
                <div className="flex flex-col gap-1.5">
                  {filteredEntries.map((entry, idx) => (
                    <div
                      key={`${entry.category}-${entry.key}-${idx}`}
                      className="flex items-center justify-between gap-3 rounded-lg border border-[#252a36] bg-[#0e1015] px-3 py-2 text-xs"
                    >
                      <div className="flex min-w-0 items-center gap-2">
                        <Badge tone={categoryTone(entry.category)}>
                          {t(`report.categories.${entry.category}`)}
                        </Badge>
                        <span className="truncate font-mono text-[11px] text-[#f1f5f9]">
                          {entry.key}
                        </span>
                      </div>
                      <span className="shrink-0 text-right text-[11px] text-[#cbd5e1]">
                        {entry.detail}
                      </span>
                    </div>
                  ))}
                </div>
              )}
            </div>
          )}
        </div>

        <div className="mt-4 flex items-center justify-between gap-2 border-t border-[#252a36] pt-4">
          <Button
            variant="secondary"
            size="sm"
            onClick={() => void handleCopyLoadSheet()}
          >
            {copied ? (
              <>
                <Check className="h-3.5 w-3.5 text-[#34d399]" />
                {t("report.copiedButton")}
              </>
            ) : (
              <>
                <ClipboardCopy className="h-3.5 w-3.5" />
                {t("report.copyLoadSheetButton")}
              </>
            )}
          </Button>
          <Button variant="primary" size="sm" onClick={onClose}>
            {t("report.closeButton")}
          </Button>
        </div>
      </div>
    </dialog>
  );
};
