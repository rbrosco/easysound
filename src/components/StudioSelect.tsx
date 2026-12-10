import React, { useEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { Check, ChevronDown } from "lucide-react";

export interface SelectOption {
  value: string;
  label: string;
  sublabel?: string;
}

interface StudioSelectProps {
  value: string;
  options: SelectOption[];
  placeholder?: string;
  accent?: "amber" | "cyan" | "slate";
  size?: "xs" | "sm" | "md";
  className?: string;
  title?: string;
  onChange: (value: string) => void;
}

export const StudioSelect: React.FC<StudioSelectProps> = ({
  value,
  options,
  placeholder = "Selecionar...",
  accent = "slate",
  size = "sm",
  className = "",
  title,
  onChange,
}) => {
  const [open, setOpen] = useState(false);
  const [coords, setCoords] = useState<{ top: number; left: number; width: number; openUp: boolean }>({
    top: 0,
    left: 0,
    width: 200,
    openUp: false,
  });
  const btnRef = useRef<HTMLButtonElement | null>(null);
  const menuRef = useRef<HTMLDivElement | null>(null);

  const selected = options.find((o) => o.value === value);

  const updatePosition = () => {
    const el = btnRef.current;
    if (!el) return;
    const rect = el.getBoundingClientRect();
    const menuWidth = Math.max(rect.width, 190);
    const spaceBelow = window.innerHeight - rect.bottom;
    const openUp = spaceBelow < 220 && rect.top > 220;
    const left = Math.min(rect.left, window.innerWidth - menuWidth - 10);
    setCoords({
      top: openUp ? rect.top - 6 : rect.bottom + 6,
      left: Math.max(8, left),
      width: menuWidth,
      openUp,
    });
  };

  useEffect(() => {
    if (!open) return;
    updatePosition();
    const onOutside = (e: MouseEvent) => {
      if (
        btnRef.current?.contains(e.target as Node) ||
        menuRef.current?.contains(e.target as Node)
      ) {
        return;
      }
      setOpen(false);
    };
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") setOpen(false);
    };
    window.addEventListener("mousedown", onOutside);
    window.addEventListener("keydown", onKey);
    window.addEventListener("resize", updatePosition);
    return () => {
      window.removeEventListener("mousedown", onOutside);
      window.removeEventListener("keydown", onKey);
      window.removeEventListener("resize", updatePosition);
    };
  }, [open]);

  const sizeCls =
    size === "xs"
      ? "h-6 px-2 text-[10px] rounded-md"
      : size === "md"
      ? "h-8 px-3 text-xs rounded-lg"
      : "h-7 px-2.5 text-[11px] rounded-lg";

  const ringFocus =
    accent === "amber"
      ? "border-violet-500/35 hover:border-violet-400/60"
      : accent === "cyan"
      ? "border-cyan-500/35 hover:border-cyan-400/60"
      : "border-slate-700/80 hover:border-slate-500/80";

  return (
    <>
      <button
        ref={btnRef}
        type="button"
        title={title ?? selected?.label ?? placeholder}
        onClick={() => setOpen((o) => !o)}
        className={`flex items-center justify-between gap-1.5 bg-[#0a0e16] text-slate-200 border transition-colors shadow-inner outline-none ${sizeCls} ${ringFocus} ${className}`}
      >
        <span className="truncate font-medium text-left">
          {selected ? selected.label : <span className="text-slate-500">{placeholder}</span>}
        </span>
        <ChevronDown
          size={size === "xs" ? 11 : 13}
          className={`shrink-0 text-slate-400 transition-transform duration-150 ${
            open ? "rotate-180 text-violet-400" : ""
          }`}
        />
      </button>

      {open &&
        createPortal(
          <div
            ref={menuRef}
            style={{
              position: "fixed",
              top: coords.top,
              left: coords.left,
              width: coords.width,
              transform: coords.openUp ? "translateY(-100%)" : undefined,
              zIndex: 9999,
            }}
            className="max-h-64 overflow-y-auto rounded-xl bg-[#111726]/98 backdrop-blur-xl border border-slate-700/80 p-1.5 shadow-[0_18px_45px_rgba(0,0,0,0.75)] ring-1 ring-white/5"
          >
            {options.map((opt) => {
              const isSelected = opt.value === value;
              return (
                <button
                  key={opt.value}
                  type="button"
                  onClick={() => {
                    onChange(opt.value);
                    setOpen(false);
                  }}
                  className={`w-full flex items-center justify-between gap-2 px-2.5 py-2 rounded-lg text-left text-[11.5px] transition-colors ${
                    isSelected
                      ? accent === "cyan"
                        ? "bg-cyan-500/20 text-cyan-200 font-semibold"
                        : "bg-violet-500/20 text-violet-200 font-semibold"
                      : "text-slate-200 hover:bg-slate-800/80"
                  }`}
                >
                  <div className="min-w-0 flex-1">
                    <div className="truncate">{opt.label}</div>
                    {opt.sublabel && (
                      <div className="text-[9.5px] text-slate-400 truncate">{opt.sublabel}</div>
                    )}
                  </div>
                  {isSelected && (
                    <Check
                      size={13}
                      className={accent === "cyan" ? "text-cyan-400 shrink-0" : "text-violet-400 shrink-0"}
                    />
                  )}
                </button>
              );
            })}
          </div>,
          document.body
        )}
    </>
  );
};
