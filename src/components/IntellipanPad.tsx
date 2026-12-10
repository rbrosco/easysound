import React, { useRef } from "react";
import type { IntellipanMode } from "../types/mixer";

interface IntellipanPadProps {
  mode: IntellipanMode;
  x: number;
  y: number;
  height?: number;
  onModeChange: (m: IntellipanMode) => void;
  onChange: (x: number, y: number) => void;
}

const MODE_LABELS: Record<IntellipanMode, { top: string; bottom: string; left: string; right: string }> = {
  Color: { top: "CLARO", bottom: "SUAVE", left: "QUENTE", right: "BRILHO" },
  Modulation: { top: "FUNDO", bottom: "SUB", left: "VIBRA", right: "ROBÔ" },
  Position: { top: "PERTO", bottom: "LONGE", left: "ESQ", right: "DIR" },
};

export const IntellipanPad: React.FC<IntellipanPadProps> = ({
  mode,
  x,
  y,
  height = 68,
  onModeChange,
  onChange,
}) => {
  const padRef = useRef<HTMLDivElement | null>(null);
  const dragging = useRef(false);

  const updateFromClient = (clientX: number, clientY: number) => {
    const el = padRef.current;
    if (!el) return;
    const rect = el.getBoundingClientRect();
    const nx = ((clientX - rect.left) / rect.width) * 2 - 1;
    const ny = -(((clientY - rect.top) / rect.height) * 2 - 1);
    onChange(
      Number(Math.max(-1, Math.min(1, nx)).toFixed(2)),
      Number(Math.max(-1, Math.min(1, ny)).toFixed(2))
    );
  };

  const labels = MODE_LABELS[mode];
  const leftPct = (x + 1) * 50;
  const topPct = (1 - y) * 50;

  return (
    <div className="bg-[#090d16] border border-slate-800/90 rounded-xl p-1.5 flex flex-col gap-1.5 shadow-inner">
      <div className="grid grid-cols-3 gap-1">
        {(["Color", "Modulation", "Position"] as IntellipanMode[]).map((m) => (
          <button
            key={m}
            type="button"
            className={`text-[8.5px] font-bold uppercase tracking-wide py-1 rounded-md transition-colors ${
              mode === m
                ? "bg-violet-500/20 text-violet-300 border border-violet-500/40"
                : "bg-slate-900/80 text-slate-500 hover:text-slate-300 border border-transparent"
            }`}
            onClick={() => onModeChange(m)}
          >
            {m === "Color" ? "Cor" : m === "Modulation" ? "Mod" : "Pos"}
          </button>
        ))}
      </div>

      <div
        ref={padRef}
        style={{ height }}
        className="relative w-full rounded-lg border border-slate-800 bg-[radial-gradient(circle_at_center,#1a2336_0%,#070a10_100%)] cursor-crosshair overflow-hidden touch-none"
        onPointerDown={(e) => {
          e.preventDefault();
          dragging.current = true;
          (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
          updateFromClient(e.clientX, e.clientY);
        }}
        onPointerMove={(e) => {
          if (!dragging.current) return;
          updateFromClient(e.clientX, e.clientY);
        }}
        onPointerUp={(e) => {
          dragging.current = false;
          try {
            (e.currentTarget as HTMLElement).releasePointerCapture(e.pointerId);
          } catch {
            // ignore
          }
        }}
        onDoubleClick={() => onChange(0, 0)}
        title="Intellipan 2D — Arraste para moldar timbre/efeito/posição | Duplo clique para centralizar"
      >
        <div className="absolute top-1/2 inset-x-0 h-[1px] bg-white/10 pointer-events-none" />
        <div className="absolute left-1/2 inset-y-0 w-[1px] bg-white/10 pointer-events-none" />
        <span className="absolute top-1 left-1/2 -translate-x-1/2 text-[7.5px] font-mono text-slate-400/70 pointer-events-none">
          {labels.top}
        </span>
        <span className="absolute bottom-1 left-1/2 -translate-x-1/2 text-[7.5px] font-mono text-slate-400/70 pointer-events-none">
          {labels.bottom}
        </span>
        <span className="absolute left-1.5 top-1/2 -translate-y-1/2 text-[7.5px] font-mono text-slate-400/70 pointer-events-none">
          {labels.left}
        </span>
        <span className="absolute right-1.5 top-1/2 -translate-y-1/2 text-[7.5px] font-mono text-slate-400/70 pointer-events-none">
          {labels.right}
        </span>
        <div
          style={{ left: `${leftPct}%`, top: `${topPct}%` }}
          className="absolute w-3 h-3 -translate-x-1/2 -translate-y-1/2 rounded-full bg-violet-400 border-2 border-white shadow-[0_0_12px_#7C3AED] pointer-events-none"
        />
      </div>
    </div>
  );
};
