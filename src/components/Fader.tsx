import React, { useRef } from "react";

interface FaderProps {
  valueDb: number; // -60 .. +12
  accent?: "amber" | "cyan" | "master";
  showScale?: boolean;
  onChange: (db: number) => void;
}

function dbToPct(db: number): number {
  const clamped = Math.max(-60, Math.min(12, db));
  if (clamped >= 0) {
    return 75 + (clamped / 12) * 25;
  }
  const norm = (clamped + 60) / 60;
  return Math.pow(norm, 1.55) * 75;
}

function pctToDb(pct: number): number {
  const c = Math.max(0, Math.min(100, pct));
  if (c >= 75) {
    return ((c - 75) / 25) * 12;
  }
  const norm = Math.pow(c / 75, 1 / 1.55);
  return norm * 60 - 60;
}

const SCALE_MARKS = [12, 0, -12, -24, -48];

export const Fader: React.FC<FaderProps> = ({
  valueDb,
  accent = "amber",
  showScale = true,
  onChange,
}) => {
  const trackRef = useRef<HTMLDivElement | null>(null);
  const dragRef = useRef<{ active: boolean; startY: number; startDb: number }>({
    active: false,
    startY: 0,
    startDb: 0,
  });

  const pct = dbToPct(valueDb);
  const zeroPct = dbToPct(0);

  const setFromPointer = (clientY: number) => {
    const el = trackRef.current;
    if (!el) return;
    const rect = el.getBoundingClientRect();
    const rel = 1 - (clientY - rect.top) / rect.height;
    const db = pctToDb(rel * 100);
    onChange(Number(db.toFixed(1)));
  };

  const handlePointerDown = (e: React.PointerEvent) => {
    e.preventDefault();
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    dragRef.current = { active: true, startY: e.clientY, startDb: valueDb };
    if (!e.shiftKey) {
      setFromPointer(e.clientY);
    }
  };

  const handlePointerMove = (e: React.PointerEvent) => {
    if (!dragRef.current.active) return;
    if (e.shiftKey) {
      const dy = dragRef.current.startY - e.clientY;
      const next = Math.max(-60, Math.min(12, dragRef.current.startDb + dy * 0.08));
      onChange(Number(next.toFixed(1)));
    } else {
      setFromPointer(e.clientY);
    }
  };

  const handlePointerUp = (e: React.PointerEvent) => {
    dragRef.current.active = false;
    try {
      (e.currentTarget as HTMLElement).releasePointerCapture(e.pointerId);
    } catch {
      // ignore
    }
  };

  const handleWheel = (e: React.WheelEvent) => {
    e.preventDefault();
    const step = e.shiftKey ? 0.2 : 1.0;
    const next = Math.max(-60, Math.min(12, valueDb + (e.deltaY < 0 ? step : -step)));
    onChange(Number(next.toFixed(1)));
  };

  const label = valueDb <= -59.5 ? "-∞" : `${valueDb > 0 ? "+" : ""}${valueDb.toFixed(1)}`;

  const fillGrad =
    accent === "cyan"
      ? "bg-gradient-to-t from-cyan-600/40 via-cyan-400 to-cyan-200"
      : accent === "master"
      ? "bg-gradient-to-t from-indigo-500/60 via-violet-400 to-violet-200"
      : "bg-gradient-to-t from-violet-600/40 via-violet-400 to-violet-200";

  const capLine =
    accent === "cyan"
      ? "bg-cyan-300 shadow-[0_0_6px_#06B6D4]"
      : "bg-violet-300 shadow-[0_0_6px_#7c3aed]";

  return (
    <div className="flex flex-col items-center gap-1.5 flex-1 min-h-0">
      <div className="flex items-stretch justify-center gap-1 flex-1 min-h-[92px] w-full">
        {showScale && (
          <div className="relative w-5 select-none pointer-events-none">
            {SCALE_MARKS.map((mark) => (
              <span
                key={mark}
                style={{ bottom: `${dbToPct(mark)}%` }}
                className={`absolute right-0 translate-y-1/2 font-mono text-[8px] leading-none tabular-nums ${
                  mark === 0 ? "text-slate-300 font-bold" : "text-slate-600"
                }`}
              >
                {mark > 0 ? `+${mark}` : mark}
              </span>
            ))}
          </div>
        )}

        <div
          ref={trackRef}
          className="relative w-8 flex-1 flex justify-center cursor-ns-resize touch-none"
          onPointerDown={handlePointerDown}
          onPointerMove={handlePointerMove}
          onPointerUp={handlePointerUp}
          onDoubleClick={() => onChange(0)}
          onWheel={handleWheel}
          title={`Ganho: ${label} dB (Duplo clique = 0.0 dB | Shift+Arrastar = ajuste fino)`}
        >
          {/* Unity 0 dB Tick */}
          <div
            style={{ bottom: `${zeroPct}%` }}
            className="absolute inset-x-0.5 h-[1px] bg-white/25 pointer-events-none"
          />

          {/* Recessed Track Groove */}
          <div className="relative w-1.5 h-full rounded-full bg-[#05070c] border border-slate-800 overflow-hidden shadow-inner">
            <div
              style={{ height: `${pct}%` }}
              className={`absolute bottom-0 inset-x-0 rounded-full ${fillGrad}`}
            />
          </div>

          {/* Machined Tactile Fader Cap */}
          <div
            style={{ bottom: `${pct}%` }}
            className="fader-cap-machined absolute left-1/2 -translate-x-1/2 translate-y-1/2 w-7 h-4 rounded-[5px] border border-slate-500/80 flex items-center justify-center pointer-events-none"
          >
            <div className={`w-4 h-[2.5px] rounded-full ${capLine}`} />
          </div>
        </div>
      </div>

      <div className="font-mono text-[10px] font-semibold tabular-nums text-slate-200 bg-[#0b101b] border border-slate-800/80 px-1.5 py-0.5 rounded-md min-w-[42px] text-center">
        {label} <span className="text-[8px] text-slate-500">dB</span>
      </div>
    </div>
  );
};
