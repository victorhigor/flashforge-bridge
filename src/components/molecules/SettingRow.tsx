import React from "react";

interface SettingRowProps {
  label: string;
  control: React.ReactNode;
  hint?: string;
  stacked?: boolean;
  headerAction?: React.ReactNode;
}

export const SettingRow: React.FC<SettingRowProps> = ({
  label,
  control,
  hint,
  stacked = false,
  headerAction,
}) => {
  if (stacked) {
    return (
      <div className="flex flex-col gap-1.5 border-b border-[#252a36]/80 py-2.5 last:border-b-0">
        <div className="flex items-center justify-between gap-2">
          <div className="min-w-0 break-words text-xs font-medium text-[#94a3b8]">
            {label}
          </div>
          {headerAction && <div className="shrink-0">{headerAction}</div>}
        </div>
        <div className="w-full min-w-0">{control}</div>
        {hint && (
          <div className="w-full min-w-0 break-words text-[11px] leading-snug text-[#64748b]">
            {hint}
          </div>
        )}
      </div>
    );
  }

  return (
    <div className="flex flex-col gap-1 border-b border-[#252a36]/80 py-2.5 last:border-b-0">
      <div className="flex items-center justify-between gap-3">
        <div className="min-w-0 flex-1 break-words text-xs font-medium text-[#94a3b8]">
          {label}
        </div>
        <div className="max-w-[65%] shrink-0 overflow-hidden">{control}</div>
      </div>
      {hint && (
        <div className="w-full min-w-0 break-words text-[11px] leading-snug text-[#64748b]">
          {hint}
        </div>
      )}
    </div>
  );
};
