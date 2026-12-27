import React from "react";

interface PreviewQualityBadgeProps {
  isSimplified: boolean;
  canToggle: boolean;
  disabled?: boolean;
  label: string;
  actionLabel: string;
  tooltip?: string;
  onToggle: () => void;
}

export const PreviewQualityBadge: React.FC<PreviewQualityBadgeProps> = ({
  isSimplified,
  canToggle,
  disabled = false,
  label,
  actionLabel,
  tooltip,
  onToggle,
}) => {
  const dotColor = isSimplified ? "bg-[#38bdf8]" : "bg-[#34d399]";

  if (!canToggle) {
    return (
      <div
        title={tooltip}
        className="pointer-events-auto absolute left-4 top-3 z-10 inline-flex items-center gap-1.5 rounded-full border border-[#252a36] bg-[#111319]/85 px-3 py-1 text-[11px] font-medium text-[#94a3b8] backdrop-blur-sm"
      >
        <span className={`h-1.5 w-1.5 rounded-full ${dotColor}`} />
        <span>{label}</span>
      </div>
    );
  }

  return (
    <button
      type="button"
      title={tooltip}
      disabled={disabled}
      onClick={onToggle}
      className="pointer-events-auto absolute left-4 top-3 z-10 inline-flex cursor-pointer items-center gap-2 rounded-full border border-[#252a36] bg-[#111319]/88 px-3 py-1 text-[11px] font-medium text-[#cbd5e1] backdrop-blur-sm transition-colors hover:border-[#38bdf8]/60 hover:bg-[#161b26] hover:text-[#f1f5f9] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[#38bdf8]/60 disabled:cursor-not-allowed disabled:opacity-60"
    >
      <span className={`h-1.5 w-1.5 shrink-0 rounded-full ${dotColor}`} />
      <span>{label}</span>
      <span className="h-3 w-px bg-[#252a36]" aria-hidden="true" />
      <span className={isSimplified ? "text-[#38bdf8]" : "text-[#34d399]"}>
        {actionLabel}
      </span>
    </button>
  );
};
